//! A picture shape as a picture element.

use std::collections::HashMap;

use diacraft_doc::{Media, Shape};
use diacraft_scenejson::write::{Crop, Filed, Picture};

use super::{Mapper, refused};
use crate::draw::Problem;
use crate::draw::diagram_copy::shape::Node;
use crate::draw::pictures::{self, Format, shown_foreign};
use crate::picture_standin::webp_size;

/// What is known of the pictures of a drawing, each looked at once however many shapes show it: by where its bytes are, which stay there as long as the drawing does.
#[derive(Default)]
pub(super) struct Known {
    files: HashMap<*const u8, Option<Filed>>,
    sizes: HashMap<*const u8, Option<(f64, f64)>>,
}

/// What shows of a picture in its shape.
pub(super) enum Part {
    Whole,
    Cropped(Crop),
    /// Some of the box shows no picture, or the picture's size is not known.
    NotKept,
}

impl<'d> Mapper<'_, 'd> {
    /// Whether the shape of `node` shows foreign data, its own or its master's.
    pub(super) fn shows_foreign(&self, node: &Node, shape: &'d Shape) -> bool {
        shown_foreign(self.reader.resolver(), node.at(), shape).is_some()
    }

    /// The picture that the shape shows, its own or its master's, when the file holds one of its kind and has room for it. An embedded object's picture is none.
    pub(super) fn picture_of(&mut self, node: &Node, shape: &'d Shape) -> Result<Option<(Filed, &'d Media)>, Problem> {
        let shown = shown_foreign(self.reader.resolver(), node.at(), shape);
        let Some(media) = shown.filter(|foreign| foreign.attr("ForeignType") != Some("Object")).and_then(|f| f.picture.as_deref()) else {
            return Ok(None);
        };
        let key = media.bytes.as_ptr();
        let file = match self.pictures.files.get(&key) {
            Some(file) => *file,
            None => {
                let made = match mime(&media.bytes) {
                    Some(mime) => self.writer.file(&Picture { mime, bytes: &media.bytes }).map_err(refused)?,
                    None => None,
                };
                self.pictures.files.insert(key, made);
                made
            }
        };
        Ok(file.map(|file| (file, media)))
    }

    /// The part of the picture `media` that fills the box of the shape of `node`.
    pub(super) fn part_of(&mut self, node: &Node, media: &'d Media) -> Part {
        let [w, h, across, down, left, bottom] =
            ["Width", "Height", "ImgWidth", "ImgHeight", "ImgOffsetX", "ImgOffsetY"].map(|name| self.number(node, name));
        if !(w > 0.0 && h > 0.0 && across > 0.0 && down > 0.0) {
            return Part::Whole;
        }
        // Shares of the picture, from its top left.
        let shares = [-left / across, (bottom + down - h) / down, w / across, h / down];
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-4;
        let [x, y, wide, high] = shares;
        if near(x, 0.0) && near(y, 0.0) && near(wide, 1.0) && near(high, 1.0) {
            return Part::Whole;
        }
        let inside = x >= -1e-4 && y >= -1e-4 && x + wide <= 1.0 + 1e-4 && y + high <= 1.0 + 1e-4;
        if !inside {
            return Part::NotKept;
        }
        let size = *self.pictures.sizes.entry(media.bytes.as_ptr()).or_insert_with(|| natural(&media.bytes));
        let Some(natural) = size else { return Part::NotKept };
        let (x, y) = (x.max(0.0), y.max(0.0));
        let (wide, high) = (wide.min(1.0 - x), high.min(1.0 - y));
        Part::Cropped(Crop { x: x * natural.0, y: y * natural.1, width: wide * natural.0, height: high * natural.1, natural })
    }
}

/// The kind of a picture that the file holds, told by its bytes: the kind a drawing says may be wrong, and what opens the file believes the bytes. `None` for any other.
fn mime(bytes: &[u8]) -> Option<&'static str> {
    match pictures::sniff(bytes) {
        Some(Format::Png) => Some("image/png"),
        Some(Format::Jpeg) => Some("image/jpeg"),
        Some(Format::Gif) => Some("image/gif"),
        Some(Format::Bmp) => Some("image/bmp"),
        Some(_) => None,
        None if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        None => diacraft_doc::standin::is_svg(bytes).then_some("image/svg+xml"),
    }
}

/// The size of a picture in its own pixels, as its header says it.
fn natural(bytes: &[u8]) -> Option<(f64, f64)> {
    const PIXELS_PER_INCH: f64 = 96.0;
    let pixels = |(w, h): (f64, f64)| (w * PIXELS_PER_INCH, h * PIXELS_PER_INCH);
    match mime(bytes)? {
        "image/webp" => webp_size(bytes).map(|(w, h)| (f64::from(w), f64::from(h))),
        // A drawing has the size its root says, which the file's own crop of it is counted in.
        "image/svg+xml" => diacraft_svg::read::stated_size(bytes, &diacraft_svg::read::Limits::default()).ok().map(pixels),
        _ => pictures::inspect(bytes).ok().map(|info| pixels((info.width, info.height))).map(|(w, h)| (w.round(), h.round())),
    }
    .filter(|(w, h)| w.is_finite() && h.is_finite() && *w > 0.0 && *h > 0.0)
}
