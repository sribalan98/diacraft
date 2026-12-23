//! The `.odg` writer writes a `PolylineTo` row as `L` segments, so that another program draws the outline and not a rectangle. DiaCraft's own
//! outline comes back from the data kept beside the path, as an arc's does. The plant below is synthetic: it stands for the crops of the garden stencil, which are
//! made elsewhere: a group of a footprint, art members whose outlines are a `RelMoveTo` row and one `PolylineTo` row for each polygon, and a member of words.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use proptest::prelude::*;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save};
use crate::io::formats::odgfile::odg_poly1d_arcs::assert_markup_draws_as_the_session;
use crate::run;
use crate::stencil::families::stencils2_support::{PIXEL_SLACK, drawn, reopened};
use crate::stencil::store::stencil_open::{CT_STENCIL, LOOK, ids, open};
use crate::support::odg_build::{Dir, content_of};

/// A square outline with a square hole in it and a square in the hole, from the outside in.
const NESTED: [Polygon; 3] = [
    &[(0.05, 0.05), (0.95, 0.05), (0.95, 0.95), (0.05, 0.95)],
    &[(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)],
    &[(0.35, 0.35), (0.65, 0.35), (0.65, 0.65), (0.35, 0.65)],
];

/// A leaf: a closed outline of many corners, none of them an axis of the frame.
const LEAF: [Polygon; 1] = [&[(0.5, 0.02), (0.7, 0.2), (0.85, 0.45), (0.75, 0.7), (0.5, 0.98), (0.25, 0.7), (0.15, 0.45), (0.3, 0.2)]];

/// Two petals, apart.
const PETALS: [Polygon; 2] = [&[(0.1, 0.5), (0.3, 0.3), (0.5, 0.5), (0.3, 0.7)], &[(0.55, 0.55), (0.8, 0.45), (0.9, 0.8), (0.65, 0.9)]];

// ---- the shapes -----------------------------------------------------------------------------------------------------------------------

/// A polygon of art in shares of its member's frame: the points in order, the last of which goes back to the first.
type Polygon = &'static [(f64, f64)];

/// What a `Geometry` row says: its type and, for each cell, its name, formula, value text and unit.
type RowSays = (String, Vec<(String, Option<String>, String, Option<String>)>);

/// The text of a `POLYLINE` of the shares `points`.
fn polyline(points: &[(f64, f64)]) -> String {
    let pairs: Vec<String> = points.iter().map(|(x, y)| format!("{x},{y}")).collect();
    format!("POLYLINE(0,0,{})", pairs.join(","))
}

/// One `Geometry` section of art in a frame `w` by `h`: a `RelMoveTo` to the first point and one `PolylineTo` through the rest, back to the first, its end a formula of the size with the value that
/// formula has. `NoLine` 1 as the art has.
fn polygon_section(ix: usize, polygon: Polygon, (w, h): (f64, f64)) -> String {
    let (x, y) = polygon[0];
    let (xv, yv) = (x * w, y * h);
    let rest: Vec<(f64, f64)> = polygon[1..].to_vec();
    format!(
        r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="0"/><Cell N="NoLine" V="1"/><Row T="RelMoveTo" IX="1"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="{xv}" F="Width*{x}"/><Cell N="Y" V="{yv}" F="Height*{y}"/><Cell N="A" V="{a}" U="POLYLINE"/></Row></Section>"#,
        a = polyline(&rest)
    )
}

/// The cells of a member 1 by 1 inch in the middle of the group, filled with `color`.
fn member_cells(color: &str) -> String {
    format!(
        r##"<Cell N="PinX" V="0.5" F="GUARD(Sheet.5!Width*0.5)"/><Cell N="PinY" V="0.5" F="GUARD(Sheet.5!Height*0.5)"/><Cell N="Width" V="1" F="GUARD(Sheet.5!Width)"/><Cell N="Height" V="1" F="GUARD(Sheet.5!Height)"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{color}"/>"##
    )
}

