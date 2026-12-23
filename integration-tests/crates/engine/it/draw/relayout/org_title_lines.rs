//! A title (or a name) of more than one line, typed on a position, goes with it through a change of family: no family's data holds a text of two lines, so the words
//! travel as typed, to the title's home in the new family.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use serde_json::json;

use crate::draw::shapeops::shapeops_cases::edit_shape;
use crate::run;

/// The ten families the Change Style gallery lists, by the id `orgchart.change_family` takes.
const TEN: [&str; 10] = ["outline", "tab", "side-bar", "split", "shaded", "round", "stack", "spacious", "underline", "raised"];

const TWO_LINES: &str = "Chief\nOfficer";

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn drop_at(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A Compact card of kind `kind` (`executive`, `staff`) on a new US page → its `ID`.
fn compact_card(s: &mut Session, kind: &str) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    drop_at(s, &format!("orgchart-compact.{kind}"))
}

/// The `name` and the `title` member of the position `id`.
fn members(s: &Session, id: u32) -> (Option<u32>, Option<u32>) {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
    (parts.name().map(|m| m.id), parts.title().map(|m| m.id))
}

/// The shape that shows the title of the position `id`: its `title` member, else the position.
fn title_home(s: &Session, id: u32) -> u32 {
    members(s, id).1.unwrap_or(id)
}

/// The shape that shows the name of the position `id`: its `name` member, else the position.
fn name_home(s: &Session, id: u32) -> u32 {
    members(s, id).0.unwrap_or(id)
}

/// What shape `id` shows: its characters, with the results of its fields in their places.
fn displayed(s: &Session, id: u32) -> String {
    let view = diacraft_engine::draw::shown_text_view(s.document().unwrap(), 1, id).unwrap();
    let mut fields = view.fields.iter().peekable();
    let mut out = String::new();
    for (i, c) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|f| f.at <= i) {
            out.push_str(&field.text);
        }
        out.push(c);
    }
    fields.for_each(|f| out.push_str(&f.text));
    out
}

fn data_of(s: &mut Session, id: u32, row: &str) -> String {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    let fields = listed["fields"].as_array().cloned().unwrap_or_default();
    fields.iter().find(|f| f["row"].as_str() == Some(row)).and_then(|f| f["value"].as_str()).unwrap_or_default().to_owned()
}

/// Types `words` over the whole text of shape `home`.
fn type_over(s: &mut Session, home: u32, words: &str) {
    run(s, "shape.set_text", json!({"id": home, "text": words}));
}

fn change_family(s: &mut Session, family: &str) {
    run(s, "orgchart.change_family", json!({"family": family}));
}

/// What a card of `family` shows below its title line when its title is the default: nothing, but on Spacious its department's line.
fn below(family: &str) -> String {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    change_family(&mut s, family);
    let shown = displayed(&s, title_home(&s, id));
    shown.strip_prefix("Title").expect("a fresh card shows its title first").to_owned()
}

/// What the title shape of a card of `family` shows when `words` are its title: on Compact the title line holds them alone, on the others the card's own text holds them first.
fn want(family: &str, words: &str) -> String {
    if family == "compact" { words.to_owned() } else { format!("{words}{}", below(family)) }
}

/// A Compact card of the kind `position`, made from an Outline one as a person changes the family.
fn compact_position(s: &mut Session) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    let id = drop_at(s, "orgchart.position");
    change_family(s, "compact");
    id
}

#[test]
fn a_title_of_two_lines_typed_on_a_compact_card_is_on_the_card_of_each_of_the_ten_families_and_one_undo_gives_the_old_one_back() {
    for family in TEN {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, "executive");
        let line = title_home(&s, id);
        assert_ne!(line, id, "{family}: a Compact card's title is its own member's");
        type_over(&mut s, line, TWO_LINES);
        assert_eq!(displayed(&s, line), TWO_LINES, "{family}: typed");
        let (steps, hidden) = (undo_steps(&s), displayed(&s, id));
        change_family(&mut s, family);
        assert_eq!(undo_steps(&s), steps + 1, "{family}: one undo step");
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, TWO_LINES), "{family}: the two lines are on the card");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(undo_steps(&s), steps, "{family}: undone");
        assert_eq!(
            (displayed(&s, title_home(&s, id)), displayed(&s, id)),
            (TWO_LINES.to_owned(), hidden),
            "{family}: one undo gives the Compact card back"
        );
    }
}

