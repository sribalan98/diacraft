//! A metafile read, with its bitmaps decoded, kept between frames.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_metafile as mf;

use crate::frames::limits::MAX_PICTURE_PIXELS;
use crate::painting::picture::{Decoded, Format, check_size, decode_bmp, decode_jpeg, decode_png, header_size, pixmap_of, sniff, to_pixmap};

use super::{Bitmap, DecodeRoom, NotDrawn, key_of};

/// The most calls ([`MetaPicture::work`], one a frame) that decode a picture's bitmaps. A picture whose bitmaps need more frames' time than
/// this has the rest marked as not drawn, for a reason that is stated, and is whole after that.
pub(crate) const MAX_DECODING_FRAMES: u32 = 8;

/// An image not yet decoded: where its items find it, what it is, and how big its header says it is.
struct Pending {
    stub: Arc<Vec<u8>>,
    pub(super) image: mf::Image,
    size: (u32, u32),
}

/// A metafile read, with its bitmaps decoded, kept between frames. The parse is kept at once; the bitmaps are decoded in the time a frame
/// has, from the first not yet decoded, a frame at a time, so that a picture that needs several frames' time finishes and stays kept.
pub(crate) struct MetaPicture {
    pub(super) pic: mf::Picture,
    /// The bitmaps by the address of the (emptied) data an item holds: items that draw one image share one entry.
    pub(super) bitmaps: HashMap<usize, Result<Bitmap, NotDrawn>>,
    /// The images still to be decoded, in the order the picture first draws them.
    pending: VecDeque<Pending>,
    /// Pixels decoded so far, for the running total (`MAX_PICTURE_PIXELS`).
    total: u64,
    /// How many times decoding has been given a frame's time.
    frames: u32,
    /// How many bitmaps this picture has decoded to pixels, in all its frames.
    decodes: u64,
    /// What the parsed picture costs to keep, worked out once (a million items are not walked each frame).
    base_cost: u64,
}

impl MetaPicture {
    /// Keeps a picture: each distinct bitmap is found (by its header's size, not decoded), the bytes of the picture's items are let go, and
    /// decoding starts with `time_left`.
    pub(crate) fn new(mut pic: mf::Picture, room: &mut DecodeRoom) -> MetaPicture {
        let mut bitmaps: HashMap<usize, Result<Bitmap, NotDrawn>> = HashMap::new();
        let mut pending: VecDeque<Pending> = VecDeque::new();
        // The emptied data that stands for an image in its items, by the address of the data it replaced.
        let mut stubs: HashMap<usize, Arc<Vec<u8>>> = HashMap::new();
        for item in &mut pic.items {
            let mf::Drawn::Bitmap(b) = &mut item.drawn else { continue };
            let old = key_of(&b.image);
            let stub = match stubs.get(&old) {
                Some(stub) => Arc::clone(stub),
                None => {
                    let stub = Arc::new(Vec::new());
                    match image_size(&b.image) {
                        Err(why) => {
                            bitmaps.insert(Arc::as_ptr(&stub) as usize, Err(why));
                        }
                        Ok(size) => pending.push_back(Pending { stub: Arc::clone(&stub), image: b.image.clone(), size }),
                    }
                    stubs.insert(old, Arc::clone(&stub));
                    stub
                }
            };
            b.image = match &b.image {
                mf::Image::Rgba { width, height, .. } => mf::Image::Rgba { width: *width, height: *height, data: stub },
                mf::Image::Encoded(_) => mf::Image::Encoded(stub),
            };
        }
        let base_cost = pic.cost();
        let mut meta = MetaPicture { pic, bitmaps, pending, total: 0, frames: 0, decodes: 0, base_cost };
        meta.work(room);
        meta
    }

    /// Decodes the images not yet decoded, in order, while the room's time lasts, and one more when the frame's forced decode is unused (and
    /// then it is used): a frame with no time left still moves one picture on, so that pictures finish (one bitmap's decode is bounded by the
    /// caps). **A running total of pixels** is kept (`MAX_PICTURE_PIXELS`), and an image that would take it past the cap is not decoded: it is
    /// marked as not drawn, with the cap as the reason. After [`MAX_DECODING_FRAMES`] calls what is left is marked as not drawn too, for the
    /// time it needs, so a picture that the forced decode never reaches (a page of many pictures) is whole all the same.
    pub(crate) fn work(&mut self, room: &mut DecodeRoom) {
        let started = room.clock.now();
        while !self.pending.is_empty() {
            if room.left.is_some_and(|left| room.clock.since(started) >= left) {
                if !room.force {
                    break;
                }
                room.force = false;
            }
            // The work of a decode is the pixels the header gives, taken from the room before it is made; past it, the image waits (a forced decode is the
            // clock's, and never the work's).
            let wanted = self.pending.front().map_or(0, |p| u64::from(p.size.0).saturating_mul(u64::from(p.size.1)));
            if wanted > room.pixels {
                room.short = true;
                break;
            }
            let Some(p) = self.pending.pop_front() else { break };
            let pixels = u64::from(p.size.0).saturating_mul(u64::from(p.size.1));
            let answer = if self.total.saturating_add(pixels) > MAX_PICTURE_PIXELS {
                Err(NotDrawn::Cap(format!("{pixels} pixels past the {MAX_PICTURE_PIXELS} a picture decodes ({} already)", self.total)))
            } else {
                self.total += pixels;
                room.pixels = room.pixels.saturating_sub(pixels);
                let decoded = decode_bitmap(&p.image, p.size);
                if decoded.is_ok() {
                    self.decodes = self.decodes.saturating_add(1);
                }
                decoded
            };
            self.bitmaps.insert(Arc::as_ptr(&p.stub) as usize, answer);
        }
        self.frames += 1;
        if self.frames >= super::MAX_DECODING_FRAMES {
            self.give_up("the frame's time did not suffice to decode it in 8 frames");
        }
    }

