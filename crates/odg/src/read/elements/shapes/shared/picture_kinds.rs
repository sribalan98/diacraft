//! What a read has learned of the kinds of its pictures: the first bytes of a picture part are looked at once, however many frames name it.

use crate::package::picturetype::{INLINE_PART, KindTold, judge};
use crate::read::{ITEM_BYTES, Reader, cost};

use super::PLACE;

use diacraft_doc::Media;

use std::cell::RefCell;
use std::collections::HashMap;

/// The most bytes of a picture that telling its kind looks at: an SVG's root is looked for in its first 64 KiB.
pub(in crate::read::elements::shapes) const KIND_HEAD: usize = 64 * 1024;

/// The kinds of the pictures a read has met, by the name of each part.
#[derive(Default)]
pub(in crate::read) struct PictureKinds {
    parts: RefCell<HashMap<String, KindTold>>,
}

impl PictureKinds {
    /// The kind of the picture in the part `name` of the package, whose bytes `bytes` are.
    pub(in crate::read::elements::shapes) fn of_part(&self, r: &mut Reader, name: &str, bytes: &[u8]) -> KindTold {
        if let Some(&told) = self.parts.borrow().get(name) {
            return told;
        }
        let told = judged(r, bytes);
        r.holds_for_later(PLACE.saturating_add(cost::text(name.len()).div_ceil(ITEM_BYTES)));
        self.parts.borrow_mut().insert(name.to_owned(), told);
        told
    }

    /// The kind of a picture the read holds: a part's is its part's, and inline data is judged as it stands.
    pub(in crate::read::elements::shapes) fn of_media(&self, r: &mut Reader, media: &Media) -> KindTold {
        if &*media.part == INLINE_PART { judged(r, &media.bytes) } else { self.of_part(r, &media.part, &media.bytes) }
    }
}

/// The kind of the picture `bytes` hold, counted ([`crate::ReadWork::scanned_bytes`]).
pub(in crate::read::elements::shapes) fn judged(r: &mut Reader, bytes: &[u8]) -> KindTold {
    r.report.work.scanned_bytes = r.report.work.scanned_bytes.saturating_add(bytes.len().min(KIND_HEAD) as u64);
    judge(bytes)
}
