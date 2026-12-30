//! IC7/IC14 selection, source loading and the BA662 differential pairs.
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    oscillator::SelectorSample,
};

// Both selectors have a 15 V supply span. Use the CD4052B 25 °C proxy.
const SWITCH_OHMS: f64 = 125.;
const LEVEL_INPUT: f64 = 100e3 + 470.;
// R102/R104 load the same IC14 output independently of X-MOD depth.
const SECOND_INPUT: f64 = 1. / (1. / LEVEL_INPUT + 1. / (100e3 + 330.));
pub(crate) const NOISE_BUS_OHMS: f64 = (SECOND_INPUT + SWITCH_OHMS) / 4.;

#[derive(Clone, Copy)]
enum Source {
    Pulse,
    Ramp,
    Continuous,
}

#[derive(Clone, Copy)]
pub(super) struct Port {
    divider: f64,
    source: Source,
}

impl Port {
    fn new(channel: usize, source_ohms: f64, source: Source) -> Self {
        let load = [LEVEL_INPUT, SECOND_INPUT][channel];
        Self {
            divider: 470. / LEVEL_INPUT * load / (load + SWITCH_OHMS + source_ohms),
            source,
        }
    }

    pub(super) fn pulse(channel: usize) -> Self {
        // Conducting comparator, 4.7 kΩ series and 10 kΩ pull-down.
        Self::new(channel, 4700. * 10000. / 14700., Source::Pulse)
    }

    pub(super) fn select(channel: usize, waveform: u8) -> Self {
        match (channel, waveform) {
            (1, 3) => Self::new(channel, 0., Source::Continuous), // R7 is on the shared noise board.
            (_, 1) => Self::new(channel, 10e3, Source::Ramp),
            (_, 2 | 3) => Self::pulse(channel),
            _ => Self::new(channel, 10e3, Source::Continuous),
        }
    }

    pub(super) fn fraction(self, volts: f64) -> f64 {
        pair_current(self.divider * volts / THERMAL_PAIR_VOLTS)
    }

    pub(super) fn transfer(self, offset: f64) -> Transfer {
        match self.source {
            Source::Pulse => {
                // Integrate high and low currents separately at fractional edges.
                let low = pair_current(offset / THERMAL_PAIR_VOLTS);
                let high = pair_current((10. * self.divider + offset) / THERMAL_PAIR_VOLTS);
                Transfer::Pulse {
                    low,
                    delta: (high - low) / 10.,
                }
            }
            Source::Ramp => Transfer::Ramp {
                slope: self.divider / THERMAL_PAIR_VOLTS,
                bias: offset / THERMAL_PAIR_VOLTS,
            },
            Source::Continuous => Transfer::Continuous {
                divider: self.divider,
                offset,
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Transfer {
    Pulse { low: f64, delta: f64 },
    Ramp { slope: f64, bias: f64 },
    Continuous { divider: f64, offset: f64 },
}

impl Transfer {
    // Mean current over one unsynchronized cycle at the initial control voltages.
    // Ramp and triangle both spend equal time in equal voltage intervals.
    pub(super) fn cycle_mean(self, channel: usize, duty: f64) -> f64 {
        let uniform = |slope: f64, bias: f64| {
            let span = 10. * slope;
            ((bias + span).cosh().ln() - bias.cosh().ln()) / span
        };
        match self {
            Self::Pulse { low, delta } => low + delta * 10. * duty,
            Self::Ramp { slope, bias } => uniform(slope, bias),
            Self::Continuous { divider, offset } if channel == 0 => {
                uniform(divider / THERMAL_PAIR_VOLTS, offset / THERMAL_PAIR_VOLTS)
            }
            // Approximate the sine shaper and noise bus as centered.
            Self::Continuous { offset, .. } => pair_current(offset / THERMAL_PAIR_VOLTS),
        }
    }

    pub(super) fn current_fraction(&self, sample: &SelectorSample, channel: usize) -> f64 {
        let volts = sample.volts[channel];
        match *self {
            Self::Pulse { low, delta } => low + delta * volts,
            Self::Ramp { slope, bias } => {
                if let Some(span) = sample.rising_span(channel) {
                    let width = slope * span;
                    if width <= 0.04 {
                        // Integrate the quadratic term about the midpoint.
                        let center = pair_current(slope * volts + bias);
                        return center - center * (1. - center * center) * width * width / 12.;
                    }
                }
                let origin = bias.cosh().ln();
                sample.ramp_mean(channel, |v| {
                    ((slope * v + bias).cosh().ln() - origin) / slope
                })
            }
            Self::Continuous { divider, offset } => {
                pair_current((divider * volts + offset) / THERMAL_PAIR_VOLTS)
            }
        }
    }
}
