//! A group that draws its figure and its words in front of its members keeps them in front in a `.drawio` file, on a front cell that is read back as the group's own
//! (vector V88).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, Shape, ShapeType, SheetRef, TextPart};
use diacraft_engine::draw::{shape_corners, text_block_place};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::{Shape as _, Size};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{
    attr, box_geometry, boxed, cell, flag, letter, one_page, reader_classes, rect, reopen, save, style_of,
};
use crate::{blank_session, for_a_sweep, run};

/// The most masters dropped on one page: a command reads the whole page, so one page of all of them takes the square of their number.
const MASTERS_A_PAGE: usize = 40;

/// The group: 1.2 by 0.8 in, 1 in from the page's left and top, its own box lined with no fill, the text "Class", holding a filled rectangle of its own size.
fn group() -> ShapeBuilder {
    let outline = flag(box_geometry(boxed(1, 1.6, 9.6, 1.2, 0.8).group().text("Class"), 1.2, 0.8), 0, "NoFill");
    outline.child(rect(2, 0.6, 0.4, 1.2, 0.8))
}

/// The drawing of a page that holds `group`, saved.
fn saved(group: ShapeBuilder) -> String {
    save(&one_page(letter().shape(group))).0
}

/// The number of a `mxGeometry` attribute of `element`, 0 when it is not written.
fn geometry(element: &str, name: &str) -> f64 {
    let at = element.find("<mxGeometry").map_or(element, |at| &element[at..]);
    attr(at, name).and_then(|value| value.parse().ok()).unwrap_or(0.0)
}

/// The box of cell `id` as `[x, y, width, height]`.
fn frame(xml: &str, id: &str) -> [f64; 4] {
    ["x", "y", "width", "height"].map(|name| geometry(cell(xml, id), name))
}

/// The text of `shape`.
fn words(shape: &Shape) -> String {
    let parts = shape.text.as_deref().map(|text| text.parts.iter());
    parts.into_iter().flatten().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect()
}

/// The only top-level shape of the first page of `doc`.
fn top(doc: &Document) -> &Shape {
    let shapes: Vec<&Shape> = doc.first_foreground_page().expect("a page").shapes.iter().map(|shape| &**shape).collect();
    assert_eq!(shapes.len(), 1, "one shape");
    shapes[0]
}

/// What the reopened group of `xml` holds: its kind, its members, its words, its Geometry sections and its local `DisplayMode`.
fn held(xml: &str) -> (bool, usize, String, usize, Option<f64>) {
    let doc = reopen(xml);
    let group = top(&doc);
    let sections = group.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    let mode = group.sheet.cell("DisplayMode").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    (group.kind == ShapeType::Group, group.children.len(), words(group), sections, mode)
}

/// The group as it was made: one member, its words in front of it, its box.
fn kept(words: &str) -> (bool, usize, String, usize, Option<f64>) {
    (true, 1, words.to_owned(), 1, Some(2.0))
}

/// The group's cell holds no words, the front cell follows its member with the outline and the words, and they are read back as the group's own.
#[test]
fn a_group_drawn_over_its_members_is_written_with_a_front_cell_and_read_back_as_it_was() {
    let xml = saved(group());
    let at = |id: &str| xml.find(&format!(" id=\"{id}\"")).unwrap_or_else(|| panic!("no cell {id}: {xml}"));
    assert!(at("s1") < at("s2") && at("s2") < at("s1_front"), "{xml}");
    assert!(style_of(&xml, "s1").starts_with("group;"), "{xml}");
    assert_eq!(attr(cell(&xml, "s1"), "value").unwrap_or_default(), "", "{xml}");
    assert_eq!(frame(&xml, "s1"), [100.0, 100.0, 120.0, 80.0], "{xml}");
    let front = cell(&xml, "s1_front");
    assert_eq!(
        (attr(front, "parent").as_deref(), attr(front, "vertex").as_deref(), attr(front, "connectable").as_deref()),
        (Some("s1"), Some("1"), Some("0")),
        "{front}"
    );
    assert_eq!(frame(&xml, "s1_front"), [0.0, 0.0, 120.0, 80.0], "{front}");
    assert_eq!(attr(front, "value").as_deref(), Some("Class"), "{front}");
    assert!(!style_of(&xml, "s1_front").contains("strokeColor=none"), "{front}");
    assert_eq!(held(&xml), kept("Class"), "{xml}");
    assert!(reader_classes(&xml).is_empty(), "{:?}", reader_classes(&xml));
    let again = save(&reopen(&xml)).0;
    let cells = again.matches("<mxCell id=\"s").count();
    assert_eq!(cells, 3, "{again}");
    assert_eq!(attr(cell(&again, "s1_front"), "value").as_deref(), Some("Class"), "{again}");
}

