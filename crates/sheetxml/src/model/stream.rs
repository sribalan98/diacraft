//! A page or a master part made as **a stream of the children of its root**, so that what is held is the child in hand, whatever the number of
//! shapes.
//!
//! The head of the root is made first (its attributes, and the fields too long for an attribute), then each child (the page's sheet, a shape, a
//! connect) and the tail (what the page keeps), each handed to a [`PartSink`] and let go. The sink is a tree ([`TreeSink`], what
//! [`Encoder::page_part`] gives) or the bytes of the part ([`ByteSink`]: what a package stores, and what the save's check reads as an open does);
//! one code makes both, so the bytes are what the writer makes of the tree. Kept unknown content goes among the children by the number of known
//! elements it followed, and the root's kept attributes are on its head. An open reads such a part a child at a time
//! ([`super::OPEN_ELEMENT_ITEMS`]), so each child, the head and the tail are held to the items of one tree ([`ChildCap`]), and the one that
//! passes is refused in words while it is made.

mod byte_sink;
mod interleave;
mod part_body;
mod tree_sink;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Connect, Master, Page};

use super::CodecError;
use super::encode::{Encoder, element_floor, is_default_sheet};
use super::vocab::{at, el};

pub(super) use byte_sink::ByteSink;
use interleave::Interleave;
use part_body::PartBody;
pub(super) use tree_sink::TreeSink;

/// Where the children of a part go as they are made.
pub(super) trait PartSink {
    /// The root's start tag: its name and its attributes. Called once, first.
    fn head(&mut self, root: &El) -> Result<(), CodecError>;
    /// A child of the root, whole, in order.
    fn child(&mut self, node: Node) -> Result<(), CodecError>;
}

/// What one child of the root of a part may have, when the part is made as a stream: the items of a tree of the reader's, and the words it is refused in; and what the whole
/// part may have, which is the format's limit of items in one part (the spec's 6.1: a writer does not write a part that passes it, however it is made).
#[derive(Clone, Copy)]
pub(super) struct ChildCap {
    pub(super) items: u64,
    pub(super) what: &'static str,
    pub(super) max: u64,
    /// The items the part may have in all, the head and every child; `u64::MAX` for a walk that refuses nothing (the content stamp).
    pub(super) part: u64,
}

