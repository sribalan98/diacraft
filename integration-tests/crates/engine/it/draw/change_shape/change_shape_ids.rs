//! Change Shape gives the result a new `ID` (vector V20),
//! and what reached the old shape by its `ID` reaches the new one (the project rule): the glue of connectors, the formulas that name
//! it on its page and through `Pages[...]`, the ties of containers, lists and callouts, and the anchors of comments. One undo gives everything back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{blank_session, check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The `ID`s of the top-level shapes of page `page`, in the drawing order.
fn order(d: &Document, page: u32) -> Vec<u32> {
    d.page(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// The `Name` of shape `id` of page 1.
fn name_of(d: &Document, id: u32) -> Option<String> {
    d.shape(&d.find_shape(Owner::Page(1), id)?)?.name.as_deref().map(str::to_owned)
}

fn has(d: &Document, page: u32, id: u32) -> bool {
    d.find_shape(Owner::Page(page), id).is_some()
}

fn master_name(d: &Document, page: u32, id: u32) -> Option<String> {
    let at = d.find_shape(Owner::Page(page), id)?;
    let m = d.shape(&at)?.master?;
    d.master(m).and_then(|m| m.name.as_deref().map(str::to_owned))
}

/// The formula of a cell directly under shape `id` of page `page`, if it holds one of its own.
fn formula(d: &Document, page: u32, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(page), id)?;
    match &d.shape(&at)?.sheet.cell(cell)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// The value of a cell directly under shape `id` of page `page`, by inheritance.
fn value(d: &Document, page: u32, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let res = diacraft_doc::Resolver::new(d);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap()
}

/// The `Connect` rows of page 1: (from shape, from cell, to shape, to part).
fn connects(d: &Document) -> Vec<(u32, String, u32, u32)> {
    d.page(1)
        .unwrap()
        .connects
        .iter()
        .map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0)))
        .collect()
}

fn ids(v: &Json) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| u32::try_from(x.as_u64().unwrap()).unwrap()).collect()
}

/// The answer's `renumbered`: (was, now) for each shape changed.
fn renumbered(answer: &Json) -> Vec<(u32, u32)> {
    answer["renumbered"]
        .as_array()
        .unwrap_or_else(|| panic!("the answer names each new ID beside the old one: {answer}"))
        .iter()
        .map(|r| (u32::try_from(r["was"].as_u64().unwrap()).unwrap(), u32::try_from(r["now"].as_u64().unwrap()).unwrap()))
        .collect()
}

/// The new `ID` of the shape that had `was`, from the answer.
fn now_of(answer: &Json, was: u32) -> u32 {
    renumbered(answer).iter().find(|(w, _)| *w == was).map(|(_, now)| *now).unwrap_or_else(|| panic!("shape {was} took no new ID: {answer}"))
}

/// Writes `cell` at `addr` of shape `id` of page `page` as a cell of its own (`sheet.set_cell` adds no row or section).
fn put(s: &mut Session, page: u32, id: u32, addr: CellAddr, cell: Cell) {
    s.edit("test: put", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
        d.write_cell(&sheet, &addr, diacraft_doc::CellEdit::Cell(cell), diacraft_doc::WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
}

fn set_formula(s: &mut Session, page: u32, id: u32, cell: &str, text: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": text}));
}

/// `SUM(DEPENDSON(code, Sheet.<id>!SheetRef(), ...), ...)`.
fn ties(calls: &[(u32, &[u32])]) -> Cell {
    let calls: Vec<String> = calls
        .iter()
        .map(|(code, named)| {
            let named: String = named.iter().map(|id| format!(",Sheet.{id}!SheetRef()")).collect();
            format!("DEPENDSON({code}{named})")
        })
        .collect();
    Cell::with_formula(&format!("SUM({})", calls.join(",")), Some(Value::from_text("0")))
}

// ---- V20: the new ID, its place, the answer, the next drop and undo ------------------------------------------------------------------

#[test]
#[expect(clippy::cast_precision_loss, reason = "the five masters are indexed below five, exact in f64")]
fn v20_the_changed_shape_takes_the_next_free_id_in_its_place_and_the_next_drop_the_one_after() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let made: Vec<u32> = ["square", "circle", "rectangle", "diamond", "triangle"]
        .iter()
        .enumerate()
        .map(|(k, m)| drop_shape(&mut s, m, 1.0 + 1.5 * k as f64, 3.0))
        .collect();
    assert_eq!(made, [1, 2, 3, 4, 5], "a fresh page gives IDs 1 to 5");
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.change", json!({"ids": [3], "master": "ellipse"}));
    assert_eq!(renumbered(&r), [(3, 6)], "the answer names 6 for 3: {r}");
    assert_eq!(ids(&r["changed"]), [6], "changed lists the shapes as they are now: {r}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    let d = doc(&s);
    assert!(!has(d, 1, 3), "shape 3 is gone");
    assert_eq!(order(d, 1), [1, 2, 6, 4, 5], "the Ellipse is in the Rectangle's place: in front of the Square and behind the Diamond ((b))");
    assert_eq!(master_name(d, 1, 6).as_deref(), Some("Ellipse"));
    assert_eq!(name_of(d, 6).as_deref(), Some("Ellipse"), "the page's first Ellipse");
    assert!(near(num(d, 6, "PinX"), num(&before, 3, "PinX")) && near(num(d, 6, "PinY"), num(&before, 3, "PinY")), "where the Rectangle was");
    check_session(&s).unwrap();
    // The next drop takes 7: 3 is not given again.
    let next = drop_shape(&mut s, "circle", 8.0, 3.0);
    assert_eq!(next, 7);
    assert_eq!(name_of(doc(&s), 7).as_deref(), Some("Circle.7"), "Circle 2 holds the name");
    // Two undos give back Rectangle 3 with its cells, and neither 6 nor 7.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "the document is as it was before the change");
    assert!(!has(doc(&s), 1, 6) && !has(doc(&s), 1, 7));
    // A redo gives 6 again, and the session does not give 6 or 7 to a drop after it.
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(order(doc(&s), 1), [1, 2, 6, 4, 5]);
    assert_eq!(drop_shape(&mut s, "circle", 8.0, 5.0), 8, "an ID given once is not given again");
}

/// V28 (R31 (h)): three overlapping Rectangles, 3 sent to the back (drawn 3, 1, 2), changed with `ids` [2, 3, 1]: 2 → 4 "Ellipse", 3 → 5 "Ellipse.5", 1 → 6 "Ellipse.6",
/// each with its old text, drawn 5, 6, 4 from the back; one undo gives back 1, 2, 3 drawn 3, 1, 2.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the three texts are indexed below three, exact in f64")]
fn v28_three_shapes_take_new_ids_in_the_order_of_the_selection_and_keep_their_places() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let texts = ["one", "two", "three"];
    for (k, said) in texts.iter().enumerate() {
        let id = drop_shape(&mut s, "rectangle", 3.0 + 0.3 * k as f64, 3.0 + 0.2 * k as f64);
        assert_eq!(id, u32::try_from(k).unwrap() + 1);
        run(&mut s, "shape.set_text", json!({"id": id, "text": said}));
    }
    run(&mut s, "shape.order", json!({"ids": [3], "to": "back"}));
    assert_eq!(order(doc(&s), 1), [3, 1, 2], "drawn 3, 1, 2 from the back");
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.change", json!({"ids": [2, 3, 1], "master": "ellipse"}));
    assert_eq!(renumbered(&r), [(2, 4), (3, 5), (1, 6)], "{r}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    let d = doc(&s);
    assert_eq!(order(d, 1), [5, 6, 4], "each takes its old shape's place: drawn 5, 6, 4 from the back");
    for (id, name, said) in [(4, "Ellipse", "two"), (5, "Ellipse.5", "three"), (6, "Ellipse.6", "one")] {
        assert_eq!(name_of(d, id).as_deref(), Some(name));
        let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        let text = shape
            .text
            .as_ref()
            .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(&**c) } else { None }).collect::<String>());
        assert_eq!(text.as_deref(), Some(said), "shape {id} keeps its old shape's text");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back 1, 2, 3 drawn 3, 1, 2");
}

