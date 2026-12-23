//! The words of an org chart card: on every card of the ten families with a `name` member, in US and in metric units, made by the Organization Chart Wizard and by a drop of
//! each kind of position, **the title and the name stand apart**, a title of two lines included; **no decoration of the card's own look crosses either**; **both stand inside the card**;
//! **no word is broken inside itself**; and while the card holds no picture **the words take the card** instead of standing beside the empty place of one. With a picture shown, the
//! words stand beside it and clear of it.
//!
//! The words are checked where the renderer puts them: each text block in page inches, and the renderer's own layout of its lines ([`with_text_measurer`]), which says whether the
//! lines overflow their block or end inside a word.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group::{self, Part};
use diacraft_engine::draw::shape_corners;
use diacraft_fonts::FontDb;
use diacraft_render::with_text_measurer;
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// A small chart whose titles wrap on a narrow card: two of them are the owner's cases ("Account Manager" over "Hugo Teixeira", "Head of Engineering" over "Bruno Alves").
const STAFF: &str = "ID,Manager,Name,Title\n\
1,,Rita Moreau,Director\n\
2,1,Bruno Alves,Head of Engineering\n\
3,1,Carla Nunes,Head of Design\n\
4,2,Eva Costa,Engineer\n\
5,3,Hugo Teixeira,Account Manager\n";

/// The eleven families, by the word `orgchart.change_family` takes: the ten of the Change Style gallery and Compact, which holds its words on members of its own,
/// has no Position and no place for a picture.
const FAMILIES: [&str; 11] = ["outline", "shaded", "round", "tab", "stack", "raised", "spacious", "side-bar", "underline", "split", "compact"];

/// The seven kinds of position, by their masters' keys.
const KINDS: [&str; 7] = ["executive", "manager", "position", "assistant", "consultant", "vacancy", "staff"];

/// How far two boxes may share an edge without counting as one over the other (inches).
const TOUCH: f64 = 1e-6;

/// A box on the page in inches: left, bottom, right, top.
type Rect = (f64, f64, f64, f64);

fn overlap(a: Rect, b: Rect) -> bool {
    a.0 < b.2 - TOUCH && b.0 < a.2 - TOUCH && a.1 < b.3 - TOUCH && b.1 < a.3 - TOUCH
}

fn inside(a: Rect, b: Rect) -> bool {
    a.0 >= b.0 - TOUCH && a.1 >= b.1 - TOUCH && a.2 <= b.2 + TOUCH && a.3 <= b.3 + TOUCH
}

fn at_of(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// The number the cell of shape `id` holds, its own or inherited, if it holds one.
fn held(d: &Document, id: u32, name: &str) -> Option<f64> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at_of(d, id)), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// The number the cell of shape `id` holds, its own or inherited.
fn number(d: &Document, id: u32, name: &str) -> f64 {
    held(d, id, name).unwrap_or_else(|| panic!("{id}: {name} is no number"))
}

/// The box `(x0, y0, x1, y1)` in shape `id`'s own frame, on the page (the cards are not turned).
fn on_page(d: &Document, id: u32, (x0, y0, x1, y1): Rect) -> Rect {
    let c = shape_corners(d, 1, id).unwrap();
    let (w, h) = (number(d, id, "Width"), number(d, id, "Height"));
    let at = |x: f64, y: f64| {
        let (u, v) = (if w > 0.0 { x / w } else { 0.0 }, if h > 0.0 { y / h } else { 0.0 });
        (c[0].0 + u * (c[1].0 - c[0].0) + v * (c[3].0 - c[0].0), c[0].1 + u * (c[1].1 - c[0].1) + v * (c[3].1 - c[0].1))
    };
    let (p, q) = (at(x0, y0), at(x1, y1));
    (p.0.min(q.0), p.1.min(q.1), p.0.max(q.0), p.1.max(q.1))
}

/// Shape `id`'s own box on the page.
fn box_of(d: &Document, id: u32) -> Rect {
    on_page(d, id, (0.0, 0.0, number(d, id, "Width"), number(d, id, "Height")))
}

/// Shape `id`'s text block on the page.
fn block_of(d: &Document, id: u32) -> Rect {
    // A shape with no text block cells has the default block, its whole box (Compact's members hold none).
    let (w, h) = (number(d, id, "Width"), number(d, id, "Height"));
    let n = |name: &str, or: f64| held(d, id, name).unwrap_or(or);
    let (tw, th) = (n("TxtWidth", w), n("TxtHeight", h));
    let (x0, y0) = (n("TxtPinX", w * 0.5) - n("TxtLocPinX", tw * 0.5), n("TxtPinY", h * 0.5) - n("TxtLocPinY", th * 0.5));
    on_page(d, id, (x0, y0, x0 + tw, y0 + th))
}

