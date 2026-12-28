//! One arpeggiator drives Whole, both layers, or the Lower bank in Split.
use crate::{arpeggiator::Gate, keyboard::Zone, parameters::*, performance::Performance};

impl Performance {
    /// Clock changes in Split must leave the upper player's envelopes running.
    pub fn reassign(&mut self, settings: &Parameters, mode_changed: bool) {
        let lower_only = !mode_changed && settings[KEY_MODE] == 2.;
        let zone = if lower_only { Zone::Lower } else { Zone::Whole };
        zone.release(&mut self.voices);
        self.arpeggiator = Default::default();
        self.keyboard.arp_keys = 0;
        let mut notes = self.keyboard.down;
        while notes != 0 {
            let key = notes.trailing_zeros() as u8;
            notes &= notes - 1;
            if !lower_only || Zone::for_key(settings, key) == Zone::Lower {
                self.press(key, settings);
            }
        }
    }

    fn play(&mut self, zone: Zone, key: u8) {
        let [upper, lower] = self.keyboard.play(&mut self.voices, zone, key);
        if upper {
            self.lfo.trigger_delay();
        }
        if lower {
            self.lower_lfo.trigger_delay();
        }
    }

    pub(crate) fn apply_gate(&mut self, gate: Gate, settings: &Parameters) {
        let zone = Zone::arpeggio(settings);
        match gate {
            Gate::Hold => {}
            Gate::Close => zone.release(&mut self.voices),
            Gate::Open(key) => {
                zone.release(&mut self.voices);
                self.play(zone, key);
            }
        }
    }

    pub fn update_hold(&mut self, settings: &Parameters) {
        let arp = settings[ARPEGGIATOR_ENABLED] == 1.;
        let split = settings[KEY_MODE] == 2.;
        for (index, voice) in self.voices.iter_mut().enumerate() {
            if arp && (!split || index >= 4) {
                continue;
            }
            if !self.keyboard.holding(settings, index >= 4)
                && self.keyboard.down & (1 << voice.key) == 0
            {
                voice.gate = false;
            }
        }
        if arp && !self.keyboard.holding(settings, true) {
            self.arpeggiator.retain(self.keyboard.arp_keys);
            if self.arpeggiator.is_empty() {
                self.apply_gate(Gate::Close, settings);
            }
        }
    }

    fn press(&mut self, key: u8, settings: &Parameters) {
        let zone = Zone::for_key(settings, key);
        self.keyboard.down |= 1 << key;
        if settings[ARPEGGIATOR_ENABLED] == 1. && zone != Zone::Upper {
            if self.keyboard.arp_keys == 0 && self.keyboard.holding(settings, true) {
                self.arpeggiator.clear_keys();
            }
            self.keyboard.arp_keys |= 1 << key;
            self.arpeggiator.press(key);
        } else {
            self.play(zone, key);
        }
    }

    fn release_key(&mut self, key: u8, settings: &Parameters) {
        self.keyboard.down &= !(1 << key);
        if self.keyboard.arp_keys & (1 << key) != 0 {
            self.keyboard.arp_keys &= !(1 << key);
            if !self.keyboard.holding(settings, true) {
                self.arpeggiator.release(key);
                if self.arpeggiator.is_empty() {
                    self.apply_gate(Gate::Close, settings);
                }
            }
        }
        for (index, voice) in self.voices.iter_mut().enumerate() {
            if settings[ARPEGGIATOR_ENABLED] == 1. && (settings[KEY_MODE] != 2. || index >= 4) {
                continue;
            }
            if voice.key == key && !self.keyboard.holding(settings, index >= 4) {
                voice.gate = false;
            }
        }
    }

    pub fn handle_midi(&mut self, data: [u8; 3], length: u8, settings: &Parameters) {
        let [status, key, value] = data;
        let arp = settings[ARPEGGIATOR_ENABLED] > 0.5;
        if arp && settings[ARP_CLOCK] == 0. && length == 1 {
            let gate = self.arpeggiator.transport(status, settings);
            self.apply_gate(gate, settings);
            return;
        }
        if length != 3 || key >= 128 || value >= 128 {
            return;
        }
        match status & 0xf0 {
            0x90 if value > 0 => self.press(key, settings),
            0x80 | 0x90 => self.release_key(key, settings),
            0xb0 => match key {
                80 => {
                    self.lfo.pad_pressed = value >= 64;
                    self.lower_lfo.pad_pressed = value >= 64;
                }
                1 => self.modulation_wheel = value as f32 / 127.,
                64 => {
                    self.keyboard.pedal = value >= 64;
                    self.update_hold(settings);
                }
                119 if arp && settings[ARP_CLOCK] == 1. => {
                    let gate = self.arpeggiator.external_gate(value >= 64, settings);
                    self.apply_gate(gate, settings)
                }
                120 => self.reset(),
                123 => {
                    self.arpeggiator.clear_keys();
                    self.keyboard.down = 0;
                    self.keyboard.arp_keys = 0;
                    Zone::Whole.release(&mut self.voices);
                }
                _ => {}
            },
            0xe0 => {
                self.midi_bender_position =
                    ((value as u16 * 128 + key as u16) as f32 - 8192.) / 8192.
            }
            _ => {}
        }
    }
}
