//! The five per-stencil checks of the second stencil batch, for UML Class (`uml-class`).
//!
//! Each test loops over the masters of `builtin_stencil("uml-class")` (`stencils2_support.rs`). **While the stencil has no masters each passes on nothing; the day it ships, each runs on every master and
//! fails, naming the master, where a check does not hold.** Nothing here changes when the stencil is filled.

use crate::stencil::families::stencils2_support as support;

#[test]
fn every_master_of_uml_class_is_dropped_labelled_resized_turned_copied_undone_and_redone() {
    support::drop_edit_undo("uml-class");
}

#[test]
fn every_master_of_uml_class_draws_with_nothing_skipped_and_its_ink_inside_its_box() {
    // Each master drops with the text its spec gives, which fits its box; a lifeline's stem hangs below its head.
    support::render_inside_its_box_but("uml-class", |_| None, &[]);
}

#[test]
fn every_master_of_uml_class_round_trips_through_vsdx_odg_and_diacraft_and_saves_again_as_no_edit() {
    // A classifier's name is inherited from its master, and an `.odg` writes the text a shape shows as its own: the harness compares what is shown for the three.
    // The masters an `.odg` shows other programs as a rectangle are the family's to report: most outlines are written as they are drawn.
    let approximated = support::round_trips("uml-class");
    eprintln!("uml-class: written as a rectangle for other programs in an .odg: {approximated:?}");
}

#[test]
fn a_connector_master_of_uml_class_is_glued_between_two_nodes_and_follows_the_second_when_it_moves() {
    support::glue("uml-class");
}

#[test]
fn the_accent_masters_of_uml_class_follow_three_themes_and_have_their_default_with_none() {
    support::theme("uml-class");
}
