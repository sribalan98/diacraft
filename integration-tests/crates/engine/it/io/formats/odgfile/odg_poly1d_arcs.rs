//! A one-dimensional figure whose geometry has an arc or is a closed area is written to an `.odg` as the `draw:path` it draws, in the page's coordinates: the arc as the
//! cubic curves of DiaCraft's own arithmetic (`C` in `svg:d`), cut where the arc turns on the page so that the box of the path is the box of the figure, and an area that
//! fills closed with `Z`, which another program fills with the style's fill. **The standard markup is tested apart from DiaCraft's own data**: the file with every attribute of DiaCraft's
//! namespace taken out (what a program that knows only the standard reads) draws the picture the session draws, and the whole file reads back as the session has the shape.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::assert_saves_again_as_no_edit;
use crate::stencil::families::stencils2_support::{assert_reads_back_as_made, drawn};
use crate::support::odg_build::{Dir, content_of};
use crate::{blank_session, run};

/// The pixels to the inch the two pictures are drawn at: a pixel is 0.005 inch (an eighth of a millimetre).
const FINE: f64 = 200.0;

/// A pixel is ink when a channel is below this on white paper.
const INK: u8 = 240;

/// The value of the attribute `name` of the first element that starts with `open` in `content`.
pub(crate) fn attr(content: &str, open: &str, name: &str) -> Option<String> {
    let from = content.find(open)?;
    let tag = content.get(from..)?.split('>').next()?;
    let key = format!(" {name}=\"");
    let at = tag.find(&key)? + key.len();
    Some(tag.get(at..)?.split('"').next()?.to_owned())
}

