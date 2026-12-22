//! The law of the `convert_metafile` target, which the engine's tests include (`integration-tests/crates/engine/it/draw/group/metafile_convert_fuzzed.rs`): Convert to Group of a picture whose bytes are a metafile.
//! No file is read.
//!
//! **The input.** A first byte that four divides leaves the rest as the file. Otherwise the rest is a recipe: an EMF whose records are drawn from a small set (brushes, pens, polygons, clips, text,
//! bitmaps, transforms), their numbers from a small list with the bad ones in it, so that the items meet, cross and repeat.
//!
//! **The properties.** Nothing panics; the call is refused in words, or gives a drawing the model accepts, with no more shapes than a call makes, every cell of a frame a number, and a word for each
//! note.

use std::sync::Arc;

use diacraft_engine::doc::{Document, Shape, Value};
use diacraft_engine::draw::convert_group::convert_to_group;
use diacraft_engine::draw::pictures::{Format, Info, Where, insert_picture};

/// The numbers of the recipe.
const NUMBERS: [i32; 16] = [0, 1, -1, 2, 5, 10, 20, 39, 40, 41, 79, 80, -80, 400, i32::MAX, i32::MIN];
/// The factors of its transforms.
const FACTORS: [f32; 8] = [1.0, -1.0, 0.0, 0.5, 2.0, 1.0e9, 1.0e-9, f32::NAN];
/// The most shapes one call makes, with the group it puts them in.
const MOST_SHAPES: usize = 10_001;

/// The law over `input`.
pub fn convert_metafile(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    let bytes = if first.is_multiple_of(4) { rest.to_vec() } else { recipe(rest) };
    let mut doc = diacraft_engine::snap::blank_drawing();
    let Some(page) = doc.pages.get(0).map(|p| p.id) else { return };
    let info = Info { format: Format::Emf, width: 2.0, height: 1.0 };
    let width = if first.is_multiple_of(3) { 4.0 } else { 2.0 };
    let at = Where { centre: Some((4.0, 5.0)), width: Some(width), height: Some(1.0) };
    let Ok(inserted) = insert_picture(&mut doc, page, &info, Arc::from(bytes), &at, 0) else { return };
    match convert_to_group(&mut doc, page, &[inserted.id], inserted.id, false) {
        Ok(done) => {
            assert!(done.notes.iter().all(|note| !note.trim().is_empty()));
            // Bytes of no metafile leave no picture to convert, and are refused.
            assert_eq!(done.converted.len(), 1);
            holds(&doc);
        }
        Err(why) => assert!(!why.message.trim().is_empty()),
    }
}

fn holds(doc: &Document) {
    assert!(doc.validate().is_ok(), "a drawing that breaks the model");
    let mut left: Vec<&Shape> = doc.pages.iter().flat_map(|p| p.shapes.iter()).map(Arc::as_ref).collect();
    let mut shapes = 0_usize;
    while let Some(shape) = left.pop() {
        shapes += 1;
        for name in ["PinX", "PinY", "Width", "Height", "Angle"] {
            let held = shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
            assert!(held.is_none_or(f64::is_finite), "{name} is no number");
        }
        left.extend(shape.children.iter().map(Arc::as_ref));
    }
    assert!(shapes <= MOST_SHAPES, "{shapes} shapes");
}

fn words(list: &[i32]) -> Vec<u8> {
    list.iter().flat_map(|n| n.to_le_bytes()).collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a recipe record's fields are a few hundred bytes, fitting u32")]
fn record(kind: u32, fields: &[u8]) -> Vec<u8> {
    let size = 8 + fields.len().div_ceil(4) * 4;
    let mut out = kind.to_le_bytes().to_vec();
    out.extend((size as u32).to_le_bytes());
    out.extend(fields);
    out.resize(size, 0);
    out
}

/// What is left of the input, a byte at a time: 0 after its end.
struct Bytes<'a>(std::slice::Iter<'a, u8>);

impl Bytes<'_> {
    fn next(&mut self) -> u8 {
        self.0.next().copied().unwrap_or(0)
    }

    fn number(&mut self) -> i32 {
        let byte = self.next();
        // Half of them small, so that most items are in the picture.
        if byte < 128 { i32::from(byte) % 90 } else { NUMBERS[usize::from(byte) % NUMBERS.len()] }
    }

    fn numbers(&mut self, n: usize) -> Vec<i32> {
        (0..n).map(|_| self.number()).collect()
    }
}