    /// Marks the images still waiting as not drawn, for `why`: the picture is whole after this.
    pub(crate) fn give_up(&mut self, why: &str) {
        for p in self.pending.drain(..) {
            self.bitmaps.insert(Arc::as_ptr(&p.stub) as usize, Err(NotDrawn::Cap(why.to_owned())));
        }
    }

    /// How many bitmaps this picture has decoded to pixels so far, over all the frames that worked on it.
    pub(crate) fn decodes(&self) -> u64 {
        self.decodes
    }

    /// Whether every bitmap has been looked at (decoded, or marked as not drawn for a reason that stays).
    pub(crate) fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }

    /// About how many bytes the picture holds, for the cache: the parse, the pixmaps decoded, and for each image waiting its bytes and the
    /// **most its decoded pixels can take** (4 bytes a pixel of the header's size). A decode replaces the second by something no bigger, so
    /// the cost never rises as the picture is worked on: what the cache reserved when it took the picture covers everything that follows.
    pub(crate) fn cost(&self) -> u64 {
        // Saturating throughout: a weight that wrapped would let the cache take what it cannot hold.
        let pixels: u64 = self
            .bitmaps
            .values()
            .filter_map(|b| b.as_ref().ok())
            .map(|b| u64::from(b.pixmap.width()).saturating_mul(u64::from(b.pixmap.height())).saturating_mul(4))
            .fold(0, u64::saturating_add);
        let waiting: u64 = self
            .pending
            .iter()
            .map(|p| {
                let held = match &p.image {
                    mf::Image::Rgba { data, .. } => data.len() as u64,
                    mf::Image::Encoded(data) => data.len() as u64,
                };
                held.saturating_add(u64::from(p.size.0).saturating_mul(u64::from(p.size.1)).saturating_mul(4))
            })
            .fold(0, u64::saturating_add);
        self.base_cost.saturating_add(pixels).saturating_add(waiting)
    }
}

/// The size of an image in pixels, from the item for raw pixels and from the header of an encoded file, without decoding anything. **A size
/// no picture could decode** (none, or more pixels than `MAX_PICTURE_PIXELS`) is refused here, as not drawn with that reason, so that it
/// never goes into the queue of images to decode or adds to the weight of the picture: a crafted header cannot name a size that overflows a
/// sum.
fn image_size(image: &mf::Image) -> Result<(u32, u32), NotDrawn> {
    let bad = |why: &str| NotDrawn::Undecodable(why.to_owned());
    let (width, height) = match image {
        mf::Image::Rgba { width, height, .. } => (*width, *height),
        mf::Image::Encoded(data) => match sniff(data) {
            Format::Png | Format::Jpeg | Format::Bmp => header_size(data).ok_or_else(|| bad("an image whose header cannot be read"))?,
            Format::Gif => return Err(bad("a GIF, which is not decoded yet")),
            Format::Tiff => return Err(bad("a TIFF, which is not decoded yet")),
            _ => return Err(bad("bytes of no picture format")),
        },
    };
    if width == 0 || height == 0 {
        return Err(bad("an image of no size"));
    }
    let pixels = u64::from(width).saturating_mul(u64::from(height));
    if pixels > MAX_PICTURE_PIXELS {
        return Err(NotDrawn::Cap(format!("an image of {width} by {height} pixels, past the {MAX_PICTURE_PIXELS} a picture decodes")));
    }
    Ok((width, height))
}

fn decode_bitmap(image: &mf::Image, (width, height): (u32, u32)) -> Result<Bitmap, NotDrawn> {
    let bad = |why: String| NotDrawn::Undecodable(why);
    check_size(width, height).map_err(bad)?;
    let size = (f64::from(width), f64::from(height));
    let decoded = match image {
        mf::Image::Rgba { data, .. } => pixmap_of(width, height, data),
        mf::Image::Encoded(data) => {
            let raw = match sniff(data) {
                Format::Png => decode_png(data, Some((width, height))),
                Format::Jpeg => decode_jpeg(data, Some((width, height))),
                Format::Bmp => decode_bmp(data, Some((width, height))),
                _ => Err("bytes of no picture format".to_owned()),
            }
            .map_err(bad)?;
            // The header and the decoder agree on the size, or the source rectangles would count in the wrong pixels.
            let size = (f64::from(raw.width), f64::from(raw.height));
            return match to_pixmap(raw) {
                Decoded::Raster(pixmap) => Ok(Bitmap { pixmap, size }),
                Decoded::Undecodable(why) => Err(NotDrawn::Undecodable(why)),
                _ => Err(NotDrawn::Undecodable("a bitmap that does not decode".to_owned())),
            };
        }
    };
    match decoded {
        Decoded::Raster(pixmap) => Ok(Bitmap { pixmap, size }),
        Decoded::Undecodable(why) => Err(NotDrawn::Undecodable(why)),
        _ => Err(NotDrawn::Undecodable("a bitmap that does not decode".to_owned())),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/meta_picture/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/meta_picture/tests.rs"]
mod tests;
