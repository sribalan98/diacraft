//! A template's picture as a file: the two sizes of it in one palette PNG, and the comparison of two such files that the check makes.
//!
//! **The file.** The picture at twice the tile's size ([`TWICE`]) is on top, and the one at the tile's size ([`ONCE`]) under it at the left; the rest is the
//! paper. Both share one palette of at most [`MAX_COLOURS`] colours, which is what keeps the files small: a diagram is a few flat colours and the soft edges
//! between them. The window reads the same layout (`crates/ui-egui/src/backstage/template_previews.rs`).
//!
//! **The palette.** The colours are cut down by a median cut over the colours the pixels use, each box of colours standing for its most used colour, so that a
//! flat fill keeps its colour exactly and only the soft edges move to a near one. Everything is whole numbers and sorted orders: the same pixels give the same
//! bytes.

mod bin;
mod rgb;

pub use rgb::Rgb;

use std::collections::BTreeMap;
use std::io::Cursor;

use bin::Bin;

/// The picture at the tile's size, and at twice it, in pixels.
pub const ONCE: (u32, u32) = (112, 70);
pub const TWICE: (u32, u32) = (224, 140);
/// The side of the file: the larger picture's width, and the two pictures' heights.
pub const FILE: (u32, u32) = (TWICE.0, TWICE.1 + ONCE.1);
/// The most colours of a file's palette.
pub const MAX_COLOURS: usize = 64;

/// How far apart two channels may be for a pixel to count as the same, and the share of pixels (in thousandths) that may be further apart, before two
/// pictures are not the same picture: the renderer's soft edges may come out a shade apart on another machine's processor, and a moved shape, another colour
/// or another master is far past both.
pub const SAME_CHANNEL: u8 = 40;
pub const SAME_SHARE_PER_MILLE: usize = 5;

/// The palette of `pixels`: every colour when there are at most `most`, else `most` colours a median cut finds. Sorted, so that the same colours give the
/// same palette.
pub fn palette(pixels: &[[u8; 3]], most: usize) -> Vec<[u8; 3]> {
    let mut used: BTreeMap<[u8; 3], u32> = BTreeMap::new();
    for p in pixels {
        let n = used.entry(*p).or_insert(0);
        *n = n.saturating_add(1);
    }
    let most = most.clamp(1, 256);
    if used.len() <= most {
        return used.into_keys().collect();
    }
    let mut bins = vec![Bin(used.into_iter().collect())];
    let mut whole: Vec<Bin> = Vec::new();
    // Cut the box with the most pixels (of those that can be cut) until there are enough.
    while bins.len() + whole.len() < most {
        let Some(at) = (0..bins.len()).max_by_key(|&i| (bins[i].count(), std::cmp::Reverse(i))) else { break };
        let bin = bins.swap_remove(at);
        match bin.split() {
            Ok((low, high)) => {
                bins.push(low);
                bins.push(high);
            }
            Err(one) => whole.push(one),
        }
    }
    let mut colours: Vec<[u8; 3]> = bins.iter().chain(&whole).map(Bin::most_used).collect();
    colours.sort_unstable();
    colours.dedup();
    colours
}

/// The palette entry nearest `colour` (the first of equals).
fn nearest(palette: &[[u8; 3]], colour: [u8; 3]) -> u8 {
    let distance = |p: &[u8; 3]| -> u32 { (0..3).map(|k| u32::from(p[k].abs_diff(colour[k])).pow(2)).sum() };
    let best = palette.iter().enumerate().fold((0_usize, u32::MAX), |best, (i, p)| {
        let d = distance(p);
        if d < best.1 { (i, d) } else { best }
    });
    u8::try_from(best.0).unwrap_or(0)
}

/// A palette PNG of `picture`, with at most [`MAX_COLOURS`] colours.
pub fn encode(picture: &Rgb) -> Result<Vec<u8>, String> {
    if picture.pixels.len() != picture.width as usize * picture.height as usize || picture.width == 0 || picture.height == 0 {
        return Err("the pixels do not fill the picture".to_owned());
    }
    let colours = palette(&picture.pixels, MAX_COLOURS);
    let mut lookup: BTreeMap<[u8; 3], u8> = BTreeMap::new();
    let indices: Vec<u8> = picture.pixels.iter().map(|p| *lookup.entry(*p).or_insert_with(|| nearest(&colours, *p))).collect();
    let fail = |e: png::EncodingError| e.to_string();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, picture.width, picture.height);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(colours.iter().flatten().copied().collect::<Vec<u8>>());
    encoder.set_deflate_compression(png::DeflateCompression::Level(9));
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(fail)?;
    writer.write_image_data(&indices).map_err(fail)?;
    writer.finish().map_err(fail)?;
    Ok(bytes)
}

/// The pixels of a PNG, of any colour type, as opaque RGB; `None` for bytes that are no PNG, or one larger than a file of a template's picture may be.
pub fn decode(bytes: &[u8]) -> Option<Rgb> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width == 0 || height == 0 || width > 4 * FILE.0 || height > 4 * FILE.1 {
        return None;
    }
    let mut buf = vec![0_u8; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = buf.get(..frame.buffer_size())?;
    let pixels: Vec<[u8; 3]> = match frame.color_type {
        png::ColorType::Rgb => data.as_chunks::<3>().0.to_vec(),
        png::ColorType::Rgba => data.as_chunks::<4>().0.iter().map(|[r, g, b, _]| [*r, *g, *b]).collect(),
        png::ColorType::Grayscale => data.iter().map(|g| [*g; 3]).collect(),
        png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().map(|[g, _]| [*g; 3]).collect(),
        png::ColorType::Indexed => return None,
    };
    (pixels.len() == width as usize * height as usize).then_some(Rgb { width, height, pixels })
}

/// Whether two PNGs are the same picture within [`SAME_CHANNEL`] and [`SAME_SHARE_PER_MILLE`]; the words say why not.
pub fn same_picture(held: &[u8], made: &[u8]) -> Result<(), String> {
    if held == made {
        return Ok(());
    }
    let held = decode(held).ok_or("the file is no PNG that reads")?;
    let made = decode(made).ok_or("the picture made does not read")?;
    if (held.width, held.height) != (made.width, made.height) {
        return Err(format!("it is {} by {} pixels, and the picture is {} by {}", held.width, held.height, made.width, made.height));
    }
    let apart = held.pixels.iter().zip(&made.pixels).filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > SAME_CHANNEL)).count();
    let allowed = held.pixels.len() * SAME_SHARE_PER_MILLE / 1000;
    if apart <= allowed { Ok(()) } else { Err(format!("{apart} of its {} pixels are another colour", held.pixels.len())) }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-stencil-gen/src/previews/picture/tests.rs"]
mod tests;