#[test]
fn several_shapes_take_new_ids_in_the_order_named_and_a_shape_left_as_it_is_keeps_its_own() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let e = drop_shape(&mut s, "ellipse", 6.0, 2.0);
    let c = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    let line = u32::try_from(run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 6.0}, "to": {"x": 3.0, "y": 6.0}}))["id"].as_u64().unwrap())
        .unwrap();
    let top = *order(doc(&s), 1).iter().max().unwrap();
    // Named bottom first: the order of `ids` decides, not the order of the drawing.
    let r = run(&mut s, "shape.change", json!({"ids": [a, e, c, line], "master": "ellipse"}));
    assert_eq!(renumbered(&r), [(a, top + 1), (c, top + 2)], "each changed shape takes the next free ID, in the order named: {r}");
    assert_eq!(ids(&r["changed"]), [top + 1, top + 2]);
    assert_eq!(ids(&r["unchanged"]), [e], "an Ellipse already keeps its ID");
    assert_eq!(r["skipped"][0]["id"].as_u64(), Some(u64::from(line)), "a connector is skipped and keeps its ID");
    let d = doc(&s);
    assert_eq!(order(d, 1), [top + 1, b, e, top + 2, line], "each takes the place of the shape it replaced");
    // The answer lists what it left as it was in the order named too.
    let mut s = blank_session();
    let (x, y) = (drop_shape(&mut s, "ellipse", 2.0, 2.0), drop_shape(&mut s, "ellipse", 4.0, 2.0));
    let r = run(&mut s, "shape.change", json!({"ids": [y, x], "master": "ellipse"}));
    assert_eq!(ids(&r["unchanged"]), [y, x], "{r}");
    check_session(&s).unwrap();
}

/// V21 (R31 (h)): two Rectangles changed at once take new `ID`s in the order `ids` lists them: [2, 1] gives 2 → 3 "Ellipse" and 1 → 4 "Ellipse.4",
/// and [1, 2] gives 1 → 3 "Ellipse" and 2 → 4 "Ellipse.4"; each keeps its own text, in one undo step.
#[test]
fn v21_two_shapes_changed_at_once_take_new_ids_in_the_order_named() {
    for named in [[1_u32, 2], [2, 1]] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 3.0), 1);
        assert_eq!(drop_shape(&mut s, "rectangle", 5.0, 3.0), 2);
        run(&mut s, "shape.set_text", json!({"id": 1, "text": "alpha"}));
        run(&mut s, "shape.set_text", json!({"id": 2, "text": "beta"}));
        let before = doc(&s).clone();
        let steps = s.history().unwrap().undo_len();
        let r = run(&mut s, "shape.change", json!({"ids": named, "master": "ellipse"}));
        assert_eq!(renumbered(&r), [(named[0], 3), (named[1], 4)], "ids {named:?}: {r}");
        assert_eq!(ids(&r["changed"]), [3, 4]);
        let said = |old: u32| if old == 1 { "alpha" } else { "beta" };
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
        let d = doc(&s);
        let text = |id: u32| {
            let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
            shape
                .text
                .as_ref()
                .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(&**c) } else { None }).collect::<String>())
        };
        assert_eq!(text(3).as_deref(), Some(said(named[0])));
        assert_eq!(text(4).as_deref(), Some(said(named[1])));
        assert_eq!(master_name(d, 1, 3).as_deref(), Some("Ellipse"));
        assert_eq!(master_name(d, 1, 4).as_deref(), Some("Ellipse"));
        assert_eq!(
            (name_of(d, 3).as_deref(), name_of(d, 4).as_deref()),
            (Some("Ellipse"), Some("Ellipse.4")),
            "each name sees the one given before it"
        );
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "one undo gives back 1 and 2");
    }
}

// ---- what reached the old shape reaches the new one -----------------------------------------------------------------------------------

#[test]
fn a_connector_glued_at_a_point_and_one_glued_to_the_whole_shape_follow_the_new_id() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    let at_point =
        u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 0}}))["id"].as_u64().unwrap())
            .unwrap();
    // A shape with no connection point is glued to as a whole (`ToPart` 3, `_XFTRIGGER(Sheet.<id>!EventXFMod)`); the new master's points leave that glue as it is.
    let w = drop_shape(&mut s, "rectangle", 3.0, 7.0);
    s.edit("test: no points", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = (0..page.shapes.len()).find(|at| page.shapes.get(*at).unwrap().id == w).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        // A `Connection` section marked deleted hides the master's points, as a file's `Del="1"` does.
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|sec| sec.name.as_str() != "Connection");
        let mut gone = diacraft_doc::Section::new("Connection", None);
        gone.del = true;
        sheet.sections.push(Arc::new(gone));
        Ok(())
    })
    .unwrap();
    let whole = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": w}, "to": {"id": b, "point": 1}}))["id"].as_u64().unwrap()).unwrap();
    assert!(connects(doc(&s)).iter().any(|c| c.0 == whole && c.2 == w && c.3 == 3), "glued to the whole shape: {:?}", connects(doc(&s)));
    let r = run(&mut s, "shape.change", json!({"ids": [a, w], "master": "ellipse"}));
    let (na, nw) = (now_of(&r, a), now_of(&r, w));
    let d = doc(&s);
    let rows = connects(d);
    assert!(rows.iter().all(|c| c.2 != a && c.2 != w), "no Connect row names a gone shape: {rows:?}");
    assert!(rows.iter().any(|c| c.0 == at_point && c.1 == "BeginX" && c.2 == na), "the point glue names the new ID: {rows:?}");
    assert!(rows.iter().any(|c| c.0 == whole && c.1 == "BeginX" && c.2 == nw && c.3 == 3), "the whole-shape glue names the new ID: {rows:?}");
    let begin = formula(d, 1, at_point, "BeginX").unwrap();
    assert!(begin.contains(&format!("Sheet.{na}!")) && !begin.contains(&format!("Sheet.{a}!")), "{begin}");
    let trigger = formula(d, 1, whole, "BegTrigger").unwrap();
    assert_eq!(trigger, format!("_XFTRIGGER(Sheet.{nw}!EventXFMod)"));
    // The ends go with the new shapes.
    let (bx, wx) = (num(d, at_point, "BeginX"), num(d, whole, "BeginX"));
    run(&mut s, "shape.move", json!({"ids": [na, nw], "dx": 1.0, "dy": 0.0}));
    assert!(near(num(doc(&s), at_point, "BeginX"), bx + 1.0), "the point-glued end moves with the shape");
    assert!(near(num(doc(&s), whole, "BeginX"), wx + 1.0), "the whole-glued end moves with the shape");
    check_session(&s).unwrap();
}

