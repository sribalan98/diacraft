//! The bitmaps of a metafile picture as picture shapes.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use craft_geom::FillRule;
use diacraft_doc::{Cell, CellName, Media, Shape, Sheet, Value};
use diacraft_metafile as mf;
use diacraft_svg::shapes::PX_PER_IN;
use kurbo::{BezPath, Point, Rect};

use super::Map;
use super::clips::Region;
use super::notes::{Notes, Said};
use crate::draw::pictures::{self, Format, Info};
use crate::external::bitmap::{Decoded, decoded_tiff, png_bytes};
use crate::stencil::{number_text, picture_shape, plain, share};

/// How far from square the box of a bitmap may be and still be one, as the share its corners are off.
const SKEWED: f64 = 1.0e-3;
/// A source rectangle this near all of the bitmap, as a share of its side, is all of it.
const WHOLE: f64 = 1.0e-6;

/// A bitmap as a picture the drawing can hold, and its size in its own pixels.
#[derive(Clone)]
struct Made {
    media: Arc<Media>,
    size: (f64, f64),
}

/// The bitmaps made so far, by the address of the data an item holds: items that draw one bitmap show one picture.
#[derive(Default)]
pub(super) struct Bitmaps {
    made: HashMap<usize, Option<Made>>,
}

/// Where a bitmap stands: its size and its middle in viewport pixels, its turn on the page and which way round it is.
struct Pose {
    width: f64,
    height: f64,
    middle: Point,
    angle: f64,
    flip: (bool, bool),
}

impl Bitmaps {
    /// Whether the bitmap of `b` decodes: `None` when it has not been looked at.
    pub fn decodes(&self, b: &mf::BitmapItem) -> Option<bool> {
        self.made.get(&address(&b.image)).map(Option::is_some)
    }

    /// The picture shape `id` of a bitmap item, on a page whose viewport is `height` pixels high. `None` for one that does not decode, which is counted, and for one of no size.
    pub fn shape(&mut self, id: u32, b: &mf::BitmapItem, map: &Map, height: f64, notes: &mut Notes) -> Option<Shape> {
        let Some(made) = self.made.entry(address(&b.image)).or_insert_with(|| make(&b.image)).clone() else {
            notes.add(Said::NoPicture);
            return None;
        };
        let pose = pose(b, map, notes)?;
        let frame = (pose.width / PX_PER_IN, pose.height / PX_PER_IN);
        let pin = (pose.middle.x / PX_PER_IN, (height - pose.middle.y) / PX_PER_IN);
        let mut shape = picture_shape(id, pin, frame, "Bitmap", made.media);
        let sheet = Arc::make_mut(&mut shape.sheet);
        if pose.angle != 0.0 {
            put(sheet, "Angle", Cell::constant(Value::from_text(&number_text(pose.angle))).with_unit("DEG"));
        }
        for (name, on) in [("FlipX", pose.flip.0), ("FlipY", pose.flip.1)] {
            if on {
                put(sheet, name, plain(1.0));
            }
        }
        // A source rectangle of no size is all of the bitmap, as the page draws it.
        if let Some(src) = b.src.filter(|s| s[2] > 0.0 && s[3] > 0.0 && s.iter().all(|v| v.is_finite())) {
            crop(sheet, src, made.size, frame);
        }
        Some(shape)
    }
}

/// The width and the height in pixels that the header of a picture file says.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a header's frame in pixels fits u32: a raster is within MAX_PICTURE_PIXELS and a metafile frame is below u32::MAX"
)]
fn sides(info: &Info) -> (u32, u32) {
    let side = |inches: f64| (inches * PX_PER_IN).round() as u32;
    (side(info.width), side(info.height))
}

/// The pixels of a bitmap, from its header, before anything is decoded: none when it says no size. [`make`] decodes a file only to the size counted here.
pub(super) fn pixels(image: &mf::Image) -> u64 {
    let (width, height) = match image {
        mf::Image::Rgba { width, height, .. } => (*width, *height),
        mf::Image::Encoded(data) => pictures::inspect(data).map_or((0, 0), |info| sides(&info)),
    };
    u64::from(width).saturating_mul(u64::from(height))
}

fn address(image: &mf::Image) -> usize {
    match image {
        mf::Image::Rgba { data, .. } | mf::Image::Encoded(data) => Arc::as_ptr(data) as usize,
    }
}

fn held(format: Format, bytes: Arc<[u8]>, size: (f64, f64)) -> Made {
    // The part gets its name in the drawing it is brought into.
    let part = Arc::from(format!("media/image1.{}", format.word()));
    Made { media: Arc::new(Media { part, content_type: Arc::from(format.content_type()), bytes }), size }
}

