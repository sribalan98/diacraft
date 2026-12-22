//! The tier 2 of a new shape, and the extension that carries it.

use std::collections::HashSet;

use crate::ext::payload;
use crate::write::elements::own::{self, PageTurn};
use crate::write::splice::shapes::extrude;

use super::{NewShape, TierCtx, WORDS_PIN_DISAGREES, WriteError, native, refuse};

/// What the extension of a new shape carries from phase to phase.
struct Extension<'a, 'e, 'w, 'n, 't> {
    ed: &'a mut super::Editor<'e, 'w>,
    n: &'a NewShape,
    native: &'a native::Native<'n>,
    tc: &'a TierCtx<'t>,
    tier2: payload::Tier2,
}

impl Extension<'_, '_, '_, '_, '_> {
    /// Sections are carried by their key, one attribute each: two of one key cannot be told apart in the file. The markers of a shape written as one element, whose members are all markers
    /// Its style's shell holds them. The glue of an end the markup cannot say, glued to a connector: a `Connect` row the reader takes again while the markup
    /// still puts the end where the glue does.
    fn start<'a, 'e, 'w, 'n, 't>(
        ed: &'a mut super::Editor<'e, 'w>,
        n: &'a NewShape,
        native: &'a native::Native<'n>,
        tc: &'a TierCtx<'t>,
    ) -> Result<Extension<'a, 'e, 'w, 'n, 't>, WriteError> {
        ed.work.charge_compared(ed.limits)?;
        let mut keys: HashSet<(&str, Option<u32>)> = HashSet::new();
        if !n.shape.sheet.sections.iter().all(|s| keys.insert((s.name.as_str(), s.ix))) {
            return refuse("a new shape with two sections of one name (the file carries a section by its name)");
        }
        let markers = std::sync::Arc::clone(&ed.work.del_markers);
        let page_id = match n.at.owner {
            diacraft_doc::Owner::Page(id) => Some(id),
            _ => None,
        };
        let own = page_id.filter(|_| n.shape.children.is_empty()).map_or(&[][..], |page| markers.of(page, Some(n.shape.id)));
        let mut tier2 = native::tier2_with(&n.shape, native, tc.referenced.contains(&n.shape.id), own);
        if let Some(glue) = tc.onto.get(&n.shape.id) {
            tier2.connects.clone_from(glue);
            if tier2.id.is_none() {
                tier2.id = Some(n.shape.id);
            }
        }
        Ok(Extension { ed, n, native, tc, tier2 })
    }

    /// The fingerprints of the cells an extrusion was written from, each for a cell the data carries.
    fn extrusion_fps(&mut self) {
        for (cell, fp) in std::mem::take(&mut self.ed.kept.extruded) {
            let key = crate::ext::fingerprint::Key::Cell(cell.to_owned()).attr();
            match fp.filter(|_| self.tier2.cells.contains_key(cell)) {
                Some(fp) => {
                    self.tier2.fps.insert(key, fp.text());
                }
                None => {
                    self.tier2.fps.remove(&key);
                }
            }
        }
    }

    /// The record of an extrusion made from values the shape takes from elsewhere, which a read needs to leave the shape taking them.
    fn extrusion_record(&mut self) {
        extrude::give_record(&mut self.tier2, self.ed.kept.record.take(), self.n.shape.id);
    }

    /// What the element written takes nowhere rides beside the rest (a stand-in custom shape alone has any).
    fn carried_markup(&mut self) {
        self.tier2.markup = Some(std::mem::take(&mut self.ed.kept.carried)).filter(|kept| *kept != diacraft_doc::Kept::default());
        if (self.n.parent.is_some() || self.n.in_group.is_some()) && crate::ext::member_positions::any_formula(&self.tier2.cells) {
            self.ed.work.member_positions = true;
        }
    }

    /// The style cells the engine's copy holds as inherited are none of the shape's own, or its cached values.
    fn inherited(&mut self) -> Result<(), WriteError> {
        let steps = native::restore_inherited(&mut self.tier2, self.ed.doc, &self.n.at, &self.n.shape);
        self.ed.work.charge_steps(steps)?;
        Ok(())
    }

    /// A text, or the rows of a text the file says in its characters, is stamped with the formatting its markup says: the model writer reads its first pass for it.
    fn carried(&mut self) {
        self.ed.work.carried_texts =
            self.ed.work.carried_texts.saturating_add(u64::from(self.tier2.text.is_some() || self.tier2.carries_text_rows()));
        self.ed.work.carried_shapes = self
            .ed
            .work
            .carried_shapes
            .saturating_add(u64::from(self.tier2.vsdx.is_some() || self.tier2.foreign.is_some() || self.tier2.markup.is_some()));
    }

    /// A formula of a new shape that names a shape of the file which the save gives no `ID` is refused in words, and so is a pin that disagrees with its frame.
    fn validate(&self) -> Result<(), WriteError> {
        if native::carried_pin_the_reader_drops(self.native, &self.tier2) {
            return refuse(WORDS_PIN_DISAGREES);
        }
        let mut named: Vec<u32> = Vec::new();
        for cell in self.tier2.cells.values() {
            named.extend(native::formula_sheets(cell));
        }
        for section in &self.tier2.sections {
            for cell in section.cells.values().chain(section.rows.iter().flat_map(|r| r.cells.values())) {
                named.extend(native::formula_sheets(cell));
            }
        }
        if named.iter().any(|id| !self.tc.new_ids.contains(id) && self.tc.held.ordinal(*id).is_some() && !self.tc.stamped.contains(id)) {
            return refuse(
                "a formula of a new shape that names a shape of the file that the save is not to give an ID (a shape that is taken away in the same save has none the formula can rely on)",
            );
        }
        Ok(())
    }

    /// **The ends a line or a connector carries are written in the page's frame**: the file's markup is the page's, the reader judges a carried end against it and puts the
    /// group's corner off every member's ends, and the model holds a member's in the group's frame (`native::with_ends_on_page`). The tier 2 the check of the file made compares is the model's.
    fn ends_on_page(&self) -> Option<payload::Tier2> {
        if matches!(self.native.frame, native::Frame::OneD) {
            own::ends(&self.n.shape.sheet, &self.n.outer).and_then(|page| native::with_ends_on_page(&self.tier2, &page))
        } else {
            None
        }
    }

    /// A carried turn or flip of a member of a turned or flipped group is written as the page shows it, too.
    fn turn_on_page(&self, on_page: &mut Option<payload::Tier2>) {
        if self.n.outer_turn != PageTurn::NONE && matches!(self.native.frame, native::Frame::TwoD { .. }) {
            native::turn_cells_on_page(&mut on_page.get_or_insert_with(|| self.tier2.clone()).cells, self.n.outer_turn);
        }
    }

    fn encode(&self, on_page: Option<payload::Tier2>) -> Result<Vec<(String, String)>, WriteError> {
        match payload::encode(on_page.as_ref().unwrap_or(&self.tier2)) {
            Ok(Some(attrs)) => Ok(attrs),
            Ok(None) => refuse(crate::write::splice::WORDS_XML_CHAR),
            Err(words) => refuse(words),
        }
    }
}

/// The tier 2 of a new shape, and the attributes of the extension that carry it.
pub(super) fn extension_of(
    ed: &mut super::Editor<'_, '_>,
    n: &NewShape,
    native: &native::Native<'_>,
    tc: &TierCtx<'_>,
) -> Result<(payload::Tier2, Vec<(String, String)>), WriteError> {
    let mut extension = Extension::start(ed, n, native, tc)?;
    extension.extrusion_fps();
    extension.extrusion_record();
    extension.carried_markup();
    extension.inherited()?;
    extension.carried();
    extension.validate()?;
    let mut on_page = extension.ends_on_page();
    extension.turn_on_page(&mut on_page);
    let attrs = extension.encode(on_page)?;
    Ok((extension.tier2, attrs))
}
