//! Shapes in a hyperlink (`draw:a`) of an `.odg`: each is a shape of the page, the link stands round it in the file after every edit, and what it names goes with it to a new file. The files of
//! other programs are written here from the ODF standard.

use diacraft_container::xml::{El, parse};
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, glued, open_bytes_in, open_drawing, part_of, rect, rect_on};

/// A solid (`dr3d:extrude`) is kept as the file had it, and names the red style `gr2`, which the rectangle `R` names too.
const SOLID: &str = r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="S" svg:x="12cm" svg:y="10cm" svg:width="4cm" svg:height="4cm" dr3d:projection="parallel" dr3d:shade-mode="flat"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr2" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##;

/// What is done to the shapes named, before a save.
type Edit = (&'static str, &'static str, &'static [&'static str]);

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// `inside` in a hyperlink to the page `to` of a web site.
fn link(to: &str, inside: &str) -> String {
    format!(r#"<draw:a xlink:href="https://example.org/{to}" xlink:type="simple">{inside}</draw:a>"#)
}

/// A rectangle called `name`, one for each `column` of the page.
fn at(name: &str, column: u32) -> String {
    rect(name, (1.0 + 3.0 * f64::from(column), 2.0, 2.0, 2.0), "")
}

/// The group `name` of `members`.
fn grouped(name: &str, members: &str) -> String {
    format!(r#"<draw:g draw:name="{name}">{members}</draw:g>"#)
}

/// The name a shape is written about in these tests: its own up to the number a copy's has, and `-` for one a command made with no name.
fn short(name: &str) -> &str {
    let name = name.split('.').next().unwrap_or(name);
    if name.is_empty() || name.starts_with("Group_") || name == "Group" { "-" } else { name }
}

/// The first page of `content` as `A one(B two(C)) G[D E]`: each shape by its name, a hyperlink by the last word of its address with what is in it in round brackets, a group with its members
/// in square ones.
fn outline(content: &str) -> String {
    fn attr<'a>(el: &'a El, name: &str) -> &'a str {
        el.attrs.iter().find(|(key, _)| key == name).map_or("", |(_, value)| value)
    }
    fn list(el: &El) -> String {
        let shapes = el.elements().filter(|el| el.name.starts_with("draw:") && !matches!(el.name.as_str(), "draw:glue-point" | "draw:layer-set"));
        let words = shapes.map(|el| match el.name.as_str() {
            "draw:a" => format!("{}({})", attr(el, "xlink:href").rsplit('/').next().unwrap_or_default(), list(el)),
            "draw:g" => format!("{}[{}]", short(attr(el, "draw:name")), list(el)),
            _ => short(attr(el, "draw:name")).to_owned(),
        });
        words.collect::<Vec<_>>().join(" ")
    }
    let root = parse(content.as_bytes()).expect("the content is XML");
    let child = |el: &'_ El, name: &str| el.elements().find(|el| el.name == name).cloned().unwrap_or_else(|| panic!("no {name}"));
    list(&child(&child(&child(&root, "office:body"), "office:drawing"), "draw:page"))
}

/// The shapes of the first page, as [`outline`] writes them, with no hyperlinks.
fn tree(s: &Session) -> String {
    fn level(list: &diacraft_doc::ShapeList) -> String {
        let word = |shape: &diacraft_doc::Shape| {
            let name = short(shape.name_u.as_deref().unwrap_or_default()).to_owned();
            if shape.children.is_empty() { name } else { format!("{name}[{}]", level(&shape.children)) }
        };
        list.iter().map(|shape| word(shape)).collect::<Vec<_>>().join(" ")
    }
    level(&s.document().unwrap().pages.get(0).unwrap().shapes)
}

/// An outline without its hyperlinks: what is in them stands where they do.
fn without_links(outline: &str) -> String {
    let mut out = String::new();
    for c in outline.chars() {
        match c {
            '(' => out.truncate(out.rfind([' ', '[']).map_or(0, |at| at + 1)),
            ')' => {}
            _ => out.push(c),
        }
    }
    out
}

