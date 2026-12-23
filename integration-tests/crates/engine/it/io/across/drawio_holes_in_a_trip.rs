//! A hole is a hole after a trip through a `.drawio` file (vector V85; S-W3, vector V29;  M-STENCIL read back).
//! The paths are read as another program reads them, and a program that fills a path by its winding number and one that fills it by odd crossings must draw the
//! same holes.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_testkit::mxfile::encode;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{boxed, flag, letter, lines, one_page, reopen, save, stencil_of};
use crate::{blank_session, run};

/// The XML: the outer ring clockwise on the page, the hole the other way round.
const V29: &str = r#"<shape name="DiaCraft" w="100" h="100" aspect="variable" strokewidth="inherit"><background><path><move x="0" y="0"/><line x="100" y="0"/><line x="100" y="100"/><line x="0" y="100"/><close/><move x="20" y="20"/><line x="20" y="80"/><line x="80" y="80"/><line x="80" y="20"/><close/></path></background><foreground><fillstroke/></foreground></shape>"#;

/// A command of a `path`: the element's name, the point it goes to and, of an arc, its sweep flag.
#[derive(Debug, Clone)]
struct Step {
    name: String,
    to: (f64, f64),
    sweep: bool,
}

/// A `path` or an `ellipse` of a stencil, with the paint after it.
#[derive(Debug)]
struct Part {
    paint: String,
    subpaths: Vec<Vec<Step>>,
    ellipse: bool,
}

/// The parts of a stencil's XML in the order draw.io paints them: the figure of `background` first.
fn parts(stencil: &str) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for piece in stencil.split('<') {
        let name = piece.split([' ', '/', '>']).next().unwrap_or_default();
        let number = |key: &str| {
            piece.split_once(&format!(" {key}=\"")).and_then(|(_, rest)| rest.split_once('"')).and_then(|(value, _)| value.parse::<f64>().ok())
        };
        let step =
            || Step { name: name.to_owned(), to: (number("x").unwrap_or(0.0), number("y").unwrap_or(0.0)), sweep: number("sweep-flag") == Some(1.0) };
        match name {
            "path" => parts.push(Part { paint: String::new(), subpaths: Vec::new(), ellipse: false }),
            "ellipse" => parts.push(Part { paint: String::new(), subpaths: Vec::new(), ellipse: true }),
            "move" => parts.last_mut().expect("a move inside a path").subpaths.push(vec![step()]),
            "line" | "curve" | "arc" | "close" => {
                parts.last_mut().and_then(|part| part.subpaths.last_mut()).expect("a command after a move").push(step());
            }
            "fill" | "stroke" | "fillstroke" => {
                parts.iter_mut().find(|part| part.paint.is_empty()).expect("a figure for the paint").paint = name.to_owned();
            }
            _ => {}
        }
    }
    parts
}

/// The corners of a subpath of straight lines.
fn corners(subpath: &[Step]) -> Vec<(f64, f64)> {
    subpath.iter().filter(|step| step.name != "close").map(|step| step.to).collect()
}

/// The way a subpath runs on the page, y down: 1 clockwise, -1 the other way round. An arc says it by its sweep flag, straight lines by the sign of their area.
fn way(subpath: &[Step]) -> i32 {
    let arcs: Vec<bool> = subpath.iter().filter(|step| step.name == "arc").map(|step| step.sweep).collect();
    if let Some(first) = arcs.first() {
        assert!(arcs.iter().all(|sweep| sweep == first), "one way round: {subpath:?}");
        return if *first { 1 } else { -1 };
    }
    let points = corners(subpath);
    let area: f64 = points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    if area > 0.0 { 1 } else { -1 }
}

/// Whether `p` is in the fill of a filled part of straight lines, by the winding number and by odd crossings alike.
fn filled(parts: &[Part], p: (f64, f64)) -> bool {
    parts.iter().filter(|part| part.paint.starts_with("fill")).any(|part| {
        let (mut winding, mut crossings) = (0i32, 0u32);
        for subpath in &part.subpaths {
            let points = corners(subpath);
            for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
                if (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) > p.0 {
                    crossings += 1;
                    winding += if b.1 > a.1 { 1 } else { -1 };
                }
            }
        }
        assert_eq!(winding != 0, crossings % 2 == 1, "the two rules differ at {p:?}: {part:?}");
        winding != 0
    })
}