/// The file `bytes` opened as a program that knows only the standard reads it: every attribute of DiaCraft's namespace taken out of the drawing, so that each shape is what its markup says.
pub(crate) fn markup_only(bytes: &[u8]) -> Session {
    let dir = Dir::new();
    let path = dir.write("markup.odg", &crate::draw::connect::conn_points::conn_points_files::without_extension_attributes(bytes));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The first page of `doc` drawn at [`FINE`] pixels to the inch on white paper: its width and, for each pixel, whether it is ink.
fn ink(doc: &diacraft_doc::Document) -> (usize, Vec<bool>) {
    let page = doc.pages.get(0).unwrap().id;
    let view = diacraft_render::View::fit_page(doc, page, FINE).unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    (frame.width as usize, frame.rgba_premul.chunks(4).map(|p| p.iter().take(3).any(|c| *c < INK)).collect())
}

/// The pixels of `a` that are ink with no ink of `b` within a pixel of them (at most 8, as `(x, y)`), and how many there are.
fn lone_ink(width: usize, a: &[bool], b: &[bool]) -> (usize, Vec<(usize, usize)>) {
    let height = a.len() / width.max(1);
    let mut lone = Vec::new();
    let mut count = 0;
    for (i, _) in a.iter().enumerate().filter(|(_, inked)| **inked) {
        let (x, y) = (i % width, i / width);
        let near = (y.saturating_sub(1)..=(y + 1).min(height - 1))
            .any(|yy| (x.saturating_sub(1)..=(x + 1).min(width - 1)).any(|xx| b.get(yy * width + xx).copied().unwrap_or(false)));
        if !near {
            count += 1;
            if lone.len() < 8 {
                lone.push((x, y));
            }
        }
    }
    (count, lone)
}

/// **The standard markup of the file `bytes` draws the figure the session `s` draws**: drawn at 200 pixels to the inch, every pixel of ink of either picture has ink of the other within a
/// pixel of it (0.005 inch), and the picture is not blank, so that another program that draws the markup draws the arc, the circle or the area, and not a straight line. (The ink is compared and
/// not the shades of each pixel: the session draws an arc from its row and the file holds it as cubics, which the rasterizer cuts into other straight pieces, and the anti-aliasing of a
/// hairline 0.17 pixel wide at 50 to the inch moves by tens of levels for a tenth of a pixel; measured on Center Drag Circle, 47 levels.)
#[track_caller]
pub(crate) fn assert_markup_draws_as_the_session(s: &Session, bytes: &[u8], what: &str) {
    let markup = markup_only(bytes);
    let ((wa, a), (wb, b)) = (ink(s.document().unwrap()), ink(markup.document().unwrap()));
    assert_eq!((wa, a.len()), (wb, b.len()), "{what}: the picture's size");
    let inked = a.iter().filter(|v| **v).count();
    assert!(inked > 0, "{what}: the picture is not blank");
    let (session_only, at) = lone_ink(wa, &a, &b);
    assert_eq!(session_only, 0, "{what}: the session draws ink the standard markup does not draw near it, at {at:?} of {inked} pixels of ink");
    let (markup_only, at) = lone_ink(wa, &b, &a);
    assert_eq!(markup_only, 0, "{what}: the standard markup draws ink the session does not draw near it, at {at:?}");
}

/// The `svg:d` of the first `draw:path` of `content`, which must hold no straight `draw:line` and no polyline.
#[track_caller]
pub(crate) fn path_data(content: &str, what: &str) -> String {
    assert!(content.contains("<draw:path "), "{what}: a path: {content}");
    assert!(!content.contains("<draw:line ") && !content.contains("<draw:polyline ") && !content.contains("<draw:connector "), "{what}: {content}");
    attr(content, "<draw:path ", "svg:d").unwrap_or_else(|| panic!("{what}: the path's data: {content}"))
}

/// A Comm-link dropped at (4, 3) of a new drawing (a one-dimensional figure of its own geometry, 1.5 inch long: `Fixed1D`), its geometry then changed by `rows`, the cells to write (as
/// `Geometry1.X2` names them), after a row of the type `insert` is added after its move when there is one: the session, the page's `ID` and the shape's. The rows are written by
/// `sheet.add_row` and `sheet.set_cells`, the commands the ShapeSheet window sends, on a figure dropped by `shape.drop`.
fn changed_link(insert: Option<&str>, cells: &[(&str, &str)]) -> (Session, u32, u32) {
    let mut s = blank_session();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    // The first batch's Comm-link, 1.5 inches long (`network.comm-link` has its spec's length and frame): the drop copies its master into the
    // drawing.
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let made = run(&mut s, "shape.drop", json!({ "master": "legacy.comm-link", "stencil": "legacy-network", "page": page, "x": 4.0, "y": 3.0 }));
    let id = u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("a shape: {made}"))).unwrap();
    if let Some(kind) = insert {
        run(&mut s, "sheet.add_row", json!({ "page": page, "id": id, "section": "Geometry1", "type": kind, "after": 1 }));
    }
    let writes: Vec<Value> = cells.iter().map(|(name, formula)| json!({ "page": page, "id": id, "cell": name, "formula": formula })).collect();
    run(&mut s, "sheet.set_cells", json!({ "writes": writes }));
    (s, page, id)
}

/// A Comm-link whose first leg is **one arc**: an `ArcTo` from its begin to a tenth of its length that bows a tenth of its length off the line, then the rest of the zigzag.
fn arc_link() -> (Session, u32, u32) {
    changed_link(Some("ArcTo"), &[("Geometry1.X2", "Width*0.1"), ("Geometry1.Y2", "0"), ("Geometry1.A2", "Width*0.1")])
}

/// A Comm-link whose geometry is **a closed area that fills**: its six points made a pentagon on its length, back to its begin, `NoFill` 0, and a red fill.
fn area_link() -> (Session, u32, u32) {
    let (mut s, page, id) = changed_link(
        None,
        &[
            ("Geometry1.X2", "Width"),
            ("Geometry1.Y2", "0"),
            ("Geometry1.X3", "Width*0.75"),
            ("Geometry1.Y3", "Width*0.25"),
            ("Geometry1.X4", "Width*0.5"),
            ("Geometry1.Y4", "Width*0.5"),
            ("Geometry1.X5", "Width*0.25"),
            ("Geometry1.Y5", "Width*0.25"),
            ("Geometry1.X6", "0"),
            ("Geometry1.Y6", "0"),
            ("Geometry1.NoFill", "0"),
        ],
    );
    run(&mut s, "shape.format", json!({ "ids": [id], "page": page, "fill": "#ff0000" }));
    (s, page, id)
}

/// The value of the cell `name` of the shape.
fn cell(s: &mut Session, page: u32, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }))["value"].clone()
}

