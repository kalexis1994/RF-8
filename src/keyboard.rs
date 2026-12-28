//! Key routing is latched on note-on. Moving the division cannot strand a gate.
use crate::{held_keys::HeldKeys, parameters::*, voice::Voice};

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

    pub fn index(self) -> usize {
        usize::from(self == Self::Lower)
    }

    pub fn slots(self) -> std::ops::Range<usize> {
        match self {
            Self::Whole => 0..8,
            Self::Dual | Self::Upper => 0..4,
            Self::Lower => 4..8,
        }
    }

    pub fn voices(self) -> std::ops::Range<usize> {
        if self == Self::Dual {
            0..8
        } else {
            self.slots()
        }
    }

    pub fn manual_zones(settings: &Parameters) -> &'static [Self] {
        match (
            settings[KEY_MODE] as u8,
            settings[ARPEGGIATOR_ENABLED] == 1.,
        ) {
            (2, true) => &[Self::Upper],
            (_, true) => &[],
            (2, false) => &[Self::Upper, Self::Lower],
            (1, false) => &[Self::Dual],
            _ => &[Self::Whole],
        }
    }
}

#[derive(Default)]
pub(crate) struct Keyboard {
    pub pedal: bool,
    pub down: HeldKeys,
    pub arp_keys: u128,
    pub lower_keys: u128,
    pub assigned: [HeldKeys; 2],
    pub sequence: u64,
}

impl Keyboard {
    pub fn close(&mut self, voices: &mut [Voice; 8], zone: Zone) {
        self.assigned[zone.index()].clear();
        if zone == Zone::Whole {
            self.assigned[1].clear();
        }
        for voice in &mut voices[zone.voices()] {
            voice.gate = false;
        }
    }

    pub fn holding(&self, settings: &Parameters, lower: bool) -> bool {
        if settings[KEY_MODE] != 2. {
            self.pedal || settings[UPPER_HOLD] == 1. || settings[LOWER_HOLD] == 1.
        } else if lower {
            self.pedal || settings[LOWER_HOLD] == 1.
        } else {
            settings[UPPER_HOLD] == 1.
        }
    }
}