impl Encoder<'_> {
    /// Runs `make` as one child of a part made as a stream: its items are counted from nothing against the cap of one child (`cap`), and added to the part's when it is done.
    /// A part made as a tree (`cap` is `None`) counts every item against its own cap.
    fn one_child<T>(&mut self, cap: Option<ChildCap>, make: impl FnOnce(&mut Self) -> Result<T, CodecError>) -> Result<T, CodecError> {
        let Some(cap) = cap else { return make(self) };
        let (items, limit, error) = (self.items, self.cap, self.cap_error);
        self.items = 0;
        self.cap = cap.items;
        self.cap_error = (cap.what, cap.max);
        let made = make(self);
        let used = self.items;
        self.items = items.saturating_add(used);
        self.cap = limit;
        self.cap_error = error;
        if made.is_ok() && self.items > cap.part {
            return Err(CodecError::Limit { what: "XML items in one part", max: cap.part });
        }
        made
    }

    /// The tail of a part: what its object keeps (the attributes and nodes the model has no field for, and its extension slot), as children in order.
    fn tail_children(&mut self, fill: impl FnOnce(&mut Self, &mut El) -> Result<(), CodecError>) -> Result<Vec<Node>, CodecError> {
        let mut scratch = self.elem("tail");
        fill(self, &mut scratch)?;
        Ok(scratch.children)
    }

    /// A page as a stream of the children of its root: the head, then each child, to `sink` ([`Encoder::part_stream`]). Gives the items of the part.
    pub(super) fn page_stream(&mut self, p: &Page, cap: Option<ChildCap>, sink: &mut dyn PartSink) -> Result<u64, CodecError> {
        let Page { id, name, name_u, background, back_page, rel_id, sheet, shapes, connects, raw, passthrough, ext, part_name } = p;
        self.begin_part();
        self.units = self.units_of(std::iter::once(sheet), &[shapes]);
        let native = ext.get().map(|d| &d.native);
        let mut root = self.root(el::PAGE);
        self.one_child(cap, |enc| {
            Self::put_u32(&mut root, at::ID, *id, 0);
            enc.put_req(&mut root, at::NAME, name)?;
            enc.put_opt(&mut root, at::NAME_U, name_u.as_ref())?;
            Self::put_flag(&mut root, at::BACKGROUND, *background);
            Self::put_opt_u32(&mut root, at::BACK_PAGE, *back_page);
            enc.put_opt(&mut root, at::REL_ID, rel_id.as_ref())?;
            enc.put_opt(&mut root, at::PART_NAME, part_name.as_ref())?;
            enc.native_attrs_end(&mut root, native)?;
            // A part made as a stream counts its root where it is made, before its children; a part made as a tree counts it last, when it is whole.
            if cap.is_some() { enc.count_head(&root) } else { Ok(()) }
        })?;
        let body = PartBody { native, sheet, shapes, connects, raw, passthrough };
        self.part_stream(root, body, cap, sink, |enc, e| enc.ext_slot(e, ext, |enc, o, el| enc.odf_page(o, el)))
    }

    /// A master as a stream of the children of its root ([`Encoder::page_stream`]).
    pub(super) fn master_stream(&mut self, m: &Master, cap: Option<ChildCap>, sink: &mut dyn PartSink) -> Result<u64, CodecError> {
        let Master { id, name, name_u, unique_id, pattern_flags, rel_id, icon, sheet, shapes, connects, raw, passthrough, ext, part_name } = m;
        self.begin_part();
        self.units = self.units_of(std::iter::once(sheet), &[shapes]);
        let native = ext.get().map(|d| &d.native);
        let mut root = self.root(el::MASTER);
        self.one_child(cap, |enc| {
            Self::put_u32(&mut root, at::ID, *id, 0);
            enc.put_opt(&mut root, at::NAME, name.as_ref())?;
            enc.put_opt(&mut root, at::NAME_U, name_u.as_ref())?;
            enc.put_opt(&mut root, at::UNIQUE_ID, unique_id.as_ref())?;
            Self::put_opt_u32(&mut root, at::PATTERN_FLAGS, *pattern_flags);
            enc.put_opt(&mut root, at::REL_ID, rel_id.as_ref())?;
            enc.put_opt(&mut root, at::ICON, icon.as_ref())?;
            enc.put_opt(&mut root, at::PART_NAME, part_name.as_ref())?;
            enc.native_attrs_end(&mut root, native)?;
            // A part made as a stream counts its root where it is made, before its children; a part made as a tree counts it last, when it is whole.
            if cap.is_some() { enc.count_head(&root) } else { Ok(()) }
        })?;
        let body = PartBody { native, sheet, shapes, connects, raw, passthrough };
        self.part_stream(root, body, cap, sink, |enc, e| enc.ext_kept(e, ext))
    }

    /// What a page and a master do alike once the attributes of their root are put. The head (`root`, the long fields taken out of it as children of their own), the sheet, each shape and connect
    /// and the tail (what the object keeps, `ext` last) go to `sink` in that order, which is the order the limits are met in. With `cap` each child is held to the items of one tree
    /// ([`ChildCap`]); without it the whole part is counted against the part's cap, as a tree is, and the root last. Gives the items of the part.
    fn part_stream(
        &mut self,
        mut root: El,
        body: PartBody<'_>,
        cap: Option<ChildCap>,
        sink: &mut dyn PartSink,
        ext: impl FnOnce(&mut Self, &mut El) -> Result<(), CodecError>,
    ) -> Result<u64, CodecError> {
        let PartBody { native, sheet, shapes, connects, raw, passthrough } = body;
        let longs = std::mem::take(&mut root.children);
        sink.head(&root)?;
        let mut among = Interleave::new(native);
        for node in longs {
            among.push(self, sink, cap, node)?;
        }
        if !is_default_sheet(sheet) {
            let e = self.one_child(cap, |enc| enc.child_el(|enc| enc.sheet(sheet)))?;
            among.push(self, sink, cap, Node::El(e))?;
        }
        for shape in shapes {
            let e = self.one_child(cap, |enc| enc.child_el(|enc| enc.shape(shape, 1)))?;
            among.push(self, sink, cap, Node::El(e))?;
        }
        self.connects_stream(connects, cap, &mut among, sink)?;
        let tail = self.one_child(cap, |enc| {
            enc.tail_children(|enc, e| {
                enc.raw_attrs(e, raw)?;
                enc.kept(e, passthrough)?;
                ext(enc, e)
            })
        })?;
        for node in tail {
            among.push(self, sink, cap, node)?;
        }
        among.finish(self, sink, cap)?;
        if cap.is_none() {
            self.count_head(&root)?;
        }
        Ok(self.items)
    }

    fn connects_stream<'c>(
        &mut self,
        connects: impl IntoIterator<Item = &'c Connect>,
        cap: Option<ChildCap>,
        among: &mut Interleave<'_>,
        sink: &mut dyn PartSink,
    ) -> Result<(), CodecError> {
        // A derived record is no part of the file: the formulas it was worked out from are written, and an open
        // works it out again.
        for c in connects.into_iter().filter(|c| !c.derived) {
            let e = self.one_child(cap, |enc| enc.child_el(|enc| enc.connect(c)))?;
            among.push(self, sink, cap, Node::El(e))?;
        }
        Ok(())
    }

    /// The element `make` gives, counted as a child of the root: its own items and its bytes, as [`Encoder::add`] counts what it puts in a parent.
    fn child_el(&mut self, make: impl FnOnce(&mut Self) -> Result<El, CodecError>) -> Result<El, CodecError> {
        let e = make(self)?;
        self.count_child(&e)?;
        Ok(e)
    }

    /// The root of a part, counted: its element, its attributes and the bytes of its start tag, as the part is counted when it is whole.
    fn count_head(&mut self, root: &El) -> Result<(), CodecError> {
        self.count_child(root)
    }

    /// The items and the bytes an element adds to its parent: itself and each attribute.
    pub(super) fn count_child(&mut self, e: &El) -> Result<(), CodecError> {
        self.count(1u64.saturating_add(u64::try_from(e.attrs.len()).unwrap_or(u64::MAX)))?;
        self.count_bytes(element_floor(e))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/stream/tests.rs"]
mod tests;
