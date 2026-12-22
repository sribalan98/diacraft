//! Pictures: `Foreign` shapes, decoded from the bytes of their part and drawn clipped to their frame.
//!
//! The decoder is chosen from the bytes ([`sniff`]). The image is stretched to its box, which moves, turns and flips with the shape, and cut
//! to the frame or to `ClippingPath`; a box or a frame of no size draws nothing and says nothing. Metafiles are
//! drawn by `metafile.rs`, BMPs read by `bmp.rs`, and a PNG that stops after its pixels is drawn (`with_png_end`). SVG and WebP are not
//! decoded: the PNG stand-in the drawing holds is drawn (`diacraft_doc::standin`). A shape marked as ink draws its fallback picture, or
//! nothing with a warning. Bytes are hostile: dimensions are checked before any pixel is allocated, and a picture past the limits, one
//! with no stand-in, a header no reader takes and a decoder that panics are each a placeholder that says so. The adjustments
//! (`Brightness`, `Contrast`, `Gamma`, `Blur`, `Sharpen`, `Denoise`, `Transparency`) are not applied.

pub(crate) mod bmp;
pub(crate) mod metafile;
pub(crate) mod placeholder;

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{ForeignData, Media, ShapeType};
use kurbo::{Affine, BezPath, Rect, Shape as _};
use vello_cpu::Pixmap;
use vello_cpu::color::PremulRgba8;

use crate::cells::geometry::ShapeGeometry;
use crate::cells::read::Cx;
use crate::frames::frame::{Frame, ShapeCtx};
use crate::frames::limits::{BYTES_PER_WORK, MAX_PICTURE_BYTES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, PIXELS_PER_WORK};
use crate::frames::skips::SkipKind;
pub(crate) use crate::painting::picture::bmp::decode_bmp;
use crate::painting::picture::metafile::{DecodeRoom, MetaPicture};
use crate::painting::target::{Paint, Refused, Target};

/// The pale grey a placeholder box is filled with (a picture that is not drawn, an object that cannot be: `placeholder.rs`).
pub(crate) const PLACEHOLDER_FILL: Rgba = Rgba::rgb(232, 232, 232);
/// The most pictures kept.
const MAX_KEPT_PICTURES: usize = 64;
/// The most bytes kept: pixels decoded, and the parts' own bytes that the entries keep alive.
const MAX_KEPT_BYTES: u64 = 512 * 1024 * 1024;

/// The chunk a PNG ends with: no data, the type `IEND`, its CRC.
const PNG_END: [u8; 12] = [0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82];

/// The decoders' guess from the first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    Png,
    Jpeg,
    Bmp,
    Gif,
    Tiff,
    Emf,
    Wmf,
    Unknown,
}

/// What a part decodes to.
#[derive(Clone)]
pub(crate) enum Decoded {
    Raster(Arc<Pixmap>),
    /// An EMF, EMF+ or WMF, read: drawn by `metafile.rs`.
    Meta(Arc<MetaPicture>),
    /// An EMF or WMF whose header no reader takes: drawn as a placeholder.
    Metafile,
    /// Bytes that could not be decoded, with the reason in words.
    Undecodable(String),
}

/// Decoded pictures kept between frames, by the part's identity.
pub(crate) struct Pictures {
    map: HashMap<usize, (Arc<Media>, Decoded)>,
    /// Bytes held: for each entry, its part's bytes (which the entry keeps alive) and, for a raster, its decoded pixels.
    held: u64,
    max_pictures: usize,
    max_bytes: u64,
    /// Images decoded to pixels since the cache was made, however many frames it took and whatever was let go since: the pictures that
    /// are rasters and the bitmaps of metafile pictures. A count of work done, for a test or a status line to compare from frame to frame.
    pub(crate) decoded: u64,
}

/// An image decoded to straight 8-bit RGBA.
pub(crate) struct Raw {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

impl Pictures {
    fn with_limits(max_pictures: usize, max_bytes: u64) -> Pictures {
        Pictures { map: HashMap::new(), held: 0, max_pictures, max_bytes, decoded: 0 }
    }

    /// Whether the decoded picture of `media` is kept: finding it costs no decode.
    pub(crate) fn holds(&self, media: &Arc<Media>) -> bool {
        self.map.contains_key(&(Arc::as_ptr(media) as usize))
    }

    /// Drops every picture, and with them the parts they hold on to.
    pub(crate) fn clear(&mut self) {
        self.map.clear();
        self.held = 0;
    }

