//! **The sizes a position's runs drop with**: its master's own.

use super::super::org_group::Role;
use super::ROWS_MOST;
use super::dropped_lines;
use super::field_role;
use crate::stencil::orgchart::DROPPED_SIZE;
use diacraft_doc::Document;
use diacraft_doc::Resolver;
use diacraft_doc::ShapeRef;
use diacraft_doc::SheetRef;
use std::collections::HashMap;

/// **The sizes a position's runs drop with**: its master's own. A row the master holds drops with that row's `Size`; a row it does not (a run
/// split off after a family) with the size of the master's row for the same line, the name's or the title's (the master's text read as a position's is), else the master's
/// row 0. **A shape with no master `Character` size at all** (a position read from a file that keeps no masters, such as an `.odg`) takes [`DROPPED_SIZE`] for both lines, the
/// size the masters drop them at.
#[derive(Clone, Debug, Default)]
pub(super) struct Drops {
    pub(super) rows: HashMap<u32, f64>,
    pub(super) name: Option<f64>,
    pub(super) title: Option<f64>,
}

impl Drops {
    /// The sizes the shape at `at` drops with: its master's `Character` rows and lines.
    pub(super) fn of(res: &Resolver<'_>, doc: &Document, at: &ShapeRef) -> Drops {
        let Some(step) = res.master_step(at).ok().flatten() else { return Drops::default() };
        let Some(master) = doc.shape(&step.shape) else { return Drops::default() };
        let rows: HashMap<u32, f64> = master
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "Character" && !s.del)
            .flat_map(|s| s.rows.iter())
            .take(ROWS_MOST)
            .filter_map(|row| Some((row.ix?, row.cells.get("Size")?.value.as_ref()?.number().filter(|n| n.is_finite() && *n > 0.0)?)))
            .collect();
        let sheet = SheetRef::Shape(step.shape.clone());
        let lines = dropped_lines(master.text.as_deref(), |ix| field_role(res, &sheet, ix));
        let line = |want: Role| lines.iter().filter(|(_, l)| **l == want).map(|(row, _)| *row).min().and_then(|row| rows.get(&row).copied());
        Drops { name: line(Role::Name), title: line(Role::Title), rows }
    }

    /// The size the row `row`, which holds the line `line`, drops with.
    pub(super) fn size(&self, row: u32, line: Role) -> f64 {
        let of_line = match line {
            Role::Name => self.name,
            Role::Title => self.title,
        };
        self.rows.get(&row).copied().or(of_line).or_else(|| self.rows.get(&0).copied()).unwrap_or(DROPPED_SIZE)
    }
}
