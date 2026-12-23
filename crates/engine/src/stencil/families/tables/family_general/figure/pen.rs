//! What a drawing function writes.

use diacraft_doc::Cell;

use crate::stencil::number_text;

use super::{E, Facts, Member, Path, constant_number, points_cell};

/// A `User` row: its name and its value.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum UserValue {
    Number(E),
    Length(E),
    Flag(bool),
    /// A point, `PNT(x,y)`, held as it is written.
    Point(&'static str),
}

/// What a drawing function writes.
pub(in crate::stencil) struct Pen {
    pub facts: &'static Facts,
    /// Whether the shape being built is a member of a group, whose length factor is the group's.
    pub paths: Vec<Path>,
    pub members: Vec<Member>,
    pub(super) users: Vec<(&'static str, UserValue)>,
    pub(super) handles: Vec<(usize, E, E)>,
    pub(super) points: Vec<(usize, E, E)>,
    /// The rows whose tick follows a cell: the label and the formula.
    pub(super) ticks: Vec<(&'static str, String)>,
    pub(super) cells: Vec<(&'static str, Cell)>,
    pub(super) text_size: Option<f64>,
    /// The words the shape shows on drop.
    pub(super) words: Option<&'static str>,
}

impl Pen {
    pub(in crate::stencil) fn new(facts: &'static Facts) -> Pen {
        Pen {
            facts,
            paths: Vec::new(),
            members: Vec::new(),
            users: Vec::new(),
            handles: Vec::new(),
            points: Vec::new(),
            ticks: Vec::new(),
            cells: Vec::new(),
            text_size: None,
            words: None,
        }
    }

    /// Adds a path of the shape's own geometry.
    pub(in crate::stencil) fn path(&mut self, path: Path) {
        self.paths.push(path);
    }

    /// Adds a member of the group.
    pub(in crate::stencil) fn member(&mut self, member: Member) {
        self.members.push(member);
    }

    /// Draws the members over the group's own figure, which a group draws over them without it (`DisplayMode` 1): a face's eyes on its disc, a lid on its cylinder.
    pub(in crate::stencil) fn members_over(&mut self) {
        self.number("DisplayMode", 1.0);
    }

    /// The text of the name of the `Controls` row of handle `at` (from 0).
    pub(in crate::stencil) fn row_of(&self, at: usize) -> String {
        match self.facts.handles.get(at).and_then(|h| h.name) {
            Some(name) => name.to_owned(),
            None => format!("Row_{}", at.saturating_add(1)),
        }
    }

    /// The x of handle `at` in a formula of the top shape.
    pub(in crate::stencil) fn hx(&self, at: usize) -> String {
        format!("Controls.{}", self.row_of(at))
    }

    /// The y of handle `at` in a formula of the top shape.
    pub(in crate::stencil) fn hy(&self, at: usize) -> String {
        format!("Controls.{}.Y", self.row_of(at))
    }

    /// Sets the formulas a handle starts with, in the place of the shares the spec records: a handle that holds a fixed length from an edge is written with it.
    pub(in crate::stencil) fn handle_at(&mut self, at: usize, x: E, y: E) {
        self.handles.push((at, x, y));
    }

    /// Sets the formulas of connection point `at` (from 0), in the place of the shares the spec records: a point that follows a handle reads it.
    pub(in crate::stencil) fn point_at(&mut self, at: usize, x: E, y: E) {
        self.points.push((at, x, y));
    }

    pub(in crate::stencil) fn user(&mut self, name: &'static str, value: UserValue) {
        self.users.push((name, value));
    }

    /// The menu row of `label` shows a tick while `checked` is true. What a row does is the catalogue's declaration (`tables.rs`).
    pub(in crate::stencil) fn tick(&mut self, label: &'static str, checked: impl Into<String>) {
        self.ticks.push((label, checked.into()));
    }

    pub(in crate::stencil) fn set(&mut self, name: &'static str, cell: Cell) {
        self.cells.push((name, cell));
    }

    /// A cell holding a number with no unit.
    pub(in crate::stencil) fn number(&mut self, name: &'static str, value: f64) {
        self.set(name, constant_number(value));
    }

    /// A cell holding a formula in inches.
    pub(in crate::stencil) fn length(&mut self, name: &'static str, formula: impl Into<String>) {
        self.set(name, E::F(formula.into()).cell());
    }

    /// The words the shape shows when it is dropped.
    pub(in crate::stencil) fn words(&mut self, words: &'static str) {
        self.words = Some(words);
    }

    /// The line weight of the master's shape, in points.
    pub(in crate::stencil) fn line_points(&mut self, points: f64) {
        self.set("LineWeight", points_cell(points / 72.0));
    }

    /// The text size of the master, in points.
    pub(in crate::stencil) fn text_points(&mut self, points: f64) {
        self.text_size = Some(points / 72.0);
    }

    /// The text block as shares of the box (width and height), centred.
    pub(in crate::stencil) fn text_block(&mut self, width: f64, height: f64) {
        for (name, formula) in [
            ("TxtPinX", "Width*0.5".to_owned()),
            ("TxtPinY", "Height*0.5".to_owned()),
            ("TxtWidth", format!("Width*{}", number_text(width))),
            ("TxtHeight", format!("Height*{}", number_text(height))),
            ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
            ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
        ] {
            self.length(name, formula);
        }
    }
}
