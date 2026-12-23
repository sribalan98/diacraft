//! The decoded pictures kept from frame to frame.
//!
//! **The cache is never emptied for being full.** A walk goes in the order of the page, so a cache that started again when it was full
//! would hold the end of the page when the next frame asked for its beginning. When there is no room, what the frame being drawn has not
//! used is let go, the longest unused first, and when every picture left is one this frame uses the new one is drawn and not kept.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Media;
use vello_cpu::Pixmap;

use super::adjust::{OPAQUE, faded_pixmap};
use super::metafile::DecodeRoom;
use super::{Decoded, decode};

/// The most pictures kept.
const MAX_KEPT_PICTURES: usize = 64;
/// The most bytes kept: pixels decoded, and the parts' own bytes that the entries keep alive.
const MAX_KEPT_BYTES: u64 = 512 * 1024 * 1024;

/// Decoded pictures kept between frames, by the part's identity and the opacity of 255 they were faded to.
pub(crate) struct Pictures {
    pub(super) map: HashMap<(usize, u8), Entry>,
    /// Bytes held: for each entry, its part's bytes (which the entry keeps alive) and, for a raster, its decoded pixels.
    pub(super) held: u64,
    max_pictures: usize,
    max_bytes: u64,
    /// The uses of the cache so far, and where the count stood when the frame being drawn began: an entry used since then is one this
    /// frame uses.
    uses: u64,
    frame_began: u64,
    /// Images decoded to pixels since the cache was made, however many frames it took and whatever was let go since: the pictures that
    /// are rasters and the bitmaps of metafile pictures. A count of work done, for a test or a status line to compare from frame to frame.
    pub(crate) decoded: u64,
}

pub(super) struct Entry {
    /// Kept so that its address, which is in the entry's key, cannot be taken by another part while the entry exists.
    media: Arc<Media>,
    decoded: Decoded,
    /// The count of uses when this entry was last asked for.
    used: u64,
}

impl Pictures {
    pub(super) fn with_limits(max_pictures: usize, max_bytes: u64) -> Pictures {
        Pictures { map: HashMap::new(), held: 0, max_pictures, max_bytes, uses: 0, frame_began: 0, decoded: 0 }
    }

    /// Another frame begins: what was used before now is no longer in use.
    pub(crate) fn begin_frame(&mut self) {
        self.frame_began = self.uses;
    }

    /// Whether the picture of `media` is kept at `opacity`: finding it costs no work.
    pub(crate) fn holds(&self, media: &Arc<Media>, opacity: u8) -> bool {
        self.map.contains_key(&(Arc::as_ptr(media) as usize, opacity))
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

    /// Lets go of what this frame has not used, the longest unused first, until an entry of `bytes` fits. `false` when it cannot: what
    /// this frame uses leaves no room, and then nothing is let go.
    fn make_room(&mut self, bytes: u64) -> bool {
        let began = self.frame_began;
        let (mut in_use, mut in_use_bytes) = (0usize, 0u64);
        for entry in self.map.values().filter(|e| e.used > began) {
            in_use += 1;
            in_use_bytes = in_use_bytes.saturating_add(Self::weight(&entry.media, &entry.decoded));
        }
        if in_use >= self.max_pictures || in_use_bytes.saturating_add(bytes) > self.max_bytes {
            return false;
        }
        while self.map.len() >= self.max_pictures || self.held.saturating_add(bytes) > self.max_bytes {
            let oldest = self.map.iter().filter(|(_, e)| e.used <= began).min_by_key(|(_, e)| e.used).map(|(key, _)| *key);
            let Some(gone) = oldest.and_then(|key| self.map.remove(&key)) else { return false };
            self.held = self.held.saturating_sub(Self::weight(&gone.media, &gone.decoded));
        }
        true
    }

    /// The decoded picture of a part, kept. `room` is what the frame has for decoding a metafile's bitmaps (the time left, and one forced
    /// decode for the whole frame): they are decoded while it lasts, the first not yet decoded first. A picture the room did not suffice
    /// for is kept all the same, with the bitmaps decoded so far, and each frame that asks for it again goes on from where the last stopped
    /// (and after a few frames what is left is marked as not drawn).
    ///
    /// **What the cache holds cannot grow by decoding.** A picture is weighed by the most it can come to (its parse, its pixmaps, and for
    /// each image still waiting its bytes and four bytes a pixel of the size its header gives: `MetaPicture::cost`), and a decode replaces
    /// the last by something no bigger. So the check at insertion covers all the work that follows, and the work on a kept entry only lowers
    /// the weight.
    pub(super) fn get(&mut self, media: &Arc<Media>, room: &mut DecodeRoom) -> Decoded {
        let key = (Arc::as_ptr(media) as usize, OPAQUE);
        self.uses = self.uses.saturating_add(1);
        if let Some(entry) = self.map.get_mut(&key) {
            entry.used = self.uses;
            if let Decoded::Meta(meta) = &mut entry.decoded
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
            return entry.decoded.clone();
        }
        let mut decoded = decode(&media.bytes, room);
        self.decoded = self.decoded.saturating_add(match &decoded {
            Decoded::Raster(_) => 1,
            Decoded::Meta(meta) => meta.decodes(),
            Decoded::Metafile | Decoded::Undecodable(_) => 0,
        });
        let bytes = Self::weight(media, &decoded);
        // An entry that alone is more than all the cache may hold, or for which what this frame uses leaves no room, is not kept: it is
        // decoded again when it is next asked for.
        if bytes > self.max_bytes || !self.make_room(bytes) {
            // Not kept, so no later frame goes on with it: what is waiting is marked as not drawn, and the picture is whole this once.
            if let Decoded::Meta(meta) = &mut decoded
                && let Some(inner) = Arc::get_mut(meta)
            {
                inner.give_up("there is no room to keep the picture between frames");
            }
            return decoded;
        }
        self.keep(key, media, decoded.clone(), bytes);
        decoded
    }

    /// `raster`, the picture of `media` as decoded, at `opacity` of 255: itself when whole, else a copy made once and kept as any picture
    /// is, so that a picture shown at one opacity on many shapes is faded once.
    pub(super) fn faded(&mut self, media: &Arc<Media>, raster: &Arc<Pixmap>, opacity: u8) -> Arc<Pixmap> {
        if opacity == OPAQUE {
            return Arc::clone(raster);
        }
        let key = (Arc::as_ptr(media) as usize, opacity);
        self.uses = self.uses.saturating_add(1);
        if let Some(entry) = self.map.get_mut(&key)
            && let Decoded::Raster(known) = &entry.decoded
        {
            entry.used = self.uses;
            return Arc::clone(known);
        }
        let made = Arc::new(faded_pixmap(raster, opacity));
        let decoded = Decoded::Raster(Arc::clone(&made));
        let bytes = Self::weight(media, &decoded);
        if bytes <= self.max_bytes && self.make_room(bytes) {
            self.keep(key, media, decoded, bytes);
        }
        made
    }

    /// Puts an entry of `bytes` in the room [`Pictures::make_room`] found for it.
    fn keep(&mut self, key: (usize, u8), media: &Arc<Media>, decoded: Decoded, bytes: u64) {
        self.held = self.held.saturating_add(bytes);
        self.map.insert(key, Entry { media: Arc::clone(media), decoded, used: self.uses });
    }
}

impl Default for Pictures {
    fn default() -> Pictures {
        Pictures::with_limits(MAX_KEPT_PICTURES, MAX_KEPT_BYTES)
    }
}