fn png(decoded: &Decoded) -> Option<Made> {
    let bytes = png_bytes(decoded.width, decoded.height, &decoded.rgba).ok()?;
    Some(held(Format::Png, Arc::from(bytes), (f64::from(decoded.width), f64::from(decoded.height))))
}

/// A bitmap as a picture the drawing can hold. A file of a format the page draws, and a GIF, keeps its bytes; raw pixels and a TIFF become a PNG. `None` for one that does not decode.
fn make(image: &mf::Image) -> Option<Made> {
    match image {
        mf::Image::Rgba { width, height, data } => {
            let bytes = png_bytes(*width, *height, data).ok()?;
            Some(held(Format::Png, Arc::from(bytes), (f64::from(*width), f64::from(*height))))
        }
        mf::Image::Encoded(data) => {
            let info = pictures::inspect(data).ok()?;
            let size = sides(&info);
            match info.format {
                Format::Png | Format::Jpeg | Format::Bmp if diacraft_render::pixels_decode(data, size) => {}
                Format::Gif => {}
                Format::Tiff => return png(&decoded_tiff(data, Some(size))?),
                _ => return None,
            }
            Some(held(info.format, Arc::from(data.as_slice()), (f64::from(size.0), f64::from(size.1))))
        }
    }
}

/// The corners of the box of a bitmap, in order round it.
fn corners(b: &mf::BitmapItem) -> [Point; 4] {
    let [ul, ur, ll] = b.quad.map(|p| Point::new(p[0], p[1]));
    [ul, ur, ur + (ll - ul), ll]
}

/// The area a bitmap paints, in frame units.
pub(super) fn region(b: &mf::BitmapItem) -> Region {
    let mut path = BezPath::new();
    for (i, p) in corners(b).into_iter().enumerate() {
        if i == 0 { path.move_to(p) } else { path.line_to(p) }
    }
    path.close_path();
    Region { path, rule: FillRule::NonZero }
}

/// Where the box of a bitmap puts it. A slanted box is taken as the upright one round it, and is counted. `None` for a box of no size.
fn pose(b: &mf::BitmapItem, map: &Map, notes: &mut Notes) -> Option<Pose> {
    let [ul, ur, lr, ll] = corners(b).map(|p| map.affine() * p);
    let (across, down) = (ur - ul, ll - ul);
    let (width, height) = (across.hypot(), down.hypot());
    if !(width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite()) {
        return None;
    }
    let middle = ul.midpoint(lr);
    if across.dot(down).abs() > SKEWED * width * height {
        notes.add(Said::Slanted);
        let b = Rect::from_points(ul, lr).union(Rect::from_points(ur, ll));
        return Some(Pose { width: b.width(), height: b.height(), middle, angle: 0.0, flip: (false, false) });
    }
    // The page's angles grow the other way round from the viewport's.
    let angle = (-across.y).atan2(across.x);
    let mirrored = across.cross(down) < 0.0;
    let (angle, flip) = match mirrored {
        // Turned half round and mirrored across is the same as mirrored down: the one nearer upright.
        true if angle > FRAC_PI_2 => (angle - PI, (true, false)),
        true if angle <= -FRAC_PI_2 => (angle + PI, (true, false)),
        true => (angle, (false, true)),
        false => (angle, (false, false)),
    };
    let angle = if angle.abs() < 1.0e-9 { 0.0 } else { angle };
    Some(Pose { width, height, middle, angle, flip })
}

fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

/// The cells of the box of a picture that shows `src` of a bitmap of the size `size`, as a crop has them: the whole bitmap laid so that the part shown fills the frame.
fn crop(sheet: &mut Sheet, src: [f64; 4], size: (f64, f64), frame: (f64, f64)) {
    let [x, y, w, h] = src;
    let near = |a: f64, b: f64, side: f64| (a - b).abs() <= WHOLE * side;
    if near(x, 0.0, size.0) && near(y, 0.0, size.1) && near(w, size.0, size.0) && near(h, size.1, size.1) {
        return;
    }
    put(sheet, "ImgWidth", share("Width", size.0 / w, frame.0));
    put(sheet, "ImgHeight", share("Height", size.1 / h, frame.1));
    put(sheet, "ImgOffsetX", share("Width", -x / w, frame.0));
    // The cells count up from the foot of the picture, the rectangle down from its top.
    put(sheet, "ImgOffsetY", share("Height", -(size.1 - (y + h)) / h, frame.1));
}

/// The box a bitmap paints in, in frame units.
pub(super) fn room(b: &mf::BitmapItem) -> Rect {
    region(b).path.control_box()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/bitmaps/tests.rs"]
mod tests;
