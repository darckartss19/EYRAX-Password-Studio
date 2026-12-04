//! Bounded native-messaging transport. No authorization or vault access here.
use std::io::{self, Read, Write};
use zeroize::Zeroizing;

// Requests are intentionally smaller than Chromium's transport maximum.
pub const MAX_MESSAGE: usize = 16 * 1024;

pub fn read_frame(input: &mut impl Read) -> io::Result<Option<Zeroizing<Vec<u8>>>> {
    let mut header = [0; 4];
    loop {
        match input.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    input.read_exact(&mut header[1..])?;
    let length = u32::from_ne_bytes(header) as usize;
    if length == 0 || length > MAX_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid frame length",
        ));
    }
    let mut payload = Zeroizing::new(vec![0; length]);
    input.read_exact(&mut payload)?;
    Ok(Some(payload))
}

pub fn write_frame(output: &mut impl Write, payload: &[u8]) -> io::Result<()> {
    if payload.is_empty() || payload.len() > MAX_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid frame length",
        ));
    }
    output.write_all(&(payload.len() as u32).to_ne_bytes())?;
    output.write_all(payload)?;
    output.flush()
}