/// The `ID` of the first shape called `name` on the first page, at any depth.
#[track_caller]
fn id(s: &Session, name: &str) -> u32 {
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().rev().cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.name_u.as_deref() == Some(name) {
            return shape.id;
        }
        stack.extend(shape.children.iter().rev().cloned());
    }
    panic!("no shape named {name}")
}

/// Does the edit `what` to the shapes `names` (for `into`, the first is the group that takes the others).
fn edit(s: &mut Session, what: &str, names: &[&str]) {
    let ids: Vec<u32> = names.iter().map(|name| id(s, name)).collect();
    match what {
        "move" => run(s, "shape.move", json!({ "ids": ids, "dx": 0.25, "dy": 2.0 })),
        "delete" => run(s, "shape.delete", json!({ "ids": ids })),
        "duplicate" => run(s, "shape.duplicate", json!({ "ids": ids })),
        "copy to another drawing" => run(s, "edit.copy", json!({ "ids": ids })),
        "copy" => {
            run(s, "edit.copy", json!({ "ids": ids }));
            run(s, "edit.paste", json!({}))
        }
        "group" => run(s, "shape.group", json!({ "page": 0, "ids": ids })),
        "ungroup" => run(s, "shape.ungroup", json!({ "page": 0, "ids": ids })),
        "into" => run(s, "shape.add_to_group", json!({ "page": 0, "group": ids[0], "ids": &ids[1..] })),
        "out" => run(s, "shape.remove_from_group", json!({ "page": 0, "ids": ids })),
        to => run(s, "shape.order", json!({ "ids": ids, "to": to })),
    };
}

/// Each edit of `edits` on a drawing of its own whose page holds `shapes`, saved in place: the file is then the page the edit's first word says, its shapes in the order the session has them. The
/// file opens as the drawing the session has, and a save of that writes nothing.
#[track_caller]
fn assert_edits(shapes: &str, edits: &[Edit]) {
    for (expected, what, names) in edits {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(shapes));
        edit(&mut s, what, names);
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(outline(&content), *expected, "{what} {names:?}: {content}");
        assert_eq!(tree(&s), without_links(expected), "{what} {names:?}: the drawing");
        assert_eq!(tree(&opened(&dir.path("a.odg"))), tree(&s), "{what} {names:?}: the file read again");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The page `shapes` through a file of each other kind and back to a new `.odg`, which is the page `expected`.
#[track_caller]
fn assert_new_file(shapes: &str, expected: &str) {
    for between in ["b.diacraft", "b.vsdx"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(shapes));
        let (_, mut other) = trip(&mut s, &dir, between);
        assert_eq!(tree(&other), without_links(expected), "{between}: the shapes");
        let (_, back) = trip(&mut other, &dir, "c.odg");
        let content = content_of(&dir.read("c.odg"));
        assert_eq!(outline(&content), expected, "{between}: {content}");
        assert_eq!(tree(&back), without_links(expected), "{between}: the new file read");
    }
}

/// A `draw:a` is a link round a shape: the shape is one of the page's, drawn and listed as any other.
#[test]
fn a_shape_inside_a_hyperlink_is_a_shape_of_the_page() {
    let linked = format!(r#"<draw:a xlink:href="https://example.org/" xlink:type="simple">{}</draw:a>"#, rect("Linked", (8.0, 1.0, 3.0, 2.0), "Go"));
    let dir = Dir::new();
    let s = open_drawing(&dir, &Drawing::new().page(&format!("{}{linked}", rect("Plain", (1.0, 1.0, 3.0, 2.0), "Stay"))));
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.len(), 2, "the plain rectangle and the linked one");
}

