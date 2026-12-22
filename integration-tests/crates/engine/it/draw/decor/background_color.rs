//! Design › Backgrounds › Background Color (`page.design_background_color`; vector V9;  `docs/commands/themes.md`, "Page designs").
//! A pick writes the colour into the **ground** of the page's background design: a solid ground's fill becomes the colour, a
//! gradient ground's first ink becomes it and its second stays, a theme swatch writes what writes, and `default` gives back the design's own ink. Through `Session::execute`, as
//! the control channel, the CLI and MCP call it.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::{blank_session, check_session, run, snapshot};

const COMMAND: &str = "page.design_background_color";
/// The inks of the designs (`page.designs`), as a colour cell holds them.
const PAPER: &str = "#efe9dc";
const MIST: &str = "#c3dcd6";

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn shapes(s: &Session, page: u32) -> Vec<Shape> {
    doc(s).page(page).unwrap().shapes.iter().map(|shape| shape.as_ref().clone()).collect()
}

/// Every shape of a page, its groups' members and their members included.
fn all_shapes(s: &Session, page: u32) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut stack = shapes(s, page);
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().map(|child| child.as_ref().clone()));
        out.push(shape);
    }
    out
}

/// What `User.DiaCraftDecor` of a shape says.
fn mark(shape: &Shape) -> Option<String> {
    let user = shape.sheet.sections.iter().find(|sec| sec.name.as_str() == "User")?;
    let row = user.rows.iter().find(|row| row.name.as_deref() == Some("DiaCraftDecor"))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The ground shape of a design page: at the top of the page, or a member of the design's group, where a background's ground is.
fn ground(s: &Session, page: u32) -> u32 {
    let top = shapes(s, page);
    let members = top.iter().flat_map(|sh| sh.children.iter().map(|c| c.as_ref().clone()).collect::<Vec<Shape>>());
    let found: Vec<u32> =
        top.iter().cloned().chain(members).filter(|sh| mark(sh).is_some_and(|m| m.starts_with("ground:"))).map(|sh| sh.id).collect();
    assert_eq!(found.len(), 1, "one ground on page {page}: {found:?}");
    found[0]
}

fn resolved(s: &Session, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Cell> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id)?;
    Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.cloned())
}

/// The value a cell of a shape works out to, as lower-case text.
fn value(s: &Session, page: u32, id: u32, addr: &CellAddr) -> String {
    resolved(s, page, id, addr)
        .and_then(|c| c.value.map(|v| v.text().to_lowercase()))
        .unwrap_or_else(|| panic!("shape {id} of page {page} has no value in {addr:?}"))
}