    /// What an entry holds: the bytes of its part, which it keeps alive whatever it decoded to (an EMF, a part of no picture format and a
    /// picture that does not decode are all kept as their raw bytes and nothing else), and a raster's pixels besides.
    fn weight(media: &Media, decoded: &Decoded) -> u64 {
        let pixels = match decoded {
            Decoded::Raster(p) => u64::from(p.width()) * u64::from(p.height()) * 4,
            Decoded::Meta(m) => m.cost(),
            _ => 0,
        };
        (media.bytes.len() as u64).saturating_add(pixels)
    }

    /// The decoded picture of a part, kept. `room` is what the frame has for decoding a metafile's bitmaps (the time left, and one forced
    /// decode for the whole frame): they are decoded while it lasts, the first not yet decoded first. A picture the room did not suffice
    /// for is kept all the same, with the bitmaps decoded so far, and each frame that asks for it again goes on from where the last stopped
    /// (and after a few frames what is left is marked as not drawn).
    ///
    /// **What the cache holds cannot grow by decoding.** A picture is weighed by the most it can come to (its parse, its pixmaps, and for
    /// each image still waiting its bytes and four bytes a pixel of the size its header gives: [`MetaPicture::cost`]), and a decode replaces
    /// the last by something no bigger. So the check at insertion covers all the work that follows, and the work on a kept entry only lowers
    /// the weight.
    fn get(&mut self, media: &Arc<Media>, room: &mut DecodeRoom) -> Decoded {
        let key = Arc::as_ptr(media) as usize;
        if let Some((_, known)) = self.map.get_mut(&key) {
            if let Decoded::Meta(meta) = known
                && !meta.is_complete()
                // Nothing else holds the picture between two frames; a frame that does still has its own copy and goes on next time.
                && let Some(inner) = Arc::get_mut(meta)
            {
                let (before, decoded_before) = (inner.cost(), inner.decodes());
                inner.work(room);
                let after = inner.cost();
                self.decoded = self.decoded.saturating_add(inner.decodes().saturating_sub(decoded_before));
                self.held = self.held.saturating_sub(before.saturating_sub(after));
            }
            return known.clone();
        }
        let mut decoded = decode(&media.bytes, room);
        self.decoded = self.decoded.saturating_add(match &decoded {
            Decoded::Raster(_) => 1,
            Decoded::Meta(meta) => meta.decodes(),
            Decoded::Metafile | Decoded::Undecodable(_) => 0,
        });
        let bytes = Self::weight(media, &decoded);
        // An entry that alone is more than all the cache may hold is not kept: it is decoded again when it is next asked for, which for
        // such a part is a length check or a refusal.
        if bytes > self.max_bytes {
            // Not kept, so no later frame goes on with it: what is waiting is marked as not drawn, and the picture is whole this once.
            if let Decoded::Meta(meta) = &mut decoded
                && let Some(inner) = Arc::get_mut(meta)
            {
                inner.give_up("the picture is too big to keep between frames");
            }
            return decoded;
        }
        if self.map.len() >= self.max_pictures || self.held.saturating_add(bytes) > self.max_bytes {
            self.clear();
        }
        self.held = self.held.saturating_add(bytes);
        // The `Arc<Media>` is kept so that its address cannot be taken by another part while the entry exists.
        self.map.insert(key, (Arc::clone(media), decoded.clone()));
        decoded
    }
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws the picture of the shape, if it is a `Foreign` one.
    pub(crate) fn draw_picture(&mut self, sc: &ShapeCtx<'_>, geom: &ShapeGeometry, who: &dyn Fn() -> String) {
        let cx = self.cx;
        let Some(shape) = cx.res.shape(&sc.at) else {
            return;
        };
        let is_foreign = shape.kind == ShapeType::Foreign;
        let foreign = foreign_of(self, sc);
        let (Some(foreign), true) = (foreign, is_foreign || shape.foreign.is_some()) else {
            return;
        };
        let ink = foreign.attr("ForeignType") == Some("Ink");
        let Some(media) = &foreign.picture else {
            // An object that names what it is is drawn as a labelled box by `placeholder.rs`, which says so: a second word about a missing picture is not needed.
            if !ink && crate::painting::picture::placeholder::label_of(cx, sc).is_some() {
                return;
            }
            let kind = if ink { SkipKind::InkNoPicture } else { SkipKind::NoPicture };
            cx.note(kind, who);
            return;
        };
        // A picture that is not drawn from its own bytes (SVG, WebP) shows its PNG stand-in (the replacement).
        let media = cx.doc.stand_ins.png(media).unwrap_or(media);
        // The frame and the box, in the shape's own coordinates; a size of 0 or less draws nothing, and says nothing.
        let Some((clip_local, box_local)) = frame_and_box(cx, sc, geom) else {
            return;
        };
        if self.speculative {
            // The kept pictures and the one forced decode of the frame serve the shapes in order: this walk is done in order, on one thread.
            self.bail();
            return;
        }
        // A decode is work, counted before it is made: a raster by the pixels its header gives, a metafile by its bytes, and the bitmaps in a
        // metafile by their pixels as the room decodes them, which it holds to the work left. A picture kept from before costs nothing to find.
        if !self.caches.pictures.holds(media) && !self.charge(decode_work(&media.bytes), who) {
            return;
        }
        let pixels = self.work_left().saturating_mul(PIXELS_PER_WORK);
        let mut room = DecodeRoom { left: self.time_left(), force: self.decode_forced_unused, clock: self.clock.clone(), pixels, short: false };
        let decoded = self.caches.pictures.get(media, &mut room);
        self.decode_forced_unused = room.force;
        self.add_work(pixels.saturating_sub(room.pixels).div_ceil(PIXELS_PER_WORK));
        if room.short {
            self.out_of_work(who);
        }
        let clip = sc.to_paper * clip_local;
        match self.canvas.check(&clip, 0.0) {
            Ok(true) => {}
            Ok(false) => return,
            Err(Refused::OutOfRange) => {
                cx.note(SkipKind::OutOfRange, || format!("{}: a picture", who()));
                return;
            }
        }
        match decoded {
            Decoded::Raster(pixmap) => {
                let (pw, ph) = (f64::from(pixmap.width()), f64::from(pixmap.height()));
                // The image's pixel space (y down, first row at the top) onto the box: its top row along the box's upper edge.
                let place = sc.to_paper
                    * Affine::translate((box_local.x0, box_local.y1))
                    * Affine::scale_non_uniform(box_local.width() / pw, -box_local.height() / ph);
                // Drawing it is work, by the pixels it covers.
                if !self.charge(self.image_work(pw, ph, place), who) {
                    return;
                }
                self.canvas.push_clip(&clip);
                self.canvas.image(&pixmap, place);
                self.canvas.pop_clip();
            }
            Decoded::Meta(meta) => self.draw_metafile(sc, &meta, box_local, &clip, who),
            Decoded::Metafile => {
                cx.note(SkipKind::MetafilePlaceholder, || format!("{}: an EMF or WMF picture whose header cannot be read", who()));
                self.placeholder(sc, box_local, &clip);
            }
            Decoded::Undecodable(why) => {
                cx.note(SkipKind::PictureUndecoded, || format!("{}: {why}", who()));
                self.placeholder(sc, box_local, &clip);
            }
        }
    }

