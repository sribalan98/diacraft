//! The phases of a shape's comparison.

use std::sync::Arc;

use diacraft_doc::{Owner, Shape, ShapeRef};

use super::super::class::Class;
use super::super::kept;
use super::super::meter::Stop;
use super::{Compare, kept_class, missing_kept, object_elements, without_object_elements};

impl Compare<'_> {
    /// (A file that is spliced into numbers its shapes by their place: the number is no content there.)
    pub(super) fn count_shape_number(&mut self, before: &Shape, after: &Shape) {
        if before.id != after.id && self.splice.is_none() {
            let found = after.id;
            self.count(Class::ShapeNumbers, 1, || format!("the shape is the file's shape {found}"));
        }
    }

    /// Whether the cells of the frame and the outline, and those of the text block, came back: what the model writer's markup spells of them is then not asked for again.
    pub(super) fn shape_text_foreign(
        &mut self,
        before: &Shape,
        after: &Shape,
        sheet_flags: u32,
        counted: (u64, u64),
    ) -> Result<(u32, bool, bool), Stop> {
        let came_back = |class: Class, was: u64| self.tally.count(class) == was && sheet_flags & class.bit() == 0;
        let outline_back = self.odg_model && came_back(Class::Geometry, counted.0);
        let text_block_back = outline_back && came_back(Class::TextFormatting, counted.1);
        let mut flags = 0;
        if let Some(wanted) = before.text.as_ref() {
            flags |= self.text(wanted, after.text.as_deref())?;
        }
        if let Some(wanted) = before.foreign.as_ref() {
            self.foreign(wanted, after.foreign.as_deref());
        }
        Ok((flags, outline_back, text_block_back))
    }

    /// What the shape kept beside its cells: attributes, elements, and each format's data.
    pub(super) fn shape_kept_attrs(&mut self, before: &Shape, after: &Shape) {
        if !self.attrs_kept(&before.raw, &after.raw) || !self.nodes_kept(&before.passthrough, &after.passthrough) {
            self.count(Class::KeptData, 1, || "what the shape kept beside its cells (attributes and elements)".to_owned());
        }
    }

    /// A shape that shows a bevel or a turn it does not hold has its extrusion written from what it shows.
    pub(super) fn shape_held_markup(
        &mut self,
        before: &Shape,
        after: &Shape,
        at: &(ShapeRef, ShapeRef),
        outline_back: bool,
        text_block_back: bool,
    ) -> u32 {
        let mut flags = 0;
        let (shown_now, shown_was) = match at.0.owner {
            Owner::Page(page) => (self.shown.0.get(&(page, before.id)).map(Arc::clone), self.shown.1.get(&(page, before.id)).map(Arc::clone)),
            _ => (None, None),
        };
        let shows_other = shown_now.is_some() || shown_was.is_some();
        if let Some(wanted) = before.ext.get() {
            let found = after.ext.get();
            let have: &[diacraft_doc::Held] = found.map_or(&[], |f| f.odf.held.as_slice());
            // A shape a save into the file rewrote holds the markup the file had before ([`Splice`]): it is not asked for.
            let rewritten = self.rewritten_here;
            let lost = if rewritten {
                0
            } else {
                let mut asked = self.asked_held(&wanted.odf.held);
                if outline_back && self.meter.charge(asked.len()) {
                    let wanted = |h: &&diacraft_doc::Held| !kept::spells_the_cells(h) && !diacraft_odg::write::is_stale_path(h, &before.sheet);
                    asked = std::borrow::Cow::Owned(asked.iter().filter(wanted).cloned().collect());
                }
                // An extrusion whose cells changed since the read is written from them: what the reader recorded of the old one is not asked for. So is one the writer of the model makes again
                // though no cell changed (an inherited bevel the shape takes no more).
                let remade = self.odg_model && diacraft_odg::write::remakes_extrusion(before, shown_now.as_deref(), shown_was.as_deref());
                let old = |h: &diacraft_doc::Held| {
                    diacraft_odg::write::is_stale_extrusion(h, &before.sheet)
                        || (shows_other || remade) && diacraft_odg::write::is_extrusion_record(h)
                };
                if self.meter.charge(asked.len()) && asked.iter().any(old) {
                    asked = std::borrow::Cow::Owned(asked.iter().filter(|h| !old(h)).cloned().collect());
                }
                kept::held_lost_with_outline(&asked, have, &self.meter, || {
                    let Some(found) = found else { return false };
                    let children = &found.odf.kept.kept;
                    !self.meter.charge(children.len().saturating_add(before.sheet.sections.len()))
                        || diacraft_odg::write::matches_flipped_outline(&before.sheet, children)
                })
            };
            flags |= self.flags(lost, "a held value of the shape did not come back");
            let empty = diacraft_doc::Kept::default();
            let kept = found.map_or(&empty, |f| &f.odf.kept);
            // The element of an embedded object (`draw:object`, `draw:object-ole`) is the object's: a VSDX file holds it as an embedding, which the shape reads back as the object, and an object that is
            // in neither form in the file is an object that did not come back (an `.odg`'s frame shows the replacement picture, and holds the object's element).
            let object_in_file = after.foreign.as_ref().is_some_and(|f| f.attr("ForeignType") == Some("Object"));
            let mut wanted_kept = without_object_elements(&wanted.odf.kept);
            let held_objects = object_elements(&wanted.odf.kept);
            if held_objects > 0 && !object_in_file && object_elements(kept) < held_objects {
                self.count(Class::Objects, 1, || "the element of the shape's object is not in the file".to_owned());
            }
            // **The model writer writes a turned or flipped shape's glue points again, and a flipped custom shape's geometry with its mirrors**: the rows and the cells that
            // say them were compared.
            let (mut found_kept, mut kept) = (None, kept);
            if self.pose_here && self.odg_model {
                wanted_kept = kept::without_row_glue_points(&wanted_kept, &before.sheet, &self.meter);
            }
            if text_block_back {
                wanted_kept = kept::without_flip_attributes(&wanted_kept, &self.meter);
                kept = found_kept.insert(kept::without_flip_attributes(kept, &self.meter));
            }
            if shows_other || self.odg_model && diacraft_odg::write::remakes_extrusion(before, shown_now.as_deref(), shown_was.as_deref()) {
                wanted_kept = kept::without_extrusion_attributes(&wanted_kept, &self.meter);
                let found = kept::without_extrusion_attributes(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if !rewritten && !self.kept_kept(&wanted_kept, kept) {
                let class = kept_class(&wanted_kept, kept);
                let trace = self.trace_on;
                flags |=
                    self.flag(class, || format!("the shape's kept markup: {}", if trace { missing_kept(&wanted_kept, kept) } else { String::new() }));
            }
            if !self.rest_kept(&wanted.vsdx, &found.map(|f| f.vsdx.clone()).unwrap_or_default()) {
                self.count(Class::KeptData, 1, || "the VSDX elements the shape had no place for".to_owned());
            }
        }
        flags
    }
}
