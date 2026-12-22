//! **A group's own text in an `.odg`**. The words are written in one more member of the group, the face: the
//! custom shape that holds the group's own figure (`diacraft:face="1"`), or for a group that draws none a custom shape with no fill and no line (`diacraft:face="text"`). Other programs
//! draw the words in place; DiaCraft folds the face back into the group, so the group holds its words as the session had them. An org chart position that is a group is
//! the case it is for: its words, its data, its parts, the picture on its frame member and the glue of its links all ride through an `.odg`.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, ForeignData, Lookup, Media, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeType,
    SheetRef, Text, TextPart,
};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_family;
use diacraft_engine::draw::relayout::org_group::{self, Part};
use diacraft_engine::draw::text_view;
use serde_json::{Value, json};

use crate::draw::relayout::org_groups::group_position;
use crate::draw::shapes::edit::id_of;
use crate::io::formats::odgfile::odg_file::{four, save};
use crate::run;
use crate::stencil::families::stencils2_support::reopened;
use crate::support::odg_build::{Dir, content_of, open_drawing};

/// The name member's Protection cells (the masters have them): `LockMoveX`, `LockMoveY`, `LockRotate` and `LockTextEdit`.
const NAME_LOCKS: [&str; 4] = ["LockMoveX", "LockMoveY", "LockRotate", "LockTextEdit"];

/// The `ID`s of the fixture's chart: the group position, its band (a nested group), the name member in the band, and the report.
struct Chart {
    group: u32,
    band: u32,
    name: u32,
    report: u32,
}

/// A session that has opened `path`.
fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// A PNG of 16 by 24 pixels, an opaque red with a white band across its middle, so that another program's picture of it is told from an empty frame.
fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 16, 24);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels: Vec<u8> = (0..16 * 24).flat_map(|k| if (10..14).contains(&(k / 16)) { [255, 255, 255, 255] } else { [200, 30, 30, 255] }).collect();
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
    out
}

/// The shown text of each field of the shape `id`, and its whole text.
fn shown(s: &Session, id: u32) -> (Vec<String>, String) {
    let view = text_view(s.document().unwrap(), 1, id).unwrap();
    (view.fields.iter().map(|f| f.text.clone()).collect(), view.chars.clone())
}

/// The Shape Data of the shape `id`, as `[row, value]` pairs.
fn data(s: &mut Session, id: u32) -> Value {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    listed["fields"].as_array().unwrap().iter().map(|f| json!([f["row"], f["value"]])).collect()
}

/// **A group of new shapes with a text of its own saves into an `.odg` and reads back with it**.
#[test]
fn a_group_of_new_shapes_saves_its_text_into_an_odg_and_reads_it_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let g = id_of(&run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] })));
    run(&mut s, "shape.set_text", json!({ "id": g, "text": "the group says" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches(":face=\"text\"").count(), 1, "one text face: {content}");
    let back = reopened(&dir);
    let page = back.document().unwrap().pages.get(0).unwrap().id;
    assert_eq!(text_view(back.document().unwrap(), page, g).unwrap().chars, "the group says");
    let shape = back.document().unwrap().page(page).unwrap().shapes.iter().find(|x| x.id == g).unwrap().clone();
    assert_eq!(shape.children.len(), 2, "two members and no shape of the face");
}

/// A user row `name` of `value` in a new `User` section of `sheet`.
fn user_row(sheet: &mut diacraft_doc::Sheet, name: &str, value: &str) {
    let mut section = Section::new("User", None);
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), Cell::constant(diacraft_doc::Value::from_text(value)).with_unit("STR"));
    section.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(section));
}

/// Sets the frame cells of `sheet`, in inches: the pin at (`x`, `y`) of its parent, the size, the local pin at the middle.
fn frame_of(sheet: &mut diacraft_doc::Sheet, (x, y, w, h): (f64, f64, f64, f64)) {
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(diacraft_doc::Value::from_text(&value.to_string())).with_unit("IN"));
    }
}

