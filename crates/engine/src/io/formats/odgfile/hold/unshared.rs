//! The walk of [`unshared_bytes`](super::unshared_bytes).

use super::{ARC, CHUNK_BYTES, NODE_BYTES, Sizer};
use diacraft_doc::{Connect, Document, Master, Page, Section, Shape, ShapeList, SharedVec, Sheet, Style, Theme};
use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::sync::Arc;

/// The walk of [`unshared_bytes`](super::unshared_bytes).
pub(super) struct Unshared {
    pub(super) sizer: Sizer,
    pub(super) bytes: u64,
}

impl Unshared {
    pub(super) fn add(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    /// What the document holds besides its pages that `new` does not: its sheet, styles, masters, themes, tables, title, properties and package parts, each
    /// when replaced or taken away.
    pub(super) fn document(&mut self, old: &Document, new: &Document) {
        self.sheet(&old.sheet, &new.sheet);
        // The replaced items are paired with the new ones by `ID` (a theme by its part name), in one map made once for the list.
        let gone = self.replaced(&old.styles, &new.styles);
        if !gone.is_empty() {
            let by_id: HashMap<u32, &Arc<Style>> = new.styles.iter().map(|n| (n.id, n)).collect();
            for style in gone {
                self.style(style, by_id.get(&style.id).copied());
            }
        }
        let gone = self.replaced(&old.masters, &new.masters);
        if !gone.is_empty() {
            let by_id: HashMap<u32, &Arc<Master>> = new.masters.iter().map(|n| (n.id, n)).collect();
            for master in gone {
                self.master(master, by_id.get(&master.id).copied());
            }
        }
        let gone = self.replaced(&old.themes, &new.themes);
        if !gone.is_empty() {
            let by_part: HashMap<&str, &Arc<Theme>> = new.themes.iter().map(|n| (n.part.as_ref(), n)).collect();
            for theme in gone {
                self.theme(theme, by_part.get(theme.part.as_ref()).copied());
            }
        }
        if !Arc::ptr_eq(&old.colors, &new.colors) {
            let rows = old.colors.iter().fold(0_u64, |sum, c| sum.saturating_add(size_of::<diacraft_doc::ColorEntry>() as u64 + c.rgb.len() as u64));
            self.add(ARC.saturating_add(rows));
        }
        if !Arc::ptr_eq(&old.fonts, &new.fonts) {
            let rows = old
                .fonts
                .iter()
                .fold(0_u64, |sum, f| sum.saturating_add(size_of::<diacraft_doc::FaceName>() as u64 + f.name_u.len() as u64 + NODE_BYTES));
            self.add(ARC.saturating_add(rows));
        }
        if !Arc::ptr_eq(&old.title, &new.title) {
            self.add(ARC + old.title.len() as u64);
        }
        if !Arc::ptr_eq(&old.data_sets, &new.data_sets) {
            self.add(old.data_sets.unshared_bytes(&new.data_sets));
        }
        if !Arc::ptr_eq(&old.props, &new.props) {
            self.add(
                ARC + size_of::<diacraft_doc::DocProps>() as u64
                    + (old.props.custom.len() as u64).saturating_mul(size_of::<diacraft_doc::CustomProp>() as u64 + NODE_BYTES),
            );
        }
        let gone = self.replaced(&old.parts, &new.parts);
        if !gone.is_empty() {
            for part in gone {
                let bytes = self.sizer.part(part);
                self.add(bytes);
            }
        }
    }

    /// Takes back from the sum what the next version still holds: the buffers of its parts, then the pictures of the shapes of its pages and masters and of
    /// the members of their groups, until no charged buffer is left.
    pub(super) fn take_back(&mut self, new: &Document) {
        let mut left = self.sizer.charged();
        if left == 0 {
            return;
        }
        for part in new.parts.iter() {
            if self.take_back_buffer(&part.bytes) > 0 {
                left = left.saturating_sub(1);
                if left == 0 {
                    return;
                }
            }
        }
        let mut stack: Vec<&ShapeList> = Vec::new();
        for page in new.pages.iter() {
            stack.push(&page.shapes);
        }
        for master in new.masters.iter() {
            stack.push(&master.shapes);
        }
        while let Some(list) = stack.pop() {
            for chunk in list.chunk_arcs() {
                for shape in chunk.iter() {
                    if let Some(media) = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref())
                        && self.take_back_buffer(&media.bytes) > 0
                    {
                        left = left.saturating_sub(1);
                        if left == 0 {
                            return;
                        }
                    }
                    if !shape.children.is_empty() {
                        stack.push(&shape.children);
                    }
                }
            }
        }
    }

