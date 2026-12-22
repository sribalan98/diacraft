//! The properties of a style the model holds whole, written in the form ODF 1.4 takes.
//!
//! The styles the `.odg` reader keeps whole ([`super::document`]) go into a part labelled 1.4, whose schema refuses what a file of 1.0 or 1.1 may
//! hold on a style's properties (`text:enable-numbering` on paragraph properties, `fo:font-weight="250"`). [`in_1_4_form`] gives their
//! `style:paragraph-properties` and `style:text-properties` the treatment a style a paragraph or a run names gets (`text_model.rs`), and the reader
//! puts each value back where it stood (`read/kept/odfdoc.rs`).
//!
//! One step is charged for each child of the style and each attribute of a properties element, before the walk; only the values that change are
//! copied.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};

use crate::ext::names::PREFIX;
use crate::ext::odf14;
use crate::write::markup::kept::{Bindings, declare_into, declared_by};
use crate::write::{WriteError, WriteWork};

/// What an attribute of a properties element becomes.
enum Change {
    /// The attribute stays, with this value (the value it had rides in the carrier `.0`).
    Value(&'static str, &'static str),
    /// The attribute becomes the carrier `.0`, in its place.
    Move(&'static str),
    /// No version of the schema has a place for it, and no carrier is made for it.
    Drop,
}

/// The prefixes in force on a properties element: its own declarations, the style's, and the container's.
struct Scope<'a> {
    own: Bindings,
    style: &'a Bindings,
    outer: &'a Bindings,
}

impl Scope<'_> {
    /// The namespace `prefix` stands for there (`None` for one nothing binds and for a binding to the empty name).
    fn uri(&self, prefix: &str) -> Option<&str> {
        self.own.get(prefix).or_else(|| self.style.get(prefix)).or_else(|| self.outer.get(prefix)).map(String::as_str).filter(|uri| !uri.is_empty())
    }
}

/// The local name of a name as written.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// What the attribute `name`, `value`, of the properties element `holder` (its local name) becomes in `scope`; `None` for one that is as it is.
fn change_of(name: &str, value: &str, holder: &str, scope: &Scope<'_>) -> Option<Change> {
    if declared_by(name).is_some() {
        return None;
    }
    let (prefix, local) = name.split_once(':')?;
    let uri = scope.uri(prefix)?;
    match odf14::space_of(uri) {
        // `fo` and `style` are written as they always were, but for the values 1.4 lists (a text's own).
        Some(space) => {
            let (kind, carrier) = odf14::listed(space, local).filter(|_| holder == "text-properties")?;
            odf14::form_14(kind, value).map(|form| Change::Value(carrier, form))
        }
        None if odf14::refused_on_properties(holder, uri, local) => {
            Some(odf14::carrier_on_properties(holder, uri, local).map_or(Change::Drop, Change::Move))
        }
        None => None,
    }
}