fn art_member(id: u32, name: &str, color: &str, polygons: &[Polygon]) -> String {
    let sections: String = polygons.iter().enumerate().map(|(i, p)| polygon_section(i, p, (1.0, 1.0))).collect();
    shape_with(id, &format!(r#" Type="Shape" Name="{name}" NameU="{name}""#), &format!("{}{sections}", member_cells(color)))
}

/// A synthetic plant: a group of a footprint, three art members and a member of words.
fn plant_master() -> MasterSpec {
    let footprint = shape_with(
        6,
        r#" Type="Shape" Name="Footprint" NameU="Footprint""#,
        &format!(
            r#"{}<Section N="Geometry" IX="0"><Cell N="NoShow" V="1"/><Cell N="NoFill" V="1"/><Row T="Ellipse" IX="1"><Cell N="X" V="0.5" F="Width*0.5"/><Cell N="Y" V="0.5" F="Height*0.5"/><Cell N="A" V="1" F="Width"/><Cell N="B" V="0.5" F="Height*0.5"/><Cell N="C" V="0.5" F="Width*0.5"/><Cell N="D" V="1" F="Height"/></Row></Section>"#,
            member_cells("#FFFFFF")
        ),
    );
    let art =
        [art_member(7, "Art 1", "#2E7D32", &NESTED), art_member(8, "Art 2", "#C62828", &LEAF), art_member(9, "Art 3", "#F9A825", &PETALS)].concat();
    let dates = shape_with(
        10,
        r#" Type="Shape" Name="Dates" NameU="Dates""#,
        &format!(
            r#"{}<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Cell N="NoLine" V="1"/><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#,
            member_cells("#FFFFFF")
        ),
    );
    let group = format!(
        r#"<Cell N="PinX" V="0.5" F="Width*0.5"/><Cell N="PinY" V="0.5" F="Height*0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>{LOOK}<Cell N="FillPattern" V="0"/><Cell N="LinePattern" V="0"/><Shapes>{footprint}{art}{dates}</Shapes>"#
    );
    MasterSpec::new(1, "Plant").attrs(&ids(701, 801)).shapes(&shape_with(5, r#" Type="Group""#, &group))
}

/// A blank drawing with the plant dropped at each of `at`.
fn planted(dir: &Dir, at: &[(f64, f64)]) -> Session {
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(plant_master()).page(PageSpec::new(1, "Page-1").without_part()).build();
    let path = dir.write("plants.vssx", &bytes);
    let mut s = diacraft_testkit::fixtures::landscape_session();
    open(&mut s, &path);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for (x, y) in at {
        run(&mut s, "shape.drop", json!({ "master": "Plant", "stencil": "file-1", "page": page, "x": x, "y": y }));
    }
    s
}

/// A shape of a page 2 by 1 inches with `sections`, drawn from a `.vsdx` (a drawing made by another program).
fn drawing(sections: &str, color: &str) -> Vec<u8> {
    let inner = format!(
        r##"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.02"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{color}"/>{sections}"##
    );
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shape(1, &inner)))
        .build()
}

fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("in.vsdx", bytes) }));
    s
}

/// The `draw:enhanced-path` of each custom shape of `content`, in order.
fn paths_of(content: &str) -> Vec<String> {
    content.split("draw:enhanced-path=\"").skip(1).map(|rest| rest.split('"').next().unwrap_or_default().to_owned()).collect()
}

/// Asserts that the drawing `again` draws as `s` does, to within [`PIXEL_SLACK`].
#[track_caller]
fn assert_same_picture(made: &Document, read: &Document, what: &str) {
    let (a, b) = (drawn(made), drawn(read));
    assert_eq!((a.0, a.1, a.2.len()), (b.0, b.1, b.2.len()), "{what}: the picture's size");
    let worst = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs()).max().unwrap_or(0);
    assert!(worst <= PIXEL_SLACK, "{what}: the picture differs by {worst}");
    assert!(a.2.iter().any(|v| *v != 255), "{what}: the picture is not blank");
}

