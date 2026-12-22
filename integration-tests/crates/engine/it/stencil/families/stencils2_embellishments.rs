//! The five per-stencil checks (`stencils2_support.rs`), for the Embellishments (`embellishments`): each loops over the masters of `builtin_stencil("embellishments")`.
//! None is a connector, so the glue check has nothing to glue.

use crate::stencil::families::stencils2_support as support;

#[test]
fn every_master_of_embellishments_is_dropped_labelled_resized_turned_copied_undone_and_redone() {
    support::drop_edit_undo("embellishments");
}

#[test]
fn every_master_of_embellishments_draws_with_nothing_skipped_and_its_ink_inside_its_box() {
    support::render_inside_its_box_with_label("embellishments", crate::stencil::families::embellishments::fitting_label);
}

#[test]
fn every_master_of_embellishments_round_trips_through_vsdx_odg_and_diacraft_and_saves_again_as_no_edit() {
    // Nacre Clasp and Paper Burr, whose group is turned, are written as any other.
    let approximated = support::round_trips("embellishments");
    assert_eq!(support::masters_of("embellishments").len(), 41);
    eprintln!("embellishments: written as a rectangle for other programs in an .odg: {approximated:?}");
}

#[test]
fn the_masters_of_embellishments_keep_their_literal_inks_under_three_themes() {
    support::theme("embellishments");
}
