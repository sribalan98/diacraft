use crate::ext::fingerprint::OutlineFp;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Section, Text, TextPart, Value};

use super::super::fingerprint::{cell_fp, name_fp, text_fp};
use super::*;

/// The key of a `Geometry` section `ix`.
pub(super) fn outline_key(ix: Option<u32>) -> Key {
    Key::Section(SectionKey::new(OUTLINE_SECTION, ix))
}

pub(super) fn fp(n: u64) -> Fp {
    Fp::parse(&format!("{n:016x}")).unwrap()
}

/// An outline whose whole is `fp(n)` (its parts are others, so that a test of the whole cannot take a part for it).
pub(super) fn whole(n: u64) -> OutlineFp {
    OutlineFp { kind: super::super::fingerprint::OutlineKind::Custom, whole: fp(n), path: fp(n + 100), modifiers: fp(n + 200), rest: fp(n + 300) }
}

pub(super) fn with(t: &mut Tier2, key: &Key, fp: Fp) {
    t.fps.insert(key.attr(), fp.text());
}

pub(super) fn text() -> Text {
    Text { parts: vec![TextPart::Chars("hi".into())], ..Default::default() }
}

pub(super) fn cell(n: f64) -> Cell {
    Cell::constant(Value::from_number(n).unwrap())
}

/// A tier 2 that holds one of each judged item, each with its fingerprint.
pub(super) fn full() -> (Tier2, Natives) {
    let mut t = Tier2 { name: Some("N".into()), master: Some(3), master_shape: Some(4), text: Some(text()), ..Tier2::default() };
    t.cells.insert(CellName::new("EndArrow"), cell(254.0));
    t.cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("c")));
    t.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    t.sections.push(Arc::new(Section::new("User", None)));
    let natives = Natives {
        outline: Some(whole(1)),
        text: Some(text_fp("hi")),
        format: None,
        foreign: None,
        name: Some(name_fp(Some("n"))),
        cells: HashMap::from([("EndArrow".to_owned(), cell_fp("EndArrow", Some(&cell(4.0))))]),
    };
    with(&mut t, &Key::Text, natives.text.unwrap());
    with(&mut t, &Key::Name, natives.name.unwrap());
    with(&mut t, &Key::Master, fp(1));
    with(&mut t, &outline_key(Some(0)), fp(1));
    with(&mut t, &Key::Cell("EndArrow".to_owned()), natives.cells["EndArrow"]);
    (t, natives)
}

/// Outputs as they were: nothing is stale and nothing is taken out.
#[test]
fn an_item_whose_outputs_are_as_they_were_stays() {
    let (mut t, natives) = full();
    let before = t.clone();
    let v = judge(&mut t, &natives, &Sheet::default());
    assert_eq!(v, Verdict::default());
    assert_eq!(t, before);
}

/// An outline the element no longer has (a rectangle where a custom shape was) is a change of the outline.
#[test]
fn an_outline_that_is_gone_makes_what_rests_on_it_stale() {
    let (mut t, mut natives) = full();
    natives.outline = None;
    let v = judge(&mut t, &natives, &Sheet::default());
    assert!(v.stale.contains(&Key::Master) && v.stale.contains(&outline_key(Some(0))), "{v:?}");
}

/// An item that has no fingerprint is not judged, a fingerprint that is not one is read as none (and counted), a fingerprint of an item the tier 2 does not
/// hold judges nothing, and a key this build does not judge (a section that is no outline, a cell that is no style cell) asks for nothing.
#[test]
fn what_is_not_fingerprinted_is_not_judged() {
    let mut t = Tier2 { text: Some(text()), master: Some(1), ..Tier2::default() };
    t.cells.insert(CellName::new("Comment"), cell(1.0));
    t.fps.insert("fp-text".to_owned(), "123".to_owned());
    t.fps.insert("fp-name".to_owned(), fp(5).text());
    t.fps.insert("fp-c-Comment".to_owned(), fp(5).text());
    t.fps.insert("fp-s-User".to_owned(), fp(5).text());
    t.fps.insert("fp-future".to_owned(), "zzz".to_owned());
    let natives = Natives {
        text: Some(fp(6)),
        format: None,
        foreign: None,
        name: Some(fp(6)),
        outline: Some(whole(6)),
        cells: HashMap::from([("Comment".to_owned(), fp(6))]),
    };
    // The natives are made for every item that rests on an output (the writer stamps the missing fingerprints from them); the judge reads only the readable ones.
    assert_eq!(
        needs(&t),
        Needs { outline: true, text: true, format: true, foreign: false, name: false, cells: Vec::new() },
        "the text and the link rest on outputs, the name has no item, and the cell and the section rest on none"
    );
    let v = judge(&mut t, &natives, &Sheet::default());
    assert_eq!(v, Verdict { stale: Vec::new(), unreadable: 1, master_link: None });
    assert!(t.text.is_some() && t.master == Some(1) && t.cells.contains_key("Comment"));
}

