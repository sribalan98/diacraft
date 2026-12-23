//! The phases of writing what a kept automatic text or paragraph style holds that no cell reads.

use std::collections::HashSet;

use diacraft_doc::{RawAttrs, RawElement, RawNode};
use diacraft_fonts::script::FontSlot;

use super::kept_style_at::KeptStyleAt;
use super::{Foreign, Remainder};
use crate::read::values::names::Ns;
use crate::write::markup::kept::{Bindings, declare_into, declared_by, is_qname};
use crate::write::markup::scan::Fam;
use crate::write::model::shapes_as_read::style_holder;
use crate::write::styling::stylemap::Op;
use crate::write::{WriteError, WriteWork};

/// The state of the walk over a kept style's properties elements.
pub(super) struct RemainderWalk<'a, 'w, 's> {
    pub(super) family: Fam,
    pub(super) kept: &'a KeptStyleAt<'a>,
    pub(super) written: &'a HashSet<(Ns, &'s str)>,
    pub(super) legacy: bool,
    pub(super) work: &'w mut WriteWork,
}

/// The collections one attribute of a kept style's properties element is written into.
struct AttrTargets<'a> {
    seen: &'a mut HashSet<(Ns, String)>,
    target: &'a mut Vec<(Ns, String, String)>,
    foreign_target: &'a mut Vec<Foreign>,
    foreign_seen: &'a mut HashSet<(String, String)>,
    left: &'a mut usize,
}

impl AttrTargets<'_> {
    fn write_standard(
        &mut self,
        (ns, local, local_name, text, legacy): (Ns, &str, &str, &str, bool),
        written: &HashSet<(Ns, &str)>,
        work: &mut WriteWork,
    ) {
        if !written.contains(&(ns, local)) && self.seen.insert((ns, local.to_owned())) {
            // **A weight, a slant or a variant that ODF 1.4 lists no value for** (a file of ODF 1.0 or 1.1 takes any text there) is written as the value it lists nearest, and the
            // value it had rides in DiaCraft's own attribute on the same element (`ext::odf14::form_14`), as `text:enable-numbering` does below; a read gives it back
            // while the attribute beside it is the one written. A part of ODF 1.0 or 1.1 takes any text and is written as it was.
            let space = if ns == Ns::Fo { crate::ext::odf14::Space::Fo } else { crate::ext::odf14::Space::Style };
            let form = (!legacy && local_name == "text-properties")
                .then(|| crate::ext::odf14::listed(space, local))
                .flatten()
                .and_then(|(kind, carrier)| crate::ext::odf14::form_14(kind, text).map(|form| (form, carrier)));
            match form {
                Some((form, carrier)) if self.foreign_seen.insert((diacraft_doc::DIACRAFT_URN.to_owned(), carrier.to_owned())) => {
                    work.forms_1_4 = true;
                    self.target.push((ns, local.to_owned(), form.to_owned()));
                    self.foreign_target.push(Foreign {
                        prefix: crate::ext::names::PREFIX.to_owned(),
                        uri: diacraft_doc::DIACRAFT_URN.to_owned(),
                        local: carrier.to_owned(),
                        value: text.to_owned(),
                    });
                }
                // A carrier of the name is written already: this value is written as it is nearest, and counted as one that was not carried.
                Some((form, _)) => {
                    self.target.push((ns, local.to_owned(), form.to_owned()));
                    *self.left = self.left.saturating_add(1);
                }
                None => self.target.push((ns, local.to_owned(), text.to_owned())),
            }
        }
    }

    fn write_refused(&mut self, (uri, local_name, local, text): (&str, &str, &str, &str)) {
        match crate::ext::odf14::carrier_on_properties(local_name, uri, local) {
            Some(carrier) => {
                if self.foreign_seen.insert((diacraft_doc::DIACRAFT_URN.to_owned(), carrier.to_owned())) {
                    self.foreign_target.push(Foreign {
                        prefix: crate::ext::names::PREFIX.to_owned(),
                        uri: diacraft_doc::DIACRAFT_URN.to_owned(),
                        local: carrier.to_owned(),
                        value: text.to_owned(),
                    });
                }
            }
            None => *self.left = self.left.saturating_add(1),
        }
    }

    fn write_foreign(&mut self, (uri, prefix, local, text): (&str, &str, &str, &str)) {
        if self.foreign_seen.insert((uri.to_owned(), local.to_owned())) {
            self.foreign_target.push(Foreign { prefix: prefix.to_owned(), uri: uri.to_owned(), local: local.to_owned(), value: text.to_owned() });
        }
    }
}

/// Each child and each attribute is a step, charged before the walk.
pub(super) fn charge_remainder_walk(el: &RawElement, work: &mut WriteWork) -> Result<(), WriteError> {
    let attrs = el.children.iter().fold(0usize, |sum, c| sum.saturating_add(if let RawNode::Element(e) = c { e.attrs.len() } else { 0 }));
    work.charge_steps(el.children.len().saturating_add(attrs).saturating_add(el.attrs.len()))?;
    Ok(())
}

