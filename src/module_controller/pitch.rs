//! OPH122 / OPH122A. The KCV holds precede the portamento and pitch summers.
use super::{Acquisition, ScanCalibration, ScanClock};
use crate::{parameters::*, voice::Voice};

pub(crate) struct PitchScanner {
    profile: ScanCalibration,
    acquisition: Acquisition,
    clock: ScanClock,
    volts: [f64; 16],
    previous: f64,
    mode: u8,
    age: [f64; 16],
}

impl Default for PitchScanner {
    fn default() -> Self {
        Self::new(ScanCalibration::pitch())
    }
}

fn command(
    voice: &Voice,
    index: usize,
    raw: &Parameters,
    mode: u8,
    profile: &ScanCalibration,
) -> f64 {
    let mut key = if voice.age == 0 { 69 } else { voice.key };
    let range = if index == 0 {
        12. * raw[OSCILLATOR_ONE_OCTAVE]
    } else {
        if raw[OSCILLATOR_TWO_LOW_RANGE] > 0.5 {
            key = 36;
        }
        raw[OSCILLATOR_TWO_SEMITONES]
    };
    let bits = if mode == 2 { 12 } else { 14 };
    let ideal = voice.oscillators.calibration[index].converter_voltage(key, range.into(), bits);
    profile.converter.apply(ideal, bits)
}

impl PitchScanner {
    pub fn restart(&self) -> Self {
        Self::new(self.profile)
    }
    pub fn new(profile: ScanCalibration) -> Self {
        Self {
            profile,
            acquisition: Acquisition::new(profile, 16, 0., 33e-9),
            clock: ScanClock::default(),
            volts: [0.; 16],
            age: [0.; 16],
            previous: 0.,
            mode: 0,
        }
    }

    #[cfg(test)]
    pub fn advance(&mut self, voices: &mut [Voice; 8], raw: &Parameters, hz: f32) {
        self.advance_parts(voices, [raw, raw], hz)
    }

    pub fn advance_parts(&mut self, voices: &mut [Voice; 8], parts: [&Parameters; 2], hz: f32) {
        let mode = parts[0][CONTROL_PATH] as u8;
        if mode != self.mode {
            self.mode = mode;
            self.clock = ScanClock::default();
            if mode == 0 {
                for voice in voices {
                    voice.oscillators.held_pitch = None;
                }
                return;
            }
            self.volts = std::array::from_fn(|i| {
                command(&voices[i / 2], i % 2, parts[i / 8], mode, &self.profile)
            });
            self.previous = self.volts[15];
            // Seed at the end of H2, one slot before A1 refreshes.
            self.age = std::array::from_fn(|i| (15 - i) as f64 * self.acquisition.slot_seconds);
        }
        if mode == 0 {
            return;
        }
        let seconds = f64::from(hz).recip();
        for age in &mut self.age {
            *age += seconds;
        }
        self.clock.advance(seconds);
        while let Some(i) = self.clock.next::<16>(self.acquisition.slot_seconds) {
            let target = command(&voices[i / 2], i % 2, parts[i / 8], mode, &self.profile);
            self.volts[i] = self
                .acquisition
                .capture(i, self.volts[i], self.previous, target);
            self.previous = target;
            self.age[i] = self.clock.remainder().max(0.);
        }
        for (slot, voice) in voices.iter_mut().enumerate() {
            let pair = &mut voice.oscillators;
            pair.held_pitch = Some(std::array::from_fn(|core| {
                let i = slot * 2 + core;
                let loss = self.age[i].min(self.acquisition.off_seconds)
                    * self.acquisition.loss_per_second[i];
                pair.calibration[core].effective_pitch(self.volts[i] - loss)
            }));
        }
    }
}
