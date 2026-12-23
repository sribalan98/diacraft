//! Paste of a shape that keeps a relationship of its page in markup no field of the drawing holds: it is pasted on that page only, as a picture is, since on another page
//! its id would name another row, or none.

use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::json;

use crate::support::odg_build::Dir;
use crate::{check_session, run, snapshot};

/// Two pages, each with a shape of `Type` `Shape` that keeps an object under the id `rId1` and a box. The two objects are two parts.
fn two_pages_with_kept_objects() -> Vec<u8> {
    let kept = r#"<Shape ID="7" Type="Shape"><Cell N="PinX" V="6"/><Cell N="PinY" V="3"/><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let shapes = format!("{}{kept}", shape(6, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>"#));
    let page = |id: u32| {
        PageSpec::new(id, &format!("P{id}")).shapes(&shapes).rel("rId1", &format!("{OD}oleObject"), &format!("../embeddings/oleObject{id}.bin"))
    };
    let object = |parts: Pkg, id: u32| {
        let ty = "application/vnd.openxmlformats-officedocument.oleObject";
        parts.part(&format!("{DIR}/embeddings/oleObject{id}.bin"), ty, format!("object {id}").into_bytes())
    };
    VsdxBuilder::new().page(page(1)).page(page(2)).with(object(object(Pkg::new(), 1), 2)).build()
}

#[test]
fn a_shape_that_keeps_an_object_as_markup_is_pasted_on_its_page_and_refused_on_another() {
    let dir = Dir::new();
    let path = dir.path("kept.vsdx");
    std::fs::write(&path, two_pages_with_kept_objects()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "edit.copy", json!({ "ids": [6, 7], "page": 1 }));
    let before = snapshot(&s);
    let refused = s.execute("edit.paste", &json!({ "page": 2 })).expect_err("the object of page 1 is no object of page 2");
    assert!(refused.to_string().contains("a picture belongs to the page it is on"), "{refused}");
    assert!(snapshot(&s) == before, "a paste that is refused changes nothing");
    // The box alone goes there, and the two of them go on their own page.
    run(&mut s, "edit.copy", json!({ "ids": [6], "page": 1 }));
    run(&mut s, "edit.paste", json!({ "page": 2 }));
    run(&mut s, "edit.copy", json!({ "ids": [6, 7], "page": 1 }));
    run(&mut s, "edit.paste", json!({ "page": 1 }));
    let shapes: Vec<usize> = s.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect();
    assert_eq!(shapes, [4, 3]);
    check_session(&s).unwrap();
}