/// The namespace of a prefix where an attribute stands: the properties element's own declarations, then the style's, then the container's and the root's as read (never the prefix's spelling).
pub(super) fn declared_bindings(attrs: &RawAttrs) -> Bindings {
    let mut own = Bindings::new();
    declare_into(&mut own, attrs.iter());
    own
}

/// What the cells and the held values write, by namespace and local name: an attribute of the remainder that names one of them is theirs.
pub(super) fn written_names<'a>(ops: &[Op], extra: &'a [(Ns, String, String)]) -> HashSet<(Ns, &'a str)> {
    ops.iter().map(|o| (o.ns, o.local)).chain(extra.iter().map(|(n, l, _)| (*n, l.as_str()))).collect()
}

/// **A triplet the cells write is theirs whole**: the language says all four of its attributes, so a script or a full tag the file stated beside it, which the cells do not
/// say, is no longer true of the language they write; the other two triplets are the file's.
pub(super) fn whole_triplets(written: &mut HashSet<(Ns, &str)>) {
    for slot in [FontSlot::Latin, FontSlot::Asian, FontSlot::Complex] {
        let triplet = crate::lang::attributes(slot);
        if triplet.iter().any(|attribute| written.contains(attribute)) {
            written.extend(triplet);
        }
    }
}

/// One copy of each attribute on each element: two properties elements of one name, or one attribute under two prefixes, would write it twice. Gives for each child of the style which properties
/// element it is, when it is one.
pub(super) fn remainder_attributes<'a>(
    args: RemainderWalk<'a, '_, '_>,
    out: &mut Remainder,
    left: &mut usize,
) -> Result<Vec<Option<&'a str>>, WriteError> {
    let RemainderWalk { family, kept, written, legacy, work } = args;
    let main = if family == Fam::Text { "text-properties" } else { "paragraph-properties" };
    let mut seen_same: HashSet<(Ns, String)> = HashSet::new();
    let mut seen_other: HashSet<(Ns, String)> = HashSet::new();
    let mut foreign_same: HashSet<(String, String)> = HashSet::new();
    let mut foreign_other: HashSet<(String, String)> = HashSet::new();
    let mut holders: Vec<Option<&'a str>> = vec![None; kept.el.children.len()];
    for (child, holder) in kept.el.children.iter().zip(&mut holders) {
        let RawNode::Element(props) = child else { continue };
        // An element of another program of the same local name is no properties element of the style: it is among the style's other children.
        *holder = style_holder(props, [&kept.own, &*kept.root], work)?;
        let Some(local_name) = *holder else { continue };
        let is_main = local_name == main;
        if !is_main && !(family == Fam::Paragraph && local_name == "text-properties") {
            continue;
        }
        let (target, seen, foreign_target, foreign_seen) = if is_main {
            (&mut out.same, &mut seen_same, &mut out.same_foreign, &mut foreign_same)
        } else {
            (&mut out.other, &mut seen_other, &mut out.other_foreign, &mut foreign_other)
        };
        let own = declared_bindings(&props.attrs);
        for (key, text) in props.attrs.iter() {
            if declared_by(key).is_some() {
                continue;
            }
            if !is_qname(key) || crate::write::splice::has_bad_char(text) {
                *left = left.saturating_add(1);
                continue;
            }
            let (prefix, local) = key.split_once(':').unwrap_or(("", key));
            // An attribute with no prefix is in no namespace, and needs no declaration.
            let uri = if prefix.is_empty() { Some("") } else { kept.uri(Some(&own), prefix) };
            let ns = match uri {
                Some(crate::write::markup::scan::FO_URI | "http://www.w3.org/1999/XSL/Format") => Some(Ns::Fo),
                Some(crate::write::markup::scan::STYLE_URI) => Some(Ns::Style),
                _ => None,
            };
            let mut targets = AttrTargets {
                seen: &mut *seen,
                target: &mut *target,
                foreign_target: &mut *foreign_target,
                foreign_seen: &mut *foreign_seen,
                left: &mut *left,
            };
            match (ns, uri) {
                (Some(ns), _) => targets.write_standard((ns, local, local_name, text, legacy), written, work),
                // **An attribute of the standard's own that the schema of the version written has no place for there** (a file of ODF 1.0 or 1.1 takes any): not written as it stands. One that an earlier
                // version had and no later has rides in DiaCraft's own attribute on the same element (`diacraft:older-...`, as a style sheet's rides in the document file), and
                // is neither counted nor said; any other is left out and counted. (A part of ODF 1.0 or 1.1 takes any attribute there and would be written as it was; the model writer, the only writer
                // of a style's remainder, labels every part 1.4, so the guard is the rule for a part nothing writes today.)
                (None, Some(uri)) if !legacy && crate::ext::odf14::refused_on_properties(local_name, uri, local) => {
                    targets.write_refused((uri, local_name, local, text));
                }
                (None, Some(uri)) => targets.write_foreign((uri, prefix, local, text)),
                // A prefix nothing binds: the attribute has no namespace to be written in.
                (None, None) => *left = left.saturating_add(1),
            }
        }
    }
    Ok(holders)
}