/// A `Geometry` section drawing the frame's rectangle, by the forms of the size.
fn rectangle() -> Section {
    let mut geometry = Section::new("Geometry", Some(0));
    for (k, (kind, x, y)) in
        [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "Height"), ("LineTo", "0", "0")]
            .into_iter()
            .enumerate()
    {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(u32::try_from(k).unwrap() + 1), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::with_formula(x, None).with_unit("IN"));
        row.cells.insert(CellName::new("Y"), Cell::with_formula(y, None).with_unit("IN"));
        geometry.rows.push(Arc::new(row));
    }
    geometry
}

/// The group's title as its words alone: the field of its `Field` row whose value is `Prop.Title`, the group's own or its master's, after the `Character` row the group's text gives that field
/// (the fixture's position held the name in row 0 and the title in row 1; the master's holds the title alone, in row 0).
fn title_field(d: &Document, g: &Shape) -> Vec<TextPart> {
    let master = g.master.and_then(|id| d.master(id)).and_then(|m| m.shapes.iter().next().cloned());
    let row = |s: &Shape| {
        s.sheet
            .sections
            .iter()
            .filter(|x| x.name.as_str() == "Field")
            .flat_map(|x| x.rows.iter())
            .find(|r| r.cells.get("Value").and_then(|c| c.formula.text()) == Some("Prop.Title"))
            .and_then(|r| r.ix)
    };
    let ix = row(g).or_else(|| master.as_deref().and_then(row)).expect("a Field row of Prop.Title");
    let text = g.text.clone().or_else(|| master.as_ref().and_then(|m| m.text.clone())).expect("the group's text");
    let at = text.parts.iter().position(|p| matches!(p, TextPart::Fld { ix: k, .. } if *k == ix)).expect("the title's field in the group's text");
    let cp = text.parts[..at].iter().rev().find_map(|p| if let TextPart::Cp(c) = p { Some(*c) } else { None });
    cp.map(TextPart::Cp).into_iter().chain([TextPart::Fld { ix, text: Arc::from("Chief") }]).collect()
}

/// The fixture's position in **Belt's pattern**: its data holds a name and a title; the group's own words are the title
/// alone, the field `Prop.Title`; its `look` member is the band, a nested group that draws its own figure and holds the `name` member, whose words are the field `Sheet.<group>!Prop.Name`; the
/// picture is on the `frame` member (it takes the `ForeignData` and `Type` `Foreign`); and a report is dropped onto it (linked to it by a connector glued to the
/// group).
fn chart(s: &mut Session, group: u32, (look, frame): (u32, u32)) -> Chart {
    run(s, "shapedata.set", json!({"id": group, "row": "Name", "value": "Ann Lee"}));
    run(s, "shapedata.set", json!({"id": group, "row": "Title", "value": "Chief"}));
    let name = {
        let doc = s.document().unwrap();
        let mut most = 0;
        let mut stack: Vec<&Arc<Shape>> = doc.page(1).unwrap().shapes.iter().collect();
        while let Some(x) = stack.pop() {
            most = most.max(x.id);
            stack.extend(x.children.iter());
        }
        most + 1
    };
    let bytes = png();
    s.edit("test: Belt's pattern and a picture on the frame member", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let title = title_field(d, d.shape(&at).unwrap());
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        // The group's words: the title alone, the field of its `Field` row of `Prop.Title`, with the `Character` row its text gave the field.
        g.text = Some(Arc::new(Text { parts: title, ..Text::default() }));
        // The band: a nested group across the card's top that draws its own figure and holds the name member.
        let k = g.children.iter().position(|m| m.id == look).unwrap();
        let mut band = Shape::new(look);
        band.kind = ShapeType::Group;
        let sheet = Arc::make_mut(&mut band.sheet);
        frame_of(sheet, (1.0, 0.85, 1.6, 0.2));
        sheet.sections.push(Arc::new(rectangle()));
        sheet.cells.insert(CellName::new("FillForegnd"), Cell::constant(diacraft_doc::Value::from_text("#ffe08a")));
        // Its figure behind its member (`DisplayMode` 1, as the group's own), so the name is drawn over it.
        sheet.cells.insert(CellName::new("DisplayMode"), Cell::constant(diacraft_doc::Value::from_text("1")));
        user_row(sheet, org_group::PART_ROW, "look");
        let mut member = Shape::new(name);
        member.kind = ShapeType::Shape;
        let sheet = Arc::make_mut(&mut member.sheet);
        frame_of(sheet, (0.8, 0.1, 1.6, 0.2));
        sheet.sections.push(Arc::new(rectangle()));
        sheet.cells.insert(CellName::new("FillPattern"), Cell::constant(diacraft_doc::Value::from_text("0")));
        sheet.cells.insert(CellName::new("LinePattern"), Cell::constant(diacraft_doc::Value::from_text("0")));
        user_row(sheet, org_group::PART_ROW, "name");
        let mut field = Section::new("Field", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(
            CellName::new("Value"),
            Cell::with_formula(&format!("Sheet.{group}!Prop.Name"), Some(diacraft_doc::Value::from_text("Ann Lee"))).with_unit("STR"),
        );
        row.cells.insert(CellName::new("Type"), Cell::constant(diacraft_doc::Value::from_text("0")));
        field.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(field));
        member.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from("Ann Lee") }], ..Text::default() }));
        band.children = ShapeList::from_vec(vec![Arc::new(member)]);
        *g.children.get_mut(k).unwrap() = Arc::new(band);
        // The picture on the frame member.
        let k = g.children.iter().position(|m| m.id == frame).unwrap();
        let member = Arc::make_mut(g.children.get_mut(k).unwrap());
        member.kind = ShapeType::Foreign;
        let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&bytes[..]) };
        member.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));
        Ok(())
    })
    .unwrap();
    let report = id_of(&run(s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0})));
    Chart { group, band: look, name, report }
}

