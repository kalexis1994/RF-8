use crate::held_keys::HeldKeys;
use crate::parameters::*;

pub enum Gate {
    Hold,
    Open(u8),
    Close,
}

#[derive(Default)]
pub struct Arpeggiator {
    keys: HeldKeys,
    next_step: usize,
    random_state: u32,
    transport_running: bool,
    midi_pulse: u8,
    internal_phase: f64,
    first_step_pending: bool,
}

impl Arpeggiator {
    pub fn contains(&self, key: u8) -> bool {
        self.keys.notes().contains(&key)
    }
    pub fn is_empty(&self) -> bool {
        self.keys.notes().is_empty()
    }
    pub fn retain(&mut self, pressed: u128) {
        self.keys.retain(|key| pressed & (1 << key) != 0);
    }
    pub fn clear_keys(&mut self) {
        self.keys.clear();
    }
    pub fn press(&mut self, key: u8) {
        if self.contains(key) || key > 127 {
            return;
        }
        if self.is_empty() {
            self.next_step = 0;
            self.internal_phase = 0.;
            self.first_step_pending = true;
        }
        self.keys.press(key);
    }
    pub fn release(&mut self, key: u8) {
        self.keys.release(key);
    }
    pub fn external_gate(&mut self, high: bool, parameters: &Parameters) -> Gate {
        if !high || self.is_empty() {
            return Gate::Close;
        }
        let sequence_length = self.keys.notes().len() * parameters[OCTAVE_SPAN] as usize;
        let direction = parameters[PLAYBACK_DIRECTION] as u8;
        let last = sequence_length - 1;
        let period = if direction == 2 {
            (2 * last).max(1)
        } else {
            sequence_length
        };
        let step = self.next_step % period;
        let position = match direction {
            1 => last - step,
            2 => last - last.abs_diff(step),
            3 => {
                self.random_state = self
                    .random_state
                    .wrapping_mul(1664525)
                    .wrapping_add(1013904223);
                (self.random_state >> 8) as usize % sequence_length
            }
            _ => step,
        };
        // Keep the cursor relative to this cycle when the chord changes.
        self.next_step = (step + 1) % period;
        let key = self.keys.notes()[position % self.keys.notes().len()] as usize;
        let transposed = key + 12 * (position / self.keys.notes().len());
        if transposed > 127 {
            Gate::Close
        } else {
            Gate::Open(transposed as u8)
        }
    }
    pub fn transport(&mut self, status: u8, parameters: &Parameters) -> Gate {
        match status {
            0xfa => {
                self.next_step = 0;
                self.midi_pulse = 0;
                self.transport_running = true;
                Gate::Close
            }
            0xfb => {
                self.transport_running = true;
                Gate::Hold
            }
            0xfc => {
                self.transport_running = false;
                Gate::Close
            }
            0xf8 if self.transport_running => {
                let pulses_per_step = [12, 8, 6][parameters[CLOCK_DIVISION] as usize];
                let pulse = self.midi_pulse % pulses_per_step;
                self.midi_pulse = (pulse + 1) % pulses_per_step;
                if pulse == 0 || pulse == pulses_per_step / 2 {
                    self.external_gate(pulse == 0, parameters)
                } else {
                    Gate::Hold
                }
            }
            _ => Gate::Hold,
        }
    }
    pub fn advance_internal(&mut self, parameters: &Parameters, sample_rate_hz: f32) -> Gate {
        if self.is_empty() {
            return Gate::Hold;
        }
        let steps_per_beat = [2., 3., 4.][parameters[CLOCK_DIVISION] as usize];
        let phase_step =
            parameters[TEMPO_BPM] as f64 * steps_per_beat / (60. * sample_rate_hz as f64);
        let gate = if self.first_step_pending || self.internal_phase >= 1. {
            self.first_step_pending = false;
            self.internal_phase = self.internal_phase.fract();
            self.external_gate(true, parameters)
        } else if self.internal_phase >= 0.5 && self.internal_phase - phase_step < 0.5 {
            Gate::Close
        } else {
            Gate::Hold
        };
        self.internal_phase += phase_step;
        gate
    }
}