/// Every row of every `Geometry` section of the shapes of the first page, members included, as the shapes draw them (their own rows over their master's), in order.
fn rows_of(doc: &Document) -> Vec<(u32, u32, Vec<RowSays>)> {
    let page = doc.pages.get(0).unwrap();
    let resolver = diacraft_doc::Resolver::new(doc);
    let mut out = Vec::new();
    let owner = diacraft_doc::Owner::Page(page.id);
    let mut shapes = Vec::new();
    for top in page.shapes.iter() {
        let mut walk = vec![(top.id, top)];
        while let Some((id, s)) = walk.pop() {
            shapes.push(id);
            walk.extend(s.children.iter().map(|m| (m.id, m)));
        }
    }
    shapes.sort_unstable();
    for id in shapes {
        let shape = doc.find_shape(owner, id).unwrap();
        let sheet = diacraft_doc::SheetRef::Shape(shape);
        for ix in 0..16 {
            let key = diacraft_doc::SectionKey::new("Geometry", Some(ix));
            let Some(rows) = resolver.effective_rows(&sheet, &key) else { continue };
            let said = rows
                .iter()
                .map(|r| {
                    let mut cells: Vec<_> = r
                        .cells
                        .iter()
                        .map(|(name, found)| {
                            let (formula, cell) = (found.formula.cell, found.value.cell);
                            (
                                name.as_str().to_owned(),
                                formula.and_then(|c| c.formula.text()).map(str::to_owned),
                                cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default(),
                                cell.and_then(|c| c.unit.as_deref()).map(str::to_owned),
                            )
                        })
                        .collect();
                    cells.sort();
                    (r.row_type.as_deref().unwrap_or_default().to_owned(), cells)
                })
                .collect();
            out.push((id, ix, said));
        }
    }
    out
}

// ---- the tests ------------------------------------------------------------------------------------------------------------------------

/// A shape of a `.vsdx` with a `PolylineTo` row is written to an `.odg` as its lines, with no note.
#[test]
fn a_polyline_shape_of_another_programs_file_is_saved_as_its_lines() {
    let dir = Dir::new();
    let section = r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="POLYLINE(1,1,0.5,1,1,0,1.5,1,2,0)" U="POLYLINE"/></Row></Section>"#;
    let mut s = opened(&dir, &drawing(section, "#4472C4"));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    // The frame is 2 by 1 inches; the points are lengths in it, and y runs down the view box.
    assert_eq!(paths_of(&content), ["M 0 21600 L 5400 0 10800 21600 16200 0 21600 21600 0 21600 Z N"], "{content}");
    let again = reopened(&dir);
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "a polyline of a .vsdx");
    assert_eq!(rows_of(s.document().unwrap()), rows_of(again.document().unwrap()), "the rows come back as they were");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// Three sections of polygons with `NoLine` 1, one inside another, are the three subpaths of one set that fills by even-odd and is not stroked, so that the middle one is a hole in another
/// program's picture as it is in DiaCraft's; and the picture the program draws before the save and after a reopen is the same.
#[test]
fn a_filled_area_of_several_sections_of_polylines_is_one_fill_rule() {
    let dir = Dir::new();
    let sections: String = NESTED.iter().enumerate().map(|(i, p)| polygon_section(i, p, (2.0, 1.0))).collect();
    let mut s = opened(&dir, &drawing(&sections, "#2E7D32"));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    let paths = paths_of(&content);
    assert_eq!(paths.len(), 1, "{content}");
    // One set (one `N`), three closed subpaths, not stroked: the even-odd fill of the three needs no more.
    assert_eq!(
        paths[0],
        "M 1080 20520 L 20520 20520 20520 1080 1080 1080 1080 20520 Z M 4320 17280 L 17280 17280 17280 4320 4320 4320 4320 17280 Z M 7560 14040 L 14040 14040 14040 7560 7560 7560 7560 14040 Z S N",
        "{content}"
    );
    let again = reopened(&dir);
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "nested polygons");
    assert_markup_draws_as_the_session(&s, &dir.read("a.odg"), "nested polygons");
}

/// A shape of polylines comes back as DiaCraft drew it: the rows, their cells and the picture.
#[test]
fn a_polyline_shape_comes_back_as_diacraft_drew_it() {
    let dir = Dir::new();
    let mut s = planted(&dir, &[(3.0, 3.0)]);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let again = reopened(&dir);
    assert_eq!(rows_of(s.document().unwrap()), rows_of(again.document().unwrap()), "the rows and the cells");
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "a plant");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let before = dir.read("a.odg");
    let mut later = reopened(&dir);
    let unedited = save(&mut later);
    assert_eq!(unedited["edited"], false, "{unedited}");
    assert_eq!(dir.read("a.odg"), before, "an unedited save is the same bytes");
}

