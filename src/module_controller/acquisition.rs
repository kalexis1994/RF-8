//! First-order DAC settling and acquisition through one selected 4051 path.
//! See docs/controller/circuit_model.md for timing assumptions.
#[derive(Clone, Copy)]
pub struct ScanCalibration {
    pub(super) vibrato_anchor: super::modulation_depth::VibratoAnchor,
    pub(super) converter: super::converter::Converter,
    slot_seconds: f64,
    aperture_seconds: f64,
    switch_ohms: f64,
    settling_seconds: f64,
    common_leakage_amps: f64,
    hold_leakage_amps: [f64; 23],
    measured_holds: usize,
    release_coulombs: f64,
}

impl ScanCalibration {
    /// Positive leakage removes charge. Positive switch injection adds charge.
    pub fn from_measurements(
        slot_us: f64,
        aperture_us: f64,
        switch_ohms: f64,
        settling_us: f64,
        leakage_pa: f64,
        release_pc: f64,
    ) -> Option<Self> {
        if !(10.0..=1000.).contains(&slot_us)
            || !(1.0..=slot_us).contains(&aperture_us)
            || !(10.0..=2000.).contains(&switch_ohms)
            || !(0.01..=slot_us / 8.).contains(&settling_us)
            || !(-10000.0..=10000.).contains(&leakage_pa)
            || !(-100.0..=100.).contains(&release_pc)
        {
            return None;
        }
        Some(Self {
            vibrato_anchor: Default::default(),
            converter: Default::default(),
            slot_seconds: slot_us * 1e-6,
            aperture_seconds: aperture_us * 1e-6,
            switch_ohms,
            settling_seconds: settling_us * 1e-6,
            common_leakage_amps: leakage_pa * 1e-12,
            hold_leakage_amps: [0.; 23],
            measured_holds: 0,
            release_coulombs: release_pc * 1e-12,
        })
    }

    /// Replace the common current for a matching bank only. Use A1, A2
    /// through H2 for pitch, or the 23 populated module addresses in order.
    pub fn with_hold_leakage_pa(mut self, readings: &[f64]) -> Option<Self> {
        if !matches!(readings.len(), 16 | 23) {
            return None;
        }
        for (amps, pa) in self.hold_leakage_amps.iter_mut().zip(readings) {
            if !(-10000.0..=10000.).contains(pa) {
                return None;
            }
            *amps = pa * 1e-12;
        }
        self.measured_holds = readings.len();
        Some(self)
    }

    /// Supply TP2 or interface readings at zero and each single-bit code.
    /// Profiles apply only at the measured resolution. Bits are LSB first.
    pub fn with_converter_readings(
        mut self,
        zero_volts: f64,
        one_hot_volts: &[f64],
    ) -> Option<Self> {
        self.converter = super::converter::Converter::measured(zero_volts, one_hot_volts)?;
        Some(self)
    }

    pub fn module() -> Self {
        Self::from_measurements(160., 40., 180., 1., 0., 0.).unwrap()
    }

    pub fn pitch() -> Self {
        Self::from_measurements(80., 64., 180., 1., 0., 0.).unwrap()
    }
}

pub(super) struct Acquisition {
    pub slot_seconds: f64,
    retained: f64,
    previous_weight: f64,
    injection_volts: f64,
    pub loss_per_second: [f64; 23],
    pub off_seconds: f64,
}

impl Acquisition {
    pub fn new(profile: ScanCalibration, slots: usize, series_ohms: f64, farads: f64) -> Self {
        let track = profile.aperture_seconds;
        let rc = (profile.switch_ohms + series_ohms) * farads;
        let dac = profile.settling_seconds;
        let retained = (-track / rc).exp();
        let blank = profile.slot_seconds - track;
        // Convolve the remaining DAC error with the track pole. Evaluate the
        // repeated-pole limit without subtracting almost equal exponentials.
        let tail = if (rc - dac).abs() < 1e-7 * rc {
            retained * track / rc
        } else {
            dac * (retained - (-track / dac).exp()) / (rc - dac)
        };
        Self {
            slot_seconds: profile.slot_seconds,
            retained,
            previous_weight: (-blank / dac).exp() * tail,
            injection_volts: profile.release_coulombs / farads,
            loss_per_second: if matches!((slots, profile.measured_holds), (16, 16) | (32, 23)) {
                profile.hold_leakage_amps.map(|amps| amps / farads)
            } else {
                [profile.common_leakage_amps / farads; 23]
            },
            off_seconds: profile.slot_seconds * slots as f64 - track,
        }
    }

    pub fn capture(&self, channel: usize, held: f64, previous: f64, target: f64) -> f64 {
        let start = held - self.loss_per_second[channel] * self.off_seconds;
        target
            + self.retained * (start - target)
            + self.previous_weight * (previous - target)
            + self.injection_volts
    }
}

/// Slot transitions are independent of block boundaries and may outnumber samples.
#[derive(Default)]
pub(super) struct ScanClock {
    elapsed: f64,
    address: usize,
}

impl ScanClock {
    pub fn advance(&mut self, seconds: f64) {
        self.elapsed += seconds;
    }
    pub fn next<const SLOTS: usize>(&mut self, slot_seconds: f64) -> Option<usize> {
        if self.elapsed + 1e-15 < slot_seconds {
            return None;
        }
        self.elapsed -= slot_seconds;
        let current = self.address;
        self.address = (current + 1) % SLOTS;
        Some(current)
    }
    pub fn remainder(&self) -> f64 {
        self.elapsed
    }
}