    /// What the shape's picture is clipped to (its frame, or the clipping path) and the box of its image, in the shape's own frame; `None` for a
    /// shape with no picture. Their common part is what the picture adds to a silhouette.
    pub(crate) fn picture_box(&self, sc: &ShapeCtx<'_>, geom: &ShapeGeometry) -> Option<(BezPath, Rect)> {
        let shape = self.cx.res.shape(&sc.at)?;
        let foreign = foreign_of(self, sc)?;
        if !(shape.kind == ShapeType::Foreign || shape.foreign.is_some()) || foreign.picture.is_none() {
            return None;
        }
        frame_and_box(self.cx, sc, geom)
    }

    /// A picture that is not drawn: a pale box with a cross in it, our own art, so that a viewer sees something is there.
    pub(crate) fn placeholder(&mut self, sc: &ShapeCtx<'_>, box_local: Rect, clip: &BezPath) {
        let outline = sc.to_paper * box_local.to_path(0.1);
        let mut cross = BezPath::new();
        let corners = [(box_local.x0, box_local.y0), (box_local.x1, box_local.y1), (box_local.x0, box_local.y1), (box_local.x1, box_local.y0)];
        for pair in corners.chunks(2) {
            if let [a, b] = pair {
                cross.move_to(sc.to_paper * kurbo::Point::new(a.0, a.1));
                cross.line_to(sc.to_paper * kurbo::Point::new(b.0, b.1));
            }
        }
        self.canvas.push_clip(clip);
        self.canvas.fill(&outline, &Paint::Solid(PLACEHOLDER_FILL), false);
        // A hundredth of an inch, and no less than the narrowest stroke the target draws.
        let stroke = kurbo::Stroke::new(0.01_f64.max(self.hairline()));
        self.canvas.stroke(&outline, &stroke, &Paint::Solid(Rgba::rgb(150, 150, 150)));
        self.canvas.stroke(&cross, &stroke, &Paint::Solid(Rgba::rgb(170, 170, 170)));
        self.canvas.pop_clip();
    }
}

impl Default for Pictures {
    fn default() -> Pictures {
        Pictures::with_limits(MAX_KEPT_PICTURES, MAX_KEPT_BYTES)
    }
}

/// The format `bytes` hold, from their first bytes and not from the part's label: a part typed GIF may hold PNG, and one typed EMF
/// may hold WMF.
pub(crate) fn sniff(bytes: &[u8]) -> Format {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Format::Png
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Format::Jpeg
    } else if bytes.starts_with(b"BM") {
        Format::Bmp
    } else if bytes.starts_with(b"GIF8") {
        Format::Gif
    } else if bytes.starts_with(&[0x49, 0x49, 0x2A, 0x00]) || bytes.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]) {
        Format::Tiff
    } else if bytes.get(40..44) == Some(b" EMF".as_slice()) {
        Format::Emf
    } else if bytes.starts_with(&[0x01, 0x00, 0x09, 0x00])
        || bytes.starts_with(&[0x02, 0x00, 0x09, 0x00])
        || bytes.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A])
    {
        Format::Wmf
    } else {
        Format::Unknown
    }
}