/// What the chart must keep: the links, the group position's words (its fields' shown text and its whole text), its data, its parts and its frame member's picture, and the connector
/// glued to it.
fn facts(s: &mut Session, c: &Chart) -> Value {
    let group = c.group;
    let info = run(s, "orgchart.info", json!({"page": 1, "ids": [group]}));
    let (fields, chars) = shown(s, group);
    let (name_fields, _) = shown(s, c.name);
    let doc = s.document().unwrap();
    let name_at = doc.find_shape(Owner::Page(1), c.name).unwrap();
    let name_formula = doc
        .shape(&name_at)
        .unwrap()
        .sheet
        .sections
        .iter()
        .find(|x| x.name.as_str() == "Field")
        .and_then(|x| x.rows.first())
        .and_then(|r| r.cells.get("Value"))
        .and_then(|v| v.formula.text().map(str::to_owned));
    let band_at = doc.find_shape(Owner::Page(1), c.band).unwrap();
    let band = doc.shape(&band_at).unwrap();
    let band_figure = band.sheet.sections.iter().filter(|x| x.name.as_str() == "Geometry").count();
    let band_members = band.children.len();
    let at = doc.find_shape(Owner::Page(1), group).unwrap();
    let parts = org_group::parts(doc, &at);
    let kinds: Vec<String> = parts.members.iter().map(|m| format!("{:?}", m.part)).collect();
    let frame = parts.members.iter().find(|m| m.part == Part::Frame).map(|m| doc.shape(&m.at).unwrap().clone()).unwrap();
    let picture = frame.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|p| p.bytes.len());
    let glued: Vec<u32> = doc.page(1).unwrap().connects.iter().filter(|c| c.to_sheet == group).map(|c| c.from_sheet).collect();
    // The group's frame, to a thousandth of an inch: the face keeps it, a connector glued to the group or not (its members fill only part of it).
    let corners: Vec<[f64; 2]> = diacraft_engine::draw::shape_corners(doc, 1, group)
        .unwrap()
        .iter()
        .map(|p| [(p.0 * 1000.0).round() / 1000.0, (p.1 * 1000.0).round() / 1000.0])
        .collect();
    json!({
        "links": info["links"],
        "positions": info["positions"],
        "fields": fields,
        "chars": chars,
        "name": name_fields,
        "name_formula": name_formula,
        "band": [band_figure, band_members],
        "data": data(s, group),
        "parts": kinds,
        "frame": format!("{:?}", frame.kind),
        "picture": picture,
        "glued": glued.len(),
        "corners": corners,
    })
}

