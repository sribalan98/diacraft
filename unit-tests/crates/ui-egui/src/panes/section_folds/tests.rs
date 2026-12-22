//! The folds of the Fill & Line tab: both open at first, each folded alone, and opened alone by an options item.

use super::*;

#[test]
fn both_sections_are_open_at_first_and_each_folds_alone() {
    let mut folds = FillLineFolds::default();
    assert!(folds.is_open(FillLineSection::Fill) && folds.is_open(FillLineSection::Line));
    folds.toggle(FillLineSection::Line);
    assert!(folds.is_open(FillLineSection::Fill) && !folds.is_open(FillLineSection::Line), "Line folded, Fill as it was");
    folds.toggle(FillLineSection::Line);
    assert!(folds.is_open(FillLineSection::Line));
}

#[test]
fn expanding_a_section_opens_it_and_brings_it_into_view_and_leaves_the_other_as_it_was() {
    let mut folds = FillLineFolds::default();
    folds.toggle(FillLineSection::Fill);
    folds.toggle(FillLineSection::Line);
    folds.expand(FillLineSection::Line);
    assert!(folds.is_open(FillLineSection::Line) && !folds.is_open(FillLineSection::Fill));
    assert_eq!(folds.reveal, Some(FillLineSection::Line));
}
