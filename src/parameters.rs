pub type Parameters = [f32; PARAMETER_COUNT];
include!(concat!(env!("OUT_DIR"), "/compiled_catalog.rs"));

pub fn built_in_programs() -> impl Iterator<Item = &'static (&'static str, Parameters)> {
    FACTORY_PROGRAMS.iter().chain(SOUND_SET_PROGRAMS)
}

pub fn mirror_upper_patch(panel: &mut Parameters) {
    for &(upper, lower) in PART_BINDINGS {
        panel[lower] = panel[upper];
    }
}

pub fn select_patch(panel: &mut Parameters, selector: usize, index: usize) {
    let patch = &built_in_programs()
        .nth(index)
        .expect("Validated patch address")
        .1;
    for &(upper, lower) in PART_BINDINGS {
        panel[if selector == LOWER_PROGRAM {
            lower
        } else {
            upper
        }] = patch[upper];
    }
    panel[selector] = index as f32;
}

/// Project the second edit buffer onto the same circuit inputs as the first.
pub fn lower_settings(panel: &Parameters) -> Parameters {
    let mut lower = *panel;
    if panel[KEY_MODE] != 0. {
        for &(destination, source) in PART_BINDINGS {
            lower[destination] = panel[source];
        }
    }
    if panel[KEY_MODE] == 2. && panel[PORTAMENTO_MODE] == 2. {
        lower[PORTAMENTO_MODE] = 0.;
    }
    lower
}

#[cfg(test)]
pub fn legacy_programs<const COUNT: usize>() -> impl Iterator<Item = (&'static str, Parameters)> {
    FACTORY_PROGRAMS.iter().map(|&(id, mut values)| {
        values[COUNT..].copy_from_slice(&PANEL_DEFAULTS[COUNT..]);
        mirror_upper_patch(&mut values);
        (id, values)
    })
}