/// **The fixture's group position in Belt's pattern, styled and with a picture on its frame member, saves as `.odg` and reads back whole**: the title on the group, written in the group's face and nowhere else; the name on the member nested in the band, written as that member's text; each field shown as its text
/// in the file, with the save's warning, and a field again for DiaCraft (the name's formula naming the group); the band, a nested group, keeping its own figure (its own face, at depth 2);
/// the data, the parts, the frame, the picture member written as a `draw:frame` holding a `draw:image`, and the connector glued to the group. So by Save As (the model writer) and by a save
/// into that file after an edit.
#[test]
fn a_group_position_saves_as_odg_with_its_words_data_parts_picture_and_glue() {
    let fixture = group_position();
    let (mut s, group) = (fixture.s, fixture.group);
    let c = chart(&mut s, group, (fixture.members[0], fixture.members[1]));
    run(&mut s, "orgchart.change_style", json!({"style": "tide-ledger", "page": 1}));
    let want = facts(&mut s, &c);
    assert_eq!(want["links"], 1, "the report is linked: {want}");
    assert_eq!(
        (want["fields"].clone(), want["name"].clone()),
        (json!(["Chief"]), json!(["Ann Lee"])),
        "the title on the group, the name on the member: {want}"
    );
    assert_eq!(want["name_formula"], json!(format!("Sheet.{group}!Prop.Name")), "{want}");
    assert_eq!(want["band"], json!([1, 1]), "the band draws its own figure and holds the name: {want}");
    assert_eq!((want["frame"].as_str(), want["glued"].as_u64()), (Some("Foreign"), Some(1)), "{want}");
    let dir = Dir::new();
    let path = dir.path("chart.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    // The check after a save finds nothing lost but formulas: the style family poses the frame member by formulas of the group's size (`Sheet.<group>!Width*k`),
    // and a member's own place is written as its value, so those two are named, and nothing else.
    assert_eq!(saved["checked"]["done"].as_bool(), Some(true), "{saved}");
    let classes = saved["checked"]["classes"].as_array().unwrap();
    assert!(classes.iter().all(|c| c["class"] == "formulas" && c["count"] == 2), "{saved}");
    let warnings = saved["warnings"].to_string();
    for shape in [group, c.name] {
        assert!(
            warnings.contains("no element in an .odg that is read back as a field") && warnings.contains(&format!("shape {shape}")),
            "{shape}: {saved}"
        );
    }
    let content = content_of(&dir.read("chart.odg"));
    // The group's own part of its markup (up to the band's `draw:g`) holds its face with the title, and not the name; the band's holds its own face and the name member, and not the title.
    let parts: Vec<&str> = content.split("<draw:g").skip(1).collect();
    let outer = parts.iter().find(|g| g.contains(">Chief<")).expect("the title is written");
    assert!(!outer.contains(">Ann Lee<"), "the face holds the title only: {outer}");
    let band = parts.iter().find(|g| g.contains(">Ann Lee<")).expect("the name is written");
    let band = band.split("</draw:g>").next().unwrap();
    assert!(!band.contains(">Chief<") && band.matches("<draw:custom-shape").count() == 2, "the band's face and the name member: {band}");
    // The group's face and the band's (the report, dropped from the stencil, may be a group with a face of its own too).
    assert!(
        content.matches(":face=\"1\"").count() >= 2 && content.matches(":face=\"text\"").count() == 0,
        "the group's face and the band's: {content}"
    );
    assert!(content.contains("<draw:frame") && content.contains("<draw:image"), "the picture member is a frame holding the picture: {content}");
    let mut back = opened(&path);
    assert_eq!(facts(&mut back, &c), want, "the chart from the model writer");
    assert!(back.document().unwrap().page(1).unwrap().shapes.iter().any(|x| x.id == c.report), "the report");
    // What was read saves as no edit: the group's rows that its master gives stay its master's (the face's data says the group's own rows, and none of a kind it has none of).
    let resaved = run(&mut back, "file.save", json!({}));
    assert_eq!(resaved["edited"], false, "a save of what was read is no edit: {resaved}");
    // An edit, saved into the file: the title follows the data.
    run(&mut back, "shapedata.set", json!({"id": group, "row": "Title", "value": "Head"}));
    run(&mut back, "file.save", json!({}));
    let mut again = opened(&path);
    let mut changed = want.clone();
    changed["fields"] = json!(["Head"]);
    changed["data"] = facts(&mut back, &c)["data"].clone();
    assert_eq!(facts(&mut again, &c), changed, "the chart saved into the file");
    let content = content_of(&dir.read("chart.odg"));
    let outer = content.split("<draw:g").skip(1).find(|g| g.contains(">Head<")).expect("the new title is written").to_owned();
    assert!(!outer.contains(">Chief<"), "the face's words in the file are the new ones: {outer}");
}

/// Writes the files another program is asked to draw (the check by LibreOffice, a script outside the repository): the fixture's position in Belt's pattern with a picture and a
/// report, saved as `org-position-plain.odg` with no style family (the picture in its frame member) and as `org-position.odg` styled with Tide Ledger (a family with no picture slot, which
/// holds the picture and does not show it), in the folder `ORGODG_LO_DIR` names. Run with `cargo test -p diacraft-engine --test it
/// write_the_group_position_for_another_program -- --ignored`.
#[test]
#[ignore = "writes a file for a check by another program"]
fn write_the_group_position_for_another_program() {
    let out = std::path::PathBuf::from(std::env::var("ORGODG_LO_DIR").expect("ORGODG_LO_DIR names the folder the file goes to"));
    for (styled, file) in [(false, "org-position-plain.odg"), (true, "org-position.odg")] {
        let fixture = group_position();
        let (mut s, group) = (fixture.s, fixture.group);
        chart(&mut s, group, (fixture.members[0], fixture.members[1]));
        if styled {
            run(&mut s, "orgchart.change_style", json!({"style": "tide-ledger", "page": 1}));
        }
        let path = out.join(file);
        run(&mut s, "file.save_as", json!({ "path": path.to_str().unwrap() }));
    }
}

/// The formula of the cell `name` of the shape `id` on the first page, as the shape holds it.
fn own_formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|p| !p.background).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned))
}