/// The `Geometry` sections of the only shape of the drawing's first page: whether each has `NoFill` and `NoLine`, and how many `MoveTo` rows it holds.
fn sections(doc: &Document) -> Vec<(bool, bool, usize)> {
    let page = doc.first_foreground_page().expect("a page");
    let id = page.shapes.iter().next().expect("a shape").id;
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page.id), id).expect("the shape"));
    let keys = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
    keys.iter()
        .map(|key| {
            let on = |name: &str| {
                let found = res.resolve(&sheet, &CellAddr::in_section("Geometry", key.ix, name));
                found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).is_some_and(|n| n != 0.0)
            };
            let rows = res.effective_rows(&sheet, key).unwrap_or_default();
            let moves = rows.iter().filter(|row| row.row_type.as_deref() == Some("MoveTo")).count();
            (on("NoFill"), on("NoLine"), moves)
        })
        .collect()
}

/// A shape of 1 by 1 in, filled and lined, with a section for each box `(x1, y1, x2, y2)` in its own inches, y up.
fn boxes(id: u32, held: &[(f64, f64, f64, f64)]) -> diacraft_testkit::build::ShapeBuilder {
    held.iter().enumerate().fold(boxed(id, 4.0, 5.0, 1.0, 1.0), |shape, (section, &(x1, y1, x2, y2))| {
        let section = u32::try_from(section).expect("a few sections");
        lines(shape, section, &[(x1, y2), (x2, y2), (x2, y1), (x1, y1), (x1, y2)])
    })
}

/// The parts of the stencil of the only shape saved from `doc`, and the file.
fn saved(doc: &Document, id: u32) -> (Vec<Part>, String) {
    let (xml, answer) = save(doc);
    assert!(answer.written.notes.iter().all(|note| note.class != "drawio_write_outline_as_box"), "{:?}", answer.written.notes);
    (parts(&stencil_of(&xml, &format!("s{id}"))), xml)
}

/// The sizes of the subpaths of each part and the paint of each.
fn shape_of_parts(parts: &[Part]) -> Vec<(String, usize, bool)> {
    parts.iter().map(|part| (part.paint.clone(), part.subpaths.len(), part.ellipse)).collect()
}

fn plain(paint: &str, subpaths: usize) -> (String, usize, bool) {
    (paint.to_owned(), subpaths, false)
}

/// The box with a box in it is one path of two subpaths, the hole run the other way, and it opens as one section with the hole.
#[test]
fn a_box_with_a_hole_is_one_path_with_its_hole_run_the_other_way() {
    let doc = one_page(letter().shape(boxes(1, &[(0.0, 0.0, 1.0, 1.0), (0.2, 0.2, 0.8, 0.8)])));
    let (xml, answer) = save(&doc);
    assert_eq!(stencil_of(&xml, "s1"), V29, "{:?}", answer.written.notes);
    assert_eq!(sections(&reopen(&xml)), [(false, false, 2)]);
}

/// With no line on the inner section the path is filled alone, and the outer box is lined by itself.
#[test]
fn a_hole_with_no_line_of_its_own_leaves_the_outer_box_lined() {
    let doc = one_page(letter().shape(flag(boxes(1, &[(0.0, 0.0, 1.0, 1.0), (0.2, 0.2, 0.8, 0.8)]), 1, "NoLine")));
    let (parts, xml) = saved(&doc, 1);
    assert_eq!(shape_of_parts(&parts), [plain("fill", 2), plain("stroke", 1)], "{xml}");
    assert_eq!(corners(&parts[1].subpaths[0]), [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)], "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, true, 2), (true, false, 1)]);
}

/// The Donut of Basic Shapes is one path of two rings run opposite ways and no `ellipse` element, its middle not filled.
#[test]
fn the_donut_of_basic_shapes_is_one_path_with_a_hole_in_its_middle() {
    let mut s = blank_session();
    let id = run(&mut s, "shape.drop", json!({"master": "donut", "stencil": "basic", "page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    let (parts, xml) = saved(s.document().unwrap(), u32::try_from(id).unwrap());
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 2)], "{xml}");
    assert_eq!([way(&parts[0].subpaths[0]), way(&parts[0].subpaths[1])], [1, -1], "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, false, 2)]);
}

/// The Frame of Basic Shapes is one path of two rings run opposite ways.
#[test]
fn the_frame_of_basic_shapes_is_one_path_with_a_rectangle_hole() {
    let mut s = blank_session();
    let id = run(&mut s, "shape.drop", json!({"master": "frame", "stencil": "basic", "page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    let (parts, xml) = saved(s.document().unwrap(), u32::try_from(id).unwrap());
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 2)], "{xml}");
    assert_eq!([way(&parts[0].subpaths[0]), way(&parts[0].subpaths[1])], [1, -1], "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, false, 2)]);
}

/// What Combine makes of a rectangle and a rectangle inside it is one path, and it opens as one section.
#[test]
fn a_combined_shape_keeps_its_hole() {
    let mut s = blank_session();
    let draw = |s: &mut diacraft_engine::Session, points: serde_json::Value| {
        run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}))["id"].as_u64().unwrap()
    };
    let outer = draw(&mut s, json!([[2.0, 2.0], [4.0, 4.0]]));
    let inner = draw(&mut s, json!([[2.5, 2.5], [3.5, 3.5]]));
    run(&mut s, "shape.combine", json!({"ids": [outer, inner], "page": 1}));
    let doc = s.document().unwrap();
    let id = doc.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    let (parts, xml) = saved(doc, id);
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 2)], "{xml}");
    assert_eq!([way(&parts[0].subpaths[0]), way(&parts[0].subpaths[1])], [1, -1], "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, false, 2)]);
}