/// What the writer keeps as the file had it names styles, and they go with it: a linked shape has its own look after the drawing went through a native file.
#[test]
fn a_kept_linked_shape_keeps_the_style_it_names() {
    let linked =
        format!(r#"<draw:a xlink:href="https://example.org/" xlink:type="simple">{}</draw:a>"#, rect_on("gr2", "Linked", (8.0, 1.0, 3.0, 2.0), "Go"));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{}{linked}", rect("Plain", (1.0, 1.0, 3.0, 2.0), "Stay"))));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    trip(&mut native, &dir, "c.odg");
    let content = content_of(&dir.read("c.odg"));
    assert!(content.contains(r#"draw:style-name="gr2""#), "the linked rectangle is kept: {content}");
    assert!(content.contains(r#"style:name="gr2""#), "and so is its style: {content}");
}

#[test]
fn a_linked_shape_moves_goes_and_is_copied_with_its_hyperlink() {
    let page = [at("A", 0), link("one", &at("L", 1)), at("B", 2)].concat();
    assert_edits(
        &page,
        &[
            ("A one(L) B", "move", &["L"]),
            ("A one(L) B", "move", &["A", "L", "B"]),
            ("A B", "delete", &["L"]),
            ("one(L) B", "delete", &["A"]),
            ("A B one(L)", "front", &["L"]),
            ("one(L) A B", "back", &["L"]),
            ("one(L) A B", "forward", &["A"]),
            ("A one(L) B one(L)", "duplicate", &["L"]),
            ("A one(L) B one(L)", "copy", &["L"]),
            ("-[A one(L)] B", "group", &["A", "L"]),
        ],
    );
    assert_new_file(&page, "A one(L) B");
}

/// A hyperlink round several shapes is divided only where a shape in it goes, moves or gets a neighbour, and each piece is the same hyperlink.
#[test]
fn a_hyperlink_round_several_shapes_stays_round_each_of_them() {
    let page = [at("A", 0), link("one", &[at("L", 1), at("M", 2), at("N", 3)].concat()), at("B", 4)].concat();
    assert_edits(
        &page,
        &[
            ("A one(L M N) B", "move", &["M"]),
            ("one(L M N) B", "delete", &["A"]),
            ("A B", "delete", &["L", "M", "N"]),
            ("A one(L) one(N) B", "delete", &["M"]),
            ("A one(L) one(N) B one(M)", "front", &["M"]),
            ("one(M) A one(L) one(N) B", "back", &["M"]),
            ("one(L) A one(M N) B", "forward", &["A"]),
            ("A one(L M N) B one(M)", "duplicate", &["M"]),
            ("A one(L) one(N) -[one(M) B]", "group", &["M", "B"]),
        ],
    );
    assert_new_file(&page, "A one(L) one(M) one(N) B");
}

#[test]
fn a_linked_shape_of_a_group_keeps_its_hyperlink_in_the_group_and_out_of_it() {
    let page = [at("A", 0), grouped("G", &[at("C", 1), link("one", &at("L", 2)), at("D", 3)].concat()), at("B", 4)].concat();
    assert_edits(
        &page,
        &[
            ("A G[C one(L) D] B", "move", &["L"]),
            ("A G[C one(L) D] B", "move", &["G"]),
            ("A G[C D] B", "delete", &["L"]),
            ("A G[C D one(L)] B", "front", &["L"]),
            ("A C one(L) D B", "ungroup", &["G"]),
            ("A G[C D] one(L) B", "out", &["L"]),
            ("A G[C one(L) D] B G[C one(L) D]", "duplicate", &["G"]),
        ],
    );
    assert_new_file(&page, "A G[C one(L) D] B");
}

/// The hyperlink is the group's: it goes where the group goes, and with the group when that is taken apart.
#[test]
fn a_hyperlink_round_a_group_goes_with_the_group() {
    let page = [at("A", 0), link("one", &grouped("G", &[at("C", 1), at("D", 2)].concat())), at("B", 3)].concat();
    assert_edits(
        &page,
        &[
            ("A one(G[C D]) B", "move", &["G"]),
            ("A one(G[C D]) B", "move", &["C"]),
            ("A B one(G[C D])", "front", &["G"]),
            ("A B", "delete", &["G"]),
            ("A one(G[D]) B", "delete", &["C"]),
            ("A C D B", "ungroup", &["G"]),
            ("A one(G[C D]) B one(G[C D])", "duplicate", &["G"]),
            ("one(G[C D A]) B", "into", &["G", "A"]),
            ("A one(G[D]) C B", "out", &["C"]),
            ("A -[one(G[C D]) B]", "group", &["G", "B"]),
        ],
    );
    assert_new_file(&page, "A one(G[C D]) B");
}

/// A linked shape put in a group of the file, whose own hyperlink stays round the group.
#[test]
fn a_linked_shape_goes_into_a_linked_group_with_its_hyperlink() {
    let page = [link("one", &at("L", 0)), link("two", &grouped("G", &[at("C", 1), at("D", 2)].concat()))].concat();
    assert_edits(&page, &[("two(G[C D one(L)])", "into", &["G", "L"]), ("-[one(L) two(G[C D])]", "group", &["L", "G"])]);
    assert_new_file(&page, "one(L) two(G[C D])");
}

#[test]
fn hyperlinks_in_a_hyperlink_go_with_the_shape_the_outer_one_outside() {
    let page = [at("A", 0), link("one", &[at("L", 1), link("two", &at("M", 2))].concat()), at("B", 3)].concat();
    assert_edits(
        &page,
        &[
            ("A one(L two(M)) B", "move", &["M"]),
            ("A one(L) B one(two(M))", "front", &["M"]),
            ("A one(two(M)) B one(L)", "front", &["L"]),
            ("A one(L) B", "delete", &["M"]),
            ("A one(two(M)) B", "delete", &["L"]),
            ("A one(L two(M)) B one(two(M))", "duplicate", &["M"]),
            ("A one(L) -[one(two(M)) B]", "group", &["M", "B"]),
        ],
    );
    assert_new_file(&page, "A one(L) one(two(M)) B");
}

/// The ID of a hyperlink names one element: it stays with the first shape of the hyperlink, and no copy has it.
#[test]
fn the_id_of_a_hyperlink_is_written_once() {
    let marked = |inside: &str| link("one", inside).replacen("<draw:a ", r#"<draw:a xml:id="link1" "#, 1);
    let page = [at("A", 0), marked(&[at("L", 1), at("M", 2)].concat()), at("B", 3)].concat();
    for (expected, what, names) in
        [("A one(L) B one(M)", "front", &["M"][..]), ("A one(L M) B one(L)", "duplicate", &["L"]), ("A one(L M) B one(L)", "copy", &["L"])]
    {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&page));
        edit(&mut s, what, names);
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(outline(&content), expected, "{what}: {content}");
        assert_eq!(content.matches(r#"xml:id="link1""#).count(), 1, "{what}: {content}");
        let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
        trip(&mut native, &dir, "c.odg");
        let content = content_of(&dir.read("c.odg"));
        assert_eq!(content.matches(r#"xml:id="link1""#).count(), 1, "{what}, in a new file: {content}");
    }
}

#[test]
fn a_linked_shape_pasted_into_another_drawing_brings_its_hyperlink() {
    let marked = link("one", &format!("{}<draw:glue-point/>", at("L", 1))).replacen("<draw:a ", r#"<draw:a xml:id="link1" "#, 1);
    let (from, to) = (Dir::new(), Dir::new());
    let mut s = open_drawing(&from, &Drawing::new().page(&[at("A", 0), marked].concat()));
    edit(&mut s, "copy to another drawing", &["L"]);
    let copied = s.clipboard_fragment().unwrap().unwrap().fragment;
    let mut other = open_drawing(&to, &Drawing::new().page(&at("B", 0)));
    other.receive_clipboard(ClipboardOffer::Shapes(&copied)).unwrap();
    run(&mut other, "edit.paste", json!({}));
    save(&mut other);
    let content = content_of(&to.read("a.odg"));
    assert_eq!(outline(&content), "B one(L)", "{content}");
    assert!(!content.contains("link1"), "the name of the hyperlink's element is the other file's: {content}");
}

/// A connector is glued to the shape in the hyperlink, by the name the shape has.
#[test]
fn a_connector_follows_the_linked_shape_it_is_glued_to() {
    let named =
        |name: &str, column| at(name, column).replacen("<draw:custom-shape ", &format!(r#"<draw:custom-shape xml:id="{name}" draw:id="{name}" "#), 1);
    let page = [link("one", &named("L", 0)), named("B", 3), glued("K", "L", "B", (3.0, 3.0, 10.0, 3.0))].concat();
    let connects = |s: &Session| s.document().unwrap().pages.get(0).unwrap().connects.len();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&page));
    assert_eq!(connects(&s), 2, "both ends are glued");
    let begin = |s: &Session| {
        let doc = s.document().unwrap();
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("K")).unwrap().clone();
        ["BeginX", "BeginY"].map(|cell| shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref().and_then(diacraft_doc::Value::number)).unwrap())
    };
    let before = begin(&s);
    edit(&mut s, "move", &["L"]);
    let after = begin(&s);
    assert!((after[1] - before[1] - 2.0).abs() < 1e-6, "the end goes with the shape: {before:?} {after:?}");
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(outline(&content), "one(L) B K");
    assert!(content.contains(r#"draw:start-shape="L""#), "{content}");
    assert_eq!(connects(&opened(&dir.path("a.odg"))), 2, "{content}");
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let (_, back) = trip(&mut native, &dir, "c.odg");
    assert_eq!(connects(&back), 2, "glued in a new file: {}", content_of(&dir.read("c.odg")));
}

/// A connector added to a linked shape that has no ID gives the shape one, and not the hyperlink.
#[test]
fn a_connector_added_to_a_linked_shape_names_the_shape() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&[link("one", &at("L", 0)), at("B", 3)].concat()));
    let (from, to) = (id(&s, "L"), id(&s, "B"));
    run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }));
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    let wrapper = &content[content.find("<draw:a ").unwrap()..];
    let wrapper = &wrapper[..=wrapper.find('>').unwrap()];
    assert!(!wrapper.contains("id="), "the hyperlink has no ID: {wrapper}");
    assert_eq!(opened(&dir.path("a.odg")).document().unwrap().pages.get(0).unwrap().connects.len(), 2, "{content}");
}

/// A hyperlink's other attributes, and an element in it that is no shape, are in the new file as they were in the old one.
#[test]
fn a_hyperlink_keeps_its_attributes_and_what_else_is_in_it() {
    let wrapped = format!(
        r#"<draw:a xlink:href="https://example.org/one" xlink:type="simple" office:name="the link" office:target-frame-name="_blank" xlink:show="new" ext:note="kept"><ext:mark ext:key="k"/>{}</draw:a>"#,
        at("L", 1)
    );
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&[at("A", 0), wrapped].concat()));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    trip(&mut native, &dir, "c.odg");
    let content = content_of(&dir.read("c.odg"));
    for said in [r#"office:name="the link""#, r#"office:target-frame-name="_blank""#, r#"xlink:show="new""#, r#"ext:note="kept""#, r#"<ext:mark"#] {
        assert!(content.contains(said), "{said}: {content}");
    }
}

/// Undo puts a linked shape back in its hyperlink, and the file is the one that was opened.
#[test]
fn a_deleted_linked_shape_undone_is_in_its_hyperlink_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&[at("A", 0), link("one", &[at("L", 1), at("M", 2)].concat())].concat()));
    let before = dir.read("a.odg");
    edit(&mut s, "delete", &["L"]);
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(content_of(&dir.read("a.odg")), content_of(&before));
}

