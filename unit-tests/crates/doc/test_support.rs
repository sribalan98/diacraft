//! What this crate's tests and the crates above use that the program does not: the work counters, the comments and validation
//! helpers, the held groups' rows, the instance test, the row completion and the value's number.

#[path = "test_support/work.rs"]
pub mod work;

use std::sync::Arc;

use crate::data::comments::{Comment, CommentError, Comments};
use crate::data::validation::{Issue, MAX_ISSUES, Validation, ValidationError};
use crate::sheet::root_text::{RootCell, complete_row_valued};
use crate::{HeldGroup, Row, Shape, Value};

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
            | HeldGroup::Geometry => &[],
        }
    }

    /// The rows, by section name and the start of their `N`, that the group's values rest on beside its sections, stamped by
    /// [`crate::stamp::stamp_rows_named`]: the geometry's equations, the `User` rows `ODFEq<i>`. The `ODFMod<n>` rows beside them are left out: a
    /// handle's drag changes a modifier's value and not the geometry.
    pub fn row_prefixes(self) -> &'static [(&'static str, &'static str)] {
        match self {
            HeldGroup::Geometry => &[("User", "ODFEq")],
            HeldGroup::Fill | HeldGroup::Line | HeldGroup::LineEnds | HeldGroup::Shadow | HeldGroup::Text | HeldGroup::Frame | HeldGroup::Glue => &[],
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

/// [`complete_row_cells`](crate::root_text::complete_row_cells) for a row of the model, **for the cells `wanted` says yes to** (a writer leaves out a cell the
/// row takes from a master's row of its `IX`), through [`Row::put_cell`], so that the nodes kept among its cells stay where they stood (a cell goes in ahead of
/// the nodes that followed the cell before it). A cell the row holds is never changed, and a cell the row cannot take (a row at the most cells it may hold) is
/// left out, as it is now. → how many were put in.
pub fn complete_row_with(section: &str, row: &mut Row, mut wanted: impl FnMut(&RootCell) -> bool) -> usize {
    complete_row_valued(section, row, |cell| wanted(cell).then_some(cell.value))
}
