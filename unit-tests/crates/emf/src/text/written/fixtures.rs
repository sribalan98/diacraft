use super::*;

impl Written {
    /// A black run for the tests: an em of `em` twips at `escapement` tenths of a degree, and a piece of one letter an advance for each of
    /// `pieces`, which gives its reference point and its advances; its face's line is 0.8 em above the baseline and 0.2 below.
    pub(crate) fn sample(em: i32, escapement: i32, pieces: &[([i32; 2], &[i32])]) -> Written {
        Written::sample_in(1, em, escapement, pieces)
    }

    /// As [`Written::sample`], in units of `unit` twips: `em` and the pieces are in those units.
    pub(crate) fn sample_in(unit: i32, em: i32, escapement: i32, pieces: &[([i32; 2], &[i32])]) -> Written {
        let key = FontKey { height: -em, escapement, weight: 400, italic: false, pitch: crate::text::SWISS_VARIABLE, family: vec![u16::from(b'a')] };
        let pieces = pieces
            .iter()
            .map(|&(at, advances)| {
                let mut p = Piece { at, units: vec![0x61; advances.len()], advances: advances.to_vec(), bounds: [0; 4] };
                p.bounds = crate::num::TextCell { at, length: p.length(), unit, height: em, escapement, ascent: 0.8, descent: 0.2 }.bounds();
                p
            })
            .collect();
        Written { key, pieces, unit, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }
    }
}