/// V22 (R31 (b)): an end glued to the Rectangle's point at (1, 0.5) of its box is glued after the change to the Ellipse's point at the same place, and one glued to the Rectangle's
/// middle to the Ellipse's middle; `BeginX` and `BeginY` name the new `ID`, the other end, glued to the whole of shape 2, stays as it is, and a move of the Ellipse alone moves the begin
/// with it and not the other end.
#[test]
fn v22_an_end_glued_at_a_point_goes_to_the_new_masters_point_at_the_old_place_and_names_the_new_id() {
    for share in [(1.0, 0.5), (0.5, 0.5)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let b = drop_shape(&mut s, "rectangle", 3.0, 6.0);
        s.edit("test: no points", |d| {
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            let at = (0..page.shapes.len()).find(|at| page.shapes.get(*at).unwrap().id == b).unwrap();
            let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            let mut gone = diacraft_doc::Section::new("Connection", None);
            gone.del = true;
            Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(gone));
            Ok(())
        })
        .unwrap();
        // The point at `share` of a shape's box (no turn, no flip: the box is the pin less the local pin).
        let place = |d: &Document, id: u32| {
            let (w, h) = (num(d, id, "Width"), num(d, id, "Height"));
            (num(d, id, "PinX") - num(d, id, "LocPinX") + share.0 * w, num(d, id, "PinY") - num(d, id, "LocPinY") + share.1 * h)
        };
        let point_at = |d: &Document, id: u32| {
            let (x, y) = place(d, id);
            diacraft_engine::draw::connection_points(d, 1, id).into_iter().find(|p| near(p.x, x) && near(p.y, y)).map(|p| p.index)
        };
        let from = point_at(doc(&s), a).unwrap_or_else(|| panic!("a rectangle has a point at {share:?}"));
        let c =
            u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a, "point": from}, "to": {"id": b}}))["id"].as_u64().unwrap()).unwrap();
        assert!(connects(doc(&s)).contains(&(c, "EndX".to_owned(), b, 3)), "the end is glued to the whole of shape 2: {:?}", connects(doc(&s)));
        let n = now_of(&run(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"})), a);
        let d = doc(&s);
        let at = point_at(d, n).unwrap_or_else(|| panic!("the Ellipse has a point at {share:?}"));
        assert!(
            connects(d).contains(&(c, "BeginX".to_owned(), n, 100 + at)),
            "{share:?}: glued to the Ellipse's point at the old place ({at}): {:?}",
            connects(d)
        );
        for cell in ["BeginX", "BeginY"] {
            let f = formula(d, 1, c, cell).unwrap();
            assert!(f.contains(&format!("Sheet.{n}!Connections.")), "{cell} names the new ID and the point: {f}");
        }
        assert!(connects(d).contains(&(c, "EndX".to_owned(), b, 3)), "the other end stays glued to the whole of shape 2: {:?}", connects(d));
        let (x, y) = place(d, n);
        assert!(near(num(d, c, "BeginX"), x) && near(num(d, c, "BeginY"), y), "{share:?}: the end is where it was");
        let (bx, ex) = (num(d, c, "BeginX"), (num(d, c, "EndX"), num(d, c, "EndY")));
        run(&mut s, "shape.move", json!({"ids": [n], "dx": 1.0, "dy": 0.0}));
        let d = doc(&s);
        assert!(near(num(d, c, "BeginX"), bx + 1.0), "{share:?}: the begin goes with the Ellipse");
        // Where the end glued to the whole of shape 2 goes is the (the place of the box nearest the other end), not Change Shape's: printed for the report only.
        println!("{share:?}: the end on the whole of shape 2 was at {ex:?} and is at {:?}", (num(d, c, "EndX"), num(d, c, "EndY")));
        check_session(&s).unwrap();
    }
}

/// V22 (R31 (b)), the whole-shape case: a rectangle drawn with the Rectangle tool (no master) whose whole a connector's end is glued to is changed to an Ellipse; the end stays glued to
/// the whole of the new shape, its `Connect` row and its trigger name the new `ID`, it follows the new shape when it moves, and the begin, on a stock Rectangle's middle point, is
/// untouched.
#[test]
fn v22_an_end_glued_to_the_whole_of_a_drawn_shape_stays_glued_to_the_whole_of_the_new_one() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let drawn = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 3.5], [8.0, 5.0]]}));
    let d2 = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
    assert!(doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), d2).unwrap()).unwrap().master.is_none(), "a drawn shape has no master");
    // DiaCraft's drawn rectangle has connection points of its own; the reference's had none, so the end was glued to its whole: take them away.
    s.edit("test: no points", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = (0..page.shapes.len()).find(|at| page.shapes.get(*at).unwrap().id == d2).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        Arc::make_mut(&mut shape.sheet).sections.retain(|sec| sec.name.as_str() != "Connection");
        Ok(())
    })
    .unwrap();
    let middle = {
        let d = doc(&s);
        let (x, y) = (num(d, a, "PinX"), num(d, a, "PinY"));
        diacraft_engine::draw::connection_points(d, 1, a).into_iter().find(|p| near(p.x, x) && near(p.y, y)).map(|p| p.index).expect("a middle point")
    };
    let c =
        u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a, "point": middle}, "to": {"id": d2}}))["id"].as_u64().unwrap()).unwrap();
    assert!(connects(doc(&s)).contains(&(c, "EndX".to_owned(), d2, 3)), "glued to the whole of the drawn shape: {:?}", connects(doc(&s)));
    let begin = (formula(doc(&s), 1, c, "BeginX"), num(doc(&s), c, "BeginX"), num(doc(&s), c, "BeginY"));
    let n = now_of(&run(&mut s, "shape.change", json!({"ids": [d2], "master": "ellipse"})), d2);
    let d = doc(&s);
    assert!(connects(d).contains(&(c, "EndX".to_owned(), n, 3)), "the end is glued to the whole of the new shape, by its new ID: {:?}", connects(d));
    assert!(connects(d).contains(&(c, "BeginX".to_owned(), a, 100 + middle)), "the begin is untouched: {:?}", connects(d));
    assert_eq!(formula(d, 1, c, "EndTrigger"), Some(format!("_XFTRIGGER(Sheet.{n}!EventXFMod)")));
    assert_eq!((formula(d, 1, c, "BeginX"), num(d, c, "BeginX"), num(d, c, "BeginY")), begin, "the begin is untouched");
    // The end is on an edge of the new shape's box, and not just inside it.
    let (x, y, w, h) = (num(d, n, "PinX"), num(d, n, "PinY"), num(d, n, "Width"), num(d, n, "Height"));
    let (ex, ey) = (num(d, c, "EndX"), num(d, c, "EndY"));
    let (left, right, bottom, top) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
    let on_a_side = (near(ex, left) || near(ex, right)) && (bottom - 1.0e-6..=top + 1.0e-6).contains(&ey);
    let on_top_or_bottom = (near(ey, bottom) || near(ey, top)) && (left - 1.0e-6..=right + 1.0e-6).contains(&ex);
    assert!(on_a_side || on_top_or_bottom, "the end ({ex}, {ey}) is on the edge of the new shape's box ({left}..{right}, {bottom}..{top})");
    run(&mut s, "shape.move", json!({"ids": [n], "dx": 1.0, "dy": 0.0}));
    let d = doc(&s);
    assert!(num(d, c, "EndX") > ex + 0.5, "the end follows the new shape");
    assert_eq!((num(d, c, "BeginX"), num(d, c, "BeginY")), (begin.1, begin.2), "and the begin stays");
    check_session(&s).unwrap();
}