/// The work of decoding a part of `bytes`, counted before it is decoded: a raster by the pixels its header gives (a header past what a picture decodes
/// to is refused at once, and costs its bytes), and anything else by its bytes, which a metafile is read from. Its bytes at the least.
pub(crate) fn decode_work(bytes: &[u8]) -> u64 {
    let read = (bytes.len() as u64).div_ceil(BYTES_PER_WORK);
    let pixels = match sniff(bytes) {
        Format::Png | Format::Jpeg | Format::Bmp => header_size(bytes).map_or(0, |(w, h)| u64::from(w).saturating_mul(u64::from(h))),
        _ => 0,
    };
    let decode = if pixels <= MAX_PICTURE_PIXELS { pixels.div_ceil(PIXELS_PER_WORK) } else { 0 };
    read.max(decode).max(1)
}

fn decode(bytes: &[u8], room: &mut DecodeRoom) -> Decoded {
    if bytes.len() > MAX_PICTURE_BYTES {
        return Decoded::Undecodable(format!("a part of {} bytes", bytes.len()));
    }
    let format = sniff(bytes);
    if matches!(format, Format::Emf | Format::Wmf) {
        return decode_metafile(bytes, room);
    }
    match raster(format, bytes, None) {
        Ok(raw) => to_pixmap(raw),
        Err(why) => Decoded::Undecodable(why),
    }
}

/// The pixels of a picture that holds pixels, `expect` being the size a caller counted for it ([`agree`]). A bug in a decoder is caught, and is a picture that does not decode.
fn raster(format: Format, bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    let attempt = catch_unwind(AssertUnwindSafe(|| match format {
        Format::Png => decode_png(bytes, expect),
        Format::Jpeg => decode_jpeg(bytes, expect),
        Format::Bmp => decode_bmp(bytes, expect),
        Format::Emf | Format::Wmf => Err("a metafile, which holds no pixels of its own".to_owned()),
        Format::Gif => Err("a GIF, which is not decoded yet".to_owned()),
        Format::Tiff => Err("a TIFF, which is not decoded yet".to_owned()),
        Format::Unknown => Err("bytes of no picture format".to_owned()),
    }));
    attempt.unwrap_or_else(|_| Err("a decoder that met a bug".to_owned()))
}

/// Whether the page would draw the bytes of a picture that holds pixels: a PNG, a JPEG or a BMP within the picture limits that decodes whole. One whose pixels are not of `size`, the width and
/// height the caller read from its header and counted, is refused before its pixels are decoded.
#[must_use]
pub fn pixels_decode(bytes: &[u8], size: (u32, u32)) -> bool {
    bytes.len() <= MAX_PICTURE_BYTES && raster(sniff(bytes), bytes, Some(size)).is_ok()
}