fn formula(s: &Session, page: u32, id: u32, addr: &CellAddr) -> Option<String> {
    match resolved(s, page, id, addr)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

fn fill(s: &Session, page: u32, id: u32) -> String {
    value(s, page, id, &CellAddr::direct("FillForegnd"))
}

fn stop(s: &Session, page: u32, id: u32, ix: u32) -> String {
    value(s, page, id, &CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopColor"))
}

/// Puts a background design on a page → the design page.
fn design(s: &mut Session, id: &str, page: u32) -> u32 {
    let said = run(s, "page.design_background", json!({"design": id, "page": page}));
    u32::try_from(said["background_page"].as_u64().unwrap_or_else(|| panic!("no background_page in {said}"))).unwrap()
}

/// The fill and line values of every shape of a page but one, to see that a pick leaves them.
fn others(s: &Session, page: u32, but: u32) -> Vec<(u32, String, String)> {
    all_shapes(s, page)
        .iter()
        .filter(|sh| sh.id != but)
        .map(|sh| {
            let read =
                |cell: &str| resolved(s, page, sh.id, &CellAddr::direct(cell)).and_then(|c| c.value.map(|v| v.text().to_owned())).unwrap_or_default();
            (sh.id, read("FillForegnd"), read("LineColor"))
        })
        .collect()
}

/// A plain-paper ground and More Colors... #336699 give the ground #336699 in one undo step named Background Color; the design's other shapes keep their inks; the same pick again is
/// no step and no change; undo gives the paper back.
#[test]
fn v9_a_plain_paper_ground_takes_the_colour_picked_in_one_undo_step_and_undo_gives_it_back() {
    let mut s = blank_session();
    let back = design(&mut s, "brackish-lintel", 1);
    let id = ground(&s, back);
    assert_eq!(fill(&s, back, id), PAPER);
    let kept = others(&s, back, id);
    let before = snapshot(&s);
    let said = run(&mut s, COMMAND, json!({"color": "#336699", "page": 1}));
    assert_eq!(said["background"], "brackish-lintel", "the answer is page.design_background's: {said}");
    assert_eq!(said["background_page"], back, "{said}");
    assert_eq!(said["ground"], "#336699", "{said}");
    assert_eq!(fill(&s, back, id), "#336699");
    assert_eq!(others(&s, back, id), kept, "every other shape of the design keeps its inks");
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one undo step");
    assert_eq!(after.next_undo.as_deref(), Some("Background Color"));
    assert_eq!(doc(&s).pages.iter().filter(|p| p.background).count(), 1, "no background page is made");
    // The same pick again: no step and no change, so no unsaved mark.
    run(&mut s, COMMAND, json!({"color": "#336699", "page": 1}));
    let again = snapshot(&s);
    assert_eq!(again.undo_steps, after.undo_steps, "no step for the colour the ground has");
    assert_eq!(again.revision, after.revision, "no change");
    assert_eq!(again.document, after.document);
    // Undo gives the paper back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fill(&s, back, id), PAPER);
    assert_eq!(check_session(&s), Ok(()));
}

/// A gradient ground's first ink becomes the colour picked, and its second stays.
#[test]
fn a_gradient_ground_takes_the_colour_as_its_first_ink_and_keeps_its_second() {
    let mut s = blank_session();
    let back = design(&mut s, "estuary-wash", 1);
    let id = ground(&s, back);
    assert_eq!((stop(&s, back, id, 0), stop(&s, back, id, 1)), (MIST.to_owned(), PAPER.to_owned()));
    run(&mut s, COMMAND, json!({"color": "#336699"}));
    assert_eq!(value(&s, back, id, &CellAddr::direct("FillGradientEnabled")), "1", "the gradient stays on");
    assert_eq!(fill(&s, back, id), "#336699");
    assert_eq!(stop(&s, back, id, 0), "#336699", "the first ink");
    assert_eq!(stop(&s, back, id, 1), PAPER, "the second ink stays");
    assert_eq!(value(&s, back, id, &CellAddr::direct("FillBkgnd")), PAPER);
    // A radial gradient the same way.
    let mut s = blank_session();
    let back = design(&mut s, "silt-halo", 1);
    let id = ground(&s, back);
    let second = stop(&s, back, id, 1);
    run(&mut s, COMMAND, json!({"color": "#AA2200"}));
    assert_eq!((stop(&s, back, id, 0), stop(&s, back, id, 1)), ("#aa2200".to_owned(), second));
}

/// Use Default gives the design's own ink back, solid and gradient; on a ground that has it, it is no step.
#[test]
fn use_default_gives_the_design_its_own_ground_ink_again() {
    for (name, first) in [("brackish-lintel", PAPER), ("folio-seam", MIST), ("estuary-wash", MIST)] {
        let mut s = blank_session();
        let back = design(&mut s, name, 1);
        let id = ground(&s, back);
        let steps = snapshot(&s).undo_steps;
        run(&mut s, COMMAND, json!({"color": "default"}));
        assert_eq!(snapshot(&s).undo_steps, steps, "{name}: the design's own ink already, no step");
        run(&mut s, COMMAND, json!({"color": "#336699"}));
        run(&mut s, COMMAND, json!({"color": "default"}));
        assert_eq!(fill(&s, back, id), first, "{name}");
        if name == "estuary-wash" {
            assert_eq!((stop(&s, back, id, 0), stop(&s, back, id, 1)), (MIST.to_owned(), PAPER.to_owned()), "{name}");
        }
        assert_eq!(snapshot(&s).undo_steps, steps + 2, "{name}");
    }
}

/// A theme swatch is a formula that follows the theme of the page the ground is drawn on, the design page; a fixed colour does not follow.
#[test]
fn a_theme_pick_follows_a_theme_change_and_a_fixed_colour_does_not() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "scope": "all"}));
    let back = design(&mut s, "estuary-wash", 1);
    // The design page is made after the theme: the theme is given to every page again, so that the design page has it too.
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "scope": "all"}));
    let id = ground(&s, back);
    run(&mut s, COMMAND, json!({"color": "theme:accent1", "page": 1}));
    let addr = CellAddr::direct("FillForegnd");
    let written = formula(&s, back, id, &addr).unwrap_or_default();
    assert!(written.contains("THEMEVAL(\"AccentColor\")") && written.contains("THEMEGUARD"), "The formula: {written}");
    let swatch = |s: &mut Session| -> String {
        let p = run(s, "theme.colors", json!({"page": back}));
        p["theme_colors"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["swatches"].as_array().unwrap().clone())
            .find(|sw| sw["pick"] == "theme:accent1")
            .unwrap()["hex"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let first = swatch(&mut s);
    assert_eq!(fill(&s, back, id), first);
    assert_eq!(stop(&s, back, id, 0), first, "the gradient's first ink follows too");
    run(&mut s, "theme.apply", json!({"theme": "cinderglow", "scope": "all"}));
    let next = swatch(&mut s);
    assert_ne!(next, first);
    assert_eq!(fill(&s, back, id), next, "the ground followed the theme");
    assert_eq!(stop(&s, back, id, 0), next);
    assert_eq!(stop(&s, back, id, 1), PAPER, "the second ink is the design's, which no theme changes");
    // A fixed colour stays through a theme change.
    run(&mut s, COMMAND, json!({"color": "#336699", "page": 1}));
    run(&mut s, "theme.apply", json!({"theme": "plumline", "scope": "all"}));
    assert_eq!(fill(&s, back, id), "#336699");
    assert_eq!(check_session(&s), Ok(()));
}

/// With no background design on the page, the command is refused in words that say so, and nothing changes; the same with a border alone, and with a design
/// whose ground is left out over the drawing's own background page.
#[test]
fn a_page_with_no_background_design_or_no_ground_is_refused_in_words() {
    let mut s = blank_session();
    let before = snapshot(&s);
    let error = s.execute(COMMAND, &json!({"color": "#336699"})).unwrap_err();
    assert!(error.to_string().contains("no background design"), "{error}");
    assert_eq!(snapshot(&s), before, "nothing changes");
    // A border alone is no background design.
    run(&mut s, "page.design_border", json!({"design": "harbor-docket", "page": 1}));
    let before = snapshot(&s);
    let error = s.execute(COMMAND, &json!({"color": "#336699", "page": 1})).unwrap_err();
    assert!(error.to_string().contains("no background design"), "{error}");
    assert_eq!(snapshot(&s), before);
    // A design over a background page of the person's own has no paper ground.
    let mut s = blank_session();
    let own = u32::try_from(run(&mut s, "page.add", json!({"name": "Watermark", "background": true}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.background", json!({"page": 1, "background": own}));
    design(&mut s, "brackish-lintel", 1);
    let before = snapshot(&s);
    let error = s.execute(COMMAND, &json!({"color": "#336699", "page": 1})).unwrap_err();
    assert!(error.to_string().contains("no ground"), "{error}");
    assert_eq!(snapshot(&s), before);
    // A word that is no colour is refused in words, and so is none: No Background is the gallery's own tile.
    let mut s = blank_session();
    design(&mut s, "brackish-lintel", 1);
    for word in ["blue", "none", "#12345"] {
        let before = snapshot(&s);
        let error = s.execute(COMMAND, &json!({"color": word})).unwrap_err();
        assert!(error.to_string().contains("color"), "{word}: {error}");
        assert_eq!(snapshot(&s), before, "{word}");
    }
    assert!(s.execute(COMMAND, &json!({})).is_err(), "a colour is needed");
}

/// With the gallery: a tile chosen after a pick, the same one included, draws the design again with its own ground.
#[test]
fn a_tile_chosen_after_a_pick_gives_the_design_its_own_ground_again() {
    let mut s = blank_session();
    let back = design(&mut s, "brackish-lintel", 1);
    run(&mut s, COMMAND, json!({"color": "#336699"}));
    design(&mut s, "brackish-lintel", 1);
    assert_eq!(fill(&s, back, ground(&s, back)), PAPER, "the same tile again");
    run(&mut s, COMMAND, json!({"color": "#336699"}));
    design(&mut s, "estuary-wash", 1);
    let id = ground(&s, back);
    assert_eq!((fill(&s, back, id), stop(&s, back, id, 0)), (MIST.to_owned(), MIST.to_owned()), "another tile");
    // A change of the border leaves the ground as the person made it.
    run(&mut s, COMMAND, json!({"color": "#336699"}));
    run(&mut s, "page.design_border", json!({"design": "harbor-docket", "page": 1}));
    assert_eq!(fill(&s, back, ground(&s, back)), "#336699");
}

/// Which pages (provisional): a pick for one page of two that share a design page copies it first, so the other keeps its ground;
/// a pick on the design page's own tab changes it for all.
#[test]
fn a_pick_for_one_page_of_two_that_share_a_design_page_copies_it_first() {
    let mut s = blank_session();
    let shared = design(&mut s, "brackish-lintel", 1);
    let second = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(doc(&s).page(second).unwrap().back_page, Some(shared));
    let steps = snapshot(&s).undo_steps;
    let said = run(&mut s, COMMAND, json!({"color": "#336699", "page": second}));
    let own = u32::try_from(said["background_page"].as_u64().unwrap()).unwrap();
    assert_ne!(own, shared, "a copy for the second page");
    assert_eq!(doc(&s).page(second).unwrap().back_page, Some(own));
    assert_eq!(fill(&s, own, ground(&s, own)), "#336699");
    assert_eq!(fill(&s, shared, ground(&s, shared)), PAPER, "the first page keeps its ground");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "the copy and the colour are one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).page(second).unwrap().back_page, Some(shared));
    assert!(doc(&s).page(own).is_none());
    // On the design page's own tab: the change is for every page that names it.
    run(&mut s, COMMAND, json!({"color": "#336699", "page": shared}));
    assert_eq!(doc(&s).page(second).unwrap().back_page, Some(shared));
    assert_eq!(doc(&s).page(1).unwrap().back_page, Some(shared));
    assert_eq!(fill(&s, shared, ground(&s, shared)), "#336699");
    assert_eq!(check_session(&s), Ok(()));
}

/// The ground's colour is a cell, so a `.diacraft` and a VSDX save keep it.
#[test]
fn a_save_keeps_the_colour_picked() {
    let dir = crate::support::native_common::Dir::new();
    let mut s = blank_session();
    let back = design(&mut s, "estuary-wash", 1);
    run(&mut s, COMMAND, json!({"color": "#336699"}));
    for name in ["bg.diacraft", "bg.vsdx"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        let first = doc(&again).first_foreground_page().unwrap().id;
        let reopened = doc(&again).page(first).unwrap().back_page.unwrap_or_else(|| panic!("{name}: no background"));
        let id = ground(&again, reopened);
        assert_eq!(fill(&again, reopened, id), "#336699", "{name}");
        assert_eq!(stop(&again, reopened, id, 0), "#336699", "{name}");
        assert_eq!(stop(&again, reopened, id, 1), PAPER, "{name}");
        let said = run(&mut again, COMMAND, json!({"color": "default", "page": first}));
        assert_eq!(said["ground"], MIST, "{name}: Use Default knows the design after a reopen");
    }
    let _ = back;
}
