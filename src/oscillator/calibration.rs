//! Late Computune two-point transfer, service addendum p. 39.
//! Voltages in the oscillator core are represented in equivalent octaves.
pub const PITCH_STEP_VOLTS: f64 = 10. / 16384.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OscillatorCalibration {
    octaves_per_volt: f64,
    volts_per_octave: f64,
    offset_octaves: f64,
    command_offset: f64,
    pub(super) residual_octaves: f64,
    pub(super) flyback_seconds: f64,
}

impl Default for OscillatorCalibration {
    fn default() -> Self {
        Self {
            octaves_per_volt: 1.,
            volts_per_octave: 1.,
            offset_octaves: 0.,
            command_offset: 0.,
            residual_octaves: 0.,
            flyback_seconds: 0.,
        }
    }
}

impl OscillatorCalibration {
    /// Supply signed errors in cents (positive means sharp) at the two
    /// uncorrected KCV voltages. Reject fits that cannot cover keys 0..96
    /// within the pitch DAC. Host notes outside that span may extrapolate.
    pub fn from_errors_cents(at_three_volts: f64, at_eight_volts: f64) -> Option<Self> {
        // Both readings must also lie in the modeled 0..10 V pitch span.
        if !(0.0..=10.).contains(&(3. + at_three_volts / 1200.))
            || !(0.0..=10.).contains(&(8. + at_eight_volts / 1200.))
        {
            return None;
        }
        let slope = 1. + (at_eight_volts - at_three_volts) / 6000.;
        if !slope.is_finite() || slope <= 0. {
            return None;
        }
        let offset = at_three_volts / 1200. + 3. * (1. - slope);
        let result = Self {
            octaves_per_volt: slope,
            volts_per_octave: slope.recip(),
            offset_octaves: offset,
            command_offset: offset,
            ..Self::default()
        };
        if !(result.control_voltage(1.) >= 0.
            && result.control_voltage(9.) <= 10. - PITCH_STEP_VOLTS)
        {
            return None;
        }
        Some(result)
    }

    /// Per-core values after two-point tuning. Use residual errors relative
    /// to the quantized model at the reference temperature. The panel spread
    /// adds to this offset. A nonzero panel flyback overrides the bench time.
    pub fn with_post_tune_response(
        mut self,
        residual_cents: f64,
        flyback_microseconds: f64,
    ) -> Option<Self> {
        if !(-100.0..=100.).contains(&residual_cents)
            || !(0.0..=10.).contains(&flyback_microseconds)
        {
            return None;
        }
        self.residual_octaves = residual_cents / 1200.;
        self.flyback_seconds = flyback_microseconds * 1e-6;
        Some(self)
    }

    fn control_voltage(self, ideal: f64) -> f64 {
        (ideal - self.command_offset) * self.volts_per_octave
    }

    pub(crate) fn reference_trim(self) -> Self {
        Self {
            command_offset: self.offset_octaves,
            volts_per_octave: self.octaves_per_volt.recip(),
            ..self
        }
    }

    /// Read the unmodulated log-frequency response at Kn24 and Kn84. Only
    /// the inverse keyboard law changes. The physical converter stays put.
    pub(crate) fn measure(
        self,
        drift: super::thermal::PitchDrift,
        first_pass: bool,
    ) -> Option<(Self, f64)> {
        let response = |volts| drift.for_tuning(self.effective_pitch(volts));
        let error = |volts| (response(volts) - volts) * 1200.;
        // Preserve the bench profile bit for bit at its reference temperature.
        let fit = if drift.for_tuning(3.) == 3. && drift.for_tuning(8.) == 8. {
            self.reference_trim()
        } else {
            Self::from_errors_cents(error(3.), error(8.))?
        };
        let remaining = |target| {
            let command = if first_pass {
                target
            } else {
                self.control_voltage(target)
            };
            (response(command) - target).abs() * 1200.
        };
        let detune_cents = remaining(3.).max(remaining(8.));
        Some((
            Self {
                command_offset: fit.command_offset,
                volts_per_octave: fit.volts_per_octave,
                ..self
            },
            detune_cents,
        ))
    }

    pub(crate) fn effective_pitch(self, volts: f64) -> f64 {
        self.modulation(volts) + self.offset_octaves
    }

    fn ideal_voltage(midi_key: u8, range_semitones: f64) -> f64 {
        let key_number = f64::from(midi_key) - 36. + 12. + range_semitones;
        8. - (84. - key_number) / 12.
    }

    pub(crate) fn converter_voltage(self, key: u8, range: f64, bits: usize) -> f64 {
        let command = self.control_voltage(Self::ideal_voltage(key, range));
        if !(0.0..10.0).contains(&command) {
            return command;
        }
        let levels = (1 << bits) as f64;
        let step = 10. / levels;
        (command / step).round().min(levels - 1.) * step
    }

    pub(super) fn key_voltage(self, midi_key: u8, range_semitones: f64) -> f64 {
        self.effective_pitch(self.converter_voltage(midi_key, range_semitones, 14))
    }

    pub(super) fn modulation(self, volts: f64) -> f64 {
        self.octaves_per_volt * volts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_example_compensates_slope_and_offset_before_quantization() {
        let tuning = OscillatorCalibration::from_errors_cents(20., -30.).unwrap();
        // The printed example rounds W to 0.084 before calculating Vk24.
        assert!((tuning.control_voltage(8.) - 8.025).abs() < 0.001);
        assert!((tuning.control_voltage(3.) - 2.985).abs() < 0.002);
        let mut worst = 0_f64;
        for key in 0..=96 {
            let measured = tuning.key_voltage(24 + key, 0.);
            let target = 1. + f64::from(key) / 12.;
            worst = worst.max((measured - target).abs() * 1200.);
        }
        println!("Service example, 97 key codes, maximum residual {worst:.6} cents");
        assert!(worst <= 600. * PITCH_STEP_VOLTS);
        for (low, high) in [
            (f64::NAN, 0.),
            (0., f64::INFINITY),
            (3000., -3000.),
            (0., -2000.),
        ] {
            assert!(OscillatorCalibration::from_errors_cents(low, high).is_none());
        }
    }
}