/// A turned group gives its front cell the same turn.
#[test]
fn a_turned_group_and_its_front_cell_turn_alike() {
    let xml = saved(group().cell("Angle", &30f64.to_radians().to_string()));
    let (own, front) = (style_of(&xml, "s1"), style_of(&xml, "s1_front"));
    let turn = |style: &str| style.split(';').find_map(|key| key.strip_prefix("rotation=").map(str::to_owned));
    assert_eq!((turn(&own), turn(&front)), (Some("330".to_owned()), Some("330".to_owned())), "{xml}");
    assert_eq!(held(&xml), kept("Class"), "{xml}");
}

/// A group drawn behind its members, and one whose words lie below them, need no front cell.
#[test]
fn a_group_whose_drawing_covers_no_member_gets_no_front_cell() {
    let behind = saved(group().cell("DisplayMode", "1"));
    assert!(!behind.contains("s1_front"), "{behind}");
    let block = [("TxtPinX", "0.6"), ("TxtPinY", "-0.2"), ("TxtWidth", "1.2"), ("TxtHeight", "0.3"), ("TxtLocPinX", "0.6"), ("TxtLocPinY", "0.15")];
    let bare = block.into_iter().fold(boxed(1, 1.6, 9.6, 1.2, 0.8).group().text("Class"), |shape, (name, value)| shape.cell(name, value));
    let below = saved(bare.child(rect(2, 0.6, 0.4, 1.2, 0.8)));
    assert!(!below.contains("s1_front"), "{below}");
}

/// What another program changed on the front cell is taken as it is, and a front cell that another program moved, followed or connected is a member of its own.
#[test]
fn a_front_cell_changed_in_another_program_is_read_as_what_it_now_is() {
    let xml = saved(group());
    let front = cell(&xml, "s1_front").to_owned();
    let changed = |to: String| xml.replacen(&front, &to, 1);
    let renamed = changed(front.replacen(r#"value="Class""#, r#"value="Order""#, 1));
    assert_eq!(held(&renamed), kept("Order"), "{renamed}");
    let moved = changed(front.replacen("<mxGeometry ", r#"<mxGeometry x="5" "#, 1).replacen(r#"x="5" x="0""#, r#"x="5""#, 1));
    let followed = changed(format!(
        r#"{front}<mxCell id="extra" value="" style="rounded=0;" vertex="1" parent="s1"><mxGeometry width="10" height="10" as="geometry"/></mxCell>"#
    ));
    let joined = changed(format!(
        r#"{front}<mxCell id="edge" style="" edge="1" parent="1" target="s1_front"><mxGeometry relative="1" as="geometry"><mxPoint x="600" y="600" as="sourcePoint"/></mxGeometry></mxCell>"#
    ));
    for (what, xml, members) in [("moved", &moved, 2), ("followed", &followed, 3), ("joined", &joined, 2)] {
        let doc = reopen(xml);
        let group = doc.first_foreground_page().expect("a page").shapes.iter().next().expect("the group").clone();
        let mode = group.sheet.cell("DisplayMode").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        assert_eq!((group.children.len(), words(&group), mode), (members, String::new(), Some(1.0)), "{what}: {xml}");
    }
    let gone = changed(String::new());
    assert_eq!(held(&gone), (true, 1, String::new(), 0, Some(1.0)), "{gone}");
}

/// Draw.io fills no placeholder of a plain cell, so a field in the words of a front cell is written as the text it shows, counted, and
/// read back as that text.
#[test]
fn a_field_in_the_words_of_a_front_cell_is_written_as_the_text_it_shows() {
    let mut s = blank_session();
    let id = |made: serde_json::Value| u32::try_from(made["id"].as_u64().expect("an id")).expect("an id");
    let [first, second] = [2.0, 3.0].map(|x| id(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))));
    let group = id(run(&mut s, "shape.group", json!({"ids": [first, second]})));
    run(&mut s, "shapedata.define", json!({"id": group, "fields": [{"label": "Cost", "name": "Cost", "value": "12"}]}));
    run(&mut s, "shape.set_text", json!({"id": group, "text": "Cost: "}));
    run(&mut s, "text.insert_field", json!({"id": group, "category": "shape_data", "field": "Cost", "at": 6}));
    let (xml, saved) = save(s.document().expect("a drawing"));
    let front = cell(&xml, &format!("s{group}_front"));
    // A field that is no placeholder makes the label HTML.
    assert_eq!(attr(front, "value").as_deref(), Some("<div>Cost: 12</div>"), "{front}");
    assert!(!xml.contains("placeholders="), "{xml}");
    let as_text = saved.written.notes.iter().find(|note| note.class == "drawio_write_field_as_text").map_or(0, |note| note.count);
    assert_eq!(as_text, 1, "{:?}", saved.written.notes);
    assert_eq!(words(top(&reopen(&xml))), "Cost: 12", "{xml}");
}

/// Whether the box round `a` and the box round `b` share more than a hairline.
fn overlap(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    let range = |points: &[(f64, f64)], pick: fn(&(f64, f64)) -> f64| {
        points.iter().map(pick).fold((f64::MAX, f64::MIN), |(low, high), v| (low.min(v), high.max(v)))
    };
    [(|p: &(f64, f64)| p.0) as fn(&(f64, f64)) -> f64, |p: &(f64, f64)| p.1].into_iter().all(|pick| {
        let (a, b) = (range(a, pick), range(b, pick));
        a.0 + 0.01 < b.1 && b.0 + 0.01 < a.1
    })
}

/// The value of the cell `name` of `shape` on the first page of `doc`, resolved, `or` when it is not set.
fn resolved(doc: &Document, page: u32, shape: u32, name: &str, or: f64) -> f64 {
    let Some(at) = doc.find_shape(Owner::Page(page), shape) else { return or };
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)).unwrap_or(or)
}