/// The properties elements of the style `style` (written whole, in a container where `outer` bindings are in force) in the form ODF 1.4 takes. The
/// number of attributes left out, or whose value could not be carried, because no version of the schema has a place for them and no carrier is made
/// for them or the carrier's prefix means another namespace there; the save is marked as one that writes a form of an earlier version in 1.4's when a
/// value was changed or moved (`WriteWork::forms_1_4`).
///
/// An attribute of the standard's own namespaces other than `fo` and `style` that the schemas of 1.2 and 1.4 have no place for
/// ([`crate::ext::odf14::refused_on_properties`]) moves into the attribute of DiaCraft's own that carries it, where it has one
/// (`text:enable-numbering`), in the place it stood, and is left out and counted where it has none. A weight, a slant or a variant 1.4 lists no value
/// for ([`crate::ext::odf14::form_14`]) is written as the value it lists nearest, and the value it had rides in an attribute of DiaCraft's own at the
/// end of the same element (`diacraft:older-font-weight`, [`crate::ext::odf14::listed`]). The attribute of DiaCraft's own is declared on the
/// properties element when nothing in force binds its prefix to DiaCraft's namespace.
pub(super) fn in_1_4_form(style: &mut El, outer: &Bindings, work: &mut WriteWork) -> Result<usize, WriteError> {
    work.charge_steps(style.children.len())?;
    let mut style_own = Bindings::new();
    declare_into(&mut style_own, style.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut left = 0usize;
    for child in style.children.iter_mut() {
        let Node::El(props) = child else { continue };
        let holder = local(&props.name).to_owned();
        if !matches!(holder.as_str(), "paragraph-properties" | "text-properties") {
            continue;
        }
        work.charge_steps(props.attrs.len())?;
        left = left.saturating_add(properties_in_1_4_form(props, &holder, &style_own, outer, work));
    }
    Ok(left)
}

/// Whether `name` is an attribute of DiaCraft's own under the prefix [`PREFIX`].
fn is_diacraft(name: &str) -> bool {
    name.split_once(':').is_some_and(|(prefix, _)| prefix == PREFIX)
}

/// One properties element `holder` in the form ODF 1.4 takes: see [`in_1_4_form`]. The attributes left out.
fn properties_in_1_4_form(props: &mut El, holder: &str, style_own: &Bindings, outer: &Bindings, work: &mut WriteWork) -> usize {
    let mut own = Bindings::new();
    declare_into(&mut own, props.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let scope = Scope { own, style: style_own, outer };
    if !props.attrs.iter().any(|(k, v)| change_of(k, v, holder, &scope).is_some()) {
        return 0;
    }
    // The carriers are written with the prefix of DiaCraft's namespace: bound so where the element is, or declared on it, which is no change to any attribute of the element when none uses
    // the prefix for another namespace.
    let bound_here = scope.uri(PREFIX) == Some(diacraft_doc::DIACRAFT_URN);
    let can_carry = bound_here || scope.uri(PREFIX).is_none() || !props.attrs.iter().any(|(k, _)| is_diacraft(k));
    let carrier_name = |carrier: &str| format!("{PREFIX}:{carrier}");
    // The names the element holds, and then the carriers written: a set, so that each carrier is looked up in one step however many attributes the element holds.
    let mut taken: HashSet<String> = props.attrs.iter().map(|(k, _)| k.clone()).collect();
    let mut out: Vec<(String, String)> = Vec::with_capacity(props.attrs.len().saturating_add(2));
    let mut later: Vec<(&'static str, String)> = Vec::new();
    let (mut left, mut carried) = (0usize, false);
    for (name, value) in std::mem::take(&mut props.attrs) {
        match change_of(&name, &value, holder, &scope) {
            None => out.push((name, value)),
            Some(Change::Value(carrier, form)) => {
                if can_carry {
                    later.push((carrier, value));
                } else {
                    left = left.saturating_add(1);
                }
                out.push((name, form.to_owned()));
            }
            // In the place the attribute stood, so that what a read puts back is where it was; a name the element holds already is left alone, and the attribute with it (counted).
            Some(Change::Move(carrier)) if can_carry && !taken.contains(&carrier_name(carrier)) => {
                carried = true;
                taken.insert(carrier_name(carrier));
                out.push((carrier_name(carrier), value));
            }
            Some(Change::Move(_) | Change::Drop) => left = left.saturating_add(1),
        }
    }
    // The carriers of the values at the end, once each, where the name is free.
    for (carrier, value) in later {
        if taken.insert(carrier_name(carrier)) {
            carried = true;
            out.push((carrier_name(carrier), value));
        } else {
            left = left.saturating_add(1);
        }
    }
    if carried && !bound_here {
        let declaration = format!("xmlns:{PREFIX}");
        out.retain(|(n, _)| *n != declaration);
        out.insert(0, (declaration, diacraft_doc::DIACRAFT_URN.to_owned()));
    }
    props.attrs = out;
    if carried {
        work.forms_1_4 = true;
    }
    left
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/forms/tests.rs"]
mod tests;
