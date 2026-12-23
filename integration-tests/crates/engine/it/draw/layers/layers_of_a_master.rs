//! **A shape with no `LayerMember` cell of its own is on no layer**, whatever its master lists:
//! the cell is not taken from the master, so `sheet.cell` reads it empty, and the drawing that is saved as a picture or printed goes by that.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_picture::readback;
use crate::{blank_session, run};

/// A square 1 inch each way, centred on its pin.
fn square(mut shape: ShapeBuilder) -> ShapeBuilder {
    for (i, (kind, x, y)) in
        [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 1.0, 1.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)].into_iter().enumerate()
    {
        let key = RowKey::Ix(u32::try_from(i).unwrap());
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind);
        shape =
            shape.row_cell("Geometry", Some(0), key.clone(), "X", &f64::to_string(&x)).row_cell("Geometry", Some(0), key, "Y", &f64::to_string(&y));
    }
    shape.cell("Width", "1").cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5")
}

/// An instance of the master at `(x, 4)`, filled with `colour` and saying `text`, with the list `layers` of its own, or none of its own.
fn instance(id: u32, x: f64, colour: &str, text: &str, layers: Option<&str>) -> ShapeBuilder {
    let shape = ShapeBuilder::new(id).master(1).cell("PinX", &x.to_string()).cell("PinY", "4").cell("FillForegnd", colour).text(text);
    match layers {
        Some(layers) => shape.cell("LayerMember", layers),
        None => shape,
    }
}

/// A page with the layers `Alpha` (0) and `Connector` (1) and two shapes of a master that lists `Connector`: shape 1, "First", green, lists it itself, and shape 2,
/// "Second", blue, holds no list of its own.
fn drawing() -> Session {
    let layer = |page: PageBuilder, ix: u32, name: &str| {
        let key = RowKey::Ix(ix);
        ["Name", "NameUniv"]
            .into_iter()
            .fold(page, |page, cell| page.row_cell("Layer", None, key.clone(), cell, name))
            .row_cell("Layer", None, key.clone(), "Status", "0")
            .row_cell("Layer", None, key.clone(), "Visible", "1")
            .row_cell("Layer", None, key, "Print", "1")
    };
    let master = MasterBuilder::new()
        .row_cell("Layer", None, RowKey::Ix(0), "NameUniv", "Connector")
        .row_cell("Layer", None, RowKey::Ix(0), "Status", "0")
        .shape(square(ShapeBuilder::new(5)).cell("LayerMember", "0"));
    let page = layer(layer(PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5"), 0, "Alpha"), 1, "Connector")
        .shape(instance(1, 2.0, "#00FF00", "First", Some("1")))
        .shape(instance(2, 6.0, "#0000FF", "Second", None));
    let built: Document = DocBuilder::new()
        .root(|r| r.cell("LinePattern", "1").cell("LineColor", "0").cell("LineWeight", "0.01").cell("FillPattern", "1").cell("FillForegnd", "1"))
        .master(1, master)
        .page(1, page)
        .build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    s
}

fn layer_set(s: &mut Session, params: Json) {
    run(s, "layer.set", params);
}

#[test]
fn a_cell_of_the_layers_is_not_taken_from_the_master() {
    let mut s = drawing();
    let cell = run(&mut s, "sheet.cell", json!({"id": 2, "page": 1, "cell": "LayerMember"}));
    assert_eq!((cell["shown"].as_str(), cell["from"].is_null()), (Some(""), true), "{cell}");
    let listed = run(&mut s, "layer.list", json!({"page": 1}));
    let count = |name: &str| listed["layers"].as_array().unwrap().iter().find(|l| l["name"] == name).and_then(|l| l["shapes"].as_u64());
    assert_eq!((count("Alpha"), count("Connector")), (Some(0), Some(1)), "{listed}");
}

#[test]
fn a_picture_of_a_page_holds_a_shape_with_no_list_of_its_own_whichever_layer_is_hidden() {
    let dir = std::env::temp_dir().join(format!("layers-of-a-master-picture-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = drawing();
    let svg = |s: &mut Session, name: &str| {
        let path = dir.join(name);
        run(s, "file.export", json!({"path": path.to_str().unwrap(), "page": 1}));
        std::fs::read_to_string(path).unwrap()
    };
    layer_set(&mut s, json!({"layer": "Connector", "visible": false}));
    let picture = svg(&mut s, "connector.svg");
    assert_eq!((picture.contains("#00ff00"), picture.contains("#0000ff")), (false, true), "Connector hidden");
    layer_set(&mut s, json!({"layer": "Connector", "visible": true}));
    layer_set(&mut s, json!({"layer": "Alpha", "visible": false}));
    let picture = svg(&mut s, "alpha.svg");
    assert_eq!((picture.contains("#00ff00"), picture.contains("#0000ff")), (true, true), "Alpha hidden");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_print_holds_a_shape_with_no_list_of_its_own_when_the_layer_of_its_master_does_not_print() {
    let dir = std::env::temp_dir().join(format!("layers-of-a-master-print-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = drawing();
    layer_set(&mut s, json!({"layer": "Connector", "print": false}));
    let path = dir.join("print.pdf");
    run(&mut s, "file.print", json!({"path": path.to_str().unwrap(), "page": 1}));
    let text: String = readback::read(&std::fs::read(path).unwrap()).glyphs.iter().map(|g| g.text.as_str()).collect();
    assert_eq!((text.contains("First"), text.contains("Second")), (false, true), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_locked_layer_of_its_master_holds_nothing_back_from_a_shape_with_no_list_of_its_own() {
    let mut s = drawing();
    layer_set(&mut s, json!({"layer": "Connector", "lock": true}));
    let picked = run(&mut s, "select.by_region", json!({"rect": [-20.0, -20.0, 30.0, 30.0]}));
    assert_eq!((picked["ids"].clone(), picked["locked"].as_u64()), (json!([2]), Some(1)), "{picked}");
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 0.0}));
    let refused = s.execute("shape.move", &json!({"ids": [1], "dx": 1.0, "dy": 0.0}));
    assert!(refused.is_err(), "the shape that lists the locked layer itself");
}