/// The natives a tier 2 needs are those of the items it holds that rest on an output, each once, whether they carry a fingerprint or not.
#[test]
fn the_natives_wanted_are_those_of_the_items_that_rest_on_an_output() {
    let (t, _) = full();
    assert_eq!(needs(&t), Needs { outline: true, text: true, format: true, foreign: false, name: true, cells: vec!["EndArrow".to_owned()] });
    let mut bare = t.clone();
    bare.fps.clear();
    assert_eq!(needs(&bare), needs(&t), "with no fingerprint at all");
    assert_eq!(needs(&Tier2::default()), Needs::default());
    assert_eq!(needs(&bare).count(), 5, "the outline, the characters, their formatting, the name and a cell");
    // A user row and a cell outside the list rest on none.
    let mut other = Tier2::default();
    other.cells.insert(CellName::new("Comment"), cell(1.0));
    other.sections.push(Arc::new(Section::new("User", None)));
    assert_eq!(needs(&other), Needs::default());
}

/// The master link that went is given back for the shape's own copies of what it inherited (the test `stale_master_link_keeps_shape_data`).
#[test]
fn the_link_a_stale_master_item_held_is_given_back() {
    let (mut t, mut natives) = full();
    natives.outline = Some(whole(2));
    let v = judge(&mut t, &natives, &Sheet::default());
    assert_eq!(v.master_link, Some((Some(3), Some(4))));
    let (mut t, mut natives) = full();
    natives.text = Some(text_fp("other"));
    assert_eq!(judge(&mut t, &natives, &Sheet::default()).master_link, None);
}

/// The items of thousands of stale keys are taken out in one pass over each list: the sections, the removals and the cells of a shape that holds 8,192 of
/// each are judged and taken out whole.
#[test]
fn thousands_of_stale_keys_are_taken_out_whole() {
    let mut t = Tier2::default();
    for k in 0..8_192u32 {
        t.sections.push(Arc::new(Section::new("Geometry", Some(k))));
        t.gone.push(Gone::Section(SectionKey::new("Geometry", Some(k + 10_000))));
        with(&mut t, &outline_key(Some(k)), fp(1));
        with(&mut t, &outline_key(Some(k + 10_000)), fp(1));
    }
    let natives = Natives { outline: Some(whole(2)), ..Natives::default() };
    let v = judge(&mut t, &natives, &Sheet::default());
    assert_eq!(v.stale.len(), 16_384);
    assert!(t.sections.is_empty() && t.gone.is_empty() && t.fps.is_empty());
}

