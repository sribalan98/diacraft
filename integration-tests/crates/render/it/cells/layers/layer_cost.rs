//! The work a frame spends reading layer tables, and the layers of a shape that holds no list of its own: none, whatever its master lists.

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

/// A page with the layers `Alpha` (0) and `Connector` (1), each shown or hidden, an instance of a master that lists `Connector` and holds no list of its own, and a shape that
/// lists `Connector` itself.
fn a_listed_and_an_unlisted_shape(alpha: &str, connector: &str) -> diacraft_doc::Document {
    let p = named_layer(named_layer(page(4.0, 4.0), 0, "Alpha", alpha), 1, "Connector", connector)
        .shape(instance(10, 1.0))
        .shape(on("1", 2.0, "#FF0000"));
    base().master(1, master_with_layer("Connector")).page(1, p).build()
}

#[test]
fn a_shape_with_no_list_of_its_own_is_on_no_layer_whatever_its_master_lists() {
    let pic = draw(&a_listed_and_an_unlisted_shape("1", "0"));
    assert!(pic.is_red(1.4, 1.4), "Connector hidden: the shape with no list of its own is drawn");
    assert!(pic.is_white(2.4, 1.4), "and the one that lists it is not");
    let pic = draw(&a_listed_and_an_unlisted_shape("0", "1"));
    assert!(pic.is_red(1.4, 1.4) && pic.is_red(2.4, 1.4), "Alpha hidden: both are drawn");
}

#[test]
fn a_layer_colour_is_not_laid_over_a_shape_whose_master_alone_lists_the_layer() {
    let p = named_layer(page(4.0, 4.0), 0, "Connector", "1")
        .row_cell("Layer", None, RowKey::Ix(0), "Color", "#00FF00")
        .row_cell("Layer", None, RowKey::Ix(0), "ColorTrans", "0")
        .shape(instance(10, 1.0))
        .shape(on("0", 2.0, "#FF0000"));
    let pic = draw(&base().master(1, master_with_layer("Connector")).page(1, p).build());
    assert!(pic.is_red(1.4, 1.4), "its own fill");
    assert!(pic.is_white(2.4, 1.4), "a control: the shape on the layer is filled white under the layer's colour");
}
