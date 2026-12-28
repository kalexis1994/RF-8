//! Master reset changes the same slave waveform that drives master pitch.
//! Re-evaluate from saved states, committing each physical state only once.
use super::integrator::Sweep;
use super::{
    Controls, Integrator, OscillatorPair, PitchMemory, PitchPath, RESET_VOLTS, Tap,
    charging_current, frequency_hz,
};

struct MasterStep {
    core: Integrator,
    pitch: PitchMemory,
    sweep: Sweep,
}

struct SlaveStep {
    core: Integrator,
    shaper: super::waveform_conversion::SineStage,
    selected_volts: f64,
}

fn charge(
    core: &mut Integrator,
    pitch: &mut PitchMemory,
    target: f64,
    drift: super::thermal::PitchDrift,
    calibration: &super::OscillatorCalibration,
    path: &PitchPath,
) -> Sweep {
    let voltage = pitch.advance(target, path.settling_fraction);
    let effective = drift.apply(voltage) + calibration.residual_octaves;
    let current = charging_current(frequency_hz(effective, path.reference_hz));
    let flyback_seconds = if path.flyback_seconds > 0. {
        path.flyback_seconds
    } else {
        calibration.flyback_seconds
    };
    core.advance_with_flyback(current, path.substep_seconds, flyback_seconds)
}

impl OscillatorPair {
    pub(super) fn advance(&mut self, controls: &Controls, path: &PitchPath) -> f64 {
        self.advance_coupled::<true>(controls, path)
    }

    pub(super) fn advance_coupled<const CORRECT: bool>(
        &mut self,
        controls: &Controls,
        path: &PitchPath,
    ) -> f64 {
        let slave = charge(
            &mut self.slave,
            &mut self.pitch[1],
            controls.targets[1],
            self.drift[1],
            &self.calibration[1],
            path,
        );
        let tap = controls.second_tap;
        let initial_sine = self.sine;
        let free_core = self.slave;

        // The slave pitch is independent of the master. Each evaluation
        // reuses its free sweep, with a different set of discharge times.
        let select_slave = |master: Option<Sweep>| {
            let mut core = free_core;
            let mut shaper = initial_sine;
            let sine = if let Some(sync) = master {
                let mean = core.synchronized_mean(slave, sync, Tap::SineJunction);
                shaper.synchronized_output(slave, sync, mean, path)
            } else {
                shaper.output(slave.mean(Tap::SineJunction), path.sine_feedback)
            };
            let selected = match (tap, master) {
                (Tap::SineJunction, _) => sine,
                (_, Some(sync)) => core.synchronized_mean(slave, sync, tap),
                (_, None) => slave.mean(tap),
            };
            SlaveStep {
                core,
                shaper,
                selected_volts: selected,
            }
        };
        let initial_master = self.master;
        let initial_pitch = self.pitch[0];
        let cross_gain = self.calibration[0].modulation(path.cross_gain);
        let predict_master = |selected: f64| {
            let mut core = initial_master;
            let mut pitch = initial_pitch;
            let target = controls.targets[0] + cross_gain * selected;
            let sweep = charge(
                &mut core,
                &mut pitch,
                target,
                self.drift[0],
                &self.calibration[0],
                path,
            );
            MasterStep { core, pitch, sweep }
        };

        let mut slave_result = select_slave(None);
        let mut master_result = predict_master(slave_result.selected_volts);
        let reaches_threshold = |sweep: Sweep| sweep.start + sweep.cycles >= 1.;
        if controls.synchronized && reaches_threshold(master_result.sweep) {
            slave_result = select_slave(Some(master_result.sweep));
            if CORRECT && path.cross_gain != 0. && !matches!(tap, Tap::Noise(_)) {
                master_result = predict_master(slave_result.selected_volts);
                let revised = master_result.sweep;
                slave_result = select_slave(reaches_threshold(revised).then_some(revised));
            }
        }

        self.master = master_result.core;
        self.pitch[0] = master_result.pitch;
        self.slave = slave_result.core;
        self.sine = slave_result.shaper;
        let master = master_result.sweep;
        let selected = slave_result.selected_volts;
        let triangle = self
            .triangle
            .output(master.mean(Tap::Triangle), path.triangle_feedback);
        let first = match controls.first_tap {
            Tap::Triangle => triangle,
            other => master.mean(other),
        } - RESET_VOLTS * 0.5;
        let second = match tap {
            Tap::SineJunction | Tap::Noise(_) => selected,
            _ => selected - RESET_VOLTS * 0.5,
        };
        (first + controls.balance * (second - first)) / 5.
    }
}
