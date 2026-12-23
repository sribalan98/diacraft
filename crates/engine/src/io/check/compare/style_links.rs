//! The look a sheet takes from its style sheets, where the file links it to other style sheets than the drawing does.
//!
//! A link is the file's form of what the sheets above give, so a link that is not the same is no difference by itself: the values are what count. The cells of a sheet are compared
//! where the sheet holds them. A value that only the style sheets gave is in no cell of the sheet, so it is asked for here.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Family, MAX_STYLE_STEPS, Resolver, RowKey, Sheet, SheetRef, cell_info};

use super::super::cells::{Same, is_default, is_theme_placeholder, kind_of};
use super::super::class::Class;
use super::super::meter::Stop;
use super::given::is_judged_by_what_shows;
use super::{Compare, RESOLVE_STEPS, cut, effective};

/// The families of a link to a style sheet.
const FAMILIES: [Family; 3] = [Family::Line, Family::Fill, Family::Text];

/// The sections of a style sheet whose cells the text family gives.
const TEXT_SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// A cell a style chain gives: where it is, and the drawing's cell that says what kind of value it holds.
pub(super) type Given<'d> = (CellAddr, &'d str, &'d Cell, Option<&'d str>);

impl<'d> Compare<'d> {
    /// The classes a sheet differs in because it follows other style sheets than in the drawing: the cells the drawing's style sheets give it that the file does not. → as bits.
    ///
    /// The cells of the look and of the text block of a shape of an `.odg` are not asked for here: [`Compare::given_by_other_sheets`] asks for those that show.
    pub(super) fn lost_links(&mut self, sheets: &(SheetRef, SheetRef), before: &Sheet, after: &Sheet) -> Result<u32, Stop> {
        let shape_of_an_odg = self.reads_odg() && matches!(sheets.0, SheetRef::Shape(_));
        for family in FAMILIES {
            self.step(RESOLVE_STEPS)?;
            let wanted = followed(self.resolver_before(), &sheets.0, before.links.get(family), family);
            let found = followed(self.resolver_after(), &sheets.1, after.links.get(family), family);
            let name_of = |resolver: &Resolver<'_>, id: u32| resolver.style(id).and_then(|style| style.name_u.clone());
            if wanted == found && name_of(self.resolver_before(), wanted) == name_of(self.resolver_after(), found) {
                continue;
            }
            for (addr, name, cell, section) in self.style_gap(family, wanted, found)?.iter() {
                if shape_of_an_odg && section.is_none() && is_judged_by_what_shows(name) {
                    continue;
                }
                self.step(RESOLVE_STEPS.saturating_mul(2))?;
                if self.gives_another(sheets, addr, kind_of(*section, name, cell))? {
                    let name = *name;
                    return Ok(self.flag(Class::StyleContent, || {
                        format!("the style sheet {wanted} gave {:?}, and the style sheet {found} of the file gives it another value", cut(name))
                    }));
                }
            }
        }
        Ok(0)
    }

    /// Whether the sheet of the file has another value at `addr` than the drawing's sheet, where the drawing's has one. The placeholder of a cell of the theme is no value that an `.odg`, which
    /// says a look by its values, could lose.
    fn gives_another(&self, sheets: &(SheetRef, SheetRef), addr: &CellAddr, kind: diacraft_doc::ValueKind) -> Result<bool, Stop> {
        let Some(given) = effective(self.resolver_before(), &sheets.0, addr).value else { return Ok(false) };
        Ok(match effective(self.resolver_after(), &sheets.1, addr).value {
            Some(has) => self.same(kind, given, has)? == Same::No,
            None if self.reads_odg() && is_theme_placeholder(kind, given) => false,
            None => !is_default(kind, given),
        })
    }

    /// The cells of the family that the drawing's style sheet `wanted` and those above it give, and that the file's style sheet `found` gives another value for. Worked out once for
    /// each pair of style sheets, a step for each cell of the chain.
    fn style_gap(&mut self, family: Family, wanted: u32, found: u32) -> Result<Arc<[Given<'d>]>, Stop> {
        if let Some(gap) = self.style_gaps.get(&(family, wanted, found)) {
            return Ok(Arc::clone(gap));
        }
        let styles = (SheetRef::Style(wanted), SheetRef::Style(found));
        let mut gap: Vec<Given<'d>> = Vec::new();
        for given in self.chain_cells(family, wanted)? {
            self.step(RESOLVE_STEPS.saturating_mul(2))?;
            if self.gives_another(&styles, &given.0, kind_of(given.3, given.1, given.2))? {
                gap.push(given);
            }
        }
        let gap: Arc<[Given<'d>]> = gap.into();
        self.style_gaps.insert((family, wanted, found), Arc::clone(&gap));
        Ok(gap)
    }

    /// The cells of the family held by the drawing's style sheet `start` and by those it is based on, each once for the place it is at.
    fn chain_cells(&mut self, family: Family, start: u32) -> Result<Vec<Given<'d>>, Stop> {
        let document = self.before;
        let mut cells: Vec<Given<'d>> = Vec::new();
        let mut seen_cells = std::collections::HashSet::new();
        let mut seen_styles = Vec::new();
        let mut next = Some(start);
        while let Some(id) = next.filter(|id| !seen_styles.contains(id) && seen_styles.len() < MAX_STYLE_STEPS) {
            seen_styles.push(id);
            self.step(document.styles.len())?;
            let Some(style) = document.styles.iter().find(|style| style.id == id) else { break };
            let sheet: &'d Sheet = &style.sheet;
            for (name, cell) in &sheet.cells {
                self.step(1)?;
                let name = name.as_str();
                if cell_info(None, name).class.family() == Some(family) && seen_cells.insert((None, 0, name)) {
                    cells.push((CellAddr::direct(name), name, cell, None));
                }
            }
            if family == Family::Text {
                for section in sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str())) {
                    let section_name = section.name.as_str();
                    for row in section.rows.iter().filter(|row| !row.del) {
                        let Some(ix) = row.ix else { continue };
                        for (name, cell) in &row.cells {
                            self.step(1)?;
                            let name = name.as_str();
                            if seen_cells.insert((Some(section_name), ix, name)) {
                                let addr = CellAddr::in_row(section_name, section.ix, RowKey::Ix(ix), name);
                                cells.push((addr, name, cell, Some(section_name)));
                            }
                        }
                    }
                }
            }
            next = sheet.links.get(family);
        }
        Ok(cells)
    }
}

/// The style sheet of the family a sheet follows: its own link, for a shape of a master instance without one the master shape's, and the root style where neither has one.
fn followed(resolver: &Resolver<'_>, sheet: &SheetRef, own: Option<u32>, family: Family) -> u32 {
    let of_master = || match sheet {
        SheetRef::Shape(at) => {
            let step = resolver.master_step(at).ok().flatten()?;
            resolver.shape(&step.shape)?.sheet.links.get(family)
        }
        _ => None,
    };
    own.or_else(of_master).unwrap_or(0)
}