/// An EMF or WMF, by the metafile crate's own reading of the bytes, kept with its bitmaps decoded. A header it refuses is
/// the placeholder's; a bug in either is caught and is the placeholder too.
fn decode_metafile(bytes: &[u8], room: &mut DecodeRoom) -> Decoded {
    match catch_unwind(AssertUnwindSafe(|| diacraft_metafile::parse(bytes).map(|pic| metafile::MetaPicture::new(pic, room)))) {
        Ok(Ok(meta)) => Decoded::Meta(Arc::new(meta)),
        Ok(Err(_)) | Err(_) => Decoded::Metafile,
    }
}

/// The size the decoder reads from the body is the size the header said, when a caller counted pixels from the header (a metafile's running
/// total): else the count would be a lie the decoder could spend.
pub(crate) fn agree(width: u32, height: u32, expect: Option<(u32, u32)>) -> Result<(), String> {
    match expect {
        Some(want) if want != (width, height) => Err(format!("an image of {width} by {height} pixels whose header says {} by {}", want.0, want.1)),
        _ => Ok(()),
    }
}

pub(crate) fn check_size(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("an image of no size".to_owned());
    }
    if u64::from(width) * u64::from(height) > MAX_PICTURE_PIXELS {
        return Err(format!("an image of {width} by {height} pixels"));
    }
    Ok(())
}

/// `bytes` with an end chunk put where they stop, when they hold pixel data and stop after a whole chunk with less than the next chunk's
/// length and type (eight bytes) to follow. The decoder reads that far past the pixel data before it gives the last of it, so without them a
/// file that holds every pixel does not decode. What is put in holds no data, and the decoder checks the chunks that are there as before:
/// pixel data that is short or damaged is still refused, and the picture is a placeholder: no pixel is made up. Any other bytes are given
/// back as they are, and the part's bytes are not changed.
fn with_png_end(bytes: &[u8]) -> Cow<'_, [u8]> {
    // The chunks follow the signature of eight bytes. Each is its length, its type, that many bytes of data and a CRC, so each step is
    // twelve bytes or more.
    let (mut at, mut pixel_data) = (8usize, false);
    while let Some(rest) = bytes.get(at..) {
        let Some(&[a, b, c, d, ref kind @ ..]) = rest.first_chunk::<8>() else {
            return match bytes.get(..at) {
                Some(whole) if pixel_data => Cow::Owned([whole, &PNG_END].concat()),
                _ => Cow::Borrowed(bytes),
            };
        };
        if kind == b"IEND" {
            break;
        }
        pixel_data |= kind == b"IDAT";
        let Some(next) = usize::try_from(u32::from_be_bytes([a, b, c, d])).ok().and_then(|length| at.checked_add(12)?.checked_add(length)) else {
            break;
        };
        at = next;
    }
    Cow::Borrowed(bytes)
}

pub(crate) fn decode_png(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    let bytes = with_png_end(bytes);
    let mut decoder = png::Decoder::new(Cursor::new(bytes.as_ref()));
    // Only pixels are used; compressed ancillary metadata must not consume unpriced scratch.
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| format!("a PNG that does not read: {e}"))?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    check_size(width, height)?;
    agree(width, height, expect)?;
    let size = reader.output_buffer_size().ok_or_else(|| "a PNG too large to hold".to_owned())?;
    if size as u64 > MAX_PICTURE_PIXELS * 8 {
        return Err("a PNG too large to hold".to_owned());
    }
    let mut buf = vec![0u8; size];
    let frame = reader.next_frame(&mut buf).map_err(|e| format!("a PNG that does not decode: {e}"))?;
    let data = buf.get(..frame.buffer_size()).ok_or_else(|| "a PNG that does not decode".to_owned())?;
    let pixels = width as usize * height as usize;
    let mut rgba = Vec::with_capacity(pixels * 4);
    match frame.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => data.as_chunks::<3>().0.iter().for_each(|[r, g, b]| rgba.extend_from_slice(&[*r, *g, *b, 255])),
        png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().for_each(|[g, a]| rgba.extend_from_slice(&[*g, *g, *g, *a])),
        png::ColorType::Grayscale => data.iter().for_each(|g| rgba.extend_from_slice(&[*g, *g, *g, 255])),
        png::ColorType::Indexed => return Err("a PNG whose palette was not expanded".to_owned()),
    }
    if rgba.len() != pixels * 4 {
        return Err("a PNG whose size does not fit its header".to_owned());
    }
    Ok(Raw { width, height, rgba })
}