#[test]
fn a_title_of_two_lines_goes_back_to_a_compact_cards_title_line_and_leaves_the_group_as_a_fresh_compact_card_has_it() {
    for family in TEN {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, "executive");
        let (line, hidden) = (title_home(&s, id), displayed(&s, id));
        type_over(&mut s, line, TWO_LINES);
        change_family(&mut s, family);
        change_family(&mut s, "compact");
        assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "{family}: the title line shows the two lines");
        assert_eq!(displayed(&s, id), hidden, "{family}: the group holds what a Compact card's group holds");
        assert_eq!(data_of(&mut s, id, "Title"), "Title", "{family}: no text of two lines is made a title's data");
    }
}

#[test]
fn a_title_of_two_lines_stays_through_a_chain_of_families_and_a_change_of_kind() {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    let line = title_home(&s, id);
    type_over(&mut s, line, TWO_LINES);
    for family in ["round", "shaded", "spacious", "round", "compact", "tab", "compact"] {
        change_family(&mut s, family);
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, TWO_LINES), "{family}");
    }
    change_family(&mut s, "outline");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Manager"}));
    assert_eq!(displayed(&s, title_home(&s, id)), want("outline", TWO_LINES), "after a change of kind in a family whose title is the group's");
}

#[test]
fn a_title_of_two_lines_replaces_only_the_titles_field_on_spacious_and_the_departments_field_stays() {
    let department = below("spacious");
    assert!(department.starts_with('\n') && department.len() > 1, "a Spacious card shows a line below its title: {department:?}");
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    let line = title_home(&s, id);
    type_over(&mut s, line, TWO_LINES);
    change_family(&mut s, "spacious");
    assert_eq!(displayed(&s, id), format!("{TWO_LINES}{department}"), "the two lines are the title and the department's line is kept below them");
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let text = doc.shape(&at).and_then(|shape| shape.text.as_ref()).expect("the card's text");
    assert_eq!(text.parts.iter().filter(|p| matches!(p, diacraft_doc::TextPart::Fld { .. })).count(), 1, "one field is left: the department's");
}

#[test]
fn a_name_of_two_lines_typed_on_a_compact_staff_card_is_the_one_line_of_the_staff_card_of_another_family() {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "staff");
    let line = name_home(&s, id);
    assert_ne!(line, id, "a Compact Staff card's name is its own member's");
    type_over(&mut s, line, "Ann\nLee");
    change_family(&mut s, "round");
    assert_eq!(members(&s, id), (None, None), "a Staff card of the ten families holds its one line itself");
    assert_eq!(displayed(&s, id), "Ann\nLee");
}

#[test]
fn a_title_of_one_line_still_goes_to_the_data_and_every_family_shows_it() {
    let mut s = Session::isolated();
    let id = compact_position(&mut s);
    let line = title_home(&s, id);
    type_over(&mut s, line, "Chief Officer");
    for family in ["round", "compact", "spacious", "compact"] {
        change_family(&mut s, family);
        assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "{family}: the data");
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, "Chief Officer"), "{family}: the title shown");
    }
}

#[test]
fn a_title_of_two_lines_typed_before_the_field_of_a_group_is_the_title_in_every_family_and_the_field_goes() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    run(&mut s, "shape.set_text", json!({"id": id, "text": TWO_LINES, "start": 0, "end": 0}));
    assert_eq!(data_of(&mut s, id, "Title"), "Title", "a text of two lines is not the data");
    change_family(&mut s, "round");
    assert_eq!(displayed(&s, id), TWO_LINES, "the title's field is not shown beside the two lines");
    change_family(&mut s, "compact");
    assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "the title line shows the two lines");
}

