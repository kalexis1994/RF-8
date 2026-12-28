//! Forward-only model. The table argument is the voltage across R and D.
include!(concat!(env!("OUT_DIR"), "/noise_diodes.rs"));

fn drop_volts(table: &[f64; 1025], drive: f64) -> f64 {
    let address = (drive * 64.).min(1024.);
    let left = (address as usize).min(1023);
    table[left] + (address - left as f64) * (table[left + 1] - table[left])
}

pub(super) fn charge_resistor_volts(drive: f64) -> f64 {
    if drive > 0. {
        drive - drop_volts(&DETECTOR, drive)
    } else {
        0.
    }
}

pub(super) fn protected_output(volts: f64) -> f64 {
    if volts < -5. {
        -5. - drop_volts(&PROTECTION, -5. - volts)
    } else if volts > 10. {
        10. + drop_volts(&PROTECTION, volts - 10.)
    } else {
        volts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detector_and_rail_clamps_respect_series_resistance() {
        assert_eq!(charge_resistor_volts(-1.), 0.);
        assert!((charge_resistor_volts(1.) - 0.58359433).abs() < 1e-7);
        for volts in [-5., -3., 0., 7., 10.] {
            assert_eq!(protected_output(volts), volts);
        }
        let drop = protected_output(11.) - 10.;
        assert!((0.55..0.65).contains(&drop));
        assert!((protected_output(-6.) + 5. + drop).abs() < 1e-12);
        assert!(protected_output(11.) > protected_output(10.5));
    }
}
