use crate::parameters::*;
pub fn encode(parameters: &Parameters, output: &mut [u8]) -> Option<usize> {
    let buffer = output.get_mut(..4 + PARAMETER_COUNT * 4)?;
    buffer[..4].copy_from_slice(b"RF8\x14");
    for (destination, value) in buffer[4..]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(storable(*parameters))
    {
        destination.copy_from_slice(&value.to_le_bytes());
    }
    Some(buffer.len())
}
pub fn decode(data: &[u8]) -> Option<Parameters> {
    const LEGACY_COUNT: usize = 36;
    let count = match data.get(..4)? {
        b"RF8\x01" => LEGACY_COUNT,
        b"RF8\x02" => 42,
        b"RF8\x03" => 45,
        b"RF8\x04" => 46,
        b"RF8\x05" => 47,
        b"RF8\x06" => 49,
        b"RF8\x07" => 52,
        b"RF8\x08" => 53,
        b"RF8\x09" => 58,
        b"RF8\x0a" => 59,
        b"RF8\x0b" => 60,
        b"RF8\x0c" => 61,
        b"RF8\x0d" => 67,
        b"RF8\x0e" => 68,
        b"RF8\x0f" => 69,
        b"RF8\x10" => 78,
        b"RF8\x11" => 126,
        b"RF8\x12" => 127,
        b"RF8\x13" => 130,
        b"RF8\x14" => PARAMETER_COUNT,
        _ => return None,
    };
    if data.len() != 4 + count * 4 {
        return None;
    }
    let mut parameters = PANEL_DEFAULTS;
    for (index, source) in data[4..].as_chunks::<4>().0.iter().enumerate() {
        let value = f32::from_le_bytes(*source);
        if !(MINIMUM[index]..=MAXIMUM[index]).contains(&value)
            || (STEP[index] == 1. && value.fract() != 0.)
        {
            return None;
        }
        parameters[index] = value;
    }
    if count <= 78 {
        mirror_upper_patch(&mut parameters);
    }
    if count <= 126 && parameters[ARPEGGIATOR_ENABLED] == 1. {
        parameters[ASSIGN_MODE] = 3.;
    }
    Some(storable(parameters))
}

fn storable(mut parameters: Parameters) -> Parameters {
    parameters[BENDER_POSITION] = 0.;
    parameters[PAD_PRESS] = 0.;
    parameters
}
