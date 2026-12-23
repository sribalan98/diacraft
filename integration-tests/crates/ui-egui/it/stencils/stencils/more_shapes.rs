//! Helpers of the More Shapes stencil check.

use std::collections::BTreeSet;

use diacraft_ui_egui::Element;

use crate::support::{Rest, Window, click};

pub(super) fn one_row_per_stencil(names: &mut Vec<String>) {
    // A stencil filed in two folders (Arrow Shapes: Flowchart, and Business > Business Process) has a row in each.
    names.sort();
    names.dedup();
}

pub(super) fn offered_titles() -> BTreeSet<&'static str> {
    // A gallery whose masters are all hidden (the legend parts) is offered nowhere; two titles stand in two folders each (Common Icons
    // and Web and Media Icons, Software and Wireframe), and a row is found by its title.
    diacraft_engine::stencil::stencils().iter().filter(|s| s.offered()).map(|s| s.name).collect()
}

pub(super) fn check_built_in_titles_and_choose_flowchart(w: &mut Window, more: &Element, names: &[String], titles: &mut BTreeSet<&'static str>) {
    // The bundled stencils are listed as built in too.
    titles.extend(diacraft_engine::stencil::bundled_rows::rows().iter().map(|row| row.title));
    assert_eq!(names.len(), titles.len(), "a row for every shipped built-in stencil: {names:?}");
    assert!(names.contains(&"shapes.more.Basic Shapes".to_owned()) && names.contains(&"shapes.more.Basic Flowchart".to_owned()));
    click(w, more.rect.center());
    w.rest();
    let category = w.state().element("shapes.category.Flowchart").unwrap().rect.center();
    click(w, category);
    w.rest();
    let flowchart = w.state().element("shapes.more.Basic Flowchart").unwrap().rect.center();
    click(w, flowchart);
    w.rest();
    assert_eq!(w.state().window_state()["stencil"], "flowchart");
    assert!(super::tile_names(w).contains(&"Start/End".to_owned()));
}
