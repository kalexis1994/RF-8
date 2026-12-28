//! Key routing is latched on note-on. Moving the division cannot strand a gate.
use crate::{parameters::*, voice::Voice};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Zone {
    Whole,
    Dual,
    Upper,
    Lower,
}

impl Zone {
    pub fn for_key(settings: &Parameters, key: u8) -> Self {
        match settings[KEY_MODE] as u8 {
            1 => Self::Dual,
            2 if key < settings[SPLIT_POINT] as u8 => Self::Lower,
            2 => Self::Upper,
            _ => Self::Whole,
        }
    }

    pub fn arpeggio(settings: &Parameters) -> Self {
        match settings[KEY_MODE] as u8 {
            1 => Self::Dual,
            2 => Self::Lower,
            _ => Self::Whole,
        }
    }

    fn pools(self) -> &'static [(usize, usize)] {
        match self {
            Self::Whole => &[(0, 8)],
            Self::Dual => &[(0, 4), (4, 8)],
            Self::Upper => &[(0, 4)],
            Self::Lower => &[(4, 8)],
        }
    }

    pub fn release(self, voices: &mut [Voice; 8]) {
        for &(start, end) in self.pools() {
            for voice in &mut voices[start..end] {
                voice.gate = false;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Keyboard {
    pub pedal: bool,
    pub down: u128,
    pub arp_keys: u128,
    sequence: u64,
}

impl Keyboard {
    pub fn holding(&self, settings: &Parameters, lower: bool) -> bool {
        if settings[KEY_MODE] != 2. {
            self.pedal || settings[UPPER_HOLD] == 1. || settings[LOWER_HOLD] == 1.
        } else if lower {
            self.pedal || settings[LOWER_HOLD] == 1.
        } else {
            settings[UPPER_HOLD] == 1.
        }
    }

    pub fn play(&mut self, voices: &mut [Voice; 8], zone: Zone, key: u8) -> [bool; 2] {
        if zone == Zone::Dual {
            // Both halves of a layered note always use the same voice number,
            // even if the two releases finish at different times.
            for voice in voices.iter_mut().filter(|v| v.key == key) {
                voice.gate = false;
            }
            let trigger = !voices.iter().any(|voice| voice.gate);
            let available =
                (0..4).filter(|&i| !voices[i].gate || self.down & (1 << voices[i].key) == 0);
            if let Some(i) = available.min_by_key(|&i| {
                (
                    voices[i].active || voices[i + 4].active,
                    voices[i].gate,
                    voices[i].age,
                )
            }) {
                self.sequence += 1;
                voices[i].start(key, self.sequence);
                voices[i + 4].start(key, self.sequence);
            }
            return [trigger; 2];
        }
        let mut delays = [false; 2];
        for &(start, end) in zone.pools() {
            let pool = &mut voices[start..end];
            for voice in pool.iter_mut().filter(|v| v.key == key) {
                voice.gate = false;
            }
            delays[start / 4] = !pool.iter().any(|v| v.gate);
            // Four held keys have priority in each part. Sustain-only notes can be reused.
            let available = pool
                .iter_mut()
                .filter(|v| zone == Zone::Whole || !v.gate || self.down & (1 << v.key) == 0);
            if let Some(voice) = available.min_by_key(|v| (v.active, v.gate, v.age)) {
                self.sequence += 1;
                voice.start(key, self.sequence);
            }
        }
        delays
    }
}