/// The Triangle case (R31 (b)): an end glued to the Rectangle's point at the middle of its right side, the other end on a Circle 60 mm straight above, goes after a change
/// to Triangle to the Triangle's bottom right corner, the point nearest the old place, and not to the point with the old number or the point nearest the other end.
#[test]
fn v22_an_end_on_a_rectangle_changed_to_a_triangle_goes_to_its_bottom_right_corner() {
    const MM: f64 = 1.0 / 25.4;
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let rect = drop_shape(&mut s, "rectangle", 4.0, 3.0);
    let circle = drop_shape(&mut s, "circle", 4.0, 3.0 + 60.0 * MM);
    let share_point = |d: &Document, id: u32, (fx, fy): (f64, f64)| {
        let (w, h) = (num(d, id, "Width"), num(d, id, "Height"));
        let (x, y) = (num(d, id, "PinX") - num(d, id, "LocPinX") + fx * w, num(d, id, "PinY") - num(d, id, "LocPinY") + fy * h);
        diacraft_engine::draw::connection_points(d, 1, id).into_iter().find(|p| near(p.x, x) && near(p.y, y)).map(|p| p.index)
    };
    let from = share_point(doc(&s), rect, (1.0, 0.5)).expect("the Rectangle's point at the middle of its right side");
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": rect, "point": from}, "to": {"id": circle}}))["id"].as_u64().unwrap())
        .unwrap();
    let n = now_of(&run(&mut s, "shape.change", json!({"ids": [rect], "master": "triangle"})), rect);
    let d = doc(&s);
    let corner = share_point(d, n, (1.0, 0.0)).expect("the Triangle's bottom right corner");
    assert!(connects(d).contains(&(c, "BeginX".to_owned(), n, 100 + corner)), "glued to the bottom right corner ({corner}): {:?}", connects(d));
    let f = formula(d, 1, c, "BeginX").unwrap();
    assert!(f.contains(&format!("Sheet.{n}!Connections.X{}", corner + 1)), "{f}");
    check_session(&s).unwrap();
}

/// V29 (R31 (c)): a Rectangle at its master's 40 × 30 mm changed to Ellipse is 60 × 40 mm, the Ellipse master's; one set to 50 × 20 mm keeps 50 × 20 mm; each keeps its
/// pin, and its `Width` and `Height` are cells of its own. A Rectangle at its master's size with a connector on its point 2, changed to Triangle, is the Triangle master's size with its
/// pin at the Rectangle's pin. One turned 30 degrees, changed to Ellipse, is 60 × 40 mm at the same pin and keeps its turn. One undo gives back each Rectangle.
#[test]
fn v29_a_changed_shape_takes_the_new_masters_size_where_it_had_its_old_masters_and_keeps_its_pin() {
    const MM: f64 = 1.0 / 25.4;
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let stock = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let resized = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    run(&mut s, "shape.resize", json!({"id": resized, "x": 7.0 - 25.0 * MM, "y": 3.0 - 10.0 * MM, "width": 50.0 * MM, "height": 20.0 * MM}));
    let probe = drop_shape(&mut s, "ellipse", 9.0, 9.0);
    let (ew, eh) = (num(doc(&s), probe, "Width"), num(doc(&s), probe, "Height"));
    assert!((ew - 60.0 * MM).abs() < 1e-6 && (eh - 40.0 * MM).abs() < 1e-6, "the Ellipse master is 60 x 40 mm: {} x {}", ew / MM, eh / MM);
    run(&mut s, "shape.delete", json!({"ids": [probe]}));
    let before = doc(&s).clone();
    let pins = |d: &Document, id: u32| (num(d, id, "PinX"), num(d, id, "PinY"));
    let own = |d: &Document, id: u32, cell: &str| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().sheet.cell(cell).is_some_and(|c| c.origin() == diacraft_doc::Origin::Local)
    };
    for (id, (w, h)) in [(stock, (60.0, 40.0)), (resized, (50.0, 20.0))] {
        let n = now_of(&run(&mut s, "shape.change", json!({"ids": [id], "master": "ellipse"})), id);
        let d = doc(&s);
        assert!(
            (num(d, n, "Width") - w * MM).abs() < 1e-6 && (num(d, n, "Height") - h * MM).abs() < 1e-6,
            "shape {id}: {} x {} mm, want {w} x {h}",
            num(d, n, "Width") / MM,
            num(d, n, "Height") / MM
        );
        let (was, now) = (pins(&before, id), pins(d, n));
        assert!(near(was.0, now.0) && near(was.1, now.1), "shape {id} keeps its pin: {was:?} {now:?}");
        assert!(own(d, n, "Width") && own(d, n, "Height"), "shape {id}: the size is a cell of its own");
    }
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "the undos give back each Rectangle");
    // The Triangle at its master's size, its pin at the Rectangle's.
    let circle = drop_shape(&mut s, "circle", 3.0, 6.0);
    let point2 = diacraft_engine::draw::connection_points(doc(&s), 1, stock).into_iter().find(|p| p.index == 1).unwrap().index;
    run(&mut s, "connector.add", json!({"from": {"id": stock, "point": point2}, "to": {"id": circle}}));
    let probe = drop_shape(&mut s, "triangle", 9.0, 9.0);
    let (tw, th, lock_y) = (num(doc(&s), probe, "Width"), num(doc(&s), probe, "Height"), num(doc(&s), probe, "LocPinY"));
    run(&mut s, "shape.delete", json!({"ids": [probe]}));
    let was = pins(doc(&s), stock);
    let t = now_of(&run(&mut s, "shape.change", json!({"ids": [stock], "master": "triangle"})), stock);
    let d = doc(&s);
    assert!(near(num(d, t, "Width"), tw) && near(num(d, t, "Height"), th), "the Triangle master's size");
    let now = pins(d, t);
    assert!(near(was.0, now.0) && near(was.1, now.1), "the Triangle's pin is at the Rectangle's: {was:?} {now:?}");
    assert!(near(num(d, t, "LocPinY"), lock_y), "and its local pin is its master's");
    // A Rectangle at its master's size turned 30 degrees: the Ellipse master's size, the same pin, and the turn kept.
    let turned = drop_shape(&mut s, "rectangle", 6.0, 6.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 30}));
    let (angle, was) = (num(doc(&s), turned, "Angle"), pins(doc(&s), turned));
    assert!((angle - 30.0_f64.to_radians()).abs() < 1e-9, "turned 30 degrees: {angle}");
    let e = now_of(&run(&mut s, "shape.change", json!({"ids": [turned], "master": "ellipse"})), turned);
    let d = doc(&s);
    assert!(
        (num(d, e, "Width") - 60.0 * MM).abs() < 1e-6 && (num(d, e, "Height") - 40.0 * MM).abs() < 1e-6,
        "the turned shape: {} x {} mm, want 60 x 40",
        num(d, e, "Width") / MM,
        num(d, e, "Height") / MM
    );
    let now = pins(d, e);
    assert!(near(was.0, now.0) && near(was.1, now.1), "the turned shape keeps its pin: {was:?} {now:?}");
    assert!(near(num(d, e, "Angle"), angle), "and its turn: {}", num(d, e, "Angle"));
    check_session(&s).unwrap();
}