/// The file's natives: a fingerprint is the output's own wherever the save leaves the output as the file has it, and a missing one is stamped.
/// A name given in DiaCraft is carried while `draw:name` is not rewritten, so the fingerprint is the file's own `draw:name`'s whether the name changed or
/// not; the outline is the file's own unless the save writes it; a cell that did not change is the file's own and one that did is taken out.
#[test]
fn a_missing_fingerprint_is_stamped_from_the_files_own_outputs_and_an_unwritten_output_keeps_its_own() {
    let (with_fps, natives) = full();
    // Nothing carries a fingerprint (a file, or an item a DiaCraft edit added): every item that rests on an output is stamped from the file's own.
    let mut was = with_fps.clone();
    was.fps.clear();
    let mut t = was.clone();
    restamp(&mut t, &was, Some(&natives), OutlineNow::File);
    assert_eq!(t.fps, with_fps.fps, "stamped from the file's outputs, the item unchanged");
    // The name changed in the edit: the name output was not rewritten, so the fingerprint is the file's own `draw:name`'s (with or without one before).
    for before in [was.clone(), with_fps.clone()] {
        let mut t = before.clone();
        t.name = Some("renamed".into());
        restamp(&mut t, &before, Some(&natives), OutlineNow::File);
        assert_eq!(t.fps.get("fp-name"), Some(&natives.name.unwrap().text()));
    }
    // The text changed: made from the characters the save wrote, natives or none.
    let mut t = was.clone();
    t.text = Some(Text { parts: vec![TextPart::Chars("bye".into())], ..Default::default() });
    restamp(&mut t, &was, Some(&natives), OutlineNow::File);
    assert_eq!(t.fps.get("fp-text"), Some(&text_fp("bye").text()));
    // A cell that changed may be rewritten natively by the save: taken out, with natives or none. One that did not is the file's own.
    let mut t = was.clone();
    t.cells.insert(CellName::new("EndArrow"), cell(5.0));
    restamp(&mut t, &was, Some(&natives), OutlineNow::File);
    assert!(!t.fps.contains_key("fp-c-EndArrow"));
    // A fingerprint that is not 16 digits is none: the natives replace it, and without natives it goes.
    let mut t = with_fps.clone();
    t.fps.insert("fp-name".to_owned(), "short".to_owned());
    restamp(&mut t, &with_fps, Some(&natives), OutlineNow::File);
    assert_eq!(t.fps.get("fp-name"), Some(&natives.name.unwrap().text()));
    t.fps.insert("fp-name".to_owned(), "short".to_owned());
    restamp(&mut t, &with_fps, None, OutlineNow::File);
    assert!(!t.fps.contains_key("fp-name"), "an unreadable one with nothing to replace it is dropped");
    // An output the element has not (a rectangle has no outline): nothing is stamped for the items that rest on it.
    let mut t = was.clone();
    let rect = Natives { outline: None, ..natives.clone() };
    restamp(&mut t, &was, Some(&rect), OutlineNow::File);
    assert!(!t.fps.contains_key("fp-master") && !t.fps.contains_key("fp-s-Geometry-0"));
    assert!(t.fps.contains_key("fp-name"));
}

pub(super) fn sheet_of(cells: &[(&str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in cells {
        sheet.cells.insert(CellName::new(name), cell(*v));
    }
    sheet
}

pub(super) fn carried(cells: &[(&str, f64)]) -> Tier2 {
    let mut t = Tier2::default();
    for (name, v) in cells {
        t.cells.insert(CellName::new(name), cell(*v));
    }
    t
}

/// The stale size is reported as the key of its cell and taken out like any cell, and the pin is derived from the place the style carries.
#[test]
fn a_stale_size_is_taken_out_by_the_judge_like_any_cell_and_the_pin_is_derived() {
    let mut t = carried(&[("LocPinX", 0.0), ("Width", 5.0), ("Comment", 1.0)]);
    let native = sheet_of(&[("PinX", 12.0), ("LocPinX", 2.0), ("Width", 4.0)]);
    let v = judge(&mut t, &Natives::default(), &native);
    assert_eq!(v.stale, vec![Key::Cell("Width".to_owned())]);
    let kept: Vec<&str> = t.cells.keys().map(CellName::as_str).collect();
    assert_eq!(kept, ["Comment", "LocPinX", "PinX"], "the pin is derived, the stale width is gone");
    assert_eq!(number(t.cells.get("PinX")), Some(10.0), "the edge 10 and the place 0");
    // Nothing stale: the pin is derived all the same.
    let mut t = carried(&[("LocPinX", 0.0)]);
    assert!(judge(&mut t, &Natives::default(), &native).stale.is_empty());
    assert_eq!(number(t.cells.get("PinX")), Some(10.0));
}

/// The natives wanted by a fingerprint of a section are the outline's when the section is a `Geometry` one and none when it is another: a fingerprint of the user
/// rows judges nothing and asks for nothing.
#[test]
fn a_fingerprint_of_a_section_that_is_no_outline_asks_for_no_native() {
    let mut t = Tier2::default();
    t.sections.push(Arc::new(Section::new("User", None)));
    t.fps.insert("fp-s-User".to_owned(), fp(1).text());
    assert_eq!(needs(&t), Needs::default());
    t.sections.push(Arc::new(Section::new("Geometry", Some(0))));
    t.fps.insert("fp-s-Geometry-0".to_owned(), fp(1).text());
    assert_eq!(needs(&t), Needs { outline: true, ..Needs::default() });
    // And the judge leaves the user rows alone whatever the outline did.
    let natives = Natives { outline: Some(whole(2)), ..Natives::default() };
    let v = judge(&mut t, &natives, &Sheet::default());
    assert_eq!(v.stale, vec![outline_key(Some(0))]);
    assert!(t.sections.iter().any(|s| s.name.as_str() == "User"));
}

/// The carried frame of a segment 1.5 inch long from (3.25, 3) to (4.75, 3), whose geometry in its own frame is a vee 0.1 deep (the box of its outline: 3.25 to 4.75 by 3.0 to 3.1).
pub(super) fn segment() -> Tier2 {
    let mut t = carried(&[
        ("BeginX", 3.25),
        ("BeginY", 3.0),
        ("EndX", 4.75),
        ("EndY", 3.0),
        ("PinX", 4.0),
        ("PinY", 3.0),
        ("LocPinX", 0.75),
        ("LocPinY", 0.0),
        ("Width", 1.5),
        ("Height", 0.0),
    ]);
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), cell(1.0));
    for (i, (kind, x, y)) in [("MoveTo", 0.0, 0.0), ("LineTo", 0.75, 0.1), ("LineTo", 1.5, 0.0)].into_iter().enumerate() {
        let mut row = diacraft_doc::Row { row_type: Some(Arc::from(kind)), ix: u32::try_from(i + 1).ok(), ..diacraft_doc::Row::default() };
        row.cells.insert(CellName::new("X"), cell(x));
        row.cells.insert(CellName::new("Y"), cell(y));
        section.rows.push(Arc::new(row));
    }
    t.sections.push(Arc::new(section));
    t.master = Some(7);
    t.connects = vec![super::super::payload::Glue {
        at: (0, 0),
        begin: true,
        to_sheet: 2,
        to_part: Some(100),
        from_part: Some(9),
        to_cell: "Connections.X1".to_owned(),
    }];
    t
}