/// The corners on the page of the box round what the filled and shown `Geometry` sections of `shape` draw. A member's own box may be far larger than what it draws.
fn painted(doc: &Document, page: u32, shape: &Shape) -> Option<[(f64, f64); 4]> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), shape.id)?);
    let res = Resolver::new(doc);
    let (width, height) = (resolved(doc, page, shape.id, "Width", 0.0), resolved(doc, page, shape.id, "Height", 0.0));
    let off = |ix: Option<u32>, name: &str| {
        let found = res.resolve(&sheet, &CellAddr::in_section("Geometry", ix, name));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)).is_none_or(|v| v == 0.0)
    };
    let shown =
        shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && off(section.ix, "NoShow") && off(section.ix, "NoFill"));
    let rows = shown.filter_map(|section| res.effective_rows(&sheet, &SectionKey::new("Geometry", section.ix)));
    let paths = rows.filter_map(|rows| diacraft_geom::build_path(&diacraft_render::geom_rows(&rows).0, Size::new(width, height)).ok());
    let drawn = paths.filter(|path| !path.elements().is_empty()).map(|path| path.bounding_box()).reduce(|all, here| all.union(here))?;
    let [origin, along, _, up] = shape_corners(doc, page, shape.id)?;
    let at = |x: f64, y: f64| {
        let (right, high) = (x / width, y / height);
        (origin.0 + right * (along.0 - origin.0) + high * (up.0 - origin.0), origin.1 + right * (along.1 - origin.1) + high * (up.1 - origin.1))
    };
    Some([at(drawn.x0, drawn.y0), at(drawn.x1, drawn.y0), at(drawn.x1, drawn.y1), at(drawn.x0, drawn.y1)])
}

/// Whether a member of `group`, at any depth, paints under the words that `group` shows.
fn covers_the_words(doc: &Document, page: u32, group: &Shape) -> bool {
    if resolved(doc, page, group.id, "HideText", 0.0) != 0.0 {
        return false;
    }
    let Some(block) = text_block_place(doc, page, group.id) else { return false };
    let mut waiting: Vec<&Shape> = group.children.iter().map(|member| &**member).collect();
    while let Some(member) = waiting.pop() {
        waiting.extend(member.children.iter().map(|member| &**member));
        let filled = resolved(doc, page, member.id, "FillPattern", 0.0) != 0.0;
        if filled && painted(doc, page, member).is_some_and(|corners| overlap(&block.corners, &corners)) {
            return true;
        }
    }
    false
}

