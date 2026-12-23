//! The electrical engineering family through the commands a person and a program use: a sample of each look class in each stencil dropped with its size, its points
//! and the ways they face, its `Label` row and its label under the symbol, and its menu; a drop turned as its spec reads it; a figure that follows its Shape Data.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::Session;
use crate::stencil::family_engineering_electrical::fixtures::all;
use crate::stencil::family_engineering_electrical::look::{Class, Ee, Words};
use crate::stencil::family_general::figure::leaving;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn blank() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    s
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn drop(s: &mut Session, master: &str) -> u32 {
    let page = page(s);
    let stencil = master.split('.').next().unwrap();
    let answer = run(s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": 4.0, "y": 4.0, "page": page }));
    assert!(answer.get("opens").is_none(), "{master}: a drop by program opens nothing: {answer}");
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A cell of shape `id` (or of its member at `member`), worked out.
fn number(doc: &Document, page: u32, id: u32, member: Option<u32>, addr: &CellAddr) -> Option<f64> {
    let mut at = doc.find_shape(Owner::Page(page), id)?;
    if let Some(k) = member {
        at = at.child(k);
    }
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The text a shape shows: its characters with each field's text where the field sits.
fn shown(doc: &Document, page: u32, id: u32) -> String {
    let view = crate::draw::shown_text_view(doc, page, id).unwrap();
    let mut out: Vec<char> = view.chars.chars().collect();
    for field in view.fields.iter().rev() {
        let at = field.at.min(out.len());
        out.splice(at..at, field.text.chars());
    }
    out.into_iter().collect()
}

/// The first master of each look class in each stencil.
fn samples() -> Vec<&'static Ee> {
    let mut seen: Vec<(&str, Class)> = Vec::new();
    let mut out = Vec::new();
    for ee in all() {
        let stencil = ee.facts.id.split('.').next().unwrap();
        if !seen.contains(&(stencil, ee.look.class)) {
            seen.push((stencil, ee.look.class));
            out.push(ee);
        }
    }
    out
}

#[test]
fn a_sample_of_each_look_class_in_each_stencil_drops_with_its_size_points_label_and_menu() {
    let samples = samples();
    assert!(samples.iter().filter(|e| e.look.class == Class::Own).count() >= 15, "an own drawing in most stencils");
    for ee in samples {
        let f = &ee.facts;
        let mut s = blank();
        let id = drop(&mut s, f.id);
        let p = page(&s);
        let doc = s.document().unwrap().clone();
        let frame = crate::draw::shape_frame(&doc, p, id).unwrap();
        if !ee.one_d() {
            assert!((frame.width - f.metric_mm.0 / 25.4).abs() < 1e-6 && (frame.height - f.metric_mm.1 / 25.4).abs() < 1e-6, "{}: {frame:?}", f.id);
        }
        let points = crate::draw::connection_points(&doc, p, id);
        assert_eq!(points.len(), f.points.len(), "{}: points", f.id);
        for (k, mark) in f.points.iter().enumerate() {
            let row = RowKey::Ix(u32::try_from(k).unwrap());
            let dx = number(&doc, p, id, None, &CellAddr::in_row("Connection", None, row.clone(), "DirX")).unwrap_or(0.0);
            let dy = number(&doc, p, id, None, &CellAddr::in_row("Connection", None, row, "DirY")).unwrap_or(0.0);
            let (wx, wy) = leaving(mark.arrival);
            assert!((dx - wx).abs() < 1e-6 && (dy - wy).abs() < 1e-6, "{}: point {} faces ({dx}, {dy}), want ({wx}, {wy})", f.id, k + 1);
        }
        let fields = run(&mut s, "shapedata.list", json!({ "id": id, "hidden": true }));
        let label = fields["fields"].as_array().unwrap().iter().find(|r| r["label"] == "Label").map(|r| r["value"].as_str().unwrap_or("").to_owned());
        if ee.look.words == Words::Label {
            let want = ee.look.label.unwrap_or("");
            assert_eq!(label.as_deref(), Some(want), "{}: the Label row", f.id);
            let holder = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap().children.iter().next_back().map_or(id, |m| m.id);
            assert_eq!(shown(&doc, p, holder), want, "{}: the label under the symbol", f.id);
        }
        let menu = run(&mut s, "shape.actions", json!({ "id": id }));
        let got: Vec<&str> = menu["items"].as_array().unwrap().iter().filter_map(|i| i["label"].as_str()).collect();
        let want: Vec<&str> = f.actions.iter().map(|a| a.label).collect();
        assert_eq!(&got[..want.len().min(got.len())], &want[..], "{}: the menu", f.id);
    }
}

#[test]
fn a_label_follows_its_row_when_the_row_is_edited() {
    // A shape's own field follows its row at once; a group's label is its last member's field, which `text.update_fields` works out again.
    for (master, group) in [("ee-fundamental-items.capacitor", false), ("ee-fundamental-items.resistor", true)] {
        let mut s = blank();
        let id = drop(&mut s, master);
        run(&mut s, "shapedata.set", json!({ "id": id, "row": "Label", "value": "R7" }));
        if group {
            run(&mut s, "text.update_fields", json!({}));
        }
        let doc = s.document().unwrap();
        let p = page(&s);
        let holder = doc.find_shape(Owner::Page(p), id).and_then(|at| doc.shape(&at)).unwrap().children.iter().next_back().map_or(id, |m| m.id);
        assert_eq!(shown(doc, p, holder), "R7", "{master}");
    }
}

#[test]
fn a_master_the_spec_turns_on_drop_drops_turned_with_its_text_level() {
    for ee in all().filter(|e| e.look.angle_deg != 0.0).take(12) {
        let mut s = blank();
        let id = drop(&mut s, ee.facts.id);
        let doc = s.document().unwrap();
        let p = page(&s);
        let angle = number(doc, p, id, None, &CellAddr::direct("Angle")).unwrap();
        assert!((angle - ee.look.angle_deg.to_radians()).abs() < 1e-9, "{}: turned {angle}", ee.facts.id);
        if ee.look.level_text {
            let text = number(doc, p, id, None, &CellAddr::direct("TxtAngle")).unwrap();
            assert!((text + angle).abs() < 1e-9, "{}: the text stays level", ee.facts.id);
        }
    }
}

/// A look at the family's figures (not a check): each stencil's masters dropped on a page in a grid, the page exported to a PNG in the folder `B13_PICTURES` names.
#[test]
#[ignore = "writes pictures of the family's figures to B13_PICTURES, for a person to look at"]
#[expect(clippy::cast_precision_loss, reason = "a stencil's figure count is small, exact in f64")]
fn pictures() {
    let dir = std::env::var("B13_PICTURES").expect("B13_PICTURES names the folder to write to");
    let only = std::env::var("B13_ONLY").ok();
    let stencils: Vec<&str> = {
        let mut v: Vec<&str> = all().map(|e| e.facts.id.split('.').next().unwrap()).collect();
        v.dedup();
        v
    };
    for stencil in stencils {
        if only.as_deref().is_some_and(|o| !stencil.contains(o)) {
            continue;
        }
        let mut s = blank();
        let p = page(&s);
        let masters: Vec<_> = all().filter(|m| m.facts.id.starts_with(&format!("{stencil}."))).collect();
        let columns = 6;
        for (n, m) in masters.iter().enumerate() {
            let (col, row) = (n % columns, n / columns);
            let x = 0.8 + 1.3 * col as f64;
            let y = 11.0 - 1.05 * row as f64;
            let answer = run(&mut s, "shape.drop", json!({ "stencil": stencil, "master": m.facts.id, "x": x, "y": y, "page": p }));
            let id = answer["id"].as_u64().unwrap();
            if !m.one_d() {
                let (w, h) = (m.facts.metric_mm.0 / 25.4, m.facts.metric_mm.1 / 25.4);
                let k = 0.6 / w.max(h).max(0.05);
                let (width, height) = (w * k, h * k);
                let sized = json!({ "id": id, "page": p, "x": x - width / 2.0, "y": y - height / 2.0, "width": width, "height": height });
                // A figure a lock keeps at its size stands as dropped, and is said so for the person who looks.
                if let Err(why) = s.execute("shape.resize", &sized) {
                    eprintln!("{}: {why}", m.facts.id);
                }
            }
        }
        let path = format!("{dir}/{stencil}.png");
        run(&mut s, "file.export", json!({ "path": path, "dpi": 200 }));
    }
}