/// **A member's own formula of its place rides through an `.odg` when its group keeps its frame**: the families pose a position's frame and name by formulas of the
/// group's size, `Sheet.<group>!Width*0.5`: a group with words of its own is written with a face on its frame, which the file gives it back on, so
/// its member's `PinX` that names the group comes back with its formula and the check names nothing lost. **A group with no face is read back as the box of its members**, the session's frame as
/// well, so its members' formulas come back too.
#[test]
fn a_members_own_formula_of_its_place_rides_through_an_odg_when_its_group_keeps_its_frame() {
    for words in [true, false] {
        let dir = Dir::new();
        let mut s = crate::blank_session();
        let a = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 3.0 })));
        let b = id_of(&run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 1, "x": 6.0, "y": 4.0 })));
        let g = id_of(&run(&mut s, "shape.group", json!({ "page": 1, "ids": [a, b] })));
        if words {
            run(&mut s, "shape.set_text", json!({ "id": g, "text": "the group's words" }));
        }
        // A formula of the member's place that names the group and gives the place it has.
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), a).unwrap();
        let x = doc.shape(&at).unwrap().sheet.cell("PinX").and_then(|c| c.value.as_ref()?.number()).unwrap();
        run(&mut s, "sheet.set_cell", json!({ "id": a, "cell": "PinX", "formula": format!("=Sheet.{g}!Width*0+{x}") }));
        let formula = own_formula(&s, a, "PinX").expect("the formula is set");
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("formula.odg") }));
        let lost = saved["checked"]["classes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["class"] == "formulas")
            .map(|c| c["count"].as_u64().unwrap())
            .sum::<u64>();
        let back = opened(&dir.path("formula.odg"));
        // A group with no face is read back as the box of its members, and a group with a face on the face's frame: the session's frame either way, so the formula comes back.
        assert_eq!(lost, 0, "words {words}: nothing lost: {saved}");
        assert_eq!(own_formula(&back, a, "PinX"), Some(formula), "words {words}: the member's formula comes back");
    }
}

// ---- the 0 × 0 picture member and its crop ---------------------------------------------

/// A PNG of `w` by `h` pixels, one flat grey: enough for a picture whose aspect the crop cells are worked out from.
fn png_of(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![180u8; (w * h * 4) as usize]).unwrap();
    out
}

