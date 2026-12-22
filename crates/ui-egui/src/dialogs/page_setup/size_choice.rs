//! What the Page Size tab's Custom size boxes and orientation buttons show for the choice made, and the size each family of the size list opens on.
//!
//! The two boxes of Custom size show the size the choice gives the page, in the unit the boxes read, and take a typed length only under Custom size: under
//! Let DiaCraft expand the page as needed they show the page's own, under Pre-defined size the size listed, under Same as printer paper size the sheet and under Size to fit
//! drawing contents the fitted page. The orientation buttons are live under Pre-defined size and Custom size only; the other choices show the way they give
//! the page. A family chosen picks the smallest size the reference lists in it.

use diacraft_engine::draw::paper::{Orientation, SIZES, SizePreset};
use diacraft_units::Unit;

use super::{Dialog, Draft, SizeOption, size_text, typed_size};

/// The size each family of the size list opens on: the smallest size the reference lists in it, so that DiaCraft's own smaller sizes (Executive, Statement, A6) are passed
/// over.
const OPENING: [(&str, &str); 5] =
    [("Standard", "letter"), ("Metric (ISO)", "a5"), ("JIS", "b5_jis"), ("ANSI Engineering", "ansi_a"), ("ANSI Architectural", "arch_a")];

impl Draft {
    /// Chooses family `group` in the family box: its size box holds the family's opening size, and the boxes of Custom size follow it.
    pub(super) fn choose_family(&mut self, group: &'static str) {
        if group == self.size_family {
            return;
        }
        self.size_family = group;
        if let Some(opening) = family_opening(group) {
            self.size_preset = opening.id;
        }
    }

    /// A length typed in a box of Custom size makes the page the way the two sides say: Landscape for a width above the height. Nothing changes while a side is no length.
    pub(super) fn follow_typed_orientation(&mut self) {
        if let Some((width, height)) = typed_size(&self.width, self.size_unit).zip(typed_size(&self.height, self.size_unit)) {
            self.orientation = Orientation::of(width, height);
            self.orientation_chosen = true;
        }
    }

    /// Shows the boxes of Custom size as `size` inches in `unit`, kept whole in `exact`.
    fn show_followed(&mut self, size: (f64, f64), unit: Unit) {
        if self.exact == Some(size) && self.size_unit == unit && self.exact_shown().is_some() {
            return;
        }
        self.exact = Some(size);
        self.size_unit = unit;
        self.width = size_text(size.0, unit);
        self.height = size_text(size.1, unit);
        let way = Orientation::of(size.0, size.1);
        if self.orientation != way {
            self.orientation_chosen = false;
        }
        self.orientation = way;
    }
}

impl Dialog {
    /// The page the draft's choice gives, in inches, across and down; `None` under Custom size, where the person types it.
    fn followed_size(&self) -> Option<(f64, f64)> {
        let d = &self.draft;
        match d.size_option {
            SizeOption::Custom => None,
            SizeOption::Auto => Some((self.base.width, self.base.height)),
            SizeOption::Predefined => SIZES.iter().find(|s| s.id == d.size_preset).map(|s| {
                // A listed size is held the way the page is held (the engine's).
                if d.orientation == Orientation::Landscape { (s.height, s.width) } else { (s.width, s.height) }
            }),
            SizeOption::Paper => Some(self.paper_sheet()),
            SizeOption::Fit => Some(self.fitted.and_then(|(_, size)| size).unwrap_or((self.base.width, self.base.height))),
        }
    }

    /// Shows the size the choice gives in the two boxes of Custom size; called each frame the dialog is drawn.
    pub(super) fn follow_size(&mut self) {
        if let Some(size) = self.followed_size() {
            let unit = self.custom_unit();
            self.draft.show_followed(size, unit);
        }
    }

    /// The way the orientation buttons show while they are greyed: the way the choice gives the page.
    pub(super) fn followed_orientation(&self) -> Orientation {
        match self.draft.size_option {
            SizeOption::Predefined | SizeOption::Custom => self.draft.orientation,
            SizeOption::Auto => self.base.orientation,
            SizeOption::Paper => {
                let (width, height) = self.paper_sheet();
                Orientation::of(width, height)
            }
            SizeOption::Fit => self.fitted.and_then(|(_, size)| size).map_or(self.base.orientation, |(width, height)| Orientation::of(width, height)),
        }
    }
}

/// The size family `group` opens on; the first size listed for a family `OPENING` does not name.
pub(super) fn family_opening(group: &str) -> Option<&'static SizePreset> {
    let named = OPENING.iter().find(|(family, _)| *family == group).and_then(|(_, id)| SIZES.iter().find(|s| s.id == *id && s.group == group));
    named.or_else(|| SIZES.iter().find(|s| s.group == group))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/size_choice/tests.rs"]
mod tests;
