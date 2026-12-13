//! Local bounded PNG input for TOTP provisioning. No network or camera access.
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
};
use zeroize::Zeroizing;

#[derive(Debug, thiserror::Error)]
#[error("No se pudo leer un único QR TOTP compatible en un PNG estático de hasta 2 MiB y un millón de píxeles.")]
pub struct InvalidQr;

pub fn read_totp_png(path: &Path) -> Result<Zeroizing<String>, InvalidQr> {
    const MAX_FILE: u64 = 2 * 1024 * 1024;
    const MAX_PIXELS: usize = 1_000_000;
    let file = File::open(path).map_err(|_| InvalidQr)?;
    let metadata = file.metadata().map_err(|_| InvalidQr)?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return Err(InvalidQr);
    }
    let mut bytes = Zeroizing::new(Vec::new());
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| InvalidQr)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(InvalidQr);
    }
    let mut decoder = png::Decoder::new_with_limits(
        Cursor::new(bytes.as_slice()),
        png::Limits {
            bytes: 8 * 1024 * 1024,
        },
    );
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| InvalidQr)?;
    let info = reader.info();
    let (width, height) = (info.width as usize, info.height as usize);
    let count = width.checked_mul(height).ok_or(InvalidQr)?;
    if width == 0
        || height == 0
        || width > 2048
        || height > 2048
        || count > MAX_PIXELS
        || info.animation_control.is_some()
    {
        return Err(InvalidQr);
    }
    let size = reader
        .output_buffer_size()
        .filter(|size| *size <= MAX_PIXELS * 4)
        .ok_or(InvalidQr)?;
    let mut pixels = Zeroizing::new(vec![0; size]);
    let frame = reader.next_frame(&mut pixels).map_err(|_| InvalidQr)?;
    reader.finish().map_err(|_| InvalidQr)?;
    if frame.bit_depth != png::BitDepth::Eight {
        return Err(InvalidQr);
    }
    let channels = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        _ => return Err(InvalidQr),
    };
    if frame.buffer_size() != count * channels {
        return Err(InvalidQr);
    }
    let mut gray = Zeroizing::new(Vec::with_capacity(count));
    for pixel in pixels[..frame.buffer_size()].chunks_exact(channels) {
        let luminance = if channels < 3 {
            u32::from(pixel[0])
        } else {
            (299 * u32::from(pixel[0]) + 587 * u32::from(pixel[1]) + 114 * u32::from(pixel[2]))
                / 1000
        };
        let alpha = if channels == 2 || channels == 4 {
            u32::from(pixel[channels - 1])
        } else {
            255
        };
        gray.push(((luminance * alpha + 255 * (255 - alpha)) / 255) as u8);
    }
    let mut decoder = quircs::Quirc::default();
    let mut codes = decoder.identify(width, height, &gray);
    let code = codes.next().ok_or(InvalidQr)?.map_err(|_| InvalidQr)?;
    if codes.next().is_some() {
        return Err(InvalidQr);
    }
    let decoded = code.decode().map_err(|_| InvalidQr)?;
    let payload = Zeroizing::new(decoded.payload);
    if payload.len() > 4096 {
        return Err(InvalidQr);
    }
    let uri = Zeroizing::new(
        std::str::from_utf8(&payload)
            .map_err(|_| InvalidQr)?
            .to_owned(),
    );
    if eyrax_vault::import::parse_totp_uri(&uri).is_none() {
        return Err(InvalidQr);
    }
    Ok(uri)
}
