pub type Parameters = [f32; PARAMETER_COUNT];
include!(concat!(env!("OUT_DIR"), "/compiled_catalog.rs"));

#[cfg(test)]
pub fn legacy_programs<const COUNT: usize>() -> impl Iterator<Item = (&'static str, Parameters)> {
    FACTORY_PROGRAMS.iter().map(|&(id, mut values)| {
        values[COUNT..].copy_from_slice(&PANEL_DEFAULTS[COUNT..]);
        (id, values)
    })
}
