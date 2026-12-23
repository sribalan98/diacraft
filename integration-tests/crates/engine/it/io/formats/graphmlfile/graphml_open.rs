//! GraphML opens as an editable drawing through the actual engine file command.

use diacraft_doc::{Document, Owner, ShapeType, TextPart};
use diacraft_engine::{Session, draw::shape_frame};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

fn file(contents: &str) -> (Dir, String) {
    let dir = Dir::new();
    let path = dir.write("workshop.graphml", contents.as_bytes());
    (dir, path)
}

fn label(doc: &Document, sheet: u32) -> String {
    let path = doc.find_shape(Owner::Page(1), sheet).unwrap();
    doc.shape(&path)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(words) | TextPart::Fld { text: words, .. } => Some(words.as_ref()),
            _ => None,
        })
        .collect()
}

#[test]
fn graphml_opens_a_new_drawing_with_layout_glue_and_typed_node_data() {
    let (_fixture, path) = file(
        r#"<g:graphml xmlns:g="http://graphml.graphdrawing.org/xmlns">
       <g:key id="label" for="node" attr.name="label" attr.type="string"/>
       <g:key id="i" for="node" attr.name="Check count" attr.type="int"/>
       <g:key id="active" for="all" attr.name="Active" attr.type="boolean"><g:default>true</g:default></g:key>
       <g:graph id="Foundry" edgedefault="directed">
         <g:edge source="start" target="check" directed="false"/>
         <g:node id="start"><g:data key="label">Forge</g:data><g:data key="i">12</g:data></g:node>
         <g:node id="check"/>
       </g:graph>
    </g:graphml>"#,
    );
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    assert!(s.path().is_none(), "opening an import does not give the drawing the source file to overwrite");
    let doc = s.document().unwrap();
    assert_eq!(doc.title.as_ref(), "workshop");
    let page = doc.first_foreground_page().unwrap();
    assert_eq!(page.shapes.len(), 3);
    assert_eq!(label(doc, 1), "Forge");
    assert_eq!(label(doc, 2), "check");
    let a = shape_frame(doc, 1, 1).unwrap();
    let b = shape_frame(doc, 1, 2).unwrap();
    assert_ne!((a.pin_x, a.pin_y), (b.pin_x, b.pin_y));
    let glue: Vec<_> = page.connects.iter().map(|link| (link.from_sheet, link.to_sheet)).collect();
    assert_eq!(glue, [(3, 1), (3, 2)]);
    assert_eq!(page.shapes.get(2).unwrap().sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "0");
    let fields = crate::draw::data::shapedata::fields(&mut s, 1);
    assert!(fields.iter().any(|f| f["label"] == "Check count" && f["type_code"] == 2));
    assert!(fields.iter().any(|f| f["label"] == "Active" && f["type_code"] == 3));
}

#[test]
fn graphml_keeps_authored_geometry_a_container_and_an_edge_out_of_it() {
    let (_fixture, path) = file(
        r##"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:z="http://www.yworks.com/xml/graphml">
       <key id="n" for="node" yfiles.type="nodegraphics"/><key id="e" for="edge" yfiles.type="edgegraphics"/>
       <graph edgedefault="directed">
          <node id="group">
             <data key="n"><z:GroupNode><z:Geometry x="-74" y="-49" width="160" height="120"/><z:NodeLabel>Room</z:NodeLabel></z:GroupNode></data>
             <graph edgedefault="undirected"><node id="source">
                <data key="n"><z:ShapeNode><z:Geometry x="-54" y="-16" width="72" height="36"/>
                   <z:Fill color="#AA5511" transparent="false"/><z:NodeLabel fontSize="13" textColor="#224466">Check</z:NodeLabel>
                   <z:Shape type="diamond"/>
                </z:ShapeNode></data>
             </node></graph>
          </node>
          <node id="finish">
             <data key="n"><z:ShapeNode><z:Geometry x="175" y="46" width="60" height="40"/>
                 <z:Shape type="ellipse"/><z:NodeLabel>Finish</z:NodeLabel>
             </z:ShapeNode></data>
          </node>
          <edge source="source" target="finish"><data key="e"><z:PolyLineEdge>
             <z:Path sx="3" sy="2" tx="0" ty="0"><z:Point x="83" y="14"/><z:Point x="120" y="62"/></z:Path>
             <z:LineStyle color="#334455" type="dashed" width="2"/><z:Arrows source="none" target="standard"/><z:EdgeLabel>Dispatch</z:EdgeLabel>
          </z:PolyLineEdge></data></edge>
       </graph>
    </graphml>"##,
    );
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap();
    let group = page.shapes.get(0).unwrap();
    assert_eq!(group.kind, ShapeType::Shape);
    let held = run(&mut s, "container.info", json!({"page": 1, "ids": [1]}));
    assert_eq!(held["containers"][0]["members"], json!([2]), "{held}");
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap();
    assert_eq!(label(doc, 2), "Check");
    assert_eq!(label(doc, 3), "Finish");
    assert_eq!(label(doc, 4), "Dispatch");
    let inside = shape_frame(doc, 1, 2).unwrap();
    assert!((inside.width - 1.0).abs() < 1e-6 && (inside.height - 0.5).abs() < 1e-6);
    let glue: Vec<_> = page.connects.iter().map(|link| (link.from_sheet, link.to_sheet)).collect();
    assert_eq!(glue, [(4, 2), (4, 3)]);
    let path = crate::draw::shapes::edit::route(doc, 4);
    assert_eq!(path.len(), 4, "two authored bends and two glued endpoints: {path:?}");
    assert!((path[2].0 - path[1].0 - 37.0 / 72.0).abs() < 1e-6);
    assert!((path[2].1 - path[1].1 + 48.0 / 72.0).abs() < 1e-6);
    // The connector stays glued to the member, not to the container's box or to a frozen path.
    run(&mut s, "shape.move", json!({"page": 1, "ids": [1], "dx": 0.7, "dy": 0.0}));
    let moved = crate::draw::shapes::edit::route(s.document().unwrap(), 4);
    assert!((moved.first().unwrap().0 - path.first().unwrap().0 - 0.7).abs() < 1e-6, "{moved:?}");
    // The other end is glued to the whole of its shape, which did not move: it is still on that shape's side.
    assert!((moved.last().unwrap().0 - path.last().unwrap().0).abs() < 0.01, "{moved:?}");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [3], "dx": 0.4, "dy": 0.0}));
    let moved_end = crate::draw::shapes::edit::route(s.document().unwrap(), 4);
    assert!((moved_end.last().unwrap().0 - moved.last().unwrap().0 - 0.4).abs() < 1e-6, "{moved_end:?}");
}
