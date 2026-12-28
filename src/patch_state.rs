use crate::parameters::*;
pub fn encode(parameters: &Parameters, output: &mut [u8]) -> Option<usize> {
    let buffer = output.get_mut(..4 + PARAMETER_COUNT * 4)?;
    buffer[..4].copy_from_slice(b"RF8\x01");
    for (destination, value) in buffer[4..]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(parameters)
    {
        destination.copy_from_slice(&value.to_le_bytes());
    }
    Some(buffer.len())
}
pub fn decode(data: &[u8]) -> Option<Parameters> {
    if data.len() != 4 + PARAMETER_COUNT * 4 || &data[..4] != b"RF8\x01" {
        return None;
    }
    let mut parameters = [0.; PARAMETER_COUNT];
    for (index, source) in data[4..].as_chunks::<4>().0.iter().enumerate() {
        let value = f32::from_le_bytes(*source);
        if !(MINIMUM[index]..=MAXIMUM[index]).contains(&value)
            || (STEP[index] == 1. && value.fract() != 0.)
        {
            return None;
        }
        parameters[index] = value;
    }
    Some(parameters)
}