    /// Takes back the charge for a buffer from the sum when one was made, and says what it was.
    fn take_back_buffer(&mut self, data: &Arc<[u8]>) -> u64 {
        let bytes = self.sizer.take_back(data);
        self.bytes = self.bytes.saturating_sub(bytes);
        bytes
    }

    /// The items of `old` that `new` does not hold behind the same pointer, after charging the chunks of `old` that `new` does not share; nothing for two lists
    /// that are one list. The charge for each item is the caller's.
    fn replaced<'a, T>(&mut self, old: &'a SharedVec<Arc<T>>, new: &SharedVec<Arc<T>>) -> Vec<&'a Arc<T>> {
        if old.is_same_list_as(new) {
            return Vec::new();
        }
        let new_chunks = new.chunk_arcs();
        let kept: HashSet<usize> = new.iter().map(|item| Arc::as_ptr(item) as usize).collect();
        let (mut open, mut gone) = (0_u64, Vec::new());
        for (i, chunk) in old.chunk_arcs().iter().enumerate() {
            if new_chunks.get(i).is_some_and(|other| Arc::ptr_eq(chunk, other)) {
                continue;
            }
            open += 1;
            gone.extend(chunk.iter().filter(|item| !kept.contains(&(Arc::as_ptr(item) as usize))));
        }
        self.add(open.saturating_mul(CHUNK_BYTES));
        gone
    }

    /// A sheet `old` that `new` replaced: its own cells (a copy of the map is made at each edit), the vector of pointers to its sections, and the sections the new
    /// sheet does not hold behind the same pointer (the others are shared), less the formulas the new sheet holds still. A sheet behind one pointer in both costs nothing.
    pub(super) fn sheet(&mut self, old: &Arc<Sheet>, new: &Arc<Sheet>) {
        if Arc::ptr_eq(old, new) {
            return;
        }
        self.sizer.share(new);
        let mut bytes = ARC + size_of::<Sheet>() as u64;
        for (name, cell) in old.cells.iter() {
            bytes = bytes.saturating_add(self.sizer.cell(name, cell));
        }
        bytes = bytes.saturating_add((old.sections.len() as u64).saturating_mul(size_of::<Arc<Section>>() as u64));
        let kept: HashSet<usize> = new.sections.iter().map(|section| Arc::as_ptr(section) as usize).collect();
        for section in old.sections.iter().filter(|section| !kept.contains(&(Arc::as_ptr(section) as usize))) {
            bytes = bytes.saturating_add(self.sizer.section(section));
        }
        bytes = bytes.saturating_add((old.raw.iter().count() as u64 + old.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES));
        self.add(bytes);
    }

    /// A sheet nothing of the next version shares: all of it.
    fn whole_sheet(&mut self, sheet: &Arc<Sheet>) {
        let bytes = self.sizer.sheet(sheet);
        self.add(bytes);
    }

    /// A style `old` the next version replaced by `new` (found by `ID`), or took away.
    pub(super) fn style(&mut self, old: &Style, new: Option<&Arc<Style>>) {
        let mut bytes = ARC + size_of::<Style>() as u64;
        for t in [&old.name, &old.name_u] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        self.add(bytes.saturating_add((old.raw.iter().count() as u64 + old.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES)));
        match new {
            Some(new) => self.sheet(&old.sheet, &new.sheet),
            None => self.whole_sheet(&old.sheet),
        }
    }

    /// A master `old` the next version replaced by `new` (found by `ID`), or took away: its sheet, its shapes and its connects.
    pub(super) fn master(&mut self, old: &Master, new: Option<&Arc<Master>>) {
        let mut bytes = ARC + size_of::<Master>() as u64;
        for t in [&old.name, &old.name_u, &old.unique_id, &old.rel_id, &old.icon, &old.part_name] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        self.add(bytes.saturating_add((old.raw.iter().count() as u64 + old.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES)));
        let shared = new.is_some_and(|n| old.connects.shares_with(&n.connects));
        if !old.connects.is_empty() && !shared {
            self.add((old.connects.len() as u64).saturating_mul(size_of::<Connect>() as u64 + NODE_BYTES));
        }
        match new {
            Some(new) => {
                self.sheet(&old.sheet, &new.sheet);
                self.lists(&old.shapes, &new.shapes, 0);
            }
            None => {
                self.whole_sheet(&old.sheet);
                self.whole(&old.shapes);
            }
        }
    }

    /// A theme `old` the next version replaced by `new` (found by part name), or took away: its bytes unless the new one holds the same.
    fn theme(&mut self, old: &Theme, new: Option<&Arc<Theme>>) {
        let mut bytes = ARC + size_of::<Theme>() as u64 + old.part.len() as u64;
        for t in [&old.major_font, &old.minor_font] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        if !new.is_some_and(|n| Arc::ptr_eq(&n.bytes, &old.bytes)) {
            bytes = bytes.saturating_add(ARC + old.bytes.len() as u64);
        }
        self.add(bytes);
    }

    pub(super) fn page(&mut self, old: &Page, new: &Page) {
        self.add(ARC + size_of::<Page>() as u64);
        self.sheet(&old.sheet, &new.sheet);
        if !old.connects.is_empty() && !old.connects.shares_with(&new.connects) {
            self.add((old.connects.len() as u64).saturating_mul(size_of::<Connect>() as u64 + NODE_BYTES));
        }
        self.lists(&old.shapes, &new.shapes, 0);
    }

    /// Everything in `list` and in the groups in it, which nothing else holds.
    fn whole(&mut self, list: &ShapeList) {
        let mut stack: Vec<&ShapeList> = vec![list];
        while let Some(list) = stack.pop() {
            for chunk in list.chunk_arcs() {
                self.add(CHUNK_BYTES);
                for shape in chunk.iter() {
                    let bytes = self.sizer.shape(shape);
                    self.add(bytes);
                    if !shape.children.is_empty() {
                        stack.push(&shape.children);
                    }
                }
            }
        }
    }

    /// A shape `old` that `new` replaced: what `old` holds of its own that `new` does not (the sections and foreign object `new` holds behind the same pointer
    /// are its too), and what is in its members.
    fn pair(&mut self, old: &Shape, new: &Shape, depth: usize) {
        self.sizer.share(&new.sheet);
        let bytes = self.sizer.shape_beside(old, Some(new));
        self.add(bytes);
        if old.children.is_empty() {
            return;
        }
        if new.children.is_empty() || depth >= diacraft_doc::MAX_SHAPE_DEPTH {
            self.whole(&old.children);
        } else {
            self.lists(&old.children, &new.children, depth + 1);
        }
    }

    fn lists(&mut self, old: &ShapeList, new: &ShapeList, depth: usize) {
        if old.is_same_list_as(new) {
            return;
        }
        let new_chunks = new.chunk_arcs();
        // The chunks of `old` that `new` does not hold at the same place are allocations `old` keeps; the shapes in the others are shared.
        let open: Vec<usize> =
            old.chunk_arcs().iter().enumerate().filter(|(i, a)| !new_chunks.get(*i).is_some_and(|b| Arc::ptr_eq(a, b))).map(|(i, _)| i).collect();
        self.add((open.len() as u64).saturating_mul(CHUNK_BYTES));
        // A list that only grew at its end (a drop) holds every shape the old one held, at its place: nothing but the chunk is priced, and no table of `ID`s is made.
        // Not when two shapes of the chunks looked at have one `ID`: they are paired below, and charged whole, as in any list that changed length.
        if crate::draw::page_index::grew_at_end(old, new) && distinct_ids(old, &open) {
            return;
        }
        let by_place = old.len() == new.len()
            && open.iter().all(|i| match (old.chunk_arcs().get(*i), new_chunks.get(*i)) {
                (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(o, n)| Arc::ptr_eq(o, n) || o.id == n.id),
                _ => false,
            });
        if by_place {
            for i in &open {
                let (Some(a), Some(b)) = (old.chunk_arcs().get(*i), new_chunks.get(*i)) else { continue };
                for (o, n) in a.iter().zip(b.iter()) {
                    if !Arc::ptr_eq(o, n) {
                        self.pair(o, n, depth);
                    }
                }
            }
            return;
        }
        let mut index: std::collections::HashMap<u32, usize> = std::collections::HashMap::with_capacity(new.len());
        let mut twice = false;
        for (k, shape) in new.iter().enumerate() {
            twice |= index.insert(shape.id, k).is_some();
        }
        for i in &open {
            let Some(chunk) = old.chunk_arcs().get(*i) else { continue };
            for o in chunk.iter() {
                // An `ID` twice pairs nothing for certain: what is priced is the whole of the old shape.
                match if twice { None } else { index.get(&o.id).and_then(|k| new.get(*k)) } {
                    Some(n) if Arc::ptr_eq(o, n) => {}
                    Some(n) => self.pair(o, n, depth),
                    None => {
                        let bytes = self.sizer.shape(o);
                        self.add(bytes);
                        if !o.children.is_empty() {
                            self.whole(&o.children);
                        }
                    }
                }
            }
        }
    }
}

/// Whether no two shapes of the chunks `at` of `list` have one `ID`.
fn distinct_ids(list: &ShapeList, at: &[usize]) -> bool {
    let mut seen = HashSet::new();
    at.iter().filter_map(|i| list.chunk_arcs().get(*i)).flat_map(|chunk| chunk.iter()).all(|shape| seen.insert(shape.id))
}