#[test]
fn a_changed_connector_takes_a_new_id_and_stays_glued_at_both_ends() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 1}}))["id"].as_u64().unwrap())
        .unwrap();
    let r = run(&mut s, "shape.change", json!({"ids": [c], "master": "gane-sarson.data-flow"}));
    let [(was, now)] = renumbered(&r)[..] else { panic!("one shape changed: {r}") };
    assert_eq!(was, c);
    let d = doc(&s);
    assert!(!has(d, 1, c) && has(d, 1, now));
    let rows = connects(d);
    assert_eq!(rows.iter().filter(|r| r.0 == now).count(), 2, "both ends of the new connector are glued: {rows:?}");
    assert!(rows.iter().all(|r| r.0 != c), "{rows:?}");
    let bx = num(d, now, "BeginX");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.5, "dy": 0.0}));
    assert!(near(num(doc(&s), now, "BeginX"), bx + 0.5), "its begin still goes with its shape");
    check_session(&s).unwrap();
}

#[test]
fn formulas_naming_the_shape_name_its_new_id_on_its_page_and_one_on_another_page_keeps_its_value() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    set_formula(&mut s, 1, b, "Width", &format!("Sheet.{a}!Width*2"));
    // A string and a reference to a page by name are text, not a reference to the shape: kept.
    put(
        &mut s,
        1,
        b,
        CellAddr::in_row("User", None, RowKey::name("Said"), "Value"),
        Cell::with_formula(&format!("\"Sheet.{a}!Width\""), Some(Value::from_text("x"))),
    );
    set_formula(&mut s, 1, b, "PinY", &format!("Pages[Page-1]!Sheet.{a}!PinY"));
    run(&mut s, "page.add", json!({"name": "Two"}));
    let c = id_on(&mut s, 2, "rectangle", 3.0, 3.0);
    let d2 = id_on(&mut s, 2, "rectangle", 5.0, 3.0);
    set_formula(&mut s, 2, c, "Height", &format!("Pages[Page-1]!Sheet.{a}!Height"));
    // `Sheet.<id>` with no page names a shape of page 2, and `Pages[Two]` page 2 itself: neither is the changed shape.
    set_formula(&mut s, 2, d2, "Height", &format!("Sheet.{a}!Height+Pages[Two]!Sheet.{a}!Height*0"));
    let had = value(doc(&s), 2, c, "Height");
    let r = run(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"}));
    let n = renumbered(&r)[0].1;
    let d = doc(&s);
    assert_eq!(formula(d, 1, b, "Width").as_deref(), Some(format!("Sheet.{n}!Width*2").as_str()));
    assert_eq!(formula(d, 1, b, "PinY").as_deref(), Some(format!("Pages[Page-1]!Sheet.{n}!PinY").as_str()), "a page that names itself");
    assert_eq!(user_formula(d, 1, b, "Said").as_deref(), Some(format!("\"Sheet.{a}!Width\"").as_str()), "a string is kept");
    // A formula of another page that named the changed shape through `Pages[...]` becomes the value it had, with no formula and no error.
    assert_eq!(formula(d, 2, c, "Height"), None, "another page's formula is made the constant of its value");
    assert!(near(value(d, 2, c, "Height"), had), "the value it had");
    assert_eq!(
        formula(d, 2, d2, "Height").as_deref(),
        Some(format!("Sheet.{a}!Height+Pages[Two]!Sheet.{a}!Height*0").as_str()),
        "a reference to page 2's own shape is kept"
    );
    // The values read the new shape.
    assert!(near(value(d, 1, b, "Width"), 2.0 * value(d, 1, n, "Width")));
    run(&mut s, "shape.resize", json!({"id": n, "x": 2.0, "y": 2.0, "width": 2.5, "height": 1.75}));
    let d = doc(&s);
    assert!(near(value(d, 1, b, "Width"), 5.0), "the formula on the page reads the new shape after a resize");
    assert!(near(value(d, 2, c, "Height"), had), "the constant on another page does not follow it");
    // One undo gives the formula back.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(doc(&s), 2, c, "Height").as_deref(), Some(format!("Pages[Page-1]!Sheet.{a}!Height").as_str()));
    check_session(&s).unwrap();
}

/// V23 (R31 (c)): a formula of the page that names the Rectangle by name names the Ellipse by its name, one that names it by `Sheet.3` names `Sheet.<new ID>`, a formula of another
/// page that names it through `Pages[...]` becomes the constant of its value, no cell is left naming `Sheet.3`, and an undo gives the three formulas back.
#[test]
fn v23_a_formula_of_the_page_follows_the_new_shape_by_name_or_id_and_one_of_another_page_becomes_its_value() {
    for by_name in [true, false] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        drop_shape(&mut s, "square", 1.0, 1.0);
        drop_shape(&mut s, "circle", 3.0, 1.0);
        let rect = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        assert_eq!(rect, 3);
        assert_eq!(name_of(doc(&s), rect).as_deref(), Some("Rectangle"));
        let diamond = drop_shape(&mut s, "diamond", 6.0, 3.0);
        let reads = if by_name { "Rectangle!Width" } else { "Sheet.3!Width" };
        set_formula(&mut s, 1, diamond, "Width", reads);
        run(&mut s, "page.add", json!({}));
        let page2 = doc(&s).pages.iter().map(|p| p.id).find(|id| *id != 1).unwrap();
        let triangle = id_on(&mut s, page2, "triangle", 3.0, 3.0);
        set_formula(&mut s, page2, triangle, "Width", "Pages[Page-1]!Sheet.3!Width");
        let had = value(doc(&s), page2, triangle, "Width");
        assert!(near(had, 40.0 / 25.4), "the Rectangle's 40 mm: {had}");
        let n = now_of(&run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"})), rect);
        let d = doc(&s);
        let want = if by_name { "Ellipse!Width".to_owned() } else { format!("Sheet.{n}!Width") };
        assert_eq!(formula(d, 1, diamond, "Width"), Some(want), "the formula of the page follows the new shape");
        assert_eq!(formula(d, page2, triangle, "Width"), None, "the formula of another page is gone");
        assert!(near(value(d, page2, triangle, "Width"), had), "and its value stays");
        let at = d.find_shape(Owner::Page(page2), triangle).unwrap();
        assert!(d.shape(&at).unwrap().sheet.cell("Width").is_some_and(|c| c.error.is_none()), "with no error");
        for p in d.pages.iter() {
            for shape in p.shapes.iter() {
                for cell in shape.sheet.cells.values() {
                    if let FormulaSlot::Local(f) = &cell.formula {
                        assert!(
                            !(p.id == 1 && f.source.contains("Sheet.3!")) && !f.source.contains("Page-1]!Sheet.3!"),
                            "page {}: {}",
                            p.id,
                            f.source
                        );
                    }
                }
            }
        }
        run(&mut s, "edit.undo", json!({}));
        let d = doc(&s);
        assert_eq!(formula(d, 1, diamond, "Width").as_deref(), Some(reads));
        assert_eq!(formula(d, page2, triangle, "Width").as_deref(), Some("Pages[Page-1]!Sheet.3!Width"));
        check_session(&s).unwrap();
    }
}

