//! The part a shape's relationship ids belong to, held on the shape when it is not the part of the shape's own page.
//!
//! A relationship id (a `ForeignData`'s `rel_id`, an `r:id` in kept markup) names a row of one part of a package. A copy of a page has no part until a save gives it one, so the ids of its shapes
//! name rows of the part of the page they were copied from, and nothing else in the drawing says which part that is: two pages may hold an equal shape and mean two objects. The copy says it
//! ([`Page::leave_package`](crate::Page::leave_package)), and a save into a VSDX file finds the row by it. **The word is an entry of the shape's slot**, among what the VSDX side holds of the
//! shape beyond the model's fields, so a shape without one pays nothing for it. It says where to look and nothing a person sees, and no foreign writer writes it.

use std::sync::Arc;

use super::{MAX_SHAPE_DEPTH, Shape, ShapeList};
use crate::held::odf::OdfShape;
use crate::parts::package::{Ext, Kept};
use crate::sheet::raw::{Passthrough, RawAttrs, RawElement, RawNode};

/// The key of [`Shape::rel_source`] among the VSDX elements of a shape's slot: a mark of the model's own, spelled as no element can be, so that no file's markup is taken for it. A pass over
/// the elements that tells one shape from another, or that counts what a file holds, leaves it out.
pub const REL_SOURCE: &str = "#rel-source";

/// The attribute of the entry that names the part.
const PART: &str = "part";

/// The most bytes of the name of a part: what the container takes.
const MAX_PART_NAME_BYTES: usize = 1024;

impl Shape {
    /// The part whose relationships the ids of this shape belong to, when it is not the part of the shape's page. A name that no part can have is none.
    pub fn rel_source(&self) -> Option<&str> {
        let (_, held) = self.ext.get()?.vsdx.0.iter().find(|(key, _)| **key == *REL_SOURCE)?;
        held.raw.get(PART).filter(|name| is_part_name(name))
    }

    /// Says that the ids of this shape belong to the part `name`; `None`, or a name no part can have, takes the word away, and the ids belong to the part of the shape's page.
    pub fn set_rel_source(&mut self, name: Option<&str>) {
        self.ext.set_rel_source(name);
    }

    /// Takes the word away when nothing of the shape relies on a relationship any more ([`Shape::relies_on_relationship`]): its object was taken out of it, or another picture was put in its place.
    pub fn tidy_rel_source(&mut self) {
        if self.rel_source().is_some() && !self.relies_on_relationship() {
            self.set_rel_source(None);
        }
    }

    /// Whether the shape itself, and not a member of it, holds something that only a relationship id leads to: an embedded object, a picture that was not read, or kept markup with an id. A picture
    /// that was read is held whole, and its id leads to nothing more.
    pub fn relies_on_relationship(&self) -> bool {
        let foreign = self.foreign.as_ref().is_some_and(|foreign| foreign.rel_id.is_some() && !(foreign.is_picture() && foreign.picture.is_some()));
        foreign || self.passthrough.iter().any(|placed| if let RawNode::Element(element) = &placed.node { holds_id(element) } else { false })
    }
}

impl Ext<OdfShape> {
    /// [`Shape::set_rel_source`], for the slot of a shape that is being made.
    pub fn set_rel_source(&mut self, name: Option<&str>) {
        if self.get().is_some_and(|data| data.vsdx.0.iter().any(|(key, _)| **key == *REL_SOURCE)) {
            self.make_mut().vsdx.0.retain(|(key, _)| **key != *REL_SOURCE);
            self.tidy();
        }
        if let Some(name) = name.filter(|name| is_part_name(name)) {
            self.make_mut().vsdx.0.push(entry(name));
        }
    }
}

/// Whether a text can be the name of a part, by the rules a package is read by: a slash and then segments, none empty and none that ends in a dot, no backslash and no
/// control character, and no more bytes than a name has.
fn is_part_name(name: &str) -> bool {
    name.len() <= MAX_PART_NAME_BYTES
        && name.strip_prefix('/').is_some_and(|rest| rest.split('/').all(|segment| !segment.is_empty() && !segment.ends_with('.')))
        && !name.chars().any(|c| c == '\\' || c.is_control())
}

/// `list`, the shapes of a page whose part is `part`, with that part named as the source of each shape, at any depth, that relies on a relationship; `None` when no shape changes. The ids on such a
/// page belong to its part, so another name that a shape there still has (a program that does not know the word may leave one) is replaced.
pub(crate) fn with_rel_source(list: &ShapeList, part: &str) -> Option<ShapeList> {
    if is_part_name(part) { named(list, part, &entry(part), 0) } else { None }
}

/// [`with_rel_source`], with `word` the one entry that every shape shares, at `depth`.
fn named(list: &ShapeList, part: &str, word: &(Arc<str>, Kept), depth: usize) -> Option<ShapeList> {
    if depth >= MAX_SHAPE_DEPTH {
        return None;
    }
    let mut changed: Vec<(usize, Arc<Shape>)> = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        let own = shape.relies_on_relationship() && shape.rel_source() != Some(part);
        let members = named(&shape.children, part, word, depth.saturating_add(1));
        if !own && members.is_none() {
            continue;
        }
        let mut copy = Shape::clone(shape);
        if own {
            copy.set_rel_source(None);
            copy.ext.make_mut().vsdx.0.push(word.clone());
        }
        if let Some(members) = members {
            copy.children = members;
        }
        changed.push((at, Arc::new(copy)));
    }
    if changed.is_empty() {
        return None;
    }
    let mut out = list.clone();
    for (at, shape) in changed {
        if let Some(place) = out.get_mut(at) {
            *place = shape;
        }
    }
    Some(out)
}

fn entry(part: &str) -> (Arc<str>, Kept) {
    (Arc::from(REL_SOURCE), Kept { raw: RawAttrs::from_pairs([(PART, part)]), kept: Passthrough::new() })
}

/// Whether an element, or one in it, has an attribute that may be a relationship id: a prefix that is not `xmlns`, and the local name `id`. What the prefix is bound to is for the writer to tell.
fn holds_id(element: &RawElement) -> bool {
    let mut waiting = vec![element];
    while let Some(element) = waiting.pop() {
        if element.attrs.iter().any(|(name, _)| matches!(name.split_once(':'), Some((prefix, "id")) if prefix != "xmlns")) {
            return true;
        }
        waiting.extend(element.children.iter().filter_map(|child| if let RawNode::Element(child) = child { Some(child) } else { None }));
    }
    false
}
