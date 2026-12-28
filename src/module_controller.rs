//! One independent parameter scanner per four voices and a shared pitch interface.
mod acquisition;
mod converter;
#[cfg(test)]
mod depth_tests;
mod modulation_depth;
mod panel;
mod pitch;
#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod service_sweep;
#[cfg(test)]
mod tests;
use crate::{EnvelopeTiming, parameters::*, voice::VoiceCoefficients};
pub use acquisition::ScanCalibration;
use acquisition::{Acquisition, ScanClock};
use panel::{ROUTES, decode, destination};
pub(crate) use pitch::PitchScanner;

const SLOTS: usize = 32;
const POST_ROUTES: [usize; 5] = [
    VIBRATO_DEPTH,
    PITCH_ENVELOPE_DEPTH,
    PULSE_WIDTH_MODULATION,
    CROSS_MODULATION,
    OSCILLATOR_TWO_CENTS,
];

pub(crate) struct Board {
    pub settings: Parameters,
    pub rates: VoiceCoefficients,
    profile: ScanCalibration,
    acquisition: Acquisition,
    clock: ScanClock,
    previous_volts: f64,
    held: [f64; 23],
    targets: [f64; 23],
    post_targets: [f64; 5],
    post_voltages: [f64; 5],
    post_step: f64,
    initialized: bool,
}

impl Board {
    pub fn new(
        raw: &Parameters,
        hz: f32,
        timing: &[EnvelopeTiming; 2],
        profile: ScanCalibration,
    ) -> Self {
        let mut board = Self {
            settings: *raw,
            rates: VoiceCoefficients::new(raw, hz, timing),
            profile,
            acquisition: Acquisition::new(profile, SLOTS, 1000., 10e-9),
            clock: ScanClock::default(),
            previous_volts: 0.,
            held: [0.; 23],
            targets: [0.; 23],
            post_targets: [0.; 5],
            post_voltages: [0.; 5],
            post_step: -(-1. / (f64::from(hz) * 0.010)).exp_m1(),
            initialized: false,
        };
        board.edit(raw, hz, timing);
        board
    }

    pub fn reset(&mut self, raw: &Parameters, hz: f32, timing: &[EnvelopeTiming; 2]) {
        *self = Self::new(raw, hz, timing, self.profile);
    }

    pub fn edit(&mut self, raw: &Parameters, hz: f32, timing: &[EnvelopeTiming; 2]) {
        let old = self.settings;
        let seed = !self.initialized || old[CONTROL_PATH] != raw[CONTROL_PATH];
        self.settings = *raw;
        if raw[CONTROL_PATH] != 0. {
            if seed {
                self.clock = ScanClock::default();
                self.previous_volts = 0.;
            }
            for (slot, route) in ROUTES.into_iter().enumerate() {
                let index = destination(route, raw);
                self.targets[slot] = self
                    .profile
                    .converter
                    .apply(self.profile.command_volts(index, raw[index]), 8);
                if seed {
                    self.held[slot] = self.targets[slot];
                    self.settings[index] = self.profile.depth(index, self.held[slot], raw[index]);
                } else {
                    self.settings[index] = old[destination(route, &old)];
                }
            }
            if seed {
                self.post_targets = std::array::from_fn(|slot| {
                    if matches!(slot, 0 | 2) {
                        self.held[slot]
                    } else {
                        f64::from(self.settings[destination(POST_ROUTES[slot], raw)])
                    }
                });
                self.post_voltages = self.post_targets;
            }
        }
        self.rates = VoiceCoefficients::new(&self.settings, hz, timing);
    }

    fn refresh(&mut self, slot: usize, raw: &Parameters, hz: f32, timing: &[EnvelopeTiming; 2]) {
        let target = self.targets[slot];
        let cell = &mut self.held[slot];
        let track = &self.acquisition;
        *cell = track
            .capture(slot, *cell, self.previous_volts, target)
            .clamp(0., 5.);
        self.previous_volts = target;
        let average = *cell - 0.5 * track.off_seconds * track.loss_per_second[slot];
        let index = destination(ROUTES[slot], raw);
        // C17 and C22 smooth voltage before TR21 and TR14A convert it to current.
        if matches!(slot, 0 | 2) {
            self.post_targets[slot] = average;
            return;
        }
        let value = decode(index, average, raw[index]);
        if slot < POST_ROUTES.len() {
            self.post_targets[slot] = value.into();
            return;
        }
        if value == self.settings[index] {
            return;
        }
        self.settings[index] = value;
        // Regenerate only coefficients whose input just changed.
        match index {
            OSCILLATOR_MIX => {
                self.rates.mixer = crate::mixer::Coefficients::new(&self.settings, hz)
            }
            LFO_RATE_HZ | LFO_DELAY_SECONDS => {
                self.rates.lfo = crate::lfo::Rates::new(&self.settings, hz)
            }
            ENVELOPE_ONE_ATTACK..=ENVELOPE_TWO_RELEASE => {
                self.rates.envelopes =
                    crate::envelope::ControllerRates::new(&self.settings, hz, timing)
            }
            _ => {}
        }
    }

    pub fn advance(&mut self, raw: &Parameters, hz: f32, timing: &[EnvelopeTiming; 2]) {
        self.initialized = true;
        if raw[CONTROL_PATH] == 0. {
            return;
        }
        self.clock.advance(f64::from(hz).recip());
        while let Some(address) = self.clock.next::<SLOTS>(self.acquisition.slot_seconds) {
            // Address zero is open. The final bank services the switch latches.
            if (1..=23).contains(&address) {
                self.refresh(address - 1, raw, hz, timing);
            } else {
                self.previous_volts = 0.;
            }
        }
        // R116/C17, R150/C23, R114/C22, R152/C24 and R99/C13.
        for (i, route) in POST_ROUTES.into_iter().enumerate() {
            let value = &mut self.post_voltages[i];
            let target = self.post_targets[i];
            *value += self.post_step * (target - *value);
            if (target - *value).abs() < 1e-12 {
                *value = target;
            }
            let index = destination(route, raw);
            self.settings[index] = if matches!(i, 0 | 2) {
                self.profile.depth(index, *value, raw[index])
            } else {
                *value as f32
            };
        }
        self.rates.pitch_path.set_depths(&self.settings);
    }
}
