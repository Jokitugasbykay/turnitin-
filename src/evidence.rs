//! Preliminary feedback, not a substitute for trusted server validation.
pub const LIMIT: usize = 5 * 1024 * 1024;
pub fn check(name: &str, mime: &str, size: usize, head: &[u8]) -> Result<(), &'static str> {
    if size > LIMIT {
        return Err("Batas demo 5 MB per gambar.");
    }
    let name = name.to_ascii_lowercase();
    let png = name.ends_with(".png")
        && (mime.is_empty() || mime == "image/png")
        && head.starts_with(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR")
        && head.len() >= 24;
    let jpeg = (name.ends_with(".jpg") || name.ends_with(".jpeg"))
        && (mime.is_empty() || mime == "image/jpeg")
        && head.starts_with(&[255, 216, 255]);
    if !jpeg && !png {
        return Err("Pilih berkas PNG atau JPEG yang valid.");
    }
    if png {
        let dim = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap()) as u64;
        let pixels = dim(16) * dim(20);
        if !(1..=20_000_000).contains(&pixels) {
            return Err("Ukuran gambar tidak valid atau melebihi 20 megapiksel.");
        }
    }
    Ok(())
}