/// V26 (R31 (e)): a comment on a Rectangle (`ID` 1) is anchored to the Ellipse's new `ID` after the change, its marker follows the Ellipse when it moves, and one undo of the
/// change gives back the Rectangle with the comment anchored to `ID` 1.
#[test]
fn v26_a_comment_is_anchored_to_the_new_shape_follows_it_and_an_undo_anchors_it_to_the_old_one_again() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let rect = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    assert_eq!(rect, 1);
    let note = run(&mut s, "comment.add", json!({"text": "Look here", "id": rect}))["comment"]["id"].as_u64().unwrap();
    let marker = |s: &mut Session| {
        let listed = run(s, "comment.list", json!({"page": 1, "details": true}));
        let all = listed["comments"].as_array().unwrap().clone();
        assert_eq!(all.len(), 1, "one comment: {listed}");
        let c = &all[0];
        assert_eq!(c["id"].as_u64(), Some(note));
        (c["shape"].as_u64(), c["anchor"]["x"].as_f64().unwrap(), c["anchor"]["y"].as_f64().unwrap())
    };
    let n = now_of(&run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"})), rect);
    let (on, x, y) = marker(&mut s);
    assert_eq!(on, Some(u64::from(n)), "the comment is on the Ellipse");
    run(&mut s, "shape.move", json!({"ids": [n], "dx": 1.0, "dy": 0.5}));
    let (_, x2, y2) = marker(&mut s);
    assert!(near(x2, x + 1.0) && near(y2, y + 0.5), "the marker follows the Ellipse: ({x}, {y}) to ({x2}, {y2})");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(marker(&mut s).0, Some(u64::from(rect)), "one undo of the change anchors it to ID 1 again");
    assert!(has(doc(&s), 1, rect) && !has(doc(&s), 1, n));
    check_session(&s).unwrap();
}

/// V27 (R31 (d)): a fresh metric UML Class (`ID` 1) holds Member 6, Separator 7 and Member.8 8; the Separator changed to Member is item 9, "Member.9",
/// in the same middle place, 6.35 mm tall and as wide as the list's inside, the last item moves down and the Class grows by what the new item adds (5.35 mm: a 6.35 mm Member for a
/// 1 mm Separator), its top edge where it was, in one undo step.
#[test]
fn v27_an_item_of_a_list_changed_takes_its_place_with_a_new_id_at_its_masters_size_and_the_list_is_laid_out_again() {
    const MM: f64 = 1.0 / 25.4;
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let class = drop_shape(&mut s, "uml-class.class", 4.0, 6.0);
    assert_eq!(class, 1);
    let items = |s: &mut Session| ids(&run(s, "list.info", json!({"id": class, "page": 1}))["items"]);
    assert_eq!(items(&mut s), [6, 7, 8], "Member 6, Separator 7, Member.8 8");
    let top = |d: &Document, id: u32| num(d, id, "PinY") - num(d, id, "LocPinY") + num(d, id, "Height");
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.change", json!({"ids": [7], "master": "uml-class.member", "page": 1}));
    assert_eq!(renumbered(&r), [(7, 9)], "{r}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    assert_eq!(items(&mut s), [6, 9, 8], "the new item is in the old one's place");
    let d = doc(&s);
    assert_eq!(name_of(d, 9).as_deref(), Some("Member.9"));
    assert_eq!(master_name(d, 1, 9).as_deref(), Some("Member"));
    assert!((num(d, 9, "Height") - 6.35 * MM).abs() < 1e-6, "the new item is its master's 6.35 mm tall: {} mm", num(d, 9, "Height") / MM);
    assert!((num(d, 9, "Width") - num(d, 6, "Width")).abs() < 1e-6, "and as wide as the list's inside");
    assert!(
        (top(d, 9) - top(&before, 7)).abs() < 1e-6 && (top(d, 6) - top(&before, 6)).abs() < 1e-6,
        "the first item and the new one keep their tops"
    );
    let dropped = top(&before, 8) - top(d, 8);
    assert!((dropped - 5.35 * MM).abs() < 1e-6, "the last item moves down by what the new item adds: {} mm", dropped / MM);
    let grew = num(d, class, "Height") - num(&before, class, "Height");
    assert!((grew - 5.35 * MM).abs() < 1e-6, "the Class is 5.35 mm taller: {} mm", grew / MM);
    assert!((top(d, class) - top(&before, class)).abs() < 1e-6, "its top edge stays");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back 6, 7 and 8 as they were");
}

/// Drops `master` on page `page`. → its `ID`.
fn id_on(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    u32::try_from(run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}))["id"].as_u64().unwrap()).unwrap()
}

