//! A plant's icon: a 32 x 32 PNG made from the icon the downloaded stencil holds, at most 4,096 bytes.
//!
//! The downloaded icons are one picture each, a 32-bit bitmap in an icon file: a `BITMAPINFOHEADER` with the picture's height doubled for the mask, then the pixels from the
//! bottom row up, blue first. The mask is not read: the pixels have an alpha channel. The picture is written as a palette of at most [`MOST_COLOURS`] colours (the byte limit of
//! the complete collection): median cut, then a few rounds of the nearest colour, all in whole numbers, so that the same icon always gives the
//! same bytes.

use std::collections::BTreeSet;

use base64::Engine as _;

/// The side of an icon, in pixels.
const SIDE: u32 = 32;
/// The most bytes of an icon (the plan's).
pub const MOST_BYTES: usize = 4_096;
/// The most colours of an icon, the transparent one included (for the byte limit of the complete collection).
pub const MOST_COLOURS: usize = 64;

/// The PNG of the icon text of a downloaded master (base64 of an icon file), as base64 text for the master that carries it.
pub fn png_text(ico_text: &str) -> Result<String, String> {
    let engine = base64::engine::general_purpose::STANDARD;
    let ico = engine.decode(ico_text.trim()).map_err(|e| format!("the icon is not base64: {e}"))?;
    let png = encode(&reduce(&pixels(&ico)?, MOST_COLOURS))?;
    if png.len() > MOST_BYTES {
        return Err(format!("an icon of {} bytes, over {MOST_BYTES}", png.len()));
    }
    Ok(engine.encode(png))
}

fn word(bytes: &[u8], at: usize, count: usize) -> Result<u32, String> {
    let part = bytes.get(at..at + count).ok_or("the icon file is cut short")?;
    Ok(part.iter().rev().fold(0, |value, byte| (value << 8) | u32::from(*byte)))
}

/// The pixels of an icon file of one 32 x 32 bitmap of 32 bits, as RGBA rows from the top.
pub fn pixels(ico: &[u8]) -> Result<Vec<[u8; 4]>, String> {
    if word(ico, 0, 2)? != 0 || word(ico, 2, 2)? != 1 || word(ico, 4, 2)? != 1 {
        return Err("not an icon file of one picture".to_owned());
    }
    let (width, height, bits) = (word(ico, 6, 1)?, word(ico, 7, 1)?, word(ico, 12, 2)?);
    if (width, height, bits) != (SIDE, SIDE, 32) {
        return Err(format!("an icon of {width} x {height} x {bits}, not {SIDE} x {SIDE} x 32"));
    }
    let at = word(ico, 18, 4)? as usize;
    let header = ico.get(at..).ok_or("the picture is past the end")?;
    let (header_size, picture_width, picture_height, depth, packing) =
        (word(header, 0, 4)?, word(header, 4, 4)?, word(header, 8, 4)?, word(header, 14, 2)?, word(header, 16, 4)?);
    if (header_size, picture_width, picture_height, depth, packing) != (40, SIDE, 2 * SIDE, 32, 0) {
        return Err("the picture is not a plain 32-bit bitmap".to_owned());
    }
    let side = SIDE as usize;
    let data = header.get(40..40 + side * side * 4).ok_or("the pixels are cut short")?;
    let (quads, _) = data.as_chunks::<4>();
    let mut out = Vec::with_capacity(side * side);
    for row in (0..side).rev() {
        for column in 0..side {
            let [blue, green, red, alpha] = quads[row * side + column];
            // A clear pixel keeps no colour, so that the picture packs.
            out.push(if alpha == 0 { [0, 0, 0, 0] } else { [red, green, blue, alpha] });
        }
    }
    Ok(out)
}

/// A pixel with its colour scaled by its alpha, as the picture is mixed: what the colours are counted and compared in.
fn premultiplied([red, green, blue, alpha]: [u8; 4]) -> [i64; 4] {
    let scale = |c: u8| (i64::from(c) * i64::from(alpha) + 127) / 255;
    [scale(red), scale(green), scale(blue), i64::from(alpha)]
}

fn straight([red, green, blue, alpha]: [i64; 4]) -> [u8; 4] {
    if alpha <= 0 {
        return [0, 0, 0, 0];
    }
    let scale = |c: i64| u8::try_from(((c * 255 + alpha / 2) / alpha).clamp(0, 255)).unwrap_or(0);
    [scale(red), scale(green), scale(blue), u8::try_from(alpha.min(255)).unwrap_or(255)]
}

/// The mean of the pixels, channel by channel, rounded.
fn mean(pixels: &[[i64; 4]]) -> [i64; 4] {
    let count = i64::try_from(pixels.len()).unwrap_or(i64::MAX).max(1);
    std::array::from_fn(|channel| (pixels.iter().map(|p| p[channel]).sum::<i64>() + count / 2) / count)
}

fn distance(a: [i64; 4], b: [i64; 4]) -> i64 {
    (0..4).map(|c| (a[c] - b[c]) * (a[c] - b[c])).sum()
}

