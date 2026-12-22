//! The phases of a cell's comparison.

use diacraft_doc::{Cell, CellAddr};

use super::super::cells::{Same, own_formula, same_formula};
use super::super::class::Class;
use super::super::meter::Stop;
use super::place::Place;
use super::{Compare, LABEL_BACKGROUND, LABEL_CELLS, RESOLVE_STEPS, cut, effective, is_the_colour_held, near_text};

impl Compare<'_> {
    /// **The label of a line or a connector with no text is the engine's**: the engine writes its text block's place and a white background whenever it routes a
    /// connector it made, and again for a connector of a file routed with text, and a text block with no text draws nothing; the `.odg` writer leaves them out of the copy of such a
    /// shape (`odgfile::flatten`'s one drop), so a file that holds none of them is no difference. A background of another colour is a person's, and is judged.
    pub(super) fn label_is_engine(&self, place: &Place<'_>, before: &Cell, after: Option<&Cell>) -> bool {
        after.is_none()
            && self.unlabelled_here
            && place.section.is_none()
            && LABEL_CELLS.contains(&place.name)
            && (place.name != "TextBkgnd" || before.value.as_ref().is_some_and(|v| v.text().eq_ignore_ascii_case(LABEL_BACKGROUND)))
    }

    /// **A glued end's formula is the glue's**: the reader of each format makes `BeginX`, `BeginY`, `EndX` and `EndY` of a glued end from the glue (`PAR(PNT(..))`), so
    /// they are no formulas of the person's, and a file that keeps the glue gives them back in its reader's form. The connection is judged as one ([`Compare::connections`], in its
    /// class), and its cells' formulas are not counted again.
    pub(super) fn compare_formulas(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>, differs: bool) -> Result<(), Stop> {
        let glue_formula = place.section.is_none()
            && match place.name {
                "BeginX" | "BeginY" => self.glued_here.0,
                "EndX" | "EndY" => self.glued_here.1,
                _ => false,
            };
        if let Some(wanted) = own_formula(before).filter(|_| !glue_formula) {
            let local = after.and_then(own_formula);
            let verdict = match local {
                Some(found) if self.reads_odg() && same_formula(wanted, found) == Same::No && near_text(wanted, found) => Same::InAnotherForm,
                Some(found) => same_formula(wanted, found),
                None => {
                    self.step(RESOLVE_STEPS)?;
                    let given = effective(self.resolver_after(), &place.sheets.1, &CellAddr::at(place.section, place.row, place.name));
                    match given.formula {
                        Some(found) => same_formula(wanted, found),
                        // A cell the file does not hold reads its default formula: the drawing's that is that formula comes back as it.
                        None if after.is_none() && self.reads_default_formula(place, before) => Same::InAnotherForm,
                        // A formula that is a colour of fixed numbers and no more, whose colour the file holds, is no loss in an `.odg`, on a splice and on a save from the model alike.
                        None if self.reads_odg() && is_the_colour_held(place, before, given.value) => Same::Exactly,
                        None => Same::No,
                    }
                }
            };
            match verdict {
                Same::Exactly => {}
                Same::InAnotherForm => self.tally.as_values = true,
                // The outline and the connection points of a turned or flipped shape are written as the values their formulas work out to: when the values come back, nothing is lost (an `.odg`).
                Same::No
                    if !differs
                        && ((self.pose_here && matches!(place.section.map(|(name, _)| name), Some("Geometry" | "Connection")))
                            || (self.group_here && place.section.is_none() && matches!(place.name, "LocPinX" | "LocPinY"))) => {}
                Same::No => {
                    self.count(Class::Formulas, 1, || {
                        format!("the formula of {:?}.{} is lost: {}", place.section.map(|(name, _)| cut(name)), cut(place.name), cut(wanted))
                    });
                }
            }
        }
        Ok(())
    }

    /// A unit the file states the length in another way is the same value in another form.
    pub(super) fn unit_in_another_form(&mut self, before: &Cell, after: Option<&Cell>) {
        if let (Some(unit), Some(found)) = (before.unit.as_deref(), after.and_then(|c| c.unit.as_deref()))
            && !unit.eq_ignore_ascii_case(found)
        {
            self.tally.as_values = true;
        }
    }

    /// What the cell holds that no field reads (an attribute of its own, a node inside it) is kept data.
    pub(super) fn kept_cell_data(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>) {
        if let Some(found) = after
            && (!self.attrs_kept(&before.raw, &found.raw))
        {
            self.count(Class::KeptData, 1, || {
                format!("the attributes of the cell {:?}.{}", place.section.map(|(name, _)| cut(name)), cut(place.name))
            });
        }
    }
}
