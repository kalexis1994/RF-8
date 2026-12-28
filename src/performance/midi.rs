//! One arpeggiator drives Whole, both layers, or the Lower bank in Split.
use crate::{
    arpeggiator::Gate, assignment::Assignment, keyboard::Zone, parameters::*,
    performance::Performance,
};

impl Performance {
    pub fn change_assignment(&mut self, settings: &Parameters) {
        self.keyboard.change_assignment(&mut self.voices, settings);
    }

    /// Clock changes in Split must leave the upper player's envelopes running.
    pub fn reassign(&mut self, settings: &Parameters, mode_changed: bool) {
        let lower_only = !mode_changed && settings[KEY_MODE] == 2.;
        let zone = if lower_only { Zone::Lower } else { Zone::Whole };
        self.keyboard.close(&mut self.voices, zone);
        self.arpeggiator = Default::default();
        self.keyboard.arp_keys = 0;
        let down = self.keyboard.down;
        for &key in down.notes() {
            if lower_only {
                if self.keyboard.lower_keys & (1 << key) != 0 {
                    self.route(Zone::Lower, key, settings);
                }
            } else {
                self.press(key, settings);
            }
        }
    }

    fn play(&mut self, zone: Zone, key: u8, settings: &Parameters) {
        if self
            .keyboard
            .strike(&mut self.voices, zone, key, Assignment::selected(settings))
        {
            if zone != Zone::Lower {
                self.lfo.trigger_delay();
            }
            if matches!(zone, Zone::Dual | Zone::Lower) {
                self.lower_lfo.trigger_delay();
            }
        }
    }

    pub(crate) fn apply_gate(&mut self, gate: Gate, settings: &Parameters) {
        let zone = Zone::arpeggio(settings);
        match gate {
            Gate::Hold => {}
            Gate::Close => self.keyboard.close(&mut self.voices, zone),
            Gate::Open(key) => {
                self.keyboard.close(&mut self.voices, zone);
                self.play(zone, key, settings);
            }
        }
    }

    fn release_unheld(&mut self, settings: &Parameters) {
        for &zone in Zone::manual_zones(settings) {
            if self.keyboard.holding(settings, zone == Zone::Lower) {
                continue;
            }
            let keys = &mut self.keyboard.assigned[zone.index()];
            let before = keys.notes().len();
            keys.retain(|key| self.keyboard.down.notes().contains(&key));
            if keys.notes().len() != before {
                self.keyboard.distribute(
                    &mut self.voices,
                    zone,
                    Assignment::selected(settings),
                    None,
                );
            }
        }
    }

    pub fn update_hold(&mut self, settings: &Parameters) {
        self.release_unheld(settings);
        if settings[ARPEGGIATOR_ENABLED] == 1. && !self.keyboard.holding(settings, true) {
            self.arpeggiator.retain(self.keyboard.arp_keys);
            if self.arpeggiator.is_empty() {
                self.apply_gate(Gate::Close, settings);
            }
        }
    }

    fn press(&mut self, key: u8, settings: &Parameters) {
        let zone = Zone::for_key(settings, key);
        self.keyboard.down.press(key);
        if zone == Zone::Lower {
            self.keyboard.lower_keys |= 1 << key;
        } else {
            self.keyboard.lower_keys &= !(1 << key);
        }
        self.route(zone, key, settings);
    }

    fn route(&mut self, zone: Zone, key: u8, settings: &Parameters) {
        if settings[ARPEGGIATOR_ENABLED] == 1. && zone != Zone::Upper {
            if self.keyboard.arp_keys == 0 && self.keyboard.holding(settings, true) {
                self.arpeggiator.clear_keys();
            }
            self.keyboard.arp_keys |= 1 << key;
            self.arpeggiator.press(key);
        } else {
            self.play(zone, key, settings);
        }
    }

    fn release_key(&mut self, key: u8, settings: &Parameters) {
        self.keyboard.down.release(key);
        self.keyboard.lower_keys &= !(1 << key);
        if self.keyboard.arp_keys & (1 << key) != 0 {
            self.keyboard.arp_keys &= !(1 << key);
            if !self.keyboard.holding(settings, true) {
                self.arpeggiator.release(key);
                if self.arpeggiator.is_empty() {
                    self.apply_gate(Gate::Close, settings);
                }
            }
        }
        self.release_unheld(settings);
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
            0x90 if value > 0 => {
                if self.computune.accept_note() {
                    self.press(key, settings);
                }
            }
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
                    self.keyboard.down.clear();
                    self.keyboard.lower_keys = 0;
                    self.keyboard.arp_keys = 0;
                    self.keyboard.close(&mut self.voices, Zone::Whole);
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
