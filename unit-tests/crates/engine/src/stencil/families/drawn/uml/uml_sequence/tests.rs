//! UML Sequence (tests first): the fourteen masters, a lifeline's head and stem points, the messages' ends and patterns, a self message's loop, a combined
//! fragment's tag and its place as a container, the activation's fill (DD2 of the batch's notation spec), the lifelines' locked width and the search words. The catalogue's invariants
//! and the five per-stencil checks (`integration-tests/crates/engine/it/stencil/families/stencils2_uml_sequence.rs`) run on every master beside these.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::stencil::{MasterSpec, Role};
use crate::{Session, draw};

// ---- what the design lists ------------------------------------------------------------------------------------------------------------

/// The fourteen masters of UML Sequence in the order of the Shapes window (the Quick Shapes are its first four that are not lines): id, name, width and height
/// in inches, how many connection points, and whether the master is a line.
const MASTERS: [(&str, &str, f64, f64, usize, bool); 14] = [
    ("uml-sequence.lifeline", "Lifeline", 1.2, 3.0, 43, false),
    ("uml-sequence.actor-lifeline", "Actor Lifeline", 1.0, 3.0, 43, false),
    ("uml-sequence.activation", "Activation", 0.16, 1.0, 12, false),
    ("uml-sequence.fragment", "Combined Fragment", 3.0, 1.6, 12, false),
    ("uml-sequence.destruction", "Destruction", 0.3, 0.3, 4, false),
    ("uml-sequence.operand-separator", "Operand Separator", 3.0, 0.25, 4, false),
    ("uml-sequence.interaction-use", "Interaction Use", 2.4, 0.8, 12, false),
    ("uml-sequence.note", "Note", 1.4, 0.8, 4, false),
    ("uml-sequence.message", "Message", 1.5, 0.0, 0, true),
    ("uml-sequence.async-message", "Asynchronous Message", 1.5, 0.0, 0, true),
    ("uml-sequence.reply-message", "Reply Message", 1.5, 0.0, 0, true),
    ("uml-sequence.create-message", "Create Message", 1.5, 0.0, 0, true),
    ("uml-sequence.self-message", "Self Message", 0.6, 0.0, 0, true),
    ("uml-sequence.note-link", "Note Link", 1.5, 0.0, 0, true),
];

/// The twelve operators of a combined fragment, in the design's order.
const OPERATORS: [&str; 12] = ["alt", "opt", "loop", "par", "break", "critical", "neg", "assert", "strict", "seq", "ignore", "consider"];

fn master(id: &str) -> &'static MasterSpec {
    super::MASTERS.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))
}

/// A session with a new drawing.
fn session() -> Session {
    Session::with_test_document(crate::snap::blank_drawing()).unwrap()
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops a built-in master of a session's drawing at (x, y) and answers its `ID`.
fn put(s: &mut Session, id: &str, (x, y): (f64, f64)) -> u32 {
    let dropped = run(s, "shape.drop", json!({ "master": id, "page": 1, "x": x, "y": y }));
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

/// A page with the master dropped at (5, 5): the document, the page and the shape's `ID`.
fn dropped(spec: &MasterSpec) -> (Document, u32, u32) {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).unwrap().id;
    let info = draw::drop_shape(&mut doc, page, spec, 5.0, 5.0).unwrap();
    (doc, page, info.id)
}

/// What a cell of the shape reads, through its master.
fn cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<f64> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

fn number(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    cell(doc, page, id, name).unwrap_or_else(|| panic!("no number in {name} of shape {id}"))
}

/// The shown text of the fields of the text a shape shows, in order, and the characters between them: its own text, or when it has none its master shape's, as the renderer reads it. A
/// member of a group holds no text of its own until it is typed in, so its placeholder is its master's.
fn label(doc: &Document, page: u32, id: u32) -> (Vec<String>, String) {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = Resolver::new(doc);
    let text = doc
        .shape(&at)
        .unwrap()
        .text
        .clone()
        .or_else(|| res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape).and_then(|master| master.text.clone())));
    let (mut fields, mut chars) = (Vec::new(), String::new());
    for part in text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Chars(c) => chars.push_str(c),
            TextPart::Fld { text, .. } => fields.push(text.to_string()),
            _ => {}
        }
    }
    (fields, chars)
}

// ---- the catalogue of the design ------------------------------------------------------------------------------------------------------

// ---- lifelines ------------------------------------------------------------------------------------------------------------------------

