//! How a shape follows the group it is in (`ResizeMode`), in a new `.odg`.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::assert_new_file_clean;
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::Dir;

fn in_group(s: &mut Session, id: u64) -> Value {
    run(s, "shape.behavior", json!({ "ids": [id] }))["shapes"][0]["in_group"].clone()
}

/// A shape that a person said only moves with its group, and one that scales with it, do so after the file is opened again.
#[test]
fn how_a_shape_follows_its_group_is_kept_in_a_new_odg() {
    let mut s = pinned();
    let words = ["group", "reposition", "scale"];
    let shapes = words.map(|word| {
        let id = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 }))["id"].as_u64().unwrap();
        run(&mut s, "shape.set_behavior", json!({ "ids": [id], "in_group": word }));
        id
    });
    assert_eq!(shapes.map(|id| in_group(&mut s, id)), words.map(|word| json!(word)));
    let dir = Dir::new();
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(shapes.map(|id| in_group(&mut back, id)), words.map(|word| json!(word)), "{saved}");
    assert_new_file_clean(&saved, "the save");
}

/// A shape that goes back to what its group says keeps that, though its master says another way.
#[test]
fn a_shape_that_follows_its_group_against_its_master_does_so_in_a_new_odg() {
    let frame = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#;
    let outline = concat!(
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row>"#,
        r#"<Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#
    );
    let master = format!(r#"<Shape ID="5" Type="Shape">{frame}<Cell N="ResizeMode" V="1"/>{outline}</Shape>"#);
    let instance = |id: u32, own: &str| format!(r#"<Shape ID="{id}" Type="Shape" Master="7">{frame}{own}</Shape>"#);
    let shapes = instance(1, r#"<Cell N="ResizeMode" V="0"/>"#) + &instance(2, "");
    let page = PageSpec::new(1, "One").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&shapes);
    let dir = Dir::new();
    dir.write("a.vsdx", &VsdxBuilder::new().master(MasterSpec::new(7, "Plate").shapes(&master)).page(page).build());
    let mut s = opened(&dir.path("a.vsdx"));
    let said = [in_group(&mut s, 1), in_group(&mut s, 2)];
    assert_eq!(said, [json!("group"), json!("reposition")], "the first shape says it itself, the second has its master's");
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!([in_group(&mut back, 1), in_group(&mut back, 2)], said, "{saved}");
}
