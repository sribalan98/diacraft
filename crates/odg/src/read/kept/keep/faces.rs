//! The faces a read has held, and how to find a declaration it has held already.

use crate::read::values::names::{Names, Ns};

use crate::read::elements::shapes::element_cost;
use diacraft_sheetxml::passthrough::raw_element;

use crate::read::{ITEM_BYTES, Reader};

use crate::error::OdgError;

use crate::read::{kept::keep::ARC, styling};

use crate::read::kept::keep::charge;

use diacraft_container::xml::{El, Node};

use diacraft_doc::{ExtData, FaceName, Kept, Passthrough, Placed, RawAttrs, RawNode};

use std::collections::{HashMap, HashSet};

use std::hash::DefaultHasher;

use std::hash::Hash;

use std::hash::Hasher;

use std::mem::size_of;

use std::sync::Arc;

/// Labelled choice: the most font faces a read holds, the cap the model gives its named definitions (`diacraft_doc::MAX_DEFINITIONS`). A real drawing declares
/// about ten; the face past this refuses the drawing, and nothing is left out.
pub(crate) const MAX_FACES: usize = 65_536;

/// Items a font face costs beside its declaration's own markup: the [`FaceName`], the slot behind its pointer, its entry in the table that finds a declaration held before (an entry
/// of 64 bytes at most, with the list it keeps), and what tells the parts apart: its byte of [`Faces::parts`] and its name's entry in [`Faces::names`] (a hash, in a
/// set that keeps room for twice what it holds: 32 bytes at most).
const FACE: usize = (size_of::<FaceName>() + ARC + size_of::<ExtData<Kept>>() + ARC + 64 + 1 + 32).div_ceil(ITEM_BYTES);

/// The faces a read has held, and how to find a declaration it has held already.
#[derive(Default)]
pub(crate) struct Faces {
    list: Vec<FaceName>,
    /// The places in `list` of the faces whose declaration has this hash (a hash of the whole declaration, so a place is a candidate and not yet a match).
    by_hash: HashMap<u64, Vec<usize>>,
    /// The parts each face of `list` was declared in, by place: a bit for each ([`part_bit`]).
    parts: Vec<u8>,
    /// The names (`style:name`) declared so far, by a hash of the name: a second declaration of a name that is not the first's is one the font table cannot hold apart.
    names: HashSet<u64>,
}

impl Faces {
    /// The place of the face held for the declaration `el`, when it is one held already: the candidates are those of its hash, and one is the face when its attributes and children are the
    /// declaration's.
    pub(super) fn find(&self, hash: u64, el: &El) -> (Option<usize>, u64, u64) {
        let (mut elements, mut attrs) = (0u64, 0u64);
        // A declaration with no attribute and no child is a slot of defaults, which is no slot (`Ext::get`).
        let nothing = Kept::default();
        for &at in self.by_hash.get(&hash).map_or(&[][..], Vec::as_slice) {
            let Some(face) = self.list.get(at) else { continue };
            let odf = face.ext.get().map_or(&nothing, |d| &d.odf);
            let nodes: Vec<&RawNode> = odf.kept.iter().map(|p| &p.node).collect();
            let same_attrs = el.attrs.len() == odf.raw.len() && el.attrs.iter().map(|(n, v)| (n.as_str(), v.as_str())).eq(odf.raw.iter());
            attrs = attrs.saturating_add(el.attrs.len() as u64);
            if !same_attrs {
                continue;
            }
            let (same, e, a) = same_nodes(&el.children, &nodes);
            elements = elements.saturating_add(e);
            attrs = attrs.saturating_add(a);
            if same {
                return (Some(at), elements, attrs);
            }
        }
        (None, elements, attrs)
    }

    /// How many faces are held.
    pub(crate) fn len(&self) -> usize {
        self.list.len()
    }

    /// The faces held, to be the document's font table.
    pub(crate) fn into_table(self) -> Vec<FaceName> {
        self.list
    }
}

/// The bit of the part a declaration is in, for [`Faces::parts`].
fn part_bit(file: styling::styles::File) -> u8 {
    match file {
        styling::styles::File::Styles => 1,
        styling::styles::File::Content => 2,
    }
}

