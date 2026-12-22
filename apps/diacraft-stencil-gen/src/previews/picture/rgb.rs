//! Opaque pixels, as `[r, g, b]`, rows from the top.

/// Opaque pixels, as `[r, g, b]`, rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 3]>,
}

impl Rgb {
    pub fn filled(width: u32, height: u32, colour: [u8; 3]) -> Rgb {
        Rgb { width, height, pixels: vec![colour; width as usize * height as usize] }
    }

    /// Premultiplied RGBA laid over `paper`.
    pub fn over_paper(width: u32, height: u32, premultiplied: &[u8], paper: [u8; 3]) -> Option<Rgb> {
        if premultiplied.len() != width as usize * height as usize * 4 {
            return None;
        }
        let over = |c: u8, a: u8, p: u8| -> u8 { u8::try_from(u32::from(c) + (u32::from(p) * (255 - u32::from(a)) + 127) / 255).unwrap_or(u8::MAX) };
        let pixels = premultiplied
            .as_chunks::<4>()
            .0
            .iter()
            .map(|[r, g, b, a]| [over(*r, *a, paper[0]), over(*g, *a, paper[1]), over(*b, *a, paper[2])])
            .collect();
        Some(Rgb { width, height, pixels })
    }

    /// Lays `other` into this picture with its top left corner at `(x, y)`; what falls outside is left out.
    pub fn put(&mut self, other: &Rgb, x: u32, y: u32) {
        for row in 0..other.height {
            for column in 0..other.width {
                let (tx, ty) = (x + column, y + row);
                if tx >= self.width || ty >= self.height {
                    continue;
                }
                let from = (row * other.width + column) as usize;
                let to = (ty * self.width + tx) as usize;
                if let (Some(colour), Some(slot)) = (other.pixels.get(from).copied(), self.pixels.get_mut(to)) {
                    *slot = colour;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/apps/diacraft-stencil-gen/src/previews/picture/rgb/tests.rs"]
mod tests;
