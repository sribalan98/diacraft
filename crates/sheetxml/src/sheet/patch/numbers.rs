//! The numbers a patched list has to state. The reader numbers an item that states no `IX` by the count of the items before it, so an item the patch left
//! without one, after it took an item out or put one in before it, states its number when the count no longer gives it. A list nobody patched keeps its bytes.

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Row, Section, keying};

use super::{has_name, is_ours};
use crate::sheet::ns::{Scope, Vocabulary};
use crate::sheet::passthrough::read_u32;
use crate::sheet::read::row::counts_its_ix;

/// States the `IX` of each `Geometry` section under `el` that the reader would number otherwise. `now` is the sections of the model, in the order of their elements.
pub(super) fn state_section_numbers<V: Vocabulary>(el: &mut El, sc: &Scope<V>, now: &[&Section]) {
    let mut sections = now.iter();
    let mut geometry = 0u32;
    for node in &mut el.children {
        let Node::El(child) = node else { continue };
        if !(is_ours(child, &sc.enter(child), "Section") && has_name(child)) {
            continue;
        }
        let Some(section) = sections.next() else { break };
        if section.name.as_str() != "Geometry" {
            continue;
        }
        // A number the reader cannot read is no number to it.
        if child.attr("IX").and_then(|text| read_u32(text).0).is_none()
            && let Some(ix) = section.ix
            && ix != geometry
        {
            child.set_attr("IX", &ix.to_string());
        }
        geometry = geometry.saturating_add(1);
    }
}

/// States the `IX` of each row under `el`, the element of the section `section`, that the reader would number otherwise. `now` is the rows of the model, in the order of their elements.
pub(super) fn state_row_numbers<V: Vocabulary>(el: &mut El, sc: &Scope<V>, section: &str, now: &[&Row]) {
    let keying = keying(section);
    let mut rows = now.iter();
    let mut before = 0u32;
    for node in &mut el.children {
        let Node::El(child) = node else { continue };
        if !is_ours(child, &sc.enter(child), "Row") {
            continue;
        }
        let Some(row) = rows.next() else { break };
        // Any `IX`, readable or not, keeps the reader from counting for a row.
        if counts_its_ix(keying, row.name.is_some())
            && child.attr("IX").is_none()
            && let Some(ix) = row.ix
            && ix != before
        {
            child.set_attr("IX", &ix.to_string());
        }
        before = before.saturating_add(1);
    }
}