#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the line ends, pattern and route are whole numbers from 0 to 30")]
fn each_message_has_the_end_and_pattern_of_6_1() {
    // The synchronous call a solid head (4), the asynchronous one and the reply and the create message an open one (3), the reply and the create message dashed (2),
    // every begin plain; the note link a dashed line with no end; the messages straight, and the self message not routed.
    let table: [(&str, (u8, u8, u8)); 6] = [
        ("uml-sequence.message", (0, 4, 1)),
        ("uml-sequence.async-message", (0, 3, 1)),
        ("uml-sequence.reply-message", (0, 3, 2)),
        ("uml-sequence.create-message", (0, 3, 2)),
        ("uml-sequence.self-message", (0, 4, 1)),
        ("uml-sequence.note-link", (0, 0, 2)),
    ];
    let mut s = session();
    let listed = run(&mut s, "stencil.open", json!({ "id": "uml-sequence" }));
    assert_eq!(listed["id"], "uml-sequence", "{listed}");
    let listing = run(&mut s, "stencil.list", json!({}));
    let stencil = listing["stencils"].as_array().unwrap().iter().find(|t| t["id"] == "uml-sequence").expect("the stencil is open now");
    for (id, (begin, end, pattern)) in table {
        let m = master(id);
        assert_eq!(m.look().map(|l| l.numbers()), Some((begin, end, pattern)), "{id}: the master's look");
        let entry = stencil["masters"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap();
        assert_eq!(entry["ends"], json!({ "begin": begin, "end": end, "pattern": pattern }), "{id}: what the listing gives the tile");
        // The instance inherits them: its own cells hold none, and what it reads is the master's.
        let (doc, page, shape) = dropped(m);
        let at = doc.find_shape(Owner::Page(page), shape).unwrap();
        assert!(doc.shape(&at).unwrap().sheet.cell("BeginArrow").is_none(), "{id}: no begin end of its own");
        assert!(doc.shape(&at).unwrap().sheet.cell("EndArrow").is_none(), "{id}: no end of its own");
        assert_eq!(number(&doc, page, shape, "BeginArrow") as u8, begin, "{id}: the begin end it reads");
        assert_eq!(number(&doc, page, shape, "EndArrow") as u8, end, "{id}: the end it reads");
        assert_eq!(cell(&doc, page, shape, "LinePattern").map_or(1, |p| p as u8), pattern, "{id}: the pattern it reads (a solid line holds none)");
        let route = number(&doc, page, shape, "ShapeRouteStyle") as u8;
        assert_eq!(route, if id == "uml-sequence.self-message" { 16 } else { 2 }, "{id}: straight, and the self message not routed");
    }
    assert!(master("uml-sequence.self-message").is_fixed_1d(), "the self message draws its own loop");
    for line in MASTERS.iter().filter(|m| m.5 && m.0 != "uml-sequence.self-message") {
        assert!(!master(line.0).is_fixed_1d(), "{}: an ordinary connector", line.0);
    }
}

// ---- the combined fragment and its tag ------------------------------------------------------------------------------------------------

/// The shape's members, in the order of the group.
fn members(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|m| m.id).collect()
}

