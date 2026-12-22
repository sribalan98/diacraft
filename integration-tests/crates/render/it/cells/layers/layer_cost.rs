//! The work a frame spends reading layer tables, and what a master shape's layer list maps to.

use diacraft_doc::RowKey;
use diacraft_render::{Limits, Renderer, SkipKind};
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder};

use crate::support::*;

fn named_layer(p: PageBuilder, ix: u32, name: &str, visible: &str) -> PageBuilder {
    let key = RowKey::Ix(ix);
    p.row_cell("Layer", None, key.clone(), "Visible", visible)
        .row_cell("Layer", None, key.clone(), "Name", name)
        .row_cell("Layer", None, key.clone(), "NameUniv", name)
        .row_cell("Layer", None, key, "Status", "0")
}

fn on(layers: &str, x: f64, color: &str) -> ShapeBuilder {
    rect(10 + x as u32, x, 1.0, 0.8, 0.8).cell("FillForegnd", color).cell("LayerMember", layers)
}

fn master_with_layer(name: &str) -> MasterBuilder {
    let key = RowKey::Ix(0);
    MasterBuilder::new()
        .row_cell("Layer", None, key.clone(), "NameUniv", name)
        .row_cell("Layer", None, key, "Status", "0")
        .shape(rect(1, 0.0, 0.0, 1.0, 1.0).cell("FillForegnd", "#FF0000").cell("LayerMember", "0"))
}

fn instance(id: u32, x: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .master(1)
        .cell("PinX", &x.to_string())
        .cell("PinY", "1")
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("LocPinX", "0")
        .cell("LocPinY", "0")
}

#[test]
fn the_rows_of_a_page_layer_table_are_charged_and_a_small_budget_stops_the_frame() {
    let mut p = page(4.0, 4.0);
    for ix in 0..50_000u32 {
        p = p.row_cell("Layer", None, RowKey::Ix(ix), "NameUniv", &format!("Layer{ix}"));
    }
    let p = p.shape(on("0", 0.0, "#FF0000"));
    let doc = base().page(1, p).build();
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits { max_work: 1_000, ..Limits::unlimited_time() });
    let pic = draw_with(&mut renderer, &doc);
    assert!(pic.r.count(SkipKind::WorkLimit) > 0, "{:?}", pic.r.skipped);
    assert!(pic.is_white(0.4, 1.4), "the frame is cut before the shape is drawn");
}

#[test]
fn the_rows_of_a_master_layer_table_are_charged_and_a_small_budget_stops_the_frame() {
    let mut master = master_with_layer("Shared");
    for ix in 1..1_000u32 {
        master = master.row_cell("Layer", None, RowKey::Ix(ix), "NameUniv", &format!("Layer{ix}"));
    }
    let doc = base().master(1, master).page(1, named_layer(page(4.0, 4.0), 0, "Shared", "1").shape(instance(10, 1.0))).build();
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits { max_work: 100, ..Limits::unlimited_time() });
    let pic = draw_with(&mut renderer, &doc);
    assert!(pic.r.count(SkipKind::WorkLimit) > 0, "{:?}", pic.r.skipped);
    assert!(pic.is_white(1.4, 1.4), "the frame is cut before the shape is drawn");
}

#[test]
fn a_master_layer_with_a_repeated_name_maps_to_the_lowest_page_row() {
    let p = named_layer(named_layer(page(4.0, 4.0), 0, "Dup", "0"), 1, "Dup", "1");
    let p = p.shape(instance(10, 1.0)).shape(on("1", 2.0, "#FF0000"));
    let doc = base().master(1, master_with_layer("Dup")).page(1, p).build();
    let pic = draw(&doc);
    assert!(pic.is_white(1.4, 1.4), "the master's layer maps to row 0, which is hidden");
    assert!(pic.is_red(2.4, 1.4), "a control on the shown duplicate");
}

#[test]
fn a_master_layer_name_the_page_lacks_leaves_the_shape_drawn_plain() {
    let p = named_layer(page(4.0, 4.0), 0, "Other", "0").shape(instance(10, 1.0));
    let doc = base().master(1, master_with_layer("Missing")).page(1, p).build();
    let pic = draw(&doc);
    assert!(pic.is_red(1.4, 1.4), "the list names no page layer: the shape is drawn");
}