fn nearest(palette: &[[i64; 4]], pixel: [i64; 4]) -> usize {
    palette.iter().enumerate().min_by_key(|(at, colour)| (distance(pixel, **colour), *at)).map_or(0, |(at, _)| at)
}

/// The pixels with at most `most` colours, the transparent one among them. A picture that has no more keeps every colour as it is.
fn reduce(rgba: &[[u8; 4]], most: usize) -> Vec<[u8; 4]> {
    let distinct: BTreeSet<[u8; 4]> = rgba.iter().copied().collect();
    if distinct.len() <= most {
        return rgba.to_vec();
    }
    let seen: Vec<[i64; 4]> = rgba.iter().filter(|p| p[3] != 0).map(|p| premultiplied(*p)).collect();
    let clear = usize::from(seen.len() < rgba.len());
    // Median cut: the box whose widest channel spreads most over most pixels is halved at its median, until there are enough.
    let mut boxes: Vec<Vec<[i64; 4]>> = vec![seen.clone()];
    while boxes.len() < most - clear {
        let spread = |b: &[[i64; 4]], c: usize| b.iter().map(|p| p[c]).max().unwrap_or(0) - b.iter().map(|p| p[c]).min().unwrap_or(0);
        let chosen = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.len() > 1)
            .map(|(at, b)| {
                // The first of the channels that spread most, and the first of the boxes that weigh most.
                let channel = (0..4).rev().max_by_key(|c| spread(b, *c)).unwrap_or(0);
                (spread(b, channel) * i64::try_from(b.len()).unwrap_or(0), std::cmp::Reverse(at), channel)
            })
            .filter(|(weight, _, _)| *weight > 0)
            .max();
        let Some((_, std::cmp::Reverse(at), channel)) = chosen else { break };
        let mut lower = boxes.swap_remove(at);
        lower.sort_by_key(|p| (p[channel], *p));
        let upper = lower.split_off(lower.len() / 2);
        boxes.push(lower);
        boxes.push(upper);
    }
    let mut palette: Vec<[i64; 4]> = boxes.iter().map(|b| mean(b)).collect();
    // The means move to the pixels nearest to each, a few rounds, which keeps the thin outlines and the small highlights apart.
    for _ in 0..8 {
        let mut nearby: Vec<Vec<[i64; 4]>> = vec![Vec::new(); palette.len()];
        for pixel in &seen {
            nearby[nearest(&palette, *pixel)].push(*pixel);
        }
        for (colour, mine) in palette.iter_mut().zip(&nearby) {
            if !mine.is_empty() {
                *colour = mean(mine);
            }
        }
    }
    rgba.iter().map(|p| if p[3] == 0 { [0, 0, 0, 0] } else { straight(palette[nearest(&palette, premultiplied(*p))]) }).collect()
}

/// A palette PNG of the pixels, which hold at most 256 colours: the smallest of the row filters.
fn encode(rgba: &[[u8; 4]]) -> Result<Vec<u8>, String> {
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut indices = Vec::with_capacity(rgba.len());
    for pixel in rgba {
        let at = match palette.iter().position(|p| p == pixel) {
            Some(at) => at,
            None => {
                palette.push(*pixel);
                palette.len() - 1
            }
        };
        indices.push(u8::try_from(at).map_err(|_| "more than 256 colours")?);
    }
    let failed = |e: png::EncodingError| format!("the PNG: {e}");
    let filters = [png::Filter::NoFilter, png::Filter::Sub, png::Filter::Up, png::Filter::Avg, png::Filter::Paeth, png::Filter::Adaptive];
    let mut best: Option<Vec<u8>> = None;
    for filter in filters {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, SIDE, SIDE);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_compression(png::Compression::High);
        encoder.set_filter(filter);
        encoder.set_palette(palette.iter().flat_map(|p| [p[0], p[1], p[2]]).collect::<Vec<u8>>());
        encoder.set_trns(palette.iter().map(|p| p[3]).collect::<Vec<u8>>());
        let mut writer = encoder.write_header().map_err(failed)?;
        writer.write_image_data(&indices).map_err(failed)?;
        writer.finish().map_err(failed)?;
        if best.as_ref().is_none_or(|b| out.len() < b.len()) {
            best = Some(out);
        }
    }
    best.ok_or_else(|| "no filter gave a PNG".to_owned())
}

/// The pixels of a PNG as RGBA, with its width and height.
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<[u8; 4]>), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| format!("the PNG: {e}"))?;
    let mut buffer = vec![0; reader.output_buffer_size().ok_or("the PNG is too large")?];
    let info = reader.next_frame(&mut buffer).map_err(|e| format!("the PNG: {e}"))?;
    let data = buffer.get(..info.buffer_size()).ok_or("the PNG is cut short")?;
    let pixels = match info.color_type {
        png::ColorType::Rgba => data.as_chunks::<4>().0.to_vec(),
        png::ColorType::Rgb => data.as_chunks::<3>().0.iter().map(|p| [p[0], p[1], p[2], 255]).collect(),
        other => return Err(format!("a PNG of {other:?}")),
    };
    Ok((info.width, info.height, pixels))
}
