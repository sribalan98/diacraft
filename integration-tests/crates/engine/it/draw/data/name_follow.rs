//! A formula that reads an instance with no name of its own by its master's stem and its `ID` (`Disc.7!`, step 3) follows that instance where its `ID` changes:
//! Change Shape, Duplicate, Move to Page. A rename of the master leaves the `NameU` the stem comes from.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::Dir;
use crate::{check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The cells of a shape `width` wide.
fn frame(width: f64) -> String {
    format!(
        r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="{width}"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#
    )
}

/// A drawing of the master "Disc" (`ID` 1) and, on page 1, an instance of it with `ID` 7 that has no name of its own, 3 wide, and a shape named "Reader", `ID` 8, whose `Angle` is
/// `reader`, a formula, with the value 3.
fn nameless(dir: &Dir, reader: &str) -> Session {
    let master = shape_with(5, r#" Type="Shape""#, &frame(2.0));
    let instance = shape_with(7, r#" Type="Shape" Master="1""#, &frame(3.0));
    let reading = shape_with(8, r#" NameU="Reader" Name="Reader" Type="Shape""#, &format!(r#"{}<Cell N="Angle" V="3" F="{reader}"/>"#, frame(1.0)));
    let built = VsdxBuilder::new()
        .master(MasterSpec::new(1, "Disc").shapes(&master))
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{instance}{reading}")))
        .page(PageSpec::new(2, "Page-2"))
        .build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("nameless.vsdx", &built) }));
    s
}

fn set(s: &mut Session, page: u32, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": formula}));
}

/// The formula of `Angle` of shape `id` of page `page`.
fn angle_formula(s: &Session, page: u32, id: u32) -> String {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    match &shape.sheet.cell("Angle").unwrap().formula {
        FormulaSlot::Local(f) => f.source.to_string(),
        other => panic!("shape {id}: Angle holds {other:?}"),
    }
}

fn angle(s: &Session, page: u32, id: u32) -> f64 {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    shape.sheet.cell("Angle").unwrap().value.as_ref().and_then(|v| v.number()).unwrap()
}

fn ids_of(answer: &serde_json::Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn a_reader_of_an_instance_with_no_name_reads_it_by_its_masters_stem_and_its_id() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.7!Width");
    set(&mut s, 1, 7, "Width", "5");
    assert!(near(angle(&s, 1, 8), 5.0), "{}", angle(&s, 1, 8));
    check_session(&s).unwrap();
}

#[test]
fn a_reader_of_an_instance_with_no_name_follows_it_when_change_shape_gives_it_a_new_id() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.7!Width");
    let r = run(&mut s, "shape.change", json!({"ids": [7], "master": "ellipse"}));
    let new = u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap();
    assert_ne!(new, 7);
    assert_eq!(angle_formula(&s, 1, 8), format!("Sheet.{new}!Width"));
    set(&mut s, 1, new, "Width", "2.5");
    assert!(near(angle(&s, 1, 8), 2.5), "the reader follows the changed shape: {}", angle(&s, 1, 8));
    check_session(&s).unwrap();
}

#[test]
fn the_copy_of_a_reader_and_its_instance_reads_the_copy() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.7!Width");
    let copies = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [7, 8]})));
    let (copied, reader) = (copies[0], copies[1]);
    assert_eq!(angle_formula(&s, 1, reader), format!("Sheet.{copied}!Width"));
    set(&mut s, 1, copied, "Width", "9");
    assert!(near(angle(&s, 1, reader), 9.0), "the copy's reader follows the copy: {}", angle(&s, 1, reader));
    // The original reader still reads the original.
    assert_eq!(angle_formula(&s, 1, 8), "Disc.7!Width");
    set(&mut s, 1, 7, "Width", "4");
    assert!(near(angle(&s, 1, 8), 4.0), "{}", angle(&s, 1, 8));
    assert!(near(angle(&s, 1, reader), 9.0), "{}", angle(&s, 1, reader));
    check_session(&s).unwrap();
}

