//! What a save does on purpose, which the check does not call a difference, each as narrow as the rule that makes it: what the file draws no part of, what a write makes of its own,
//! what it names and what it takes out, and what says nothing.

use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, Owner, Shape, ShapeType, SheetRef};

use super::super::cells;
use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, Place, is_on, page_of_owner};

impl Compare<'_> {
    /// The classes of a shape that a save into the file does not draw: a gradient that nothing turns on, and the look of a guide, which is a line of the editor's and is drawn
    /// in no file (the file gives it no fill and no line). A guide that holds a cell of its look is compared: what the file loses of it is told.
    pub(super) fn drawn_in_no_file(shape: &Shape) -> u32 {
        let mut classes = 0;
        if !is_on(&shape.sheet, "FillGradientEnabled") && !is_on(&shape.sheet, "LineGradientEnabled") {
            classes |= Class::Gradients.bit();
        }
        if shape.kind == ShapeType::Guide && !shape.sheet.cells.iter().any(|(name, _)| cells::class_of(None, name.as_str()) == Class::StyleContent) {
            classes |= Class::StyleContent.bit();
        }
        classes
    }

    /// Whether the cell the file holds and the drawing does not is one that the read or the write of the file makes of its own: the transparency of a fill's background, which the reader
    /// of a splice gives as its foreground's, and no fill and no line on a guide of an `.odg` that holds none of its own, which the writer states.
    pub(super) fn made_by_the_file(&self, place: &Place<'_>, value: &str) -> bool {
        if place.section.is_some() {
            return false;
        }
        match place.name {
            "FillBkgndTrans" => self.splice.is_some(),
            "FillPattern" | "LinePattern" => self.reads_odg() && value == "0" && self.is_guide(&place.sheets.0),
            _ => false,
        }
    }

    fn is_guide(&self, sheet: &SheetRef) -> bool {
        matches!(sheet, SheetRef::Shape(at) if self.resolver_before().shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide))
    }

    /// Whether a name that the drawing's shape holds is not the file's. **A group that the save named** (its data is found by a name that no other group
    /// of the page has) holds that name in the file, which is no difference; any other name is one.
    pub(super) fn name_lost(&self, before: &Shape, after: &Shape, owner: Owner) -> bool {
        let differs = |was: &Option<Arc<str>>, now: &Option<Arc<str>>| was.is_some() && was != now;
        if !differs(&before.name_u, &after.name_u) && !differs(&before.name, &after.name) {
            return false;
        }
        let given = page_of_owner(owner).and_then(|page| self.beside.2.get(&(page, before.id)));
        let names = [&after.name_u, &after.name];
        !given.is_some_and(|given| names.iter().any(|name| name.is_some()) && names.into_iter().flatten().all(|name| name == given))
    }

    /// Whether a save into the file left `style` out of the styles the file holds beside the drawing on purpose: **a paragraph or text style that nothing named**, which the save either
    /// names for a text it writes with the same attributes or takes out, and which draws nothing either way, and **a master page** that a page of the drawing named and no page of the
    /// file names, which is taken out.
    pub(super) fn style_left_on_purpose(&mut self, style: &KeptStyle) -> Result<bool, Stop> {
        if self.splice.is_some() && matches!(style.family.split_once(':'), Some(("unused" | "unused-styles", "paragraph" | "text"))) {
            return Ok(true);
        }
        if self.splice.is_none() || &*style.family != "master:master-page" {
            return Ok(false);
        }
        let (before, after) = (self.before, self.after);
        self.step(before.pages.len().saturating_add(after.pages.len()))?;
        let names = |doc: &Document| doc.pages.iter().any(|page| page.ext.get().is_some_and(|ext| ext.odf.master_page.as_ref() == Some(&style.name)));
        Ok(names(before) && !names(after))
    }

    /// Whether the elements of the document that no field reads came back. Where they are not the file's as they are, the Snap & Glue words are compared as words and the rest as
    /// elements: **a list of snap angles that holds none says nothing**, and no writer gives it again.
    pub(super) fn document_elements_kept(&self) -> bool {
        let (before, after) = (self.before, self.after);
        if self.nodes_kept(&before.passthrough, &after.passthrough) {
            return true;
        }
        let (wanted, found) = (before.snap_words(), after.snap_words());
        let lost = |was: &Option<Arc<str>>, now: &Option<Arc<str>>| was.is_some() && was != now;
        let words_lost = lost(&wanted.glue, &found.glue)
            || lost(&wanted.snap, &found.snap)
            || lost(&wanted.extensions, &found.extensions)
            || lost(&wanted.dynamic_grid, &found.dynamic_grid)
            || !wanted.angles.is_empty() && wanted.angles != found.angles;
        !words_lost && self.nodes_kept(&before.passthrough_but_snap_words(), &after.passthrough_but_snap_words())
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/on_purpose/tests.rs"]
mod tests;
