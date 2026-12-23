//! The style sheets, and the links between them.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Style;
use diacraft_sheetxml::model::cost::push_bytes;
use diacraft_sheetxml::price::{POINTER_BYTES, SHEET_BYTES, arc_str, block};

use crate::error::Error;
use crate::ns::{Scope, enter};
use crate::reader::Reader;
use crate::report::{PARTS_REPEATED, STYLE_LINK_INVALID};
use crate::values::whole;

/// The families a style links by.
const FAMILIES: [&str; 3] = ["LineStyle", "FillStyle", "TextStyle"];

impl Reader<'_> {
    /// Reads `StyleSheets` after the drawing's own style 0. The file's style 0 is ignored, as the format's own application ignores it.
    pub(crate) fn styles(&mut self, el: &El, sc: &Scope, into: &mut Vec<Arc<Style>>) -> Result<(), Error> {
        // The numbers first: a style may link to a later one. Each is entered again when it is read: one that waits is not open.
        let mut found: Vec<(u32, &El)> = Vec::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, "StyleSheet")? else { continue };
            let Some(id) = child.attr("ID").and_then(whole) else {
                self.notes.bad_value("ID", child.attr("ID").unwrap_or_default());
                continue;
            };
            if id == 0 {
                continue;
            }
            if !self.styles.insert(id) {
                self.notes.note(PARTS_REPEATED, child.local());
                continue;
            }
            if self.styles.len() > self.limits.styles {
                return Err(Error::TooMuch { what: "styles", most: self.limits.styles as u64 });
            }
            found.push((id, child));
        }
        let mut ids: Vec<u32> = into.iter().map(|style| style.id).collect();
        for (id, child) in found {
            let names = [child.attr("Name"), child.attr("NameU")];
            let strings = names.iter().flatten().fold(0u64, |sum, name| sum.saturating_add(arc_str(name.len())));
            self.sheets.take_bytes(
                block(std::mem::size_of::<Style>())
                    .saturating_add(SHEET_BYTES)
                    .saturating_add(push_bytes(into.len(), POINTER_BYTES))
                    .saturating_add(strings),
            )?;
            let (sheet, _) = self.sheet(child, &enter(sc, child)?.0)?;
            let [name, name_u] = names.map(|name| name.map(Arc::from));
            ids.push(id);
            into.push(Arc::new(Style { id, name, name_u, sheet: Arc::new(sheet), ..Style::default() }));
        }
        self.open_circles(&ids, into);
        Ok(())
    }

    /// Resets the link that closes each circle of links, going through the styles in the order of the file.
    fn open_circles(&mut self, ids: &[u32], styles: &mut [Arc<Style>]) {
        let places: std::collections::HashMap<u32, usize> = ids.iter().enumerate().map(|(at, id)| (*id, at)).collect();
        for (family, name) in FAMILIES.iter().enumerate() {
            let mut up: Vec<usize> = (0..styles.len()).collect();
            for (at, style) in styles.iter_mut().enumerate().skip(1) {
                let links = &style.sheet.links;
                let Some(to) = [links.line, links.fill, links.text].get(family).copied().flatten() else { continue };
                let Some(target) = places.get(&to).copied() else { continue };
                if link(&mut up, at, target) {
                    continue;
                }
                self.notes.note(STYLE_LINK_INVALID, &format!("{name}={to}"));
                let links = &mut Arc::make_mut(&mut Arc::make_mut(style).sheet).links;
                match family {
                    0 => links.line = Some(0),
                    1 => links.fill = Some(0),
                    _ => links.text = Some(0),
                }
            }
        }
    }
}

/// The end of the chain of links that starts at `from`, where `up` gives the next place of each. Every place passed on the way is moved nearer the end,
/// so that many chains cost little more than one step a link.
pub(crate) fn end_of(up: &mut [usize], from: usize) -> usize {
    let mut at = from;
    // A chain has no circle, so it is shorter than the list: the count only bounds a list that breaks that.
    for _ in 0..up.len() {
        let Some(next) = up.get(at).copied().filter(|next| *next != at) else { break };
        let after = up.get(next).copied().unwrap_or(next);
        if let Some(place) = up.get_mut(at) {
            *place = after;
        }
        at = next;
    }
    at
}

/// Links the place `from`, which links nowhere yet, to `to`, unless that would close a circle: whether it did.
pub(crate) fn link(up: &mut [usize], from: usize, to: usize) -> bool {
    let end = end_of(up, to);
    if end == from {
        return false;
    }
    match up.get_mut(from) {
        Some(place) => {
            *place = end;
            true
        }
        None => false,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/styles/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/vdx/src/styles/kani_proofs.rs"]
mod kani_proofs;