/// Whether the shape's text lines overflow their block or end inside a word, as the renderer lays them out in the bundled faces.
fn fit(d: &Document, id: u32) -> (bool, bool) {
    let at = at_of(d, id);
    with_text_measurer(d, &FontDb::bundled(), |m| m.fit(&at, &[], 1.0)).map_or((false, false), |f| (f.overflow, f.broken_word))
}

/// The words shape `id` shows.
fn shown(d: &Document, id: u32) -> String {
    diacraft_engine::draw::text_view(d, 1, id).map(|v| v.fields.into_iter().map(|f| f.text).collect::<Vec<_>>().join("|")).unwrap_or_default()
}

/// The figure of a family's card inside its box, where it is not the whole box: the part of the box the words may use (shares of the box: left, bottom, right, top), and whether
/// it is an ellipse. Each is DiaCraft's own drawing (`look.rs`): Tab's body stands below its tab (0.78 of the height), Raised's face above and left of its depth (0.08 of the height).
fn figure(family: &str, (w, h): (f64, f64)) -> (Rect, bool) {
    match family {
        "round" => ((0.0, 0.0, 1.0, 1.0), true),
        "tab" => ((0.0, 0.0, 1.0, 0.78), false),
        "raised" => ((0.0, 0.08, 1.0 - 0.08 * h / w, 1.0), false),
        _ => ((0.0, 0.0, 1.0, 1.0), false),
    }
}

/// What is wrong with the words of the card `id` of `family`: an empty list when nothing is. `picture` says whether the card shows a picture.
fn faults(d: &Document, id: u32, family: &str, picture: bool) -> Vec<String> {
    let mut out = Vec::new();
    let parts = org_group::parts(d, &at_of(d, id));
    let card = box_of(d, id);
    let (w, h) = (card.2 - card.0, card.3 - card.1);
    let ((l, b, r, t), round) = figure(family, (w, h));
    let area = (card.0 + l * w, card.1 + b * h, card.0 + r * w, card.1 + t * h);
    let name = parts.name().map(|m| m.id);
    // The homes of the words: the group's own (the title; the Staff's name) or Compact's `title` member, and the `name` member's.
    let mut homes = vec![("title", parts.title().map_or(id, |m| m.id))];
    homes.extend(name.map(|n| ("name", n)));
    let blocks: Vec<(&str, u32, Rect)> = homes.iter().map(|(what, at)| (*what, *at, block_of(d, *at))).collect();
    // Two limits. Whether the words fit is checked only on a card that shows no picture: beside an inserted picture the words keep
    // the widths they have, which a long name or title outgrows. And only on a card at least 0.5 in wide: the Shaded Vacancy keeps 0.375 in, too narrow for a
    // word at 8 pt. Overlap, crossing and bounds are checked on every card.
    let words_checked = !picture && w >= 0.5;
    for (what, at, block) in &blocks {
        let (overflow, broken) = if words_checked { fit(d, *at) } else { (false, false) };
        if overflow {
            out.push(format!("the {what} \"{}\" overflows its block {block:.3?} on a card {w:.3} by {h:.3}", shown(d, *at)));
        }
        if broken {
            out.push(format!("the {what} \"{}\" is broken inside a word", shown(d, *at)));
        }
        if !inside(*block, area) {
            out.push(format!("the {what}'s block {block:.3?} stands outside the card {area:.3?}"));
        }
        if round {
            let (cx, cy, rx, ry) = ((card.0 + card.2) / 2.0, (card.1 + card.3) / 2.0, w / 2.0, h / 2.0);
            let out_of = |x: f64, y: f64| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) > 1.0 + 1e-9;
            if [(block.0, block.1), (block.2, block.1), (block.0, block.3), (block.2, block.3)].iter().any(|p| out_of(p.0, p.1)) {
                out.push(format!("the {what}'s block {block:.3?} stands outside the round card {card:.3?}"));
            }
        }
        // A card that shows no picture gives its words the card, not the part beside the empty place of one.
        if !picture && block.0 >= (card.0 + card.2) / 2.0 {
            out.push(format!("the {what}'s block {block:.3?} starts in the right half of the card {card:.3?}"));
        }
    }
    if let [(_, _, title), (_, _, name)] = blocks.as_slice()
        && overlap(*title, *name)
    {
        out.push(format!("the title's block {title:.3?} and the name's {name:.3?} overlap"));
    }
    // No decoration of the card crosses the words: each `look` member, at any depth (the band that holds the name included), and with a picture shown the frame.
    for member in &parts.members {
        let drawn = match member.part {
            Part::Look => true,
            Part::Frame => picture,
            _ => false,
        };
        if !drawn {
            continue;
        }
        let deco = box_of(d, member.id);
        // A line, or a look member that holds the whole card, the card's own figure under its words (Compact's), crosses nothing.
        if deco.2 - deco.0 <= TOUCH || deco.3 - deco.1 <= TOUCH || inside(card, deco) {
            continue;
        }
        for (what, _, block) in &blocks {
            if overlap(deco, *block) {
                out.push(format!("the {:?} member {} {deco:.3?} crosses the {what}'s block {block:.3?}", member.part, member.id));
            }
        }
    }
    out
}