/// What the reader makes of a polyline of the segment above, moved right by `by`: a 2-D shape of its box, and the rows of its points (shares of the box) in its one section.
pub(super) fn polyline_box(by: f64) -> Sheet {
    let mut sheet = sheet_of(&[("PinX", 4.0 + by), ("PinY", 3.05), ("LocPinX", 0.75), ("LocPinY", 0.05), ("Width", 1.5), ("Height", 0.1)]);
    let mut section = Section::new("Geometry", Some(0));
    for (i, (kind, x, y)) in [("RelMoveTo", 0.0, 0.0), ("RelLineTo", 0.5, 1.0), ("RelLineTo", 1.0, 0.0)].into_iter().enumerate() {
        let mut row = diacraft_doc::Row { row_type: Some(Arc::from(kind)), ix: u32::try_from(i + 1).ok(), ..diacraft_doc::Row::default() };
        row.cells.insert(CellName::new("X"), cell(x));
        row.cells.insert(CellName::new("Y"), cell(y));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

/// A carried segment is judged by the box and the points of the outline it draws: a polyline that is where the writer put it is the segment, and one another program moved, resized, turned,
/// flipped or edited in its points is not.
#[test]
fn a_carried_segment_stands_while_its_polyline_is_where_it_was_and_goes_whole_when_it_is_not() {
    // As it was: nothing is stale, and the frame, the geometry, the link and the glue all stand.
    let mut t = segment();
    let verdict = judge(&mut t, &Natives::default(), &polyline_box(0.0));
    assert!(verdict.stale.is_empty(), "{:?}", verdict.stale);
    assert!(t.cells.contains_key("BeginX") && t.sections.len() == 1 && t.master == Some(7) && t.connects.len() == 1);
    // To the grid of the file: a hundredth of a millimetre either way is the same polyline.
    let mut t = segment();
    assert!(judge(&mut t, &Natives::default(), &polyline_box(0.0003)).stale.is_empty());
    // Moved, resized, turned, flipped, a point moved, a point more: the frame, the geometry, the link to the master and the glue go together, and the polyline the markup says stands.
    let mut resized = polyline_box(0.0);
    resized.cells.insert(CellName::new("Width"), cell(2.5));
    let mut turned = polyline_box(0.0);
    turned.cells.insert(CellName::new("Angle"), cell(0.5));
    let mut flipped = polyline_box(0.0);
    flipped.cells.insert(CellName::new("FlipY"), cell(1.0));
    let edited = |change: &dyn Fn(&mut Vec<Arc<diacraft_doc::Row>>)| {
        let mut sheet = polyline_box(0.0);
        let mut section = (*sheet.sections[0]).clone();
        change(&mut section.rows);
        sheet.sections = vec![Arc::new(section)];
        sheet
    };
    let shifted = edited(&|rows| {
        let mut row = (*rows[1]).clone();
        row.cells.insert(CellName::new("X"), cell(0.3));
        rows[1] = Arc::new(row);
    });
    let extra = edited(&|rows| rows.push(Arc::clone(&rows[2])));
    for (what, native) in [
        ("moved", polyline_box(1.0)),
        ("resized", resized),
        ("turned", turned),
        ("flipped", flipped),
        ("a point moved", shifted),
        ("a point more", extra),
    ] {
        let mut t = segment();
        let verdict = judge(&mut t, &Natives::default(), &native);
        assert!(
            verdict.stale.contains(&Key::Cell("BeginX".to_owned())) && verdict.stale.contains(&outline_key(Some(0))),
            "{what}: {:?}",
            verdict.stale
        );
        assert!(verdict.stale.contains(&Key::Master), "{what}: the link to the master goes");
        assert!(!t.cells.contains_key("BeginX") && !t.cells.contains_key("Width") && !t.cells.contains_key("PinX"), "{what}: the frame is out");
        assert!(t.sections.is_empty() && t.master.is_none() && t.connects.is_empty(), "{what}: the geometry, the link and the glue are out");
    }
}

/// The fingerprint of the outline's text does not judge a segment: another program that saves the file writes the points and the view box in its own form (a view box one unit wider, each
/// point a unit off), and the polyline it writes is the segment still; one that no longer draws what the carried cells draw is not, whatever the fingerprint says. A carried frame with no
/// geometry to draw, or one that draws nothing, is stale: it is no frame to rely on.
#[test]
fn a_segment_is_judged_by_what_it_draws_and_not_by_the_text_of_its_points() {
    let mut t = segment();
    with(&mut t, &outline_key(Some(0)), fp(1));
    with(&mut t, &Key::Master, fp(1));
    let natives = Natives { outline: Some(whole(2)), ..Natives::default() };
    let verdict = judge(&mut t, &natives, &polyline_box(0.0));
    assert!(verdict.stale.is_empty(), "the text of the points is another, and the polyline is the same: {:?}", verdict.stale);
    assert!(t.cells.contains_key("BeginX") && t.master == Some(7) && t.connects.len() == 1);
    // No geometry carried, or a number the cells lack: nothing is drawn, so stale.
    let mut bare = segment();
    bare.sections.clear();
    assert!(!judge(&mut bare, &Natives::default(), &polyline_box(0.0)).stale.is_empty(), "no geometry");
    let mut unnumbered = segment();
    unnumbered.cells.insert(CellName::new("PinX"), Cell::new());
    assert!(!judge(&mut unnumbered, &Natives::default(), &polyline_box(0.0)).stale.is_empty(), "a pin that holds no number");
    // A markup with no geometry of its own to compare with is no polyline of this segment.
    let mut no_rows = polyline_box(0.0);
    no_rows.sections.clear();
    assert!(!judge(&mut segment(), &Natives::default(), &no_rows).stale.is_empty(), "the markup's points are not there");
    // A frame so large that its outline has no box (the points are not numbers) is stale, and never a panic.
    let mut huge = segment();
    huge.cells.insert(CellName::new("PinX"), cell(1.0e308));
    huge.cells.insert(CellName::new("LocPinX"), cell(-1.0e308));
    assert!(!judge(&mut huge, &Natives::default(), &polyline_box(0.0)).stale.is_empty(), "a frame past what a box holds");
    // A segment whose element is a line (the markup has its ends) is judged by the ends, as it was: the polyline's rule is no part of it.
    let mut line = segment();
    let native = sheet_of(&[("BeginX", 3.25), ("BeginY", 3.0), ("EndX", 4.75), ("EndY", 3.0), ("PinX", 4.0), ("PinY", 3.0)]);
    assert!(judge(&mut line, &Natives::default(), &native).stale.is_empty(), "the ends are the markup's");
}

/// The line break that ends the text goes with the characters of the markup: other words have the line breaks they show. Another look of the same characters leaves it.
#[test]
fn the_line_break_that_ends_the_text_goes_when_the_characters_changed_and_stays_when_their_look_did() {
    let was = Tier2 { text_end: true, ..Tier2::default() };
    let natives = |words: &str, look: u64| Natives { text: Some(text_fp(words)), format: Some(fp(look)), ..Natives::default() };
    for (words, look, carried, stays) in [("hi", 1, false, true), ("hi there", 1, false, false), ("hi", 2, true, true), ("hi there", 2, true, false)]
    {
        let mut t = Tier2 { text: carried.then(text), ..was.clone() };
        with(&mut t, &Key::Text, text_fp("hi"));
        with(&mut t, &Key::Format, fp(1));
        let v = judge(&mut t, &natives(words, look), &Sheet::default());
        assert_eq!(t.text_end, stays, "{words:?}, look {look}: {v:?}");
        assert!(t.text.is_none(), "{words:?}, look {look}: the text carried goes with either");
    }
}
