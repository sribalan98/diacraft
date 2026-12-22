//! Pictures the tests of the file formats build in code.

/// The SVG: a blue rectangle and an orange circle in a root of 400 by 200 pixels.
pub const SVG_SHAPES: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><rect x="10" y="10" width="180" height="80" fill="#1f77b4"/><circle cx="300" cy="50" r="40" fill="#ff7f0e"/></svg>"##;

/// The SVG: a group of a rectangle and a circle, and a text.
pub const SVG_GROUPED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><g><rect x="0" y="0" width="200" height="100" fill="#1f77b4"/><circle cx="300" cy="50" r="40" fill="#ff7f0e"/></g><text x="20" y="160" font-size="24">Hello</text></svg>"##;

/// The SVG: a rectangle with a blur filter, which DiaCraft does not draw.
pub const SVG_BLURRED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><defs><filter id="b"><feGaussianBlur stdDeviation="3"/></filter></defs><rect x="20" y="20" width="160" height="60" fill="#c03030" filter="url(#b)"/></svg>"##;

/// The SVG: a red rectangle that fills a 100 by 50 view box.
pub const SVG_RED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect width="100" height="50" fill="#f00"/></svg>"##;

/// The pixels of [`webp_2x2`], row by row from the top, as straight RGBA: red, green, blue, white.
pub const WEBP_2X2_PIXELS: [u8; 16] = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255];

/// Bits written from the low end of each byte, as the lossless bit stream reads them.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    used: u32,
}

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        for i in 0..count {
            if self.used == 0 {
                self.out.push(0);
            }
            if value & (1 << i) != 0
                && let Some(last) = self.out.last_mut()
            {
                *last |= 1 << self.used;
            }
            self.used = (self.used + 1) % 8;
        }
    }

    /// A "simple" prefix code of one or two symbols (RFC 9649, section 3.7.2.1.1): each symbol of a code of two is one bit, the smaller one `0`.
    fn simple_code(&mut self, symbols: &[u32]) {
        self.put(1, 1);
        self.put(symbols.len() as u32 - 1, 1);
        let first = symbols.first().copied().unwrap_or(0);
        if first > 1 {
            self.put(1, 1);
            self.put(first, 8);
        } else {
            self.put(0, 1);
            self.put(first, 1);
        }
        if let Some(second) = symbols.get(1) {
            self.put(*second, 8);
        }
    }
}

/// `bytes` as a gzip stream (RFC 1952): an SVGZ when they are an SVG.
pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    // Writing to a `Vec` does not fail.
    out.write_all(bytes).ok();
    out.finish().unwrap_or_default()
}

/// A lossless WebP of 2 by 2 pixels ([`WEBP_2X2_PIXELS`]), written by hand from RFC 9649: the RIFF header, the `VP8L` chunk, and a bit stream with no
/// transform, no color cache and no meta codes. Green, red and blue each have two symbols (0 and 255), alpha and distance one each.
pub fn webp_2x2() -> Vec<u8> {
    let mut bits = Bits::default();
    bits.put(0x2F, 8); // The lossless signature.
    bits.put(2 - 1, 14); // Width less one.
    bits.put(2 - 1, 14); // Height less one.
    bits.put(0, 1); // Alpha is not used.
    bits.put(0, 3); // Version 0.
    bits.put(0, 1); // No transform.
    bits.put(0, 1); // No color cache.
    bits.put(0, 1); // No meta prefix codes.
    for _ in 0..3 {
        bits.simple_code(&[0, 255]); // Green, then red, then blue.
    }
    bits.simple_code(&[255]); // Alpha.
    bits.simple_code(&[0]); // Distance.
    for (green, red, blue) in [(0, 1, 0), (1, 0, 0), (0, 0, 1), (1, 1, 1)] {
        bits.put(green, 1);
        bits.put(red, 1);
        bits.put(blue, 1);
    }
    let data = bits.out;
    let padded = data.len() + data.len() % 2;
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&((4 + 8 + padded) as u32).to_le_bytes());
    out.extend_from_slice(b"WEBPVP8L");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    out.resize(out.len() + data.len() % 2, 0);
    out
}