/// The style called `name` of the automatic styles of `content`.
fn style_of<'a>(content: &'a str, name: &str) -> &'a str {
    let marks: Vec<usize> = content.match_indices(&format!(r#"<style:style style:name="{name}""#)).map(|(at, _)| at).collect();
    assert_eq!(marks.len(), 1, "one style {name}: {content}");
    let rest = &content[marks[0]..];
    &rest[..rest.find("</style:style>").unwrap_or(rest.len())]
}

/// Kept markup is written with the style it names as the file had it, whatever became of the shape that named it too: recoloured, it has a style of its own, and deleted, it takes none along.
#[test]
fn what_is_kept_as_it_was_has_its_style_whatever_becomes_of_the_shapes_that_name_it_too() {
    let page = [rect_on("gr2", "R", (1.0, 2.0, 2.0, 2.0), ""), SOLID.to_owned()].concat();
    for change in ["none", "recolour", "delete"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&page));
        let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
        let r = id(&native, "R");
        match change {
            "recolour" => drop(run(&mut native, "shape.format", json!({ "ids": [r], "fill": "#00ff00" }))),
            "delete" => edit(&mut native, "delete", &["R"]),
            _ => {}
        }
        let (saved, back) = trip(&mut native, &dir, "c.odg");
        let content = content_of(&dir.read("c.odg"));
        let kept = style_of(&content, "gr2");
        assert!(kept.contains(r##"draw:fill-color="#cc0000""##) && kept.contains(r#"draw:stroke="none""#), "{change}: {kept}");
        assert!(content.contains(r#"<dr3d:extrude draw:style-name="gr2""#), "{change}: {content}");
        let told: Vec<_> = saved["notes"].as_array().into_iter().flatten().filter(|note| note["class"] != "libreoffice_would_drop").collect();
        assert!(told.is_empty(), "{change}: nothing of a style is said to be lost: {told:?}");
        if change == "delete" {
            continue;
        }
        let tag = &content[content.find(r#"draw:name="R""#).map(|at| content[..at].rfind('<').unwrap()).unwrap()..];
        let tag = &tag[..tag.find('>').unwrap()];
        assert_eq!(tag.contains(r#"draw:style-name="gr2""#), change == "none", "{change}: {tag}");
        let fill = id(&back, "R");
        let shape = back.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == fill).unwrap().clone();
        let color = shape.sheet.cell("FillForegnd").map(|cell| format!("{cell:?}")).unwrap_or_default().to_lowercase();
        assert!(color.contains(if change == "none" { "cc0000" } else { "00ff00" }), "{change}: {color}");
    }
}

/// The styles that the notes of a master page name are in the part the master page is in, and those of a page in the other.
#[test]
fn what_a_master_page_keeps_has_its_styles_in_its_own_part() {
    let list = |name: &str| {
        format!(r#"<text:list-style style:name="{name}"><text:list-level-style-bullet text:level="1" text:bullet-char="-"/></text:list-style>"#)
    };
    let notes = |list: &str| {
        format!(
            r#"<presentation:notes draw:style-name="dp1"><draw:frame draw:style-name="gr7" draw:text-style-name="P7" svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="5cm"><draw:text-box><text:list text:style-name="{list}"><text:list-item><text:p text:style-name="P7">N</text:p></text:list-item></text:list></draw:text-box></draw:frame></presentation:notes>"#
        )
    };
    let styles = [
        r#"<style:style style:name="dp1" style:family="drawing-page"><style:drawing-page-properties presentation:display-header="true"/></style:style>"#,
        r##"<style:style style:name="gr7" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#abcdef"/></style:style>"##,
        r#"<style:style style:name="P7" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
        &list("L1"),
    ]
    .concat();
    let ns = |xml: String| {
        xml.replacen(" office:version=", r#" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" office:version="#, 1)
    };
    let drawing = Drawing::new().page(&at("A", 0));
    let part = ns(drawing.styles_xml()).replacen("</office:automatic-styles>", &format!("{styles}</office:automatic-styles>"), 1).replacen(
        r#"style:page-layout-name="PM1"/>"#,
        &format!(r#"style:page-layout-name="PM1">{}</style:master-page>"#, notes("L1")),
        1,
    );
    let package = |styles: String| {
        let files = vec![
            ("content.xml".to_owned(), drawing.content_xml().into_bytes()),
            ("styles.xml".to_owned(), styles.into_bytes()),
            ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
        ];
        crate::support::odg_build::package(crate::support::odg_build::DRAWING, files)
    };
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &package(part));
    // Twice round: the second new file has no style more than the first.
    for round in ["first", "second"] {
        let (_, mut native) = trip(&mut s, &dir, &format!("{round}.diacraft"));
        let name = format!("{round}.odg");
        let (_, back) = trip(&mut native, &dir, &name);
        s = back;
        let made = dir.read(&name);
        let (styles, content) = (part_of(&made, "styles.xml"), content_of(&made));
        assert!(styles.contains(r#"text:style-name="L1""#), "{round}: the notes are kept: {styles}");
        for named in ["dp1", "gr7", "P7", "L1"] {
            let mark = format!(r#"style:name="{named}""#);
            assert_eq!(styles.matches(&mark).count(), 1, "{round}: {named} is where the notes find it: {styles}");
            assert_eq!(content.matches(&mark).count(), 0, "{round}: {named} is named by nothing here: {content}");
        }
    }
}