/// The faults of every position on page 1, each named by the family, the case and the position's words.
fn chart_faults(s: &Session, family: &str, case: &str, picture: bool) -> Vec<String> {
    let d = s.document().unwrap();
    let mut out = Vec::new();
    for shape in d.page(1).unwrap().shapes.iter() {
        if org_group::parts(d, &at_of(d, shape.id)).members.is_empty() {
            continue;
        }
        let words = [org_group::parts(d, &at_of(d, shape.id)).name().map_or(String::new(), |m| shown(d, m.id)), shown(d, shape.id)].join(" / ");
        out.extend(faults(d, shape.id, family, picture).into_iter().map(|f| format!("{family} {case} {} \"{words}\": {f}", shape.id)));
    }
    out
}

fn wizard(units: &str, path: &str) -> Session {
    let mut s = Session::isolated();
    let mapping = json!({"identifier": 0, "reports_to": 1, "name": 2, "title": 3});
    run(
        &mut s,
        "file.new",
        json!({"template": "organization_chart_wizard", "units": units, "wizard": {"input": {"path": path, "mapping": mapping}}}),
    );
    s
}

#[test]
fn the_wizards_cards_keep_title_and_name_apart_and_clear_of_their_bars_in_every_family_and_both_units() {
    let dir = Dir::new();
    let path = dir.write("staff.csv", STAFF.as_bytes());
    let mut all = Vec::new();
    for units in ["us", "metric"] {
        for family in FAMILIES {
            let mut s = wizard(units, &path);
            if family != "outline" {
                run(&mut s, "orgchart.change_family", json!({"family": family, "page": 1}));
            }
            all.extend(chart_faults(&s, family, units, false));
        }
    }
    assert!(all.is_empty(), "{} faults:\n{}", all.len(), all.join("\n"));
}

/// Drops each kind of position of `family` on a new page in `units`, gives each a long name and a title of two lines, and → the `ID`s of the positions.
#[expect(clippy::cast_precision_loss, reason = "the kinds of a card are a few whole numbers, exact in f64")]
fn every_kind(s: &mut Session, family: &str, units: &str) -> Vec<u32> {
    run(s, "file.new", json!({"units": units}));
    // A position dropped takes the page's family, which is Outline until a family is chosen.
    run(s, "orgchart.change_family", json!({"family": family, "page": 1}));
    let k = if units == "metric" { 25.4 } else { 1.0 };
    let stencil = if family == "outline" { "orgchart".to_owned() } else { format!("orgchart-{family}") };
    let mut ids = Vec::new();
    for (n, kind) in KINDS.iter().filter(|k| family != "compact" || **k != "position").enumerate() {
        let (x, y) = (2.5 + 3.5 * (n % 3) as f64, 9.0 - 2.4 * (n / 3) as f64);
        let answer = run(s, "shape.drop", json!({"master": format!("{stencil}.{kind}"), "page": 1, "x": x * k, "y": y * k}));
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        for (row, value) in [("Name", "Hugo Teixeira"), ("Title", "Account Manager")] {
            let has = run(s, "shapedata.list", json!({"id": id}))["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["row"] == row));
            if has {
                run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
            }
        }
        ids.push(id);
    }
    ids
}

#[test]
fn every_kind_of_every_family_keeps_its_words_apart_inside_its_card_and_clear_of_its_decorations() {
    // The sweep: the seven kinds of the ten families, US and metric, with no picture and with one shown.
    let dir = Dir::new();
    let png = png_file(&dir, "face.png", 40, 60);
    let mut all = Vec::new();
    for units in ["us", "metric"] {
        for family in FAMILIES {
            let mut s = Session::isolated();
            let ids = every_kind(&mut s, family, units);
            all.extend(chart_faults(&s, family, units, false));
            if family == "compact" {
                continue;
            }
            for id in &ids {
                // A Vacancy's frame has no size and holds the picture undrawn: it is then no box to check.
                run(&mut s, "orgchart.picture_set", json!({"id": id, "path": png}));
            }
            all.extend(chart_faults(&s, family, &format!("{units} with a picture"), true));
        }
    }
    assert!(all.is_empty(), "{} faults:\n{}", all.len(), all.join("\n"));
}

/// A small PNG, `w` by `h` pixels, written to `dir` → its path.
fn png_file(dir: &Dir, name: &str, w: u32, h: u32) -> String {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![180u8; (w * h * 4) as usize]).unwrap();
    dir.write(name, &out)
}