/// The formula of the `Value` of the `User` row `row` of shape `id` of page `page`, if it holds one of its own.
fn user_formula(d: &Document, page: u32, id: u32, row: &str) -> Option<String> {
    let sheet = &d.shape(&d.find_shape(Owner::Page(page), id)?)?.sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let found = section.rows.iter().find(|r| r.name.as_deref() == Some(row))?;
    match &found.cells.get("Value")?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

#[test]
fn container_list_and_callout_ties_follow_the_new_id_on_both_sides_in_their_order() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    let k = u32::try_from(run(&mut s, "container.add", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    let callout = u32::try_from(run(&mut s, "callout.insert", json!({"ids": [a]}))["id"].as_u64().unwrap()).unwrap();
    // A plain list (nothing DiaCraft lays out) of x, y and z, with ties on both sides; y is changed, so its place in the middle is kept.
    let x = drop_shape(&mut s, "rectangle", 2.0, 7.0);
    let y = drop_shape(&mut s, "rectangle", 4.0, 7.0);
    let z = drop_shape(&mut s, "rectangle", 6.0, 7.0);
    let list = drop_shape(&mut s, "rectangle", 4.0, 9.0);
    put(
        &mut s,
        1,
        list,
        CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"),
        Cell::with_formula("\"List\"", Some(Value::from_text("List"))),
    );
    put(&mut s, 1, list, CellAddr::direct("Relationships"), ties(&[(2, &[x, y, z])]));
    for item in [x, y, z] {
        put(&mut s, 1, item, CellAddr::direct("Relationships"), ties(&[(5, &[list])]));
    }
    let r = run(&mut s, "shape.change", json!({"ids": [a, y], "master": "ellipse"}));
    let (na, ny) = (now_of(&r, a), now_of(&r, y));
    let members = ids(&run(&mut s, "container.info", json!({"ids": [k]}))["containers"][0]["members"]);
    assert!(members.contains(&na) && members.contains(&b) && !members.contains(&a), "the container holds the new shape: {members:?}");
    let held = run(&mut s, "container.info", json!({"ids": [na]}));
    assert_eq!(held["held_by"], json!([{"id": na, "containers": [k]}]), "the new shape is in the container: {held}");
    let listed = run(&mut s, "callout.list", json!({"id": callout}));
    assert_eq!(listed["target"].as_u64(), Some(u64::from(na)), "the callout points at the new shape: {listed}");
    let callouts = ids(&run(&mut s, "callout.list", json!({"id": na}))["callouts"]);
    assert_eq!(callouts, [callout], "the new shape names its callout");
    let items = ids(&run(&mut s, "list.info", json!({"id": list}))["items"]);
    assert_eq!(items, [x, ny, z], "the list holds the new shape in the old one's place");
    let own = formula(doc(&s), 1, ny, "Relationships").unwrap();
    assert_eq!(own, format!("SUM(DEPENDSON(5,Sheet.{list}!SheetRef()))"), "the new shape names its list");
    check_session(&s).unwrap();
}

/// V24 (R31 (d)): a Classic container round a Rectangle and a Text Callout whose target is the Rectangle; the Rectangle is changed to an Ellipse. The container holds the Ellipse and
/// the callout, no tie names the old `ID`, the callout points at the Ellipse and is still in the container, and one undo gives every tie back.
#[test]
fn v24_a_containers_membership_and_a_callouts_target_follow_the_new_shape_and_the_callout_keeps_its_own() {
    let mut s = blank_session();
    let rect = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    let callout = u32::try_from(run(&mut s, "callout.insert", json!({"ids": [rect]}))["id"].as_u64().unwrap()).unwrap();
    let k = u32::try_from(run(&mut s, "container.add", json!({"ids": [rect, callout], "style": "strip"}))["id"].as_u64().unwrap()).unwrap();
    let members = |s: &mut Session| {
        let mut m = ids(&run(s, "container.info", json!({"ids": [k]}))["containers"][0]["members"]);
        m.sort_unstable();
        m
    };
    let mut was = vec![rect, callout];
    was.sort_unstable();
    assert_eq!(members(&mut s), was, "the container holds both");
    let before = doc(&s).clone();
    let n = now_of(&run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"})), rect);
    let mut now = vec![n, callout];
    now.sort_unstable();
    assert_eq!(members(&mut s), now, "the container holds the Ellipse and the callout");
    let listed = run(&mut s, "callout.list", json!({"id": callout}));
    assert_eq!(listed["target"].as_u64(), Some(u64::from(n)), "the callout points at the Ellipse: {listed}");
    let held = run(&mut s, "container.info", json!({"ids": [callout]}));
    assert_eq!(held["held_by"][0]["containers"], json!([k]), "the callout is still in the container: {held}");
    let d = doc(&s);
    for id in [k, callout, n] {
        let ties = formula(d, 1, id, "Relationships").unwrap_or_default();
        assert!(!ties.contains(&format!("Sheet.{rect}!")), "shape {id}'s ties name the old ID: {ties}");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives the Rectangle back with every tie as it was");
    check_session(&s).unwrap();
}

/// V25 (R31 (f)): a Rectangle with the text "alpha", a red fill of its own and two String Shape Data rows, changed to an Ellipse: the Ellipse shows "alpha", holds the same red as a
/// cell of its own, and both data rows with their labels and values as rows of its own.
#[test]
fn v25_the_shapes_own_text_and_fill_are_on_the_new_shape() {
    let mut s = blank_session();
    let rect = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": rect, "text": "alpha"}));
    run(&mut s, "shape.format", json!({"ids": [rect], "fill": "#ee0000"}));
    run(
        &mut s,
        "shapedata.define",
        json!({"id": rect, "fields": [
            {"label": "censuslabel", "name": "censuslabel", "type": "string", "value": "censusvalue"},
            {"label": "secondlabel", "name": "secondlabel", "type": "string", "value": "secondvalue"}
        ]}),
    );
    let own_fill = |d: &Document, id: u32| d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.cell("FillForegnd").cloned();
    let red = own_fill(doc(&s), rect).expect("the fill is a cell of the shape's own");
    let n = now_of(&run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"})), rect);
    let d = doc(&s);
    let text = d
        .shape(&d.find_shape(Owner::Page(1), n).unwrap())
        .unwrap()
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(&**c) } else { None }).collect::<String>());
    assert_eq!(text.as_deref(), Some("alpha"));
    assert_eq!(own_fill(d, n), Some(red), "the same red, as a cell of its own");
    let held = d.shape(&d.find_shape(Owner::Page(1), n).unwrap()).unwrap().sheet.clone();
    let rows: Vec<(String, Option<String>, Option<String>)> = held
        .sections
        .iter()
        .filter(|sec| sec.name.as_str() == "Property")
        .flat_map(|sec| sec.rows.iter())
        .map(|row| {
            let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
            (row.name.as_deref().unwrap_or("").to_owned(), text("Label"), text("Value"))
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("censuslabel".to_owned(), Some("censuslabel".to_owned()), Some("censusvalue".to_owned())),
            ("secondlabel".to_owned(), Some("secondlabel".to_owned()), Some("secondvalue".to_owned()))
        ],
        "both data rows, as rows of its own"
    );
    check_session(&s).unwrap();
}

#[test]
fn a_comment_on_the_shape_stays_on_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let other = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let note = u32::try_from(run(&mut s, "comment.add", json!({"text": "Check this", "id": a}))["comment"]["id"].as_u64().unwrap()).unwrap();
    let page_note = u32::try_from(run(&mut s, "comment.add", json!({"text": "On the page"}))["comment"]["id"].as_u64().unwrap()).unwrap();
    let theirs = u32::try_from(run(&mut s, "comment.add", json!({"text": "Not this one", "id": other}))["comment"]["id"].as_u64().unwrap()).unwrap();
    let r = run(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"}));
    let n = renumbered(&r)[0].1;
    let d = doc(&s);
    let on = |id: u32| d.comments.get(id).map(|c| c.shape);
    assert_eq!(on(note), Some(Some(n)), "the comment is on the new shape");
    assert_eq!(on(page_note), Some(None));
    assert_eq!(on(theirs), Some(Some(other)));
    check_session(&s).unwrap();
}

#[test]
fn one_undo_gives_back_the_old_id_and_every_reference_and_a_redo_the_new_ones() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 0}}));
    set_formula(&mut s, 1, b, "Width", &format!("Sheet.{a}!Width"));
    run(&mut s, "comment.add", json!({"text": "Here", "id": a}));
    run(&mut s, "container.add", json!({"ids": [a]}));
    let before = doc(&s).clone();
    let r = run(&mut s, "shape.change", json!({"ids": [a], "master": "ellipse"}));
    let n = renumbered(&r)[0].1;
    let after = doc(&s).clone();
    assert!(!has(&after, 1, a) && has(&after, 1, n));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo: the old ID, the glue, the formula, the comment and the container as they were");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after, "a redo gives the new ID and every reference to it again");
    check_session(&s).unwrap();
}

