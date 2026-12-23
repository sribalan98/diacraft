//! What the walk of the model counts: the steps taken, held to [`MAX_STEPS`] before the work is done.

use super::super::{MAX_STEPS, TOO_BIG};
use super::{Class, Classes};
use diacraft_doc::{Cell, Ext, HeldGroup, Kept, OdfPage, OdfRow, OdfShape, OdfStyle, OdfText, RawAttrs, Row, Shape, ShapeList, Sheet, TextPart};
use std::collections::HashSet;

/// What the walk of the model counts: the steps taken, held to [`MAX_STEPS`] before the work is done.
pub(super) struct Walk {
    pub(super) classes: Classes,
    pub(super) steps: u64,
    /// The sheets already looked at, by address: a sheet that many shapes share is looked at once.
    pub(super) sheets: HashSet<usize>,
}

impl Walk {
    pub(super) fn step(&mut self, n: usize) -> Result<(), &'static str> {
        self.steps = self.steps.saturating_add(u64::try_from(n).unwrap_or(u64::MAX)).saturating_add(1);
        if self.steps > MAX_STEPS { Err(TOO_BIG) } else { Ok(()) }
    }

    pub(super) fn kept(&mut self, kept: &Kept, class: Class) {
        let Kept { raw, kept } = kept;
        if !raw.is_empty() || !kept.is_empty() {
            self.classes.add(class);
        }
    }

    /// A slot of `Kept` that held something of another format than VSDX: the class it is for. What a newer DiaCraft wrote is unknown.
    pub(super) fn slot_kept(&mut self, slot: &Ext<Kept>, class: Class) {
        if let Some(data) = slot.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            self.kept(odf, class);
            self.kept(native, Class::UnknownParts);
        }
    }

    /// The class a held value of one group is in; a fill's is told by what it says it fills with.
    fn held(&mut self, group: HeldGroup, attrs: &RawAttrs) {
        let class = match group {
            HeldGroup::Fill => match attrs.iter().find(|(name, _)| name.rsplit_once(':').map_or(*name, |(_, local)| local) == "fill").map(|(_, v)| v)
            {
                Some("hatch") => Class::Hatches,
                Some("bitmap") => Class::FillImages,
                _ => Class::Gradients,
            },
            HeldGroup::Line => Class::DashPatterns,
            HeldGroup::LineEnds => Class::LineEnds,
            HeldGroup::Glue => Class::GlueDirections,
            HeldGroup::Shadow | HeldGroup::Text | HeldGroup::Frame | HeldGroup::Geometry | HeldGroup::Link => Class::ShapeData,
        };
        self.classes.add(class);
    }

    fn row(&mut self, row: &Row, other: Class) {
        if let Some(data) = row.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfRow { kept, style_name, held } = odf;
            self.kept(kept, other);
            if style_name.is_some() {
                self.classes.add(Class::StyleNames);
            }
            if let Some(h) = held {
                self.held(h.group, &h.attrs);
            }
            self.kept(native, Class::UnknownParts);
        }
    }

    fn cell(&mut self, cell: &Cell, other: Class) {
        if let Some(extra) = &cell.extra {
            self.slot_kept(&extra.ext, other);
        }
    }

    /// A sheet: its slot, its sections' and rows' slots and its cells', named `other` unless a finer word fits.
    pub(super) fn sheet(&mut self, sheet: &Sheet, other: Class) -> Result<(), &'static str> {
        if !self.sheets.insert(std::ptr::from_ref(sheet).addr()) {
            return Ok(());
        }
        self.step(sheet.cells.len())?;
        self.slot_kept(&sheet.ext, other);
        for cell in sheet.cells.values() {
            self.cell(cell, other);
        }
        for section in &sheet.sections {
            self.step(section.rows.len().saturating_add(section.cells.len()))?;
            self.slot_kept(&section.ext, other);
            for cell in section.cells.values() {
                self.cell(cell, other);
            }
            for row in section.rows.iter() {
                self.row(row, other);
                for cell in row.cells.values() {
                    self.cell(cell, other);
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, text: &diacraft_doc::Text) {
        for part in &text.parts {
            if matches!(part, TextPart::OdfRaw(_)) {
                self.classes.add(Class::ShapeData);
            }
            if matches!(part, TextPart::NativeRaw(_)) {
                self.classes.add(Class::UnknownParts);
            }
        }
        if let Some(data) = text.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfText { kept, paragraphs } = odf;
            self.kept(kept, Class::ShapeData);
            if !paragraphs.is_empty() {
                self.classes.add(Class::StyleNames);
            }
            self.kept(native, Class::UnknownParts);
        }
    }

    fn shape(&mut self, shape: &Shape) -> Result<(), &'static str> {
        self.step(1)?;
        if let Some(data) = shape.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfShape { kept, style_name, held, units, in_styles: _ } = odf;
            self.kept(kept, Class::ShapeData);
            if style_name.is_some() {
                self.classes.add(Class::StyleNames);
            }
            for h in held {
                self.held(h.group, &h.attrs);
            }
            if !units.is_empty() {
                self.classes.add(Class::ShapeData);
            }
            self.kept(native, Class::UnknownParts);
        }
        if let Some(foreign) = &shape.foreign {
            self.slot_kept(&foreign.ext, Class::ShapeData);
        }
        if let Some(text) = &shape.text {
            self.text(text);
        }
        self.sheet(&shape.sheet, Class::ShapeData)
    }

    pub(super) fn shapes(&mut self, list: &ShapeList) -> Result<(), &'static str> {
        for (shape, _) in list.walk().list_by_list() {
            self.shape(shape)?;
        }
        Ok(())
    }

    pub(super) fn page(&mut self, page: &diacraft_doc::Page) -> Result<(), &'static str> {
        self.step(1)?;
        if let Some(data) = page.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfPage { kept, master_page, layout, master_page_attrs, layout_props, drawing_page_style, units, stamp: _ } = odf;
            if master_page.is_some()
                || layout.is_some()
                || !master_page_attrs.is_empty()
                || !layout_props.is_empty()
                || drawing_page_style.is_some()
                || !units.is_empty()
            {
                self.classes.add(Class::PageLayouts);
            }
            self.kept(kept, Class::PageData);
            self.kept(native, Class::UnknownParts);
        }
        for connect in page.connects.iter() {
            self.slot_kept(&connect.ext, Class::PageData);
        }
        self.sheet(&page.sheet, Class::PageData)?;
        self.shapes(&page.shapes)
    }

    pub(super) fn style(&mut self, style: &diacraft_doc::Style) -> Result<(), &'static str> {
        self.step(1)?;
        if let Some(data) = style.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfStyle { kept, name, display_name, parent, family, unmapped, units, held, text_held } = odf;
            if name.is_some()
                || display_name.is_some()
                || parent.is_some()
                || family.is_some()
                || !unmapped.is_empty()
                || !units.is_empty()
                || !text_held.is_empty()
            {
                self.classes.add(Class::StyleNames);
            }
            self.kept(kept, Class::StyleData);
            for h in held {
                self.held(h.group, &h.attrs);
            }
            self.kept(native, Class::UnknownParts);
        }
        self.sheet(&style.sheet, Class::StyleData)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/across/classes/walk/tests.rs"]
mod tests;
