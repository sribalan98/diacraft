//! What of a metafile's display list becomes one shape: each item, and a fill with the line drawn round it at once as one.

use diacraft_metafile as mf;

use super::outline::shows;

/// The most path segments that are looked at to tell whether two clips are the same: every segment a picture can hold, once.
#[expect(clippy::cast_possible_truncation, reason = "MAX_POINTS (4,000,000) fits usize on every target")]
const MOST_COMPARED: usize = mf::limits::MAX_POINTS as usize;

/// What one shape is made of.
pub(super) enum What<'p> {
    Outline { path: &'p mf::Path, fill: Option<&'p mf::Fill>, line: Option<&'p mf::Stroke> },
    Bitmap(&'p mf::BitmapItem),
    Text(&'p mf::TextItem),
}

pub(super) struct Piece<'p> {
    /// The clip it is cut by, an index into the picture's.
    pub clip: u32,
    pub what: What<'p>,
}

/// Tells whether two clips are the same: one index, or two that hold the same paths. What it compares is bounded; past the bound two clips differ.
struct SameClip<'p> {
    clips: &'p [mf::Clip],
    left: usize,
}

impl SameClip<'_> {
    fn same(&mut self, a: u32, b: u32) -> bool {
        if a == b {
            return true;
        }
        let of = |n: u32| usize::try_from(n).ok().and_then(|n| self.clips.get(n));
        let (Some(a), Some(b)) = (of(a), of(b)) else { return false };
        let size = a.parts.iter().fold(a.parts.len(), |n, p| n.saturating_add(p.path.segs.len()));
        let Some(left) = self.left.checked_sub(size) else { return false };
        self.left = left;
        a == b
    }
}

fn piece(item: &mf::Item) -> Piece<'_> {
    let what = match &item.drawn {
        mf::Drawn::Path(p) => What::Outline {
            path: &p.path,
            fill: p.fill.as_ref().filter(|f| shows(&f.paint)),
            line: p.stroke.as_ref().filter(|s| s.width.is_finite() && s.width > 0.0 && shows(&s.paint)),
        },
        mf::Drawn::Bitmap(b) => What::Bitmap(b),
        mf::Drawn::Text(t) => What::Text(t),
    };
    Piece { clip: item.clip, what }
}

/// The pieces of `picture`, the back one first.
pub(super) fn pieces(picture: &mf::Picture) -> Vec<Piece<'_>> {
    let mut clips = SameClip { clips: &picture.clips, left: MOST_COMPARED };
    let mut out: Vec<Piece<'_>> = Vec::with_capacity(picture.items.len().min(4_096));
    // Whether the last piece is the item before this one, and is only a fill.
    let mut open = false;
    for item in &picture.items {
        let next = piece(item);
        if let What::Outline { path, fill: None, line: Some(line) } = &next.what
            && open
            && let Some(Piece { clip, what: What::Outline { path: before, line: held @ None, .. } }) = out.last_mut()
            && before.segs == path.segs
            && clips.same(*clip, next.clip)
        {
            *held = Some(line);
            open = false;
            continue;
        }
        open = matches!(&next.what, What::Outline { fill: Some(_), line: None, .. });
        let blank = matches!(&next.what, What::Outline { fill: None, line: None, .. });
        if !blank {
            out.push(next);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/pieces/tests.rs"]
mod tests;