/// **A position of a real master with a picture on its frame member** (the Outline family, on a US page): the picture inserted by the command, whose crop cells it works
/// out. → the position's `ID`.
fn org_position_with_picture(s: &mut Session, dir: &Dir, file: &str, (w, h): (u32, u32)) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    let group = id_of(&run(s, "shape.drop", json!({"master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0})));
    run(s, "orgchart.picture_set", json!({"id": group, "path": dir.write(file, &png_of(w, h))}));
    group
}

/// The frame member of the position `group` on page 1.
fn frame_of_position(s: &Session, group: u32) -> u32 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), group).expect("the position");
    org_group::parts(doc, &at).frame().expect("a frame member").id
}

/// **What the frame member of `group` holds**, each cell worked out as the instance resolves it, so the master's `IF` on the group's flag counts: its kind, its picture, the
/// group's hidden flag, its `Geometry`'s `NoShow`, its size and place, and its picture box (`ImgOffsetX` to `ImgHeight`, the crop), to a millionth of an inch.
fn frame_state(s: &Session, group: u32) -> Value {
    let doc = s.document().unwrap();
    let frame = frame_of_position(s, group);
    let at = doc.find_shape(Owner::Page(1), frame).expect("the frame member");
    let shape = doc.shape(&at).expect("the frame member");
    let resolved = |id: u32, addr: CellAddr| -> Option<f64> {
        let at = doc.find_shape(Owner::Page(1), id)?;
        let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr)?;
        found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
    };
    let amount = |v: f64| (v * 1e6).round() / 1e6;
    let number = |id: u32, name: &str| resolved(id, CellAddr::direct(name)).map(amount);
    let flag = CellAddr::in_row("User", None, RowKey::name("DiaCraftOrgPictureHidden"), "Value");
    let noshow = CellAddr { section: Some(SectionKey::new("Geometry", Some(0))), row: None, cell: CellName::new("NoShow") };
    let picture = shape.foreign.as_ref().and_then(|f| f.picture.as_ref());
    let size_and_place: Vec<Option<f64>> = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"].map(|name| number(frame, name)).to_vec();
    let crop: Vec<Option<f64>> = ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"].map(|name| number(frame, name)).to_vec();
    json!({
        "kind": format!("{:?}", shape.kind),
        "picture": picture.map(|p| json!([p.content_type.as_ref(), p.bytes.len()])),
        "flag": resolved(group, flag).map(amount),
        "geometry_hidden": resolved(frame, noshow).map(amount),
        "size_and_place": size_and_place,
        "crop": crop,
        "members": shape.children.len(),
    })
}