/// The text of a `PolylineTo` row's `A` cell, as hostile as a file may hold it.
fn row_text() -> impl Strategy<Value = String> {
    let number = prop_oneof![
        Just("0".to_owned()),
        Just("1".to_owned()),
        Just("0.25".to_owned()),
        Just("-3".to_owned()),
        Just("1e300".to_owned()),
        Just("1e999".to_owned()),
        Just("NaN".to_owned()),
        Just("inf".to_owned()),
        Just(String::new()),
        (-2.0..2.0f64).prop_map(|v| format!("{v:.4}")),
    ];
    prop_oneof![
        prop::collection::vec(number, 0..9).prop_map(|n| format!("POLYLINE({})", n.join(","))),
        "[PLY()0-9, .e+-]{0,40}",
        Just(String::new()),
        Just("NURBS(1,1,0,0)".to_owned()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Any text in the `A` cell of a `PolylineTo` row of a drawing is written or refused (a rectangle and one note), never a panic, and the saved file reads back with the rows as they were.
    #[test]
    fn any_text_of_a_polyline_row_is_written_or_refused_and_reads_back_as_it_was(a in row_text()) {
        let dir = Dir::new();
        let text = diacraft_testkit::package::esc(&a);
        let section = format!(
            r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="1" F="Height"/><Cell N="A" V="{text}" U="POLYLINE"/></Row></Section>"#
        );
        let mut s = opened(&dir, &drawing(&section, "#4472C4"));
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        prop_assert!(saved["warning_count"].as_u64().unwrap_or(9) <= 1, "{saved}");
        let again = reopened(&dir);
        prop_assert_eq!(rows_of(s.document().unwrap()), rows_of(again.document().unwrap()));
    }
}

/// The four crops of the garden stencil save to an `.odg` with no rectangle in place of their art and with no note, and another program draws what DiaCraft draws. A synthetic plant stands for them, four times.
#[test]
fn the_crops_save_as_odg_with_no_rectangle() {
    let dir = Dir::new();
    let mut s = planted(&dir, &[(2.0, 2.0), (4.0, 2.0), (6.0, 2.0), (8.0, 2.0)]);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "no member is written as a rectangle: {saved}");
    let content = content_of(&dir.read("a.odg"));
    let paths = paths_of(&content);
    // For each plant: a footprint (its ellipse, hidden), three art members of no line (a set that ends `S N`) and the member of words (a rectangle of no fill and no line, hidden).
    let art: Vec<&String> = paths.iter().filter(|p| p.ends_with(" Z S N")).collect();
    assert_eq!(art.len(), 12, "three art members of each of four plants, each a path of its own polygons: {paths:?}");
    assert!(art.iter().all(|p| !p.starts_with("M 0 0 L 21600 0 21600 21600 0 21600 Z")), "no placeholder rectangle: {paths:?}");
    // 8 corners of the leaf, closed by its own first point.
    assert!(
        paths.iter().any(|p| p.matches(' ').count() > 16 && p.contains("M 10800 21168 L 15120 17280")),
        "the leaf is written through its corners: {paths:?}"
    );
    let again = reopened(&dir);
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "four plants");
    assert_markup_draws_as_the_session(&s, &dir.read("a.odg"), "four plants");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A polyline whose path would be longer than a file's reader takes in one attribute is written as a rectangle for other programs, one note, and a file that DiaCraft
/// reads back with its rows.
#[test]
fn a_polyline_too_long_for_one_attribute_is_a_rectangle_and_the_file_opens() {
    let dir = Dir::new();
    // 49,000 points whose lengths are a seventh and two sevenths of a frame of 7 by 7: the constructor is short and each view coordinate has six decimals, over a mebibyte of path.
    let a = format!("POLYLINE(1,1{})", ",1,1,2,2".repeat(24_500));
    let section = format!(
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="7" F="Width"/><Cell N="Y" V="7" F="Height"/><Cell N="A" V="{a}" U="POLYLINE"/></Row></Section>"#
    );
    let inner = format!(
        r##"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="7"/><Cell N="Height" V="7"/><Cell N="LocPinX" V="3.5"/><Cell N="LocPinY" V="3.5"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="FillPattern" V="0"/>{section}"##
    );
    let bytes = VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shape(1, &inner)))
        .build();
    let mut s = opened(&dir, &bytes);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 1, "one note: the outline is a rectangle for other programs: {saved}");
    let said = warnings(&saved);
    assert!(
        said.iter()
            .any(|w| w.contains("has an outline that is written as a rectangle") && w.contains("read its own outline from the data kept with it")),
        "the note says what the rectangle is: {said:?}"
    );
    let content = content_of(&dir.read("a.odg"));
    assert!(paths_of(&content).iter().any(|p| p == "M 0 0 L 21600 0 21600 21600 0 21600 Z N"), "the markup holds the placeholder rectangle");
    let again = reopened(&dir);
    assert_eq!(rows_of(s.document().unwrap()), rows_of(again.document().unwrap()), "the rows come back");
}