/// A hash of a declaration's `style:name`, for [`Faces::names`].
fn name_hash(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

/// A hash of a whole declaration: names, attributes and children, in order, and how many elements and attributes were walked to make it (the work, in the reader's units). The walk
/// keeps a stack of the children still to see and nothing deeper than the tree is, so no input makes it recurse.
fn declaration_hash(root: &El) -> (u64, u64, u64) {
    let mut hasher = DefaultHasher::new();
    let (mut elements, mut attrs) = (1u64, root.attrs.len() as u64);
    let open = |hasher: &mut DefaultHasher, el: &El| {
        1u8.hash(hasher);
        el.name.hash(hasher);
        el.attrs.len().hash(hasher);
        for (k, v) in &el.attrs {
            k.hash(hasher);
            v.hash(hasher);
        }
    };
    open(&mut hasher, root);
    let mut stack = vec![root.children.iter()];
    while let Some(top) = stack.last_mut() {
        match top.next() {
            Some(Node::El(child)) => {
                elements = elements.saturating_add(1);
                attrs = attrs.saturating_add(child.attrs.len() as u64);
                open(&mut hasher, child);
                stack.push(child.children.iter());
            }
            // A text and a CDATA section are one kind of node in the model.
            Some(Node::Text(t) | Node::CData(t)) => {
                2u8.hash(&mut hasher);
                t.hash(&mut hasher);
            }
            Some(Node::Comment(c)) => {
                3u8.hash(&mut hasher);
                c.hash(&mut hasher);
            }
            Some(Node::Pi { target, data }) => {
                4u8.hash(&mut hasher);
                target.hash(&mut hasher);
                data.hash(&mut hasher);
            }
            None => {
                0u8.hash(&mut hasher);
                stack.pop();
            }
        }
    }
    (hasher.finish(), elements, attrs)
}

/// Whether the child nodes `a` are the nodes `b`, every one to the last byte (a text and a CDATA section are alike), and the elements and attributes walked doing it.
fn same_nodes(a: &[Node], b: &[&RawNode]) -> (bool, u64, u64) {
    let (mut elements, mut attrs) = (0u64, 0u64);
    let mut stack: Vec<(Vec<&Node>, Vec<&RawNode>)> = vec![(a.iter().collect(), b.to_vec())];
    while let Some((left, right)) = stack.pop() {
        if left.len() != right.len() {
            return (false, elements, attrs);
        }
        for (x, y) in left.into_iter().zip(right) {
            match (x, y) {
                (Node::El(e), RawNode::Element(k)) => {
                    elements = elements.saturating_add(1);
                    attrs = attrs.saturating_add(e.attrs.len() as u64);
                    let same_attrs = e.attrs.len() == k.attrs.len() && e.attrs.iter().map(|(n, v)| (n.as_str(), v.as_str())).eq(k.attrs.iter());
                    if &*k.name != e.name.as_str() || !same_attrs {
                        return (false, elements, attrs);
                    }
                    stack.push((e.children.iter().collect(), k.children.iter().collect()));
                }
                (Node::Text(t) | Node::CData(t), RawNode::Text(u)) if t.as_str() == &**u => {}
                (Node::Comment(c), RawNode::Comment(d)) if c.as_str() == &**d => {}
                (Node::Pi { target, data }, RawNode::Pi { target: t, data: d }) if target.as_str() == &**t && data.as_str() == &**d => {}
                _ => return (false, elements, attrs),
            }
        }
    }
    (true, elements, attrs)
}

/// The name a face is known by: the family it declares, quotes off (what a font cell holds), else the name of the declaration.
fn face_name<'t>(names: &Names<'t>, el: &'t El) -> String {
    let attrs = names.attrs(el);
    let family = attrs.peek(Ns::Svg, "font-family").map(|f| f.trim().trim_matches(|c| c == '\'' || c == '"')).filter(|f| !f.is_empty());
    family.or_else(|| attrs.peek(Ns::Style, "name")).unwrap_or_default().to_owned()
}

/// Holds the declaration `el` (a `style:font-face` of the part `file`) as a face of the font table, unless an equal one is held. Charged first.
///
/// **What the one table cannot hold apart is counted** for the open's note: a declaration equal to one the same part declared already (the table holds it once, and a
/// copy declares it once), and a declaration of a `style:name` an earlier declaration that is not the same one gave (a copy declares both in each part, so that a part finds the other
/// part's under the name). A declaration the two parts make alike is one face of both, as the programs that write both write it, and is no loss.
pub(crate) fn face<'t>(r: &mut Reader<'_>, names: &Names<'t>, el: &'t El, file: styling::styles::File) -> Result<(), OdgError> {
    let (hash, elements, attrs) = declaration_hash(el);
    r.saw_elements(elements);
    r.saw_attrs(usize::try_from(attrs).unwrap_or(usize::MAX));
    let (found, elements, attrs) = r.faces.find(hash, el);
    r.saw_elements(elements);
    r.saw_attrs(usize::try_from(attrs).unwrap_or(usize::MAX));
    let bit = part_bit(file);
    if let Some(at) = found {
        let repeat = match r.faces.parts.get_mut(at) {
            Some(parts) => {
                let seen = *parts & bit != 0;
                *parts |= bit;
                seen
            }
            None => false,
        };
        if repeat {
            r.not_kept("font_declaration", 1);
        }
        return Ok(());
    }
    if r.faces.len() >= MAX_FACES {
        return Err(OdgError::TooComplex { what: "font faces", max: MAX_FACES as u64 });
    }
    // A name of a face another declaration gave: the table holds both, and cannot say which part gave which.
    let declared = names.attrs(el).peek(Ns::Style, "name").map(name_hash);
    if let Some(key) = declared
        && !r.faces.names.insert(key)
    {
        r.not_kept("font_declaration", 1);
    }
    let name = face_name(names, el);
    charge(r, FACE + element_cost(el), name.len())?;
    let made = raw_element(el);
    let kept = Kept { raw: made.attrs, kept: Passthrough::from_nodes(made.children.into_iter().map(|node| Placed { after: 0, node }).collect()) };
    let mut face = FaceName { name_u: Arc::from(name.as_str()), raw: RawAttrs::new(), ext: Default::default() };
    face.ext.make_mut().odf = kept;
    r.faces.by_hash.entry(hash).or_default().push(r.faces.list.len());
    r.faces.list.push(face);
    r.faces.parts.push(bit);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/kept/keep/faces/tests.rs"]
mod tests;