/// **A position whose picture is hidden saves as `.odg` and reads back hidden, its picture kept, by both writers**: Hide writes the
/// group's flag and the master's `IF`s leave the picture member 0 × 0 at the card's left edge (PinX 0, PinY half the 0.875 in card), its `ForeignData` still on it. LibreOffice
/// draws a shown picture stretched to its frame, its writer putting no `fo:clip`: a known look difference, not tested here.
#[test]
fn an_org_positions_hidden_picture_member_rides_through_an_odg_on_both_writer_paths() {
    let dir = Dir::new();
    // The model path: a new drawing saved as an .odg.
    let mut s = Session::isolated();
    let group = org_position_with_picture(&mut s, &dir, "hidden-model.png", (16, 24));
    run(&mut s, "orgchart.picture_hide", json!({"id": group}));
    let want = frame_state(&s, group);
    assert_eq!(want["size_and_place"], json!([0.0, 0.0, 0.0, 0.4375, 0.0, 0.0]), "hidden at the card's edge: {want}");
    assert_eq!(want["flag"], json!(1.0), "{want}");
    assert!(!want["picture"].is_null(), "the picture is kept while hidden: {want}");
    let path = dir.path("hidden-model.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let back = opened(&path);
    assert_eq!(frame_state(&back, group), want, "the model writer keeps the hidden member");
    // The file path: the same .odg, with a Shape Data edit saved into it: the member stays as the file has it.
    let mut o = opened(&path);
    run(&mut o, "shapedata.set", json!({"id": group, "row": "Title", "value": "Chief"}));
    let saved = run(&mut o, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let back = opened(&path);
    assert_eq!(frame_state(&back, group), want, "the file writer keeps the hidden member");
}

/// **A position whose picture was deleted saves as `.odg` and reads back the same way, by both writers**: Delete takes the
/// `ForeignData` away and its `Type` back to `Shape`, writes the group's flag 1, and leaves the member 0 × 0 at the card's left edge with its `Geometry` hidden.
#[test]
fn an_org_positions_deleted_picture_member_rides_through_an_odg_on_both_writer_paths() {
    let dir = Dir::new();
    // The model path: a new drawing saved as an .odg.
    let mut s = Session::isolated();
    let group = org_position_with_picture(&mut s, &dir, "deleted-model.png", (16, 24));
    run(&mut s, "orgchart.picture_delete", json!({"id": group}));
    let want = frame_state(&s, group);
    assert_eq!(want["kind"], json!("Shape"), "a plain shape once its picture is gone: {want}");
    assert_eq!(
        (want["size_and_place"].clone(), want["flag"].clone(), want["geometry_hidden"].clone()),
        (json!([0.0, 0.0, 0.0, 0.4375, 0.0, 0.0]), json!(1.0), json!(1.0)),
        "{want}"
    );
    assert!(want["picture"].is_null(), "no picture: {want}");
    let path = dir.path("deleted-model.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let back = opened(&path);
    assert_eq!(frame_state(&back, group), want, "the model writer keeps the deleted member");
    // The file path: the same .odg, with a Shape Data edit saved into it: the member stays as the file has it.
    let mut o = opened(&path);
    run(&mut o, "shapedata.set", json!({"id": group, "row": "Title", "value": "Chief"}));
    let saved = run(&mut o, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let back = opened(&path);
    assert_eq!(frame_state(&back, group), want, "the file writer keeps the deleted member");
}

/// **The crop cells ride through an `.odg` as DiaCraft's own data**: `ImgWidth`, `ImgHeight`, `ImgOffsetX` and `ImgOffsetY` say how the
/// picture fills the frame's shorter side and is cropped, and no markup of an `.odg` says them, so they are in DiaCraft's own data and read back equal. LibreOffice draws a shown
/// picture stretched to its frame, its writer putting no `fo:clip`: a known look difference, not tested here.
#[test]
fn an_org_positions_crop_cells_ride_through_an_odg_as_diacrafts_own_data() {
    let dir = Dir::new();
    // The model path: a new drawing saved as an .odg.
    let mut s = Session::isolated();
    let group = org_position_with_picture(&mut s, &dir, "crop-model.png", (16, 24));
    let want = frame_state(&s, group);
    let crop = want["crop"].as_array().unwrap();
    assert!(crop[3].as_f64().unwrap() > want["size_and_place"][1].as_f64().unwrap(), "a tall picture is cropped: {want}");
    let path = dir.path("crop-model.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let back = opened(&path);
    assert_eq!(frame_state(&back, group)["crop"], want["crop"], "the model writer keeps the crop");
    // The file path: the same .odg, with a Shape Data edit saved into it: the crop stays as the file has it.
    let mut o = opened(&path);
    run(&mut o, "shapedata.set", json!({"id": group, "row": "Title", "value": "Chief"}));
    let saved = run(&mut o, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let back = opened(&path);
    assert_eq!(frame_state(&back, group)["crop"], want["crop"], "the file writer keeps the crop");
}

/// The value of the page's own row `User.DiaCraftOrgFamily`, as the page's sheet holds it.
fn family_row(s: &Session, page: u32) -> Option<String> {
    let doc = s.document()?;
    let sheet = &doc.page(page)?.sheet;
    match sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(org_family::FAMILY_ROW), "Value")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

/// **The page's family row rides through both `.odg` save paths** ("the page family row ... survive[s] both `.odg` save paths"): a family chosen with
/// `orgchart.change_family` is the page's `User.DiaCraftOrgFamily` row, and the model writer and a save into an opened file each write it into DiaCraft's document file and read it back,
/// so `orgchart.info` names the same family and `chosen` before and after the round trip.
#[test]
fn the_org_charts_family_row_saves_into_an_odg_and_reads_back_on_both_paths() {
    // The model writer: a drawing with no file of its own, its page's family chosen, saved as `.odg`.
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let chosen = run(&mut s, "orgchart.change_family", json!({ "family": "round", "page": page }));
    assert_eq!(chosen["family"], "round", "{chosen}");
    assert_eq!(family_row(&s, page).as_deref(), Some("round"), "the row is on the page before the save");
    let before = run(&mut s, "orgchart.info", json!({ "page": page }));
    let path = dir.path("family.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    let page = back.document().unwrap().pages.get(0).unwrap().id;
    assert_eq!(family_row(&back, page).as_deref(), Some("round"), "the model writer keeps the row");
    let info = run(&mut back, "orgchart.info", json!({ "page": page }));
    assert_eq!(
        (info["family"].clone(), info["chosen"].clone()),
        (before["family"].clone(), before["chosen"].clone()),
        "the same family and choice as before the round trip: {info}"
    );

    // A save into an opened `.odg`: the file's own page, its family chosen, spliced back into it.
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "orgchart.change_family", json!({ "family": "tab", "page": page }));
    let before = run(&mut s, "orgchart.info", json!({ "page": page }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let mut back = reopened(&dir);
    let page = back.document().unwrap().pages.get(0).unwrap().id;
    assert_eq!(family_row(&back, page).as_deref(), Some("tab"), "a save into the file keeps the row");
    let info = run(&mut back, "orgchart.info", json!({ "page": page }));
    assert_eq!(
        (info["family"].clone(), info["chosen"].clone()),
        (before["family"].clone(), before["chosen"].clone()),
        "the same family and choice as before the round trip: {info}"
    );
    assert_eq!((info["family"].as_str(), info["chosen"].as_bool()), (Some("tab"), Some(true)), "{info}");
}

/// Sets the four Protection cells of the shape `id` at any depth to 1, as a master of the family does.
fn lock_the_name(s: &mut Session, id: u32) {
    s.edit("test: the name member's Protection cells", move |d| {
        let at = d.find_shape(Owner::Page(1), id).expect("the name member");
        let page = Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let (first, rest) = at.path.split_first().expect("a shape path");
        let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(*first).expect("a place")).expect("the group"));
        for step in rest {
            shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).expect("a place")).expect("a member"));
        }
        let sheet = Arc::make_mut(&mut shape.sheet);
        for name in NAME_LOCKS {
            sheet.cells.insert(CellName::new(name), Cell::constant(diacraft_doc::Value::from_text("1")));
        }
        Ok(())
    })
    .unwrap();
}

/// The four Protection cells of the shape `id` at any depth, as numbers (`NaN` for one it lacks).
fn protection(s: &Session, id: u32) -> [f64; 4] {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).expect("the name member");
    let sheet = &doc.shape(&at).expect("the name member").sheet;
    NAME_LOCKS.map(|name| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN))
}

/// **The name member's Protection cells ride through both `.odg` save paths** ("the name member's Protection cells survive both `.odg` save paths"):
/// the four locks are the member's own cells, and the model writer and a save into an opened file each carry them in DiaCraft's data and read them back.
#[test]
fn the_org_charts_name_member_protection_cells_save_into_an_odg_and_read_back_on_both_paths() {
    // The model writer: the fixture's chart, its name member locked, saved as `.odg`.
    let fixture = group_position();
    let (mut s, group) = (fixture.s, fixture.group);
    let c = chart(&mut s, group, (fixture.members[0], fixture.members[1]));
    lock_the_name(&mut s, c.name);
    assert_eq!(protection(&s, c.name), [1.0; 4], "the four cells are on the name member before the save");
    let dir = Dir::new();
    let path = dir.path("locks.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["edited"], true, "{saved}");
    let back = opened(&path);
    assert_eq!(protection(&back, c.name), [1.0; 4], "the model writer keeps the four cells");

    // A save into an opened `.odg`: the chart without the locks saved, the name member locked in the file, spliced back into it.
    let fixture = group_position();
    let (mut s, group) = (fixture.s, fixture.group);
    let c = chart(&mut s, group, (fixture.members[0], fixture.members[1]));
    let dir = Dir::new();
    let path = dir.path("locked.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    assert!(protection(&back, c.name).iter().all(|n| n.is_nan()), "the file holds no lock yet");
    lock_the_name(&mut back, c.name);
    let saved = save(&mut back);
    assert_eq!(saved["edited"], true, "{saved}");
    let again = opened(&path);
    assert_eq!(protection(&again, c.name), [1.0; 4], "a save into the file keeps the four cells");
}