#[test]
fn a_title_of_two_lines_too_long_for_a_compact_line_is_refused_in_words_and_the_card_stays() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    let long = format!("{}\n{}", "x".repeat(300), "y".repeat(300));
    type_over(&mut s, id, &long);
    let steps = undo_steps(&s);
    let refused = s.execute("orgchart.change_family", &json!({"family": "compact"})).unwrap_err().to_string();
    assert!(refused.contains("512"), "{refused}");
    assert_eq!((undo_steps(&s), displayed(&s, id)), (steps, long), "nothing changed");
}

/// The parts of the own text of shape `id`.
fn group_text(s: &Session, id: u32) -> Vec<TextPart> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.text.as_deref()).map(|text| text.parts.clone()).unwrap_or_default()
}

/// The characters shape `id` shows, with the results of its fields, in runs of one weight: each run's words and whether it is bold. A run is what a `Cp` mark names: the `Character` row,
/// the shape's own or its master's.
#[expect(clippy::cast_possible_truncation, reason = "a Character Style cell is a small non-negative whole number")]
fn runs(s: &Session, id: u32) -> Vec<(String, bool)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let bold = |row: u32| {
        let found = res.resolve(&sheet, &CellAddr::in_row("Character", None, RowKey::Ix(row), "Style"));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).is_some_and(|n| n as i64 & 1 != 0)
    };
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut row = 0;
    for part in shown_parts_with(&res, &at).iter() {
        let text = match part {
            TextPart::Cp(ix) => {
                row = *ix;
                continue;
            }
            TextPart::Chars(chars) => chars.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => continue,
        };
        match out.last_mut() {
            Some((held, weight)) if *weight == bold(row) => held.push_str(&text),
            _ => out.push((text, bold(row))),
        }
    }
    out
}

/// Whether the run that holds `word` is bold.
fn weight_of(runs: &[(String, bool)], word: &str) -> Option<bool> {
    runs.iter().find(|(text, _)| text.contains(word)).map(|(_, bold)| *bold)
}

/// The runs of a fresh card of `family`.
fn fresh_runs(family: &str) -> Vec<(String, bool)> {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    change_family(&mut s, family);
    runs(&s, id)
}

#[test]
fn a_title_of_two_lines_with_one_bold_line_stays_bold_from_round_to_shaded_to_spacious_and_one_undo_gives_the_old_card_back() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    change_family(&mut s, "round");
    type_over(&mut s, id, TWO_LINES);
    run(&mut s, "text.format", json!({"ids": [id], "start": 6, "end": 13, "bold": true}));
    let mut typed = runs(&s, id);
    if typed.len() == 1 {
        // The card's title is bold already: the second line is made plain instead, so that the two runs differ.
        run(&mut s, "text.format", json!({"ids": [id], "start": 6, "end": 13, "bold": false}));
        typed = runs(&s, id);
    }
    let lines: Vec<&str> = typed.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(lines, ["Chief\n", "Officer"], "two runs: {typed:?}");
    let own = weight_of(&typed, "Officer").unwrap();
    assert_ne!(Some(own), weight_of(&typed, "Chief"), "the lines differ in weight: {typed:?}");
    let mut before_last: (Vec<(String, bool)>, Vec<TextPart>) = (Vec::new(), Vec::new());
    for family in ["shaded", "spacious"] {
        let steps = undo_steps(&s);
        before_last = (runs(&s, id), group_text(&s, id));
        change_family(&mut s, family);
        assert_eq!(undo_steps(&s), steps + 1, "{family}: one undo step");
        let now = runs(&s, id);
        assert_eq!(displayed(&s, id), want(family, TWO_LINES), "{family}: the words");
        assert_eq!(weight_of(&now, "Officer"), Some(own), "{family}: the second line keeps the weight it had: {now:?}");
        if family == "spacious" {
            assert_eq!(
                weight_of(&now, "Department"),
                weight_of(&fresh_runs(family), "Department"),
                "the department's line has the card's own weight: {now:?}"
            );
        }
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((runs(&s, id), group_text(&s, id)), before_last, "one undo gives the Shaded card back, runs and marks");
}