pub(crate) fn decode_jpeg(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    use zune_core::bytestream::ZCursor;
    use zune_core::colorspace::ColorSpace;
    use zune_core::options::DecoderOptions;
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(MAX_PICTURE_SIDE as usize * 8)
        .set_max_height(MAX_PICTURE_SIDE as usize * 8);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(|e| format!("a JPEG that does not read: {e:?}"))?;
    let info = decoder.info().ok_or_else(|| "a JPEG with no header".to_owned())?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    check_size(width, height)?;
    agree(width, height, expect)?;
    let rgba = decoder.decode().map_err(|e| format!("a JPEG that does not decode: {e:?}"))?;
    if rgba.len() != width as usize * height as usize * 4 {
        return Err("a JPEG whose size does not fit its header".to_owned());
    }
    Ok(Raw { width, height, rgba })
}

/// Premultiplies and, when an image is larger than the side the renderer keeps, reduces it by a whole factor (a box filter).
pub(crate) fn to_pixmap(raw: Raw) -> Decoded {
    pixmap_of(raw.width, raw.height, &raw.rgba)
}

/// As [`to_pixmap`], over straight RGBA that is not given up: the bytes are not copied first. The slice must hold `width * height * 4`
/// bytes, else the image does not decode.
pub(crate) fn pixmap_of(width: u32, height: u32, rgba: &[u8]) -> Decoded {
    if u64::try_from(rgba.len()).ok() != Some(u64::from(width) * u64::from(height) * 4) {
        return Decoded::Undecodable("an image whose pixels do not fit its size".to_owned());
    }
    let factor = width.max(height).div_ceil(MAX_PICTURE_SIDE).max(1) as usize;
    let (w, h) = (width as usize, height as usize);
    let (nw, nh) = (w.div_ceil(factor), h.div_ceil(factor));
    let (Ok(pw), Ok(ph)) = (u16::try_from(nw), u16::try_from(nh)) else {
        return Decoded::Undecodable("an image too large to hold".to_owned());
    };
    // `Pixmap::from_parts` of 0.2 took the pixels as they are; the one of 0.3 takes bytes and panics on a length or a capacity it does not
    // like, so the pixmap is made empty and written through its slots, which cannot panic. It still says that it may have transparency.
    let mut pixmap = Pixmap::new(pw, ph);
    let mut slots = pixmap.data_mut().iter_mut();
    for ny in 0..nh {
        for nx in 0..nw {
            let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for y in ny * factor..((ny + 1) * factor).min(h) {
                for x in nx * factor..((nx + 1) * factor).min(w) {
                    let Some(&[pr, pg, pb, pa]) = rgba.as_chunks::<4>().0.get(y * w + x) else { continue };
                    let (pr, pg, pb, pa) = (u64::from(pr), u64::from(pg), u64::from(pb), u64::from(pa));
                    // Averaged premultiplied, so a transparent pixel adds no colour.
                    (r, g, b, a, n) = (r + pr * pa, g + pg * pa, b + pb * pa, a + pa, n + 1);
                }
            }
            let n = n.max(1);
            // r, g, b hold sum(c * a); premultiplied 8-bit is c * a / 255.
            let px = PremulRgba8 { r: (r / n / 255) as u8, g: (g / n / 255) as u8, b: (b / n / 255) as u8, a: (a / n) as u8 };
            if let Some(slot) = slots.next() {
                *slot = px;
            }
        }
    }
    Decoded::Raster(Arc::new(pixmap))
}

