//! The attribute families of a properties element: mapped cells, DiaCraft's marks and the rest.

use super::super::super::typed::Prop;
use super::super::{Collect, Dia, P};
use super::{exact_value, is_px, unread_value};
use crate::read::values::names::{Attr, Attrs, Names};
use crate::read::{Reader, values};
use crate::write::elements;
use diacraft_container::xml::El;

/// The walk of one properties element's attributes.
pub(super) struct Walk<'a, 'l, 't> {
    pub(super) r: &'a mut Reader<'l>,
    pub(super) names: &'a Names<'t>,
    pub(super) el: &'t El,
    pub(super) attrs: &'a Attrs<'t>,
    pub(super) holder: &'t str,
    pub(super) out: Vec<(P, Prop)>,
    pub(super) collect: Option<&'a mut Collect<'t>>,
    pub(super) dia: Option<&'a mut Dia>,
}

/// Declares the properties element's name and the names of the attributes kept from it, for a style sheet's style.
pub(super) fn collect_into<'t>(names: &Names<'t>, el: &'t El, collect: Option<&mut Collect<'t>>) {
    if let Some(c) = collect {
        let prefix = el.name.split_once(':').map_or("", |(prefix, _)| prefix);
        c.declare(names, &el.name, prefix);
    }
}

/// A font size DiaCraft wrote as the size of a text that states none: held as written and no cell made of it.
pub(super) fn default_size_skip<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>) {
    if let Some(c) = walk.collect.as_deref_mut() {
        c.unmapped(walk.names, walk.el.name.as_str(), a.name, a.value);
    }
}

/// A mapped property: one cell, or the repeat held with the attributes no cell reads.
pub(super) fn mapped<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>, p: P) {
    if !walk.out.iter().any(|(q, _)| *q == p) {
        // The value the file's writer carried for a value ODF 1.4 lists no such value for, while the attribute is the one it wrote for it.
        let value = exact_value(walk.attrs, walk.holder, &a);
        let prop = Prop::read(walk.r, p, value);
        if let Some(c) = walk.collect.as_deref_mut() {
            if is_px(&prop.typed) {
                c.px.push(a.name);
            }
            // A value no cell can show is held as written, with the attributes no cell reads.
            if unread_value(p, &prop) {
                c.unmapped(walk.names, walk.el.name.as_str(), a.name, value);
            }
        }
        walk.out.push((p, prop));
    } else if let Some(c) = walk.collect.as_deref_mut() {
        // A second attribute of a mapped name: the first is the one read, so the repeat is held with the attributes no cell reads.
        c.unmapped(walk.names, walk.el.name.as_str(), a.name, a.value);
    }
}

/// The form of an earlier version of ODF that this file's writer carried in an attribute of its own (`text:enable-numbering`, which ODF 1.2 and 1.4
/// have no place for): read back as the attribute it names, so that the style is the one that was read from the file written first.
pub(super) fn earlier_form<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>, original: &'t str) {
    walk.r.keep("property");
    if let Some(c) = walk.collect.as_deref_mut() {
        c.unmapped(walk.names, walk.el.name.as_str(), original, a.value);
    }
}

/// The mark of the size above: held with the attributes no cell reads, so that a style written again says it as the file had it.
pub(super) fn default_size_mark<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>) {
    if let Some(c) = walk.collect.as_deref_mut() {
        c.unmapped(walk.names, walk.el.name.as_str(), a.name, a.value);
    }
}

/// An attribute of DiaCraft's own: the version, id, links, glue, frame, face or carried attributes.
pub(super) fn dia_attribute<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>) {
    match (a.local, walk.dia.as_deref_mut()) {
        ("version", Some(d)) => d.version = Some(a.value.to_owned()),
        ("id", Some(d)) => d.id = values::units::integer(a.value).and_then(|n| u32::try_from(n).ok()),
        ("links", Some(d)) => {
            let parts: Vec<&str> = a.value.split_ascii_whitespace().collect();
            if let [l, f, t] = parts.as_slice() {
                d.links = Some([(*l).to_owned(), (*f).to_owned(), (*t).to_owned()]);
            }
        }
        ("glue", Some(d)) if a.value == "own" => d.glue_own = true,
        (local @ (elements::groups::ATTR_MEMBERS_BOX | elements::groups::ATTR_FRAME | crate::write::elements::groups::ATTR_TURN), Some(d))
            if a.value.len() <= super::MOST_FRAME_TEXT =>
        {
            let at = match local {
                crate::write::elements::groups::ATTR_MEMBERS_BOX => 0,
                crate::write::elements::groups::ATTR_FRAME => 1,
                _ => 2,
            };
            if let Some(slot) = d.group_frame.get_mut(at) {
                *slot = Some(a.value.to_owned());
            }
        }
        (crate::write::elements::groups::FACE_ATTR, Some(d)) if crate::write::elements::groups::FaceMark::of(a.value).is_some() => {
            d.face = crate::write::elements::groups::FaceMark::of(a.value);
        }
        (local, Some(d)) if crate::ext::names::owned(local) => {
            if d.tier2.len() < crate::ext::payload::MOST_ATTRIBUTES {
                d.tier2.push((local.to_owned(), a.value.to_owned()));
            } else {
                walk.r.keep("diacraft_attribute");
            }
        }
        _ => walk.r.keep("diacraft_attribute"),
    }
}

/// An attribute no family reads: kept and held with the style sheet's other unmapped attributes.
pub(super) fn other_attribute<'t>(walk: &mut Walk<'_, '_, 't>, a: Attr<'t>) {
    walk.r.keep("property");
    if let Some(c) = walk.collect.as_deref_mut() {
        c.unmapped(walk.names, walk.el.name.as_str(), a.name, a.value);
    }
}