/// A Spacious card whose own text is "Chief", "Officer", the department's field and ` (East)` typed behind it.
fn spacious_with_words_behind_the_department(s: &mut Session) -> u32 {
    let id = compact_card(s, "executive");
    change_family(s, "spacious");
    edit_shape(s, id, |shape| {
        let mut text = shape.text.as_deref().cloned().expect("the card's text");
        let title = text.parts.iter().position(|part| matches!(part, TextPart::Fld { .. })).expect("the title's field");
        text.parts[title] = TextPart::Chars(Arc::from(TWO_LINES));
        text.parts.push(TextPart::Chars(Arc::from(" (East)")));
        shape.text = Some(Arc::new(text));
    });
    id
}

#[test]
fn words_typed_behind_the_departments_field_are_left_as_typed_from_spacious_to_round_and_one_undo_gives_the_card_back() {
    let mut s = Session::isolated();
    let id = spacious_with_words_behind_the_department(&mut s);
    let (steps, was, shown) = (undo_steps(&s), group_text(&s, id), displayed(&s, id));
    assert_eq!(shown, format!("{TWO_LINES}{} (East)", below("spacious")), "the card as typed");
    change_family(&mut s, "round");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let now = displayed(&s, id);
    assert!(now.starts_with(TWO_LINES) && now.ends_with(" (East)"), "the words before and behind the field are both on the card: {now:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((undo_steps(&s), group_text(&s, id)), (steps, was), "one undo gives the Spacious card back as typed");
}

#[test]
fn words_typed_behind_the_departments_field_go_with_the_old_text_when_the_title_goes_to_a_compact_cards_line() {
    let mut s = Session::isolated();
    let id = spacious_with_words_behind_the_department(&mut s);
    let (steps, was) = (undo_steps(&s), group_text(&s, id));
    change_family(&mut s, "compact");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "the title line holds the words before the department's field");
    assert!(!displayed(&s, id).contains("East"), "the card's own text is a Compact card's: {:?}", displayed(&s, id));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((undo_steps(&s), group_text(&s, id)), (steps, was), "one undo gives the Spacious card back as typed");
}

/// What the engine holds about the title of the position `id`, for the words of a failure.
fn picture(s: &mut Session, id: u32) -> String {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    let row = listed["fields"].as_array().and_then(|fields| fields.iter().find(|f| f["row"].as_str() == Some("Title")).cloned());
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let homes = diacraft_engine::draw::relayout::org_group::text_homes(doc, &at);
    let line = doc.shape(&homes.title.at).and_then(|shape| shape.text.as_deref()).map(|text| text.parts.clone());
    format!(
        "the Title row {row:?}; the title's home is the card itself: {}, holds a field: {}; the name's home holds a field: {}; the title line's text {line:?}",
        homes.title.at == at,
        homes.title.field,
        homes.name.field
    )
}

/// A title of one line typed on the title line of a Compact card made by a drop is its Title data, and every family shows it. It does not hold yet: a dropped Compact card has no Shape Data
/// rows (its master holds none, by the spec of the Compact family), so the data has no Title row to take the words and the card is left as typed. Run it with `--run-ignored only`; it
/// goes green when a card dropped as Compact gets a Title row to type into.
#[test]
#[ignore = "a Compact card made by a drop holds no Shape Data rows, so a title typed on its line has no Title row to go to"]
fn a_title_of_one_line_typed_on_the_title_line_of_a_dropped_compact_card_is_its_title_data_and_stays_through_round() {
    for kind in ["executive", "manager"] {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, kind);
        let line = title_home(&s, id);
        type_over(&mut s, line, "Chief Officer");
        let typed = data_of(&mut s, id, "Title");
        assert_eq!(typed, "Chief Officer", "{kind}: typed on the line: {}", picture(&mut s, id));
        change_family(&mut s, "round");
        let round = data_of(&mut s, id, "Title");
        assert_eq!(round, "Chief Officer", "{kind}: after Round: {}", picture(&mut s, id));
        assert_eq!(displayed(&s, id), "Chief Officer", "{kind}: the Round card shows it");
    }
}