/// An EMF of the records `data` spells, with a frame of 80 by 40 device pixels.
#[expect(clippy::cast_possible_truncation, reason = "at most 400 records of a few hundred bytes, inside i32")]
fn recipe(data: &[u8]) -> Vec<u8> {
    let mut left = Bytes(data.iter());
    let mut body = Vec::new();
    for _ in 0..data.len().min(400) {
        if left.0.len() == 0 {
            break;
        }
        body.extend(spelled(&mut left));
    }
    body.extend(record(14, &words(&[0, 16, 20])));
    let mut head =
        words(&[0, 0, 79, 39, 0, 0, 2_000, 1_000, 0x464D_4520, 0x10000, 108 + body.len() as i32, 3, 8, 0, 0, 0, 320, 160, 80, 40, 0, 0, 0]);
    head.extend(words(&[80_000, 40_000]));
    let mut out = record(1, &head);
    out.extend(body);
    out
}

#[expect(clippy::cast_possible_truncation, reason = "a polygon's point count is below 9")]
fn spelled(left: &mut Bytes<'_>) -> Vec<u8> {
    let kind = left.next();
    let slot = i32::from(left.next() % 3) + 1;
    let select = |slot: i32| record(37, &words(&[slot]));
    match kind % 18 {
        0 => [record(39, &words(&[slot, left.number(), left.number(), 0])), select(slot)].concat(),
        1 => [record(38, &words(&[slot, left.number(), left.number(), 0, left.number()])), select(slot)].concat(),
        2 => select([0x8000_0008_u32, 0x8000_0005, 0x8000_0000][usize::from(kind) % 3] as i32),
        3 | 4 => {
            let points = usize::from(left.next() % 9);
            // A polygon, or curves through the same points.
            let of = if kind.is_multiple_of(2) { 3 } else { 2 };
            record(of, &words(&[&[0, 0, 79, 39, points as i32][..], &left.numbers(points * 2)].concat()))
        }
        5 => record(43, &words(&left.numbers(4))),
        6 => record(42, &words(&left.numbers(4))),
        7 => record(30, &words(&left.numbers(4))),
        8 => record(29, &words(&left.numbers(4))),
        9 => record(75, &words(&[0, 5])),
        10 => record(33, &[]),
        11 => record(34, &words(&[-1])),
        12 => {
            let mut font = words(&[slot, left.number(), 0, left.number().wrapping_mul(10), 0, left.number().wrapping_add(400)]);
            font.extend([left.next() % 2, left.next() % 2, 0, left.next() % 3, 0, 0, 0, 0]);
            font.extend([b'A', 0, b'r', 0, b'i', 0, b'a', 0, b'l', 0]);
            font.resize(348, 0);
            [record(82, &font), select(slot)].concat()
        }
        13 => text(left),
        14 => {
            let mut bitmap = words(&[0, 0, 0, 0]);
            let at = left.numbers(2);
            bitmap.extend(words(&[at[0], at[1], 0, 0, 2, 2, 80, 40, 120, 16, 0, 0x00CC_0020]));
            bitmap.extend(words(&left.numbers(2)));
            bitmap.extend(words(&[40, 2, 2, 0x0018_0001, 0, 0, 0, 0, 0, 0]));
            bitmap.extend([left.next(); 16]);
            record(81, &bitmap)
        }
        15 => {
            let factors: Vec<u8> = (0..6).flat_map(|_| FACTORS[usize::from(left.next()) % FACTORS.len()].to_le_bytes()).collect();
            record(35, &factors)
        }
        16 => record(19, &words(&[i32::from(left.next() % 3)])),
        _ => {
            let count = usize::from(left.next() % 12);
            let fields = left.numbers(count);
            record(u32::from(left.next()) % 123, &words(&fields))
        }
    }
}

/// A string at a point, with or without an advance for each letter, its alignment and its background set before it.
#[expect(clippy::cast_possible_truncation, reason = "the text holds at most six letters")]
fn text(left: &mut Bytes<'_>) -> Vec<u8> {
    let align = [0, 2, 6, 8, 24, 30][usize::from(left.next()) % 6];
    let letters: Vec<u16> = (0..left.next() % 7).map(|_| [0x41, 0x69, 0x20, 0x05D0, 0xFFFE, 0xD800, 0x0A][usize::from(left.next()) % 7]).collect();
    let count = letters.len() as i32;
    let spread = left.next().is_multiple_of(2);
    let after = 76 + (count * 2 + 3) / 4 * 4;
    let mut out = [record(22, &words(&[align])), record(18, &words(&[i32::from(left.next() % 2) + 1]))].concat();
    let mut fields = words(&[0, 0, 0, 0, 1, 0, 0]);
    fields.extend(words(&left.numbers(2)));
    fields.extend(words(&[count, 76, [0, 2, 4, 16][usize::from(left.next()) % 4], 0, 0, 40, 40, if spread { after } else { 0 }]));
    fields.extend(letters.iter().flat_map(|u| u.to_le_bytes()));
    fields.resize(fields.len().div_ceil(4) * 4, 0);
    if spread {
        fields.extend(words(&left.numbers(letters.len())));
    }
    out.extend(record(84, &fields));
    out
}
