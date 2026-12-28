//! Verify a JP-8 data transfer and list the raw controls in address order.
mod signal;

fn bank(bytes: &[u8]) -> Option<&[[u8; 35]]> {
    let body = bytes
        .strip_prefix(&[0x80, 0x80, 0x80, 0x50, 0, 1, 0xff, 1])?
        .strip_suffix(&[0xf0, 0, 0, 0x10])?;
    let memory = body.get(..38)?;
    if !memory.starts_with(&[0x40, 0, 34, 0x81]) || !valid_sum(memory) {
        return None;
    }
    let (records, tail) = body[38..].as_chunks::<35>();
    if records.len() != 64 || !tail.is_empty() {
        return None;
    }
    for (index, record) in records.iter().enumerate() {
        if !record.starts_with(&[0x40, 0, 31, 0x80, 1, index as u8]) || !valid_sum(record) {
            return None;
        }
    }
    Some(records)
}

fn valid_sum(record: &[u8]) -> bool {
    record[3..].iter().copied().fold(0u8, u8::wrapping_add) == 0
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("Expected path to the JP-8 cassette WAV")?;
    let wave = std::fs::read(path)?;
    let bytes = signal::decode(&wave).ok_or("Invalid 5500 Hz PCM transfer or serial framing")?;
    let records = bank(&bytes).ok_or("Unexpected file layout, patch order or checksum")?;
    print!("number");
    for address in 0..28 {
        print!(",byte_{address:02X}");
    }
    println!();
    for (index, record) in records.iter().enumerate() {
        print!("{}{}", index / 8 + 1, index % 8 + 1);
        for value in &record[6..34] {
            print!(",{value}");
        }
        println!();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_every_address_and_checksum_before_export() {
        let mut data = vec![0x80, 0x80, 0x80, 0x50, 0, 1, 0xff, 1, 0x40, 0, 34, 0x81];
        data.resize(45, 0);
        data.push(0x7f);
        for index in 0..64 {
            data.extend([0x40, 0, 31, 0x80, 1, index]);
            data.extend([0; 28]);
            data.push(127 - index);
        }
        data.extend([0xf0, 0, 0, 0x10]);
        assert_eq!(bank(&data).unwrap().len(), 64);
        assert!(bank(&data[..data.len() - 1]).is_none());
        data[52] ^= 1;
        assert!(bank(&data).is_none());
        data[52] ^= 1;
        data[51] = 1;
        data[80] -= 1;
        assert!(bank(&data).is_none());
        assert!(signal::decode(&data).is_none());
    }
}