/// A third box inside the hole runs the way the first does, and each rule of filling draws it the same.
#[test]
fn a_box_in_the_hole_runs_the_way_the_outer_box_does() {
    let doc = one_page(letter().shape(boxes(1, &[(0.0, 0.0, 1.0, 1.0), (0.2, 0.2, 0.8, 0.8), (0.4, 0.4, 0.6, 0.6)])));
    let (parts, xml) = saved(&doc, 1);
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 3)], "{xml}");
    let ways: Vec<i32> = parts[0].subpaths.iter().map(|subpath| way(subpath)).collect();
    assert_eq!(ways, [1, -1, 1], "{xml}");
    assert!(filled(&parts, (10.0, 10.0)) && !filled(&parts, (30.0, 30.0)) && filled(&parts, (50.0, 50.0)), "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, false, 3)]);
}

/// Two boxes that cross are filled as odd crossings fill them, and each box is lined by itself.
#[test]
fn two_boxes_that_cross_leave_the_area_they_share_unfilled() {
    let doc = one_page(letter().shape(boxes(1, &[(0.0, 0.0, 0.6, 0.6), (0.4, 0.4, 1.0, 1.0)])));
    let (parts, xml) = saved(&doc, 1);
    assert_eq!(parts.len(), 3, "{xml}");
    assert_eq!([parts[0].paint.as_str(), parts[1].paint.as_str(), parts[2].paint.as_str()], ["fill", "stroke", "stroke"], "{xml}");
    assert_eq!([parts[1].subpaths.len(), parts[2].subpaths.len()], [1, 1], "{xml}");
    assert!(filled(&parts, (20.0, 80.0)) && filled(&parts, (80.0, 20.0)) && !filled(&parts, (50.0, 50.0)), "{xml}");
}

/// Two boxes side by side that only touch stay two figures.
#[test]
fn two_boxes_that_only_touch_stay_two_figures() {
    let doc = one_page(letter().shape(boxes(1, &[(0.0, 0.0, 0.5, 1.0), (0.5, 0.0, 1.0, 1.0)])));
    let (parts, xml) = saved(&doc, 1);
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 1), plain("fillstroke", 1)], "{xml}");
    assert_eq!(sections(&reopen(&xml)), [(false, false, 1), (false, false, 1)]);
}

/// A section with no fill and a filled one round it: the filled one is painted first.
#[test]
fn a_filled_box_is_painted_before_a_line_only_box_inside_it() {
    let doc = one_page(letter().shape(flag(boxes(1, &[(0.2, 0.2, 0.8, 0.8), (0.0, 0.0, 1.0, 1.0)]), 0, "NoFill")));
    let (parts, xml) = saved(&doc, 1);
    assert_eq!(shape_of_parts(&parts), [plain("fillstroke", 1), plain("stroke", 1)], "{xml}");
    assert_eq!(corners(&parts[0].subpaths[0]), [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)], "{xml}");
}

/// A stencil of the file with a panel inside keeps its fill whole through an open, a save and an open again.
#[test]
fn a_stencil_with_an_inner_panel_keeps_its_fill_through_a_save() {
    let stencil = r#"<shape w="100" h="100"><background><rect x="0" y="0" w="100" h="100"/></background><foreground><fillstroke/><rect x="20" y="20" w="60" h="60"/><fillstroke/></foreground></shape>"#;
    let file = format!(
        concat!(
            r#"<mxfile><diagram id="a" name="Page-1"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/>"#,
            r#"<mxCell id="2" value="" style="shape=stencil({});" vertex="1" parent="1"><mxGeometry x="100" y="100" width="100" height="100" as="geometry"/></mxCell>"#,
            "</root></mxGraphModel></diagram></mxfile>"
        ),
        encode(stencil)
    );
    let opened = reopen(&file);
    assert_eq!(sections(&opened), [(false, false, 1), (true, false, 1)], "the panel is lined and fills nothing of its own");
    let (xml, _) = save(&opened);
    assert_eq!(sections(&reopen(&xml)), [(false, false, 1), (true, false, 1)], "{xml}");
}