#[test]
fn the_fragments_operator_field_shows_in_its_tag() {
    let mut s = session();
    let fragment = put(&mut s, "uml-sequence.fragment", (5.0, 5.0));
    let doc = s.document().unwrap();
    let parts = members(doc, 1, fragment);
    assert_eq!(parts.len(), 3, "the frame, the tag and the guard");
    let (tag, guard) = (parts[1], parts[2]);
    // A new fragment is an alt: the tag shows the field, which reads the group's Shape Data, and the guard is the last member, so that typing on the selected fragment goes to it.
    assert_eq!(label(doc, 1, tag), (vec!["alt".to_owned()], String::new()), "the tag shows the operator, as a field and not as typed text");
    assert_eq!(label(doc, 1, guard), (Vec::<String>::new(), "[condition]".to_owned()), "the guard is placeholder text");
    assert_eq!(number(doc, 1, fragment, "IsTextEditTarget"), 0.0, "typing goes to a member");
    let listed = run(&mut s, "shapedata.list", json!({ "id": fragment }));
    let field = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == "Operator").expect("an Operator field");
    assert_eq!((field["type_code"].clone(), field["value"].clone()), (json!(1), json!("alt")), "a fixed list that starts as alt");
    assert_eq!(field["format"], json!(OPERATORS.join(";")), "its twelve words, in the design's order");
    // Each of the twelve words reaches the tag.
    for word in OPERATORS {
        run(&mut s, "shapedata.set", json!({ "id": fragment, "row": "Operator", "value": word }));
        run(&mut s, "text.update_fields", json!({}));
        assert_eq!(label(s.document().unwrap(), 1, tag).0, [word], "the tag shows {word}");
    }
    // A word that is no item is refused in words, and the tag is what it was.
    let said = s.execute("shapedata.set", &json!({ "id": fragment, "row": "Operator", "value": "whenever" })).unwrap_err().to_string();
    assert!(said.contains("whenever") || said.contains("list"), "the words say why: {said}");
    assert_eq!(label(s.document().unwrap(), 1, tag).0, ["consider"]);
    // The tag's field is a formula of the group's Shape Data.
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), fragment).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    let tag_shape = master.shapes.get(0).unwrap().children.get(1).unwrap().clone();
    let formulas: Vec<String> = tag_shape
        .sheet
        .sections
        .iter()
        .filter(|sec| sec.name.as_str() == "Field")
        .flat_map(|sec| sec.rows.iter())
        .filter_map(|r| match &r.cells.get("Value")?.formula {
            FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(formulas, ["Sheet.5!Prop.Operator"]);
}

#[test]
fn a_fragment_is_a_container_that_takes_a_dropped_shape_and_moves_it_and_the_tag_stays_a_fixed_size() {
    let m = master("uml-sequence.fragment");
    assert!(matches!(m.dress().map(|d| d.role), Some(Role::Container { .. })), "a container master");
    let mut s = session();
    let fragment = put(&mut s, "uml-sequence.fragment", (5.0, 5.0));
    let info = run(&mut s, "container.info", json!({ "ids": [fragment] }));
    assert_eq!(info["containers"][0]["id"], fragment, "an instance of it is a container: {info}");
    // An activation dropped inside joins it, a shape outside does not.
    let inside = put(&mut s, "uml-sequence.activation", (5.0, 4.8));
    let outside = put(&mut s, "uml-sequence.activation", (9.5, 8.0));
    let info = run(&mut s, "container.info", json!({ "ids": [fragment] }));
    assert_eq!(info["containers"][0]["members"], json!([inside]), "{outside} is not a member: {info}");
    let before = draw::shape_corners(s.document().unwrap(), 1, inside).unwrap();
    run(&mut s, "shape.move", json!({ "ids": [fragment], "dx": 1.0, "dy": -0.5 }));
    let after = draw::shape_corners(s.document().unwrap(), 1, inside).unwrap();
    assert!(
        before.iter().zip(after.iter()).all(|(a, b)| (a.0 + 1.0 - b.0).abs() < 1e-6 && (a.1 - 0.5 - b.1).abs() < 1e-6),
        "a move of the fragment takes its member"
    );
    // Fit to Contents passes over a group (it is not resized to its members): the fragment is as big as it was.
    let was = draw::shape_frame(s.document().unwrap(), 1, fragment).unwrap();
    let fitted = run(&mut s, "container.fit", json!({ "ids": [fragment] }));
    assert_eq!(draw::shape_frame(s.document().unwrap(), 1, fragment).unwrap(), was, "a group is not resized by Fit to Contents: {fitted}");
    // A wider fragment keeps its tag 0.6 by 0.25 inch: the tag is a fixed size, whatever the frame.
    run(&mut s, "shape.resize", json!({ "id": fragment, "x": 3.0, "y": 3.5, "width": 6.0, "height": 2.4 }));
    let doc = s.document().unwrap();
    let tag = members(doc, 1, fragment)[1];
    assert!((number(doc, 1, tag, "Width") - 0.6).abs() < 1e-6 && (number(doc, 1, tag, "Height") - 0.25).abs() < 1e-6, "the tag is 0.6 by 0.25 inch");
    // The tag is at the frame's top left corner: its top left is the group's.
    let frame = draw::shape_frame(doc, 1, fragment).unwrap();
    let (left, top) = (frame.pin_x - frame.width / 2.0, frame.pin_y + frame.height / 2.0);
    let corners = draw::shape_corners(doc, 1, tag).unwrap();
    let (tag_left, tag_top) =
        (corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min), corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max));
    assert!(
        (tag_left - left).abs() < 1e-6 && (tag_top - top).abs() < 1e-6,
        "the tag's corner is the frame's: ({tag_left}, {tag_top}) for ({left}, {top})"
    );
}

// ---- the activation, the lifelines' width and the words -------------------------------------------------------------------------------

// ---- the lifeline's text --------------------------------------------------------------------------------------------------------------

// ---- hostile input ----------------------------------------------------------------------------------------------------------------------
