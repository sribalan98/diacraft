//! A paragraph element of the file: where it and its list item (when it is a list's) are.

use crate::write::paragraphs::text::ItemAt;

/// A paragraph element of the file: where it and its list item (when it is a list's) are.
#[derive(Clone, Copy, Debug)]
pub(super) struct ParaAt {
    pub(super) open: (usize, usize),
    pub(super) empty: bool,
    pub(super) close_start: usize,
    pub(super) end: usize,
    pub(super) scope: u32,
    pub(super) lead: usize,
    pub(super) item: Option<ItemAt>,
    /// The outermost `text:list` the paragraph is in, as the bytes it takes: where a paragraph that is not the list's goes beside it.
    pub(super) list: Option<(usize, usize)>,
    /// Where the first soft page break that stands right before the paragraph, between it and the paragraph before it, begins (R10 item 1: the break is an anchor at
    /// the start of this paragraph, which stays with it while the plan keeps it): a paragraph put in before this one goes before the break.
    pub(super) brk: Option<usize>,
    /// The soft page breaks that stand right before the paragraph, as a range of `NearCache::breaks`: the anchors a block that writes it whole or takes it out carries
    /// over (R10 item 3).
    pub(super) brks: (usize, usize),
}

impl ParaAt {
    /// What a paragraph that is not a list's is put beside: the outermost list this one is in, else this paragraph.
    pub(super) fn top(&self) -> (usize, usize) {
        self.list.unwrap_or((self.lead, self.end))
    }

    /// Where a paragraph goes that is put before this one's unit at the container's level: the unit's start, or the soft page break before it when it has one.
    pub(super) fn before(&self, unit_lead: usize) -> usize {
        self.brk.map_or(unit_lead, |brk| brk.min(unit_lead))
    }

    /// The unit that goes and comes with the paragraph: its list item when it is the item's only child, else the paragraph. `None` for a paragraph in an item that
    /// holds more (or a list header), which a save does not insert beside or take out.
    pub(super) fn unit(&self) -> Option<(usize, usize)> {
        match self.item {
            None => Some((self.lead, self.end)),
            Some(item) if item.alone && !item.header => Some((item.lead, item.end)),
            Some(_) => None,
        }
    }
}