/// Drops each master of the libraries that `taken` picks, by its stencil's id and its place among all masters, keeps the groups drawn in front of their members that hold words, saves each
/// page once and finds each name in front. Returns how many of the groups got a front cell.
fn names_stay_in_front(taken: impl Fn(&str, usize) -> bool) -> usize {
    let all = diacraft_engine::stencil::stencils().iter().flat_map(|stencil| stencil.masters().iter().map(move |master| (stencil.id, master)));
    let picked: Vec<_> = all
        .enumerate()
        .filter(|(nth, (stencil, master))| taken(stencil, *nth) && !master.is_connector() && !master.is_hidden() && master.report().is_none())
        .map(|(_, held)| held)
        .collect();
    let (mut found, mut front_cells, mut hidden) = (0, 0, Vec::new());
    for masters in picked.chunks(MASTERS_A_PAGE) {
        let mut s = blank_session();
        let s = for_a_sweep(&mut s);
        let page = s.document().expect("a drawing").first_foreground_page().expect("a page").id;
        let mut fronted: Vec<(u32, &str)> = Vec::new();
        let mut n = 0u32;
        for &(stencil, master) in masters {
            let at = (f64::from(n % 30) * 6.0 + 3.0, f64::from(n / 30) * 6.0 + 3.0);
            let params = json!({ "master": master.id, "stencil": stencil, "page": page, "x": at.0, "y": at.1 });
            let Some(id) = s.execute("shape.drop", &params).ok().as_ref().and_then(|made| made["id"].as_u64()).and_then(|id| u32::try_from(id).ok())
            else {
                continue;
            };
            let doc = s.document().expect("a drawing");
            let shape = doc.page(page).and_then(|held| held.shapes.iter().find(|shape| shape.id == id));
            let in_front = shape.is_some_and(|shape| !shape.children.is_empty()) && resolved(doc, page, id, "DisplayMode", 2.0) >= 1.5;
            if in_front {
                // A master whose text is locked keeps its own.
                drop(s.execute("shape.set_text", &json!({ "id": id, "page": page, "text": format!("Name {id}") })));
                let named = s.document().and_then(|doc| doc.page(page)).and_then(|held| held.shapes.iter().find(|shape| shape.id == id));
                if named.is_some_and(|shape| !words(shape).is_empty()) {
                    fronted.push((id, master.id));
                    n += 1;
                }
            } else {
                drop(s.execute("shape.delete", &json!({ "ids": [id], "page": page })));
            }
        }
        let doc = s.document().expect("a drawing");
        let (xml, _) = save(doc);
        let held = doc.page(page).expect("the page");
        for (id, master) in &fronted {
            let group = held.shapes.iter().find(|shape| shape.id == *id).expect("the group");
            let front = format!("s{id}_front");
            if xml.contains(&format!(" id=\"{front}\"")) {
                front_cells += 1;
                if !attr(cell(&xml, &front), "value").unwrap_or_default().contains(words(group).lines().next().unwrap_or_default()) {
                    hidden.push(format!("{master}: the front cell does not hold the words"));
                }
            } else if covers_the_words(doc, page, group) {
                hidden.push(format!("{master}: a filled member lies over the words"));
            }
        }
        found += fronted.len();
    }
    assert!(hidden.is_empty(), "{} names behind their members: {hidden:#?}", hidden.len());
    assert!(found > 0, "no group drawn in front of its members was found");
    front_cells
}

// Every master of the libraries: the UML stencils, then the other stencils in four quarters, so that each part takes seconds.

#[test]
fn every_group_of_the_uml_stencils_drawn_in_front_of_its_members_keeps_its_name_in_front() {
    let front_cells = names_stay_in_front(|stencil, _| stencil.starts_with("uml"));
    assert!(front_cells >= 12, "{front_cells} groups got a front cell");
}

#[test]
fn every_group_in_the_first_quarter_of_the_other_masters_keeps_its_name_in_front() {
    names_stay_in_front(|stencil, nth| !stencil.starts_with("uml") && nth % 4 == 0);
}

#[test]
fn every_group_in_the_second_quarter_of_the_other_masters_keeps_its_name_in_front() {
    names_stay_in_front(|stencil, nth| !stencil.starts_with("uml") && nth % 4 == 1);
}

#[test]
fn every_group_in_the_third_quarter_of_the_other_masters_keeps_its_name_in_front() {
    names_stay_in_front(|stencil, nth| !stencil.starts_with("uml") && nth % 4 == 2);
}

#[test]
fn every_group_in_the_last_quarter_of_the_other_masters_keeps_its_name_in_front() {
    names_stay_in_front(|stencil, nth| !stencil.starts_with("uml") && nth % 4 == 3);
}