#[test]
fn a_group_master_gives_the_members_ids_after_the_shape_and_they_name_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let top = *order(doc(&s), 1).iter().max().unwrap();
    let r = run(&mut s, "shape.change", json!({"ids": [a], "master": "uml-class.class"}));
    let [(was, n)] = renumbered(&r)[..] else { panic!("one shape changed: {r}") };
    assert_eq!((was, n), (a, top + 1));
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), n).unwrap()).unwrap();
    assert!(!shape.children.is_empty(), "the master's members");
    for member in shape.children.iter() {
        assert!(member.id > n, "a member's ID {} follows the shape's {n}", member.id);
        for cell in member.sheet.cells.values() {
            if let FormulaSlot::Local(f) = &cell.formula {
                assert!(!f.source.contains(&format!("Sheet.{a}!")), "a member names the gone shape: {}", f.source);
            }
        }
    }
    check_session(&s).unwrap();
}

// ---- a name that goes through `Pages[<this page>]!`, and the cells a change reads before it gives the new `ID`s ---------

/// The formula of the `Value` of the Shape Data row `row` of shape `id` of page 1, if it holds one of its own.
fn data_formula(d: &Document, id: u32, row: &str) -> Option<String> {
    let sheet = &d.shape(&d.find_shape(Owner::Page(1), id)?)?.sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Property")?;
    let found = section.rows.iter().find(|r| r.name.as_deref() == Some(row))?;
    match &found.cells.get("Value")?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// A formula of the changed shape's own page that names it by `Pages[<that page>]!<name>!` names its new name, as one that names it by `<name>!` does (R31 (c)): from a shape of the
/// page, from a member of a group (the name is a shape of the page's top level) and from the page's own sheet. `Pages[..]` of another page names another page's shape.
#[test]
fn a_formula_of_the_page_naming_it_by_page_and_name_follows_the_new_name() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    drop_shape(&mut s, "square", 1.0, 1.0);
    drop_shape(&mut s, "circle", 3.0, 1.0);
    let rect = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    assert_eq!(name_of(doc(&s), rect).as_deref(), Some("Rectangle"));
    let diamond = drop_shape(&mut s, "diamond", 6.0, 3.0);
    set_formula(&mut s, 1, diamond, "Width", "Pages[Page-1]!Rectangle!Width");
    set_formula(&mut s, 1, diamond, "Height", "pages['Page-1']!'Rectangle'!Height+Rectangle!Width*0");
    let (m, n) = (drop_shape(&mut s, "triangle", 8.0, 3.0), drop_shape(&mut s, "triangle", 10.0, 3.0));
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [m, n]}))["id"].as_u64().unwrap()).unwrap();
    set_formula(&mut s, 1, m, "Angle", "Pages[Page-1]!Rectangle!Angle");
    put(
        &mut s,
        1,
        group,
        CellAddr::in_row("User", None, RowKey::name("Wide"), "Value"),
        Cell::with_formula("Pages[Page-1]!Rectangle!Width", Some(Value::from_text("1"))),
    );
    s.edit("test: a page cell", |d| {
        d.write_cell(
            &SheetRef::Page(1),
            &CellAddr::in_row("User", None, RowKey::name("Wide"), "Value"),
            diacraft_doc::CellEdit::Cell(Cell::with_formula("Pages[Page-1]!Rectangle!Width", Some(Value::from_text("1")))),
            diacraft_doc::WriteOrigin::Drawing,
        )
        .unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "shape.change", json!({"ids": [rect], "master": "ellipse"}));
    let d = doc(&s);
    assert_eq!(formula(d, 1, diamond, "Width").as_deref(), Some("Pages[Page-1]!Ellipse!Width"));
    assert_eq!(formula(d, 1, diamond, "Height").as_deref(), Some("pages['Page-1']!Ellipse!Height+Ellipse!Width*0"));
    assert_eq!(formula(d, 1, m, "Angle").as_deref(), Some("Pages[Page-1]!Ellipse!Angle"), "a member");
    assert_eq!(user_formula(d, 1, group, "Wide").as_deref(), Some("Pages[Page-1]!Ellipse!Width"), "the group");
    let wide =
        d.page(1).unwrap().sheet.sections.iter().find(|x| x.name.as_str() == "User").and_then(|x| x.rows.first()).and_then(|r| r.cells.get("Value"));
    assert!(
        matches!(wide.map(|c| &c.formula), Some(FormulaSlot::Local(f)) if &*f.source == "Pages[Page-1]!Ellipse!Width"),
        "the page's sheet: {wide:?}"
    );
    // The formula still finds the shape: the diamond is as wide as the Ellipse.
    let ellipse = *order(d, 1).iter().find(|id| name_of(d, **id).as_deref() == Some("Ellipse")).unwrap();
    assert!(
        near(value(d, 1, diamond, "Width"), value(d, 1, ellipse, "Width")),
        "{} and {}",
        value(d, 1, diamond, "Width"),
        value(d, 1, ellipse, "Width")
    );
    check_session(&s).unwrap();
}

/// A Shape Data formula is read before the change and written after it: it names the new `ID` and the new name too. Two shapes are changed at once, so the
/// formula of the second names the first by its old `ID`, by `Pages[<the page>]!Sheet.<old>!` and by its old name.
#[test]
fn a_shape_data_formula_of_a_changed_shape_names_the_new_ids_and_names() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    let rows = [
        ("Byid", format!("Sheet.{a}!Width")),
        ("Bypage", format!("Pages[Page-1]!Sheet.{a}!Width")),
        ("Byname", "Rectangle!Width".to_owned()),
        ("Bypagename", "Pages[Page-1]!Rectangle!Width".to_owned()),
    ];
    for (row, source) in &rows {
        put(&mut s, 1, b, CellAddr::in_row("Property", None, RowKey::name(row), "Value"), Cell::with_formula(source, Some(Value::from_text("1"))));
    }
    let r = run(&mut s, "shape.change", json!({"ids": [a, b], "master": "ellipse"}));
    let (na, nb) = (now_of(&r, a), now_of(&r, b));
    let d = doc(&s);
    assert_eq!(name_of(d, na).as_deref(), Some("Ellipse"));
    assert_eq!(data_formula(d, nb, "Byid"), Some(format!("Sheet.{na}!Width")));
    assert_eq!(data_formula(d, nb, "Bypage"), Some(format!("Pages[Page-1]!Sheet.{na}!Width")));
    assert_eq!(data_formula(d, nb, "Byname").as_deref(), Some("Ellipse!Width"));
    assert_eq!(data_formula(d, nb, "Bypagename").as_deref(), Some("Pages[Page-1]!Ellipse!Width"));
    check_session(&s).unwrap();
}