/// **A one-dimensional figure with an arc**, saved as an `.odg`, is a `draw:path` of the curves of the arc and the lines after it (no straight line, nothing closed), which draws the picture
/// the session draws when only the standard markup is read; the file reads back as the session has the shape, the same ends and the same picture, and saves again as no edit.
#[test]
fn a_figure_with_an_arc_saved_as_an_odg_is_a_path_of_its_curves_that_draws_the_arc() {
    let (mut s, page, id) = arc_link();
    assert_eq!(run(&mut s, "sheet.read", json!({ "page": page, "id": id })).to_string().matches("\"ArcTo\"").count(), 1, "one arc");
    let dir = Dir::new();
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let d = path_data(&content, "an arc");
    // The arc (a chord of 0.15 inch bowed 0.15 inch: more than half a turn of a circle) in curves of at most an eighth of a turn, then the five legs of the zigzag.
    assert!(
        d.starts_with("M ") && d.matches(" C ").count() >= 4 && d.matches(" L ").count() == 5 && !d.ends_with('Z'),
        "the arc's curves and the legs, open: {d}"
    );
    assert_markup_draws_as_the_session(&s, &bytes, "an arc");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    for name in ["BeginX", "BeginY", "EndX", "EndY", "Geometry1.X2", "Geometry1.A2"] {
        assert_eq!(cell(&mut s, page, id, name), cell(&mut again, page, id, name), "{name} reads back");
    }
    assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, "an arc as an odg");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// **A line whose geometry is a closed area that fills**, saved as an `.odg`, is a `draw:path` closed with `Z` and a style that fills it, which draws the filled triangle the session draws
/// when only the standard markup is read; the file reads back as the session has the shape and saves again as no edit.
#[test]
fn a_line_whose_geometry_is_a_closed_area_saved_as_an_odg_is_a_path_closed_and_filled() {
    let (mut s, page, id) = area_link();
    assert_eq!(cell(&mut s, page, id, "Geometry1.NoFill"), json!(0.0), "the section fills");
    let dir = Dir::new();
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(saved["warning_count"], 0, "{saved}");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let d = path_data(&content, "an area");
    assert!(d.starts_with("M ") && d.ends_with(" Z") && d.matches(" L ").count() == 5 && !d.contains(" C "), "five sides, closed: {d}");
    assert_markup_draws_as_the_session(&s, &bytes, "an area");
    // The red fill is the markup's: the picture of the markup alone has red inside the triangle.
    let (w, _, pixels) = drawn(markup_only(&bytes).document().unwrap());
    let red = pixels.chunks(4).filter(|p| p[0] > 200 && p[1] < 60 && p[2] < 60).count();
    assert!(red > 100, "the area is filled red ({red} red pixels in a page {w} pixels wide)");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, "an area as an odg");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// **What the markup cannot say is refused whole**: the area of a file opened again, opened up (its last point moved off its first) while it still fills, is filled as if closed and stroked
/// open by DiaCraft, which no path says; its save into the file is refused in words, and the file, the drawing and its undo are as they were. A Save As to `.diacraft` keeps it.
#[test]
fn an_area_of_a_file_opened_up_while_it_fills_is_refused_whole_and_the_file_is_unchanged() {
    let (mut made, page, id) = area_link();
    let dir = Dir::new();
    run(&mut made, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path("a.odg") }));
    run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "Geometry1.X6", "formula": "Width*0.1" }));
    let before = dir.read("a.odg");
    let (steps, document) = (s.history().unwrap().undo_len(), s.document().unwrap().clone());
    let refused = s.execute("file.save", &json!({})).expect_err("an open area that fills").to_string();
    assert!(refused.contains("polyline or a path") && refused.contains("could not be saved"), "{refused}");
    assert_eq!(dir.read("a.odg"), before, "the file is as it was");
    assert_eq!(s.history().unwrap().undo_len(), steps, "the undo is as it was");
    assert!(*s.document().unwrap() == document, "the drawing is as it was");
    let kept = dir.path("kept.diacraft");
    run(&mut s, "file.save_as", json!({ "path": kept }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": kept }));
    assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, "the open area in a .diacraft");
}
