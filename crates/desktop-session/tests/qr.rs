#![cfg(feature = "qr")]
use eyrax_desktop_session::qr::read_totp_png;
use qrcode::{Color, QrCode};

const URI: &str =
    "otpauth://totp/Example:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example";

fn pixels(value: &str) -> (u32, Vec<u8>) {
    let qr = QrCode::new(value.as_bytes()).unwrap();
    let size = (qr.width() + 8) * 4;
    let mut bytes = vec![255; size * size];
    for y in 0..size {
        for x in 0..size {
            let (module_x, module_y) = (x / 4, y / 4);
            if module_x >= 4
                && module_y >= 4
                && module_x < qr.width() + 4
                && module_y < qr.width() + 4
                && qr[(module_x - 4, module_y - 4)] == Color::Dark
            {
                bytes[y * size + x] = 0;
            }
        }
    }
    (size as u32, bytes)
}
fn write_png(path: &std::path::Path, width: u32, height: u32, bytes: &[u8], color: png::ColorType) {
    let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(bytes)
        .unwrap();
}

#[test]
fn reads_a_real_synthetic_png_and_preserves_source() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("synthetic.png");
    let (size, bytes) = pixels(URI);
    write_png(&path, size, size, &bytes, png::ColorType::Grayscale);
    let original = std::fs::read(&path).unwrap();
    assert_eq!(read_totp_png(&path).unwrap().as_str(), URI);
    assert_eq!(std::fs::read(&path).unwrap(), original);
}

#[test]
fn rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("synthetic.png");
    for value in [
        "https://example.invalid/private-secret",
        "otpauth://totp/Other:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example",
    ] {
        let (size, bytes) = pixels(value);
        write_png(&path, size, size, &bytes, png::ColorType::Grayscale);
        let error = read_totp_png(&path).unwrap_err().to_string();
        assert!(!error.contains(value));
    }
    write_png(
        &path,
        64,
        64,
        &vec![255; 64 * 64],
        png::ColorType::Grayscale,
    );
    assert!(read_totp_png(&path).is_err());
}

#[test]
fn rejects_multiple_codes_even_when_their_contents_match() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("multiple.png");
    let (size, bytes) = pixels(URI);
    let size = size as usize;
    let mut image = vec![255; size * size * 2];
    for y in 0..size {
        image[y * size * 2..y * size * 2 + size].copy_from_slice(&bytes[y * size..(y + 1) * size]);
        image[y * size * 2 + size..(y + 1) * size * 2]
            .copy_from_slice(&bytes[y * size..(y + 1) * size]);
    }
    write_png(
        &path,
        (size * 2) as u32,
        size as u32,
        &image,
        png::ColorType::Grayscale,
    );
    assert!(read_totp_png(&path).is_err());
}

#[test]
fn rejects_missing_malformed_large_and_truncated_inputs() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("invalid.png");
    assert!(read_totp_png(&path).is_err());
    std::fs::write(&path, b"not a PNG").unwrap();
    assert!(read_totp_png(&path).is_err());
    std::fs::File::create(&path)
        .unwrap()
        .set_len(2 * 1024 * 1024 + 1)
        .unwrap();
    assert!(read_totp_png(&path).is_err());
    write_png(&path, 2049, 1, &vec![255; 2049], png::ColorType::Grayscale);
    assert!(read_totp_png(&path).is_err());
    write_png(
        &path,
        1025,
        1025,
        &vec![255; 1025 * 1025],
        png::ColorType::Grayscale,
    );
    assert!(read_totp_png(&path).is_err());
    let (size, bytes) = pixels(URI);
    write_png(&path, size, size, &bytes, png::ColorType::Grayscale);
    let mut png = std::fs::read(&path).unwrap();
    png.truncate(png.len() / 2);
    std::fs::write(&path, png).unwrap();
    assert!(read_totp_png(&path).is_err());
}

#[test]
fn reads_rgb_alpha_palette_and_sixteen_bit_pngs() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("formats.png");
    let (size, bytes) = pixels(URI);
    for color in [
        png::ColorType::Rgb,
        png::ColorType::Rgba,
        png::ColorType::GrayscaleAlpha,
    ] {
        let mut converted = Vec::new();
        for value in &bytes {
            match color {
                png::ColorType::Rgb => converted.extend_from_slice(&[*value, *value, *value]),
                png::ColorType::Rgba => {
                    converted.extend_from_slice(&[0, 0, 0, if *value == 0 { 255 } else { 0 }])
                }
                _ => converted.extend_from_slice(&[0, if *value == 0 { 255 } else { 0 }]),
            }
        }
        write_png(&path, size, size, &converted, color);
        assert_eq!(read_totp_png(&path).unwrap().as_str(), URI);
    }
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), size, size);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(vec![255, 255, 255, 0, 0, 0]);
    let indexed: Vec<u8> = bytes.iter().map(|value| u8::from(*value == 0)).collect();
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&indexed)
        .unwrap();
    assert_eq!(read_totp_png(&path).unwrap().as_str(), URI);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), size, size);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Sixteen);
    let sixteen: Vec<u8> = bytes.iter().flat_map(|value| [*value, *value]).collect();
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&sixteen)
        .unwrap();
    assert_eq!(read_totp_png(&path).unwrap().as_str(), URI);
}

#[test]
fn rejects_animated_png_instead_of_choosing_a_frame() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("animated.png");
    let (size, bytes) = pixels(URI);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), size, size);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(2, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&bytes).unwrap();
    writer.write_image_data(&bytes).unwrap();
    writer.finish().unwrap();
    assert!(read_totp_png(&path).is_err());
}