/// The size of a PNG, JPEG or BMP in pixels from its header, without decoding it. `None` for bytes that are not one of them, or whose
/// header is cut short. A JPEG's is found by walking its segments to the first frame header, a bounded number of them.
pub(crate) fn header_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let be32 = |at: usize| bytes.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let le32 = |at: usize| bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let le16 = |at: usize| bytes.get(at..at + 2).map(|b| u32::from(u16::from_le_bytes([b[0], b[1]])));
    match sniff(bytes) {
        Format::Png => (bytes.get(12..16) == Some(b"IHDR")).then_some(()).and(be32(16).zip(be32(20))),
        Format::Bmp => {
            if le32(14)? == 12 {
                le16(18).zip(le16(20))
            } else {
                let (w, h) = (le32(18)? as i32, le32(22)? as i32);
                Some((w.unsigned_abs(), h.unsigned_abs()))
            }
        }
        Format::Jpeg => {
            let mut at = 2usize;
            for _ in 0..1_000 {
                // A marker is 0xFF and a code; fill bytes of 0xFF may come before the code.
                while bytes.get(at) == Some(&0xFF) && bytes.get(at + 1) == Some(&0xFF) {
                    at += 1;
                }
                if bytes.get(at) != Some(&0xFF) {
                    return None;
                }
                let code = *bytes.get(at + 1)?;
                let length = bytes.get(at + 2..at + 4).map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])))?;
                // The frame headers are 0xC0 to 0xCF, less the tables 0xC4 and 0xCC and the reserved 0xC8.
                if (0xC0..=0xCF).contains(&code) && !matches!(code, 0xC4 | 0xC8 | 0xCC) {
                    let height = bytes.get(at + 5..at + 7).map(|b| u32::from(u16::from_be_bytes([b[0], b[1]])))?;
                    let width = bytes.get(at + 7..at + 9).map(|b| u32::from(u16::from_be_bytes([b[0], b[1]])))?;
                    return Some((width, height));
                }
                at = at.checked_add(2)?.checked_add(length)?;
            }
            None
        }
        _ => None,
    }
}

/// The foreign data a shape shows: its own, or its master shape's.
pub(crate) fn foreign_of<T: Target>(frame: &Frame<'_, '_, '_, T>, sc: &ShapeCtx<'_>) -> Option<Arc<ForeignData>> {
    let cx = frame.cx;
    let shape = cx.res.shape(&sc.at)?;
    if let Some(own) = &shape.foreign {
        return Some(Arc::clone(own));
    }
    match cx.res.master_step(&sc.at) {
        Ok(Some(step)) => cx.res.shape(&step.shape).and_then(|m| m.foreign.clone()),
        _ => None,
    }
}

/// What a picture is clipped to (its frame, or the clipping path) and the box of its image, in the shape's own coordinates;
/// `None` for a frame or a box of no size, or one that is not a number.
fn frame_and_box(cx: &Cx<'_, '_>, sc: &ShapeCtx<'_>, geom: &ShapeGeometry) -> Option<(BezPath, Rect)> {
    let (w, h) = (cx.num(&sc.sheet, "Width"), cx.num(&sc.sheet, "Height"));
    let (iw, ih) = (cx.num(&sc.sheet, "ImgWidth"), cx.num(&sc.sheet, "ImgHeight"));
    let (ox, oy) = (cx.num(&sc.sheet, "ImgOffsetX"), cx.num(&sc.sheet, "ImgOffsetY"));
    if !(w > 0.0 && h > 0.0 && iw > 0.0 && ih > 0.0 && w.is_finite() && h.is_finite() && (ox + iw).is_finite() && (oy + ih).is_finite()) {
        return None;
    }
    let clip = clipping_path(cx.text_at(&sc.sheet, &diacraft_doc::CellAddr::direct("ClippingPath")).as_deref(), geom)
        .unwrap_or_else(|| Rect::new(0.0, 0.0, w, h).to_path(0.1));
    Some((clip, Rect::new(ox, oy, ox + iw, oy + ih)))
}

/// The ring of the section `ClippingPath` names (`Geometry<n>.Path`, section `IX` n - 1), if it names one that the shape has.
fn clipping_path(name: Option<&str>, geom: &ShapeGeometry) -> Option<BezPath> {
    let name = name?.trim();
    let rest = name.get(..8).filter(|p| p.eq_ignore_ascii_case("geometry")).and_then(|_| name.get(8..))?;
    let (digits, tail) = rest.split_at(rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len()));
    if !tail.eq_ignore_ascii_case(".path") {
        return None;
    }
    let ix = diacraft_geom::rules::geometry_section_ix(digits.parse().ok()?)?;
    geom.sections.iter().find(|s| s.ix == Some(ix)).map(|s| s.fill.clone()).filter(|p| !p.is_empty())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/render/src/painting/picture/tests.rs"]
mod tests;

#[cfg(all(test, target_os = "linux"))]
#[path = "../../../../unit-tests/crates/render/src/painting/picture/metadata_memory_tests.rs"]
mod metadata_memory_tests;
