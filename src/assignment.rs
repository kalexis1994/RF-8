//! Logical notes occupy one physical voice, or a matched pair in Dual.
use crate::{
    keyboard::{Keyboard, Zone},
    parameters::*,
    voice::Voice,
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Assignment {
    Solo,
    Unison,
    PolyOne,
    PolyTwo,
}

impl Assignment {
    pub fn selected(settings: &Parameters) -> Self {
        match settings[ASSIGN_MODE] as u8 {
            0 => Self::Solo,
            1 => Self::Unison,
            3 => Self::PolyTwo,
            _ => Self::PolyOne,
        }
    }

    fn free_slot(self, voices: &[Voice; 8], zone: Zone) -> Option<usize> {
        let mut available = zone.slots().filter(|&i| !voices[i].gate);
        if self == Self::PolyTwo {
            // Fixed priority keeps the same glide capacitors in play across chords.
            available.next()
        } else {
            available.min_by_key(|&i| voices[i].age)
        }
    }

    fn capacity(self, zone: Zone) -> usize {
        if self == Self::Solo {
            128
        } else {
            zone.slots().len()
        }
    }
}

impl Keyboard {
    /// Return true on the first gate of a phrase, for the board's LFO delay.
    pub fn strike(
        &mut self,
        voices: &mut [Voice; 8],
        zone: Zone,
        key: u8,
        mode: Assignment,
    ) -> bool {
        let held = &mut self.assigned[zone.index()];
        if held.notes().len() == mode.capacity(zone) && !held.notes().contains(&key) {
            // Never steal a physically held note. Sustain alone does not reserve a slot.
            let Some(reusable) = held
                .notes()
                .iter()
                .copied()
                .find(|note| !self.down.notes().contains(note))
            else {
                return false;
            };
            held.release(reusable);
        }
        let first = if mode == Assignment::Solo {
            held.notes().is_empty()
        } else {
            held.notes().iter().all(|&note| note == key)
        };
        held.press(key);
        self.distribute(voices, zone, mode, Some(key));
        first
    }

    /// Keep sounding copies where possible. Unison moves only surplus voices
    /// and gives indivisible remainders to earlier keys in playing order.
    pub fn distribute(
        &mut self,
        voices: &mut [Voice; 8],
        zone: Zone,
        mode: Assignment,
        strike: Option<u8>,
    ) {
        let notes = self.assigned[zone.index()].notes();
        let Some(&low) = notes.iter().min() else {
            self.close(voices, zone);
            return;
        };
        if mode == Assignment::Solo {
            let first = zone.slots().start;
            if !voices[first].gate {
                self.sequence += 1;
                zone.start_slot(voices, first, low, self.sequence);
            } else if voices[first].key != low {
                zone.retune_slot(voices, first, low);
            }
            for slot in zone.slots().skip(1) {
                zone.release_slot(voices, slot, true);
            }
            return;
        }
        let mut needed = [1usize; 8];
        if mode == Assignment::Unison {
            let slots = zone.slots().len();
            for (i, copies) in needed.iter_mut().take(notes.len()).enumerate() {
                *copies = slots / notes.len() + usize::from(i < slots % notes.len());
            }
        }
        for slot in zone.slots() {
            let key = voices[slot].key;
            if voices[slot].gate
                && (strike != Some(key) || mode == Assignment::PolyTwo)
                && let Some(i) = notes.iter().position(|&note| note == key)
                && needed[i] > 0
            {
                // A Poly-2 re-strike under Hold already has the correct glide origin.
                if strike == Some(key) {
                    self.sequence += 1;
                    zone.start_slot(voices, slot, key, self.sequence);
                }
                needed[i] -= 1;
                continue;
            }
            // Retire surplus Unison copies on a switch to polyphony.
            let surplus = voices[slot].gate && notes.contains(&key) && strike.is_none();
            let damp = surplus || (mode == Assignment::PolyTwo && strike.is_some());
            zone.release_slot(voices, slot, damp);
        }
        for (&key, copies) in notes.iter().zip(needed) {
            for _ in 0..copies {
                let Some(slot) = mode.free_slot(voices, zone) else {
                    return;
                };
                self.sequence += 1;
                zone.start_slot(voices, slot, key, self.sequence);
            }
        }
    }

    pub fn change_assignment(&mut self, voices: &mut [Voice; 8], settings: &Parameters) {
        let mode = Assignment::selected(settings);
        let zones: &[Zone] = match settings[KEY_MODE] as u8 {
            1 => &[Zone::Dual],
            2 => &[Zone::Upper, Zone::Lower],
            _ => &[Zone::Whole],
        };
        for &zone in zones {
            // Solo remembers more fallback keys than a polyphonic pool can admit.
            self.assigned[zone.index()].truncate(mode.capacity(zone));
            self.distribute(voices, zone, mode, None);
        }
    }
}

impl Zone {
    fn start_slot(self, voices: &mut [Voice; 8], slot: usize, key: u8, age: u64) {
        voices[slot].start(key, age);
        if self == Self::Dual {
            voices[slot + 4].start(key, age);
        }
    }

    fn retune_slot(self, voices: &mut [Voice; 8], slot: usize, key: u8) {
        voices[slot].retune_legato(key);
        if self == Self::Dual {
            voices[slot + 4].retune_legato(key);
        }
    }

    fn release_slot(self, voices: &mut [Voice; 8], slot: usize, damp: bool) {
        voices[slot].release(damp);
        if self == Self::Dual {
            voices[slot + 4].release(damp);
        }
    }
}