#[test]
fn the_copy_on_another_page_of_a_reader_and_its_instance_reads_the_copy() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.7!Width");
    let copies = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": 2, "ids": [7, 8], "copy": true})));
    let (copied, reader) = (copies[0], copies[1]);
    assert_eq!(angle_formula(&s, 2, reader), format!("Sheet.{copied}!Width"));
    set(&mut s, 2, copied, "Width", "9");
    assert!(near(angle(&s, 2, reader), 9.0), "{}", angle(&s, 2, reader));
    assert_eq!(angle_formula(&s, 1, 8), "Disc.7!Width");
    check_session(&s).unwrap();
}

#[test]
fn a_reader_of_a_name_that_is_not_an_instance_with_no_name_is_copied_as_it_was() {
    // `Disc.9` reads no instance of this drawing: the text is not changed.
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.9!Width");
    let copies = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [7, 8]})));
    assert_eq!(angle_formula(&s, 1, copies[1]), "Disc.9!Width");
    check_session(&s).unwrap();
}

#[test]
fn a_rename_of_the_master_leaves_the_name_an_instance_with_no_name_is_read_by() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Disc.7!Width");
    run(&mut s, "master.rename", json!({"master": 1, "name": "Wheel"}));
    let d = doc(&s);
    let master = d.masters.iter().find(|m| m.id == 1).unwrap();
    assert_eq!(master.name.as_deref(), Some("Wheel"));
    assert_eq!(master.name_u.as_deref(), Some("Disc"), "the NameU is the stem `Disc.7!` is read by");
    set(&mut s, 1, 7, "Width", "5");
    assert!(near(angle(&s, 1, 8), 5.0), "the reader still reads the instance: {}", angle(&s, 1, 8));
    check_session(&s).unwrap();
}

#[test]
fn a_rename_of_a_master_that_no_formula_reads_a_shape_by_the_stem_of_writes_both_names_as_before() {
    let dir = Dir::new();
    let mut s = nameless(&dir, "Reader!Width");
    run(&mut s, "master.rename", json!({"master": 1, "name": "Wheel"}));
    let d = doc(&s);
    let master = d.masters.iter().find(|m| m.id == 1).unwrap();
    assert_eq!((master.name.as_deref(), master.name_u.as_deref()), (Some("Wheel"), Some("Wheel")));
}

/// A drawing of a shape named `name`, `ID` 7, 3 wide, and a shape named "Reader", `ID` 8, whose `Angle` reads it by that name (`<name>!Width`), with the value 3.
fn reader_of(dir: &Dir, name: &str) -> Session {
    let named = shape_with(7, &format!(r#" NameU="{name}" Name="{name}" Type="Shape""#), &frame(3.0));
    let reading =
        shape_with(8, r#" NameU="Reader" Name="Reader" Type="Shape""#, &format!(r#"{}<Cell N="Angle" V="3" F="{name}!Width"/>"#, frame(1.0)));
    let built = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&format!("{named}{reading}"))).build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("reader.vsdx", &built) }));
    s
}

#[test]
fn a_duplicated_pair_reads_by_a_name_with_points_as_it_does_by_a_name_without() {
    // A reference by name is kept in a copy and goes on naming what it named: the first shape of that name, here the original, for a plain name and for one with points.
    for name in ["Box", "A.B", "Big disc.v2"] {
        let dir = Dir::new();
        let mut s = reader_of(&dir, name);
        let copies = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [7, 8]})));
        let (copied, reader) = (copies[0], copies[1]);
        assert_eq!(angle_formula(&s, 1, reader), format!("{name}!Width"), "{name}");
        set(&mut s, 1, copied, "Width", "9");
        set(&mut s, 1, 7, "Width", "4");
        assert!(near(angle(&s, 1, 8), 4.0), "{name}: {}", angle(&s, 1, 8));
        assert!(near(angle(&s, 1, reader), 4.0), "{name}: the copy's reader names what it named: {}", angle(&s, 1, reader));
        check_session(&s).unwrap();
    }
}