/// A `.vsdx` page of `shapes` small shapes, each one polyline of `points` points back to its start.
#[expect(clippy::cast_precision_loss, reason = "the test's grid positions are small counts, exact in f64")]
fn many_polylines(shapes: usize, points: usize) -> Vec<u8> {
    let pairs: Vec<&str> = (0..points).map(|i| if i % 2 == 0 { "0.5,1" } else { "1,0.5" }).collect();
    let a = format!("POLYLINE(0,0,{})", pairs.join(","));
    let section = format!(
        r#"<Section N="Geometry" IX="0"><Cell N="NoLine" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="{a}" U="POLYLINE"/></Row></Section>"#
    );
    let xml: String = (0..shapes)
        .map(|i| {
            let (x, y) = (0.2 + 0.2 * (i % 50) as f64, 0.2 + 0.2 * (i / 50) as f64);
            shape(
                u32::try_from(i + 1).unwrap(),
                &format!(
                    r##"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="0.2"/><Cell N="Height" V="0.2"/><Cell N="LocPinX" V="0.1"/><Cell N="LocPinY" V="0.1"/><Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#2E7D32"/>{section}"##
                ),
            )
        })
        .collect();
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&xml)).build()
}

/// The warnings of a save's answer as text.
fn warnings(saved: &serde_json::Value) -> Vec<String> {
    saved["warnings"].as_array().map(|w| w.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// **A drawing whose outlines are more than a read takes saves** (about 690,000 points fill a read): the shapes after the room is used are rectangles for other programs, each with its note,
/// one note says how many they are, and every shape comes back as DiaCraft drew it.
#[test]
fn a_drawing_past_the_reads_points_saves_with_the_last_shapes_as_rectangles() {
    let dir = Dir::new();
    let mut s = opened(&dir, &many_polylines(1_750, 400));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let said = warnings(&saved);
    let summary: Vec<&String> = said.iter().filter(|w| w.contains("with every outline as a path, the file takes more memory")).collect();
    assert_eq!(summary.len(), 1, "one note says how many: {}", summary.len());
    let count: usize = summary[0].split(' ').next().unwrap().parse().unwrap();
    assert!((50..400).contains(&count), "the shapes past some 650,000 points are rectangles: {}", summary[0]);
    assert_eq!(saved["warning_count"].as_u64(), Some(count as u64 + 1), "each rectangle has its note besides");
    let content = content_of(&dir.read("a.odg"));
    let paths = paths_of(&content);
    assert_eq!(paths.len(), 1_750);
    let rectangle = "M 0 0 L 21600 0 21600 21600 0 21600 Z N";
    assert!(paths[..1_750 - count].iter().all(|p| p != rectangle), "the first shapes of the page have their outlines");
    assert!(paths[1_750 - count..].iter().all(|p| p == rectangle), "the last {count} are rectangles");
    let again = reopened(&dir);
    assert_eq!(rows_of(s.document().unwrap()), rows_of(again.document().unwrap()), "every shape comes back as DiaCraft drew it");
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "past the room");
}

/// A drawing of 600,000 points, just under the room, saves with every outline as a path and no note.
#[test]
fn a_drawing_just_under_the_room_saves_every_outline_as_a_path() {
    let dir = Dir::new();
    let mut s = opened(&dir, &many_polylines(1_500, 400));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{:?}", warnings(&saved).first());
    let paths = paths_of(&content_of(&dir.read("a.odg")));
    assert_eq!(paths.len(), 1_500);
    assert!(paths.iter().all(|p| p != "M 0 0 L 21600 0 21600 21600 0 21600 Z N"));
}

// ---- plants of the densest crop ------------------------------------------------------------------------------------------------------

/// The cells of an art member of the dense plant, with the frame formulas the crops' art holds.
fn dense_cells(color: &str) -> String {
    format!(
        r##"<Cell N="PinX" V="0.5" F="GUARD(Sheet.5!Width*0.5)"/><Cell N="PinY" V="0.5" F="GUARD(Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.7,0.5))"/><Cell N="Width" V="1" F="GUARD(Sheet.5!Width*IF(Sheet.5!Prop.Spacing>0,0.6,1))"/><Cell N="Height" V="1" F="GUARD(Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.6,1))"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{color}"/>"##
    )
}

/// One outline of thirteen points round the point (`cx`, `cy`) of a member, back to its first, at four decimals, as the art is written: a `RelMoveTo` and a `PolylineTo`.
#[expect(clippy::cast_precision_loss, reason = "a dense outline's point index is below 14, exact in f64")]
fn dense_section(ix: usize, (cx, cy): (f64, f64)) -> String {
    let at = |k: usize| {
        let a = std::f64::consts::TAU * (k % 14) as f64 / 14.0;
        ((cx + 0.04 * a.cos()) * 10_000.0).round() / 10_000.0
    };
    let up = |k: usize| {
        let a = std::f64::consts::TAU * (k % 14) as f64 / 14.0;
        ((cy + 0.04 * a.sin()) * 10_000.0).round() / 10_000.0
    };
    let pairs: Vec<String> = (1..=13).map(|k| format!("{},{}", at(k), up(k))).collect();
    let (x, y) = (at(0), up(0));
    format!(
        r#"<Section N="Geometry" IX="{ix}"><Cell N="NoLine" V="1"/><Row T="RelMoveTo" IX="1"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="{x}" F="Width*{x}"/><Cell N="Y" V="{y}" F="Height*{y}"/><Cell N="A" V="POLYLINE(0,0,{a})" U="POLYLINE"/></Row></Section>"#,
        a = pairs.join(",")
    )
}

/// A synthetic plant of the counts of the densest crop of the garden stencils, Curly Endive: 67 members (a footprint, 65 of art and one of words), 205 outlines and 2,665 points in all.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the dense plant's members and outline points are small counts, exact in f64 and below u32"
)]
fn dense_master() -> MasterSpec {
    let footprint = shape_with(
        6,
        r#" Type="Shape" Name="Footprint" NameU="Footprint""#,
        &format!(
            r#"{}<Section N="Geometry" IX="0"><Cell N="NoShow" V="1"/><Cell N="NoFill" V="1"/><Row T="Ellipse" IX="1"><Cell N="X" V="0.5" F="Width*0.5"/><Cell N="Y" V="0.5" F="Height*0.5"/><Cell N="A" V="1" F="Width"/><Cell N="B" V="0.5" F="Height*0.5"/><Cell N="C" V="0.5" F="Width*0.5"/><Cell N="D" V="1" F="Height"/></Row></Section>"#,
            member_cells("#FFFFFF")
        ),
    );
    let art: String = (0..65usize)
        .map(|m| {
            let outlines = if m < 10 { 4 } else { 3 };
            let sections: String = (0..outlines)
                .map(|i| dense_section(i, (0.1 + 0.8 * ((m * 7 + i) % 13) as f64 / 12.0, 0.1 + 0.8 * ((m * 5 + i) % 11) as f64 / 10.0)))
                .collect();
            let name = format!("Art {}", m + 1);
            shape_with(7 + m as u32, &format!(r#" Type="Shape" Name="{name}" NameU="{name}""#), &format!("{}{sections}", dense_cells("#2E7D32")))
        })
        .collect();
    let dates = shape_with(
        72,
        r#" Type="Shape" Name="Dates" NameU="Dates""#,
        &format!(
            r#"{}<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Cell N="NoLine" V="1"/><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#,
            member_cells("#FFFFFF")
        ),
    );
    let group = format!(
        r#"<Cell N="PinX" V="0.5" F="Width*0.5"/><Cell N="PinY" V="0.5" F="Height*0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>{LOOK}<Cell N="FillPattern" V="0"/><Cell N="LinePattern" V="0"/><Section N="Property"><Row N="Spacing"><Cell N="Value" V="0"/></Row></Section><Shapes>{footprint}{art}{dates}</Shapes>"#
    );
    MasterSpec::new(1, "Dense").attrs(&ids(702, 802)).shapes(&shape_with(5, r#" Type="Group""#, &group))
}

/// A blank drawing with `count` dense plants.
#[expect(clippy::cast_precision_loss, reason = "the dense plants' grid positions are small counts, exact in f64")]
fn dense_plants(dir: &Dir, count: usize) -> Session {
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(dense_master()).page(PageSpec::new(1, "Page-1").without_part()).build();
    let path = dir.write("dense.vssx", &bytes);
    let mut s = diacraft_testkit::fixtures::landscape_session();
    open(&mut s, &path);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for i in 0..count {
        let (x, y) = (0.6 + 0.5 * (i % 20) as f64, 0.6 + 0.5 * (i / 20) as f64);
        run(&mut s, "shape.drop", json!({ "master": "Dense", "stencil": "file-1", "page": page, "x": x, "y": y }));
    }
    s
}

/// `count` dense plants save as `.odg`, every outline real or a rectangle that the notes say (the writer that wrote no polyline saved this many of such plants, so the save is not refused), and the
/// file reads back with as many plants and the same picture.
fn dense_plants_save(count: usize, all_paths: bool) {
    let dir = Dir::new();
    let mut s = dense_plants(&dir, count);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let said = warnings(&saved);
    let past: usize = said
        .iter()
        .find(|w| w.contains("with every outline as a path, the file takes more memory"))
        .map_or(0, |w| w.split(' ').next().unwrap().parse().unwrap());
    eprintln!("OUTLINES {count} dense plants: {past} rectangles, {:?}", saved["warning_count"]);
    if all_paths {
        assert_eq!(past, 0, "every outline is a path: {said:?}");
    }
    let expected = if past == 0 { 0 } else { past as u64 + 1 };
    assert_eq!(saved["warning_count"].as_u64(), Some(expected), "a note for each rectangle and one that says how many, or none: {:?}", said.first());
    let paths = paths_of(&content_of(&dir.read("a.odg")));
    assert_eq!(paths.iter().filter(|p| *p == "M 0 0 L 21600 0 21600 21600 0 21600 Z N").count(), past, "the rectangles are those the note counts");
    let again = reopened(&dir);
    assert_eq!(again.document().unwrap().pages.get(0).unwrap().shapes.len(), count);
    assert_same_picture(s.document().unwrap(), again.document().unwrap(), "dense plants");
}

/// The synthetic plant itself: a few of them save with every outline a path.
#[test]
fn a_few_plants_of_the_densest_crop_save_with_every_outline_a_path() {
    dense_plants_save(3, true);
}

/// **150 plants save**, every outline a path or a rectangle that the notes say: the writer that wrote no polyline saved this many, so the save is not refused. About six
/// outlines in ten are paths, which fill what a read takes, and the later ones are rectangles.
///
/// It takes about 20 seconds and 1.1 GB, so it is not run by default: `cargo nextest run -p diacraft-engine --test it -E 'test(odg_polyline::)' --run-ignored all`.
#[test]
#[ignore = "about 20 s and 1.1 GB; see the doc comment"]
fn a_hundred_and_fifty_plants_of_the_densest_crop_save() {
    dense_plants_save(150, false);
}
