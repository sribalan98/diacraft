//! What this crate's tests and the crates above use that the program does not: the work counters, the comments and validation
//! helpers, the held groups' rows, the instance test, the row completion, the value's number, and lookups in the catalogue, the cell order, the
//! stamps and a document's shapes.

#[path = "test_support/work.rs"]
pub mod work;

use std::sync::Arc;

use crate::catalogue::display::NO_CHANGES;
use crate::catalogue::write_order::DIRECT_ORDER;
use crate::data::comments::{Comment, CommentError, Comments};
use crate::data::validation::{Issue, MAX_ISSUES, Validation, ValidationError};
use crate::held::stamp::{feed_section, optional_number};
use crate::sheet::root_text::{RootCell, complete_row_valued};
use crate::sheet::sheet_ref::chain_in;
use crate::{Digest, Document, HeldGroup, Row, SECTION_SPELLINGS, SectionRules, Shape, ShapeRef, Sheet, Stamp, Value, display_section};

impl Comments {
    /// Marks a comment done or not done, and sets its edit date.
    ///
    /// # Errors
    /// No such comment.
    pub fn set_done(&mut self, id: u32, done: bool, edit_date: Arc<str>) -> Result<(), CommentError> {
        let at = self.items.iter().position(|c| c.id == id).ok_or(CommentError::NoSuchComment(id))?;
        let slot = self.items.get_mut(at).ok_or(CommentError::NoSuchComment(id))?;
        if slot.done == done {
            return Ok(());
        }
        let mut next = Comment::clone(slot);
        next.done = done;
        next.edit_date = Some(edit_date);
        *slot = Arc::new(next);
        Ok(())
    }
}

impl Validation {
    /// Adds an issue at the end with a new id, and returns the id.
    ///
    /// # Errors
    /// [`ValidationError::TooManyIssues`] or no id left. Nothing changes then.
    pub fn add_issue(&mut self, mut issue: Issue) -> Result<u32, ValidationError> {
        if self.issues.len() >= MAX_ISSUES {
            return Err(ValidationError::TooManyIssues);
        }
        let id = self.next_issue_id()?;
        issue.id = id;
        self.issues.push(Arc::new(issue));
        Ok(id)
    }
}

impl HeldGroup {
    /// The sections whose **own row** a value of the group rests on, whole: the row the value is held on, stamped by [`crate::stamp::stamp_row`] with every cell it
    /// holds. `Connection` for [`HeldGroup::Glue`] ("that row's cells (`stamp_row`)"); none for the others.
    pub fn whole_rows(self) -> &'static [&'static str] {
        match self {
            HeldGroup::Glue => &["Connection"],
            HeldGroup::Fill
            | HeldGroup::Line
            | HeldGroup::LineEnds
            | HeldGroup::Shadow
            | HeldGroup::Text
            | HeldGroup::Frame
            | HeldGroup::Geometry
            | HeldGroup::Link => &[],
        }
    }

    /// The rows, by section name and the start of their `N`, that the group's values rest on beside its sections, stamped by
    /// [`crate::stamp::stamp_rows_named`]: the geometry's equations, the `User` rows `ODFEq<i>`. The `ODFMod<n>` rows beside them are left out: a
    /// handle's drag changes a modifier's value and not the geometry.
    pub fn row_prefixes(self) -> &'static [(&'static str, &'static str)] {
        match self {
            HeldGroup::Geometry => &[("User", "ODFEq")],
            HeldGroup::Fill
            | HeldGroup::Line
            | HeldGroup::LineEnds
            | HeldGroup::Shadow
            | HeldGroup::Text
            | HeldGroup::Frame
            | HeldGroup::Glue
            | HeldGroup::Link => &[],
        }
    }
}

impl Shape {
    /// Whether the shape is an instance: it names a master.
    pub fn is_instance(&self) -> bool {
        self.master.is_some()
    }
}

impl Value {
    /// The value after an evaluation gave `n`: this very value, text and all, when it already reads as `n` (a zero keeps its sign), and
    /// the number otherwise. A NaN changes nothing, and neither does an evaluation of a value that comes from the theme: `Themed` stays,
    /// in its own spelling, because the evaluation reads the theme in memory and the file goes on saying where the value comes from.
    pub fn with_number(&self, n: f64) -> Value {
        if n.is_nan() || self.is_themed() {
            return self.clone();
        }
        if self.number().is_some_and(|old| old == n && old.is_sign_negative() == n.is_sign_negative()) {
            return self.clone();
        }
        Value::from_number(n).unwrap_or_else(|| self.clone())
    }
}

impl Document {
    /// The shapes from the top-level shape down to the one `at` names, as many as its path is long: each is the parent of the
    /// next. `None` if any step leads nowhere.
    pub fn shape_chain(&self, at: &ShapeRef) -> Option<Vec<&Arc<Shape>>> {
        chain_in(self.shapes_of(at.owner)?, &at.path)
    }
}

/// [`complete_row_cells`](crate::root_text::complete_row_cells) for a row of the model, **for the cells `wanted` says yes to** (a writer leaves out a cell the
/// row takes from a master's row of its `IX`), through [`Row::put_cell`], so that the nodes kept among its cells stay where they stood (a cell goes in ahead of
/// the nodes that followed the cell before it). A cell the row holds is never changed, and a cell the row cannot take (a row at the most cells it may hold) is
/// left out, as it is now. → how many were put in.
pub fn complete_row_with(section: &str, row: &mut Row, mut wanted: impl FnMut(&RootCell) -> bool) -> usize {
    complete_row_valued(section, row, |cell| wanted(cell).then_some(cell.value))
}

/// The element a reference's spelling stands for: `Character` for `Char`. `None` for `Geometry<n>` and for any name the table does not list.
pub fn section_for_spelling(spelling: &str) -> Option<&'static str> {
    SECTION_SPELLINGS.iter().find(|(s, _)| *s == spelling).map(|(_, element)| *element)
}

/// What the section called `name` (a label or an element) allows. Nothing, for a name that is no section of the index: a section no spec lists
/// cannot be inserted, deleted or given rows.
pub fn section_rules(name: &str) -> SectionRules {
    display_section(name).map_or(NO_CHANGES, |s| s.rules)
}

/// The cells directly under a sheet in the order a new one takes after the ten transform cells, which are among them: the order of the cell tables.
#[must_use]
pub fn new_cell_order() -> &'static [&'static str] {
    DIRECT_ORDER
}

/// The stamp of the first section of `sheet` called `name` that has `IX` `ix` (`None` for a section with none), by what `section_same` compares: what
/// a connector's route is judged by (`Geometry` with `IX` 0, `route_same`), and any one section of a sheet that is asked for by its place. Domain
/// `section`: the name asked for, the `IX` asked for as an optional 4-byte number, and the section found, as [`stamp_sections`](crate::stamp::stamp_sections) feeds one. Every
/// other section is no part of it, wherever it sits (a change to another `Geometry` section leaves a route's stamp as it was), and a sheet with none
/// stamps alike with every other that asked for the same: the shorter stream. One look at each section, and the rows and cells of the one found.
pub fn stamp_section(sheet: &Sheet, name: &str, ix: Option<u32>) -> Stamp {
    let mut digest = Digest::new("section");
    digest.text(name);
    optional_number(&mut digest, ix);
    let found = sheet.sections.iter().find(|section| {
        crate::work::stamp_item();
        section.name.as_str() == name && section.ix == ix
    });
    // A sheet with none is the name and the place asked for and nothing after them, a shorter stream than any section's: no flag is needed to tell them apart.
    if let Some(section) = found {
        feed_section(&mut digest, section);
    }
    digest.finish()
}
