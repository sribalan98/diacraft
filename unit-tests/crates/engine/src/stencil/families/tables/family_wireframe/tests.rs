//! The wireframe family held to `/`: each master as the catalogue builds it, every formula a number, every fill closed, its points, locks and named parts
//! where its spec records them (M4, M7, M9), and every menu row that DiaCraft gives an effect run through `shape.run_action` as one undo step. `facts.rs` is a transcription of the spec's
//! fields and the drawing code reads them separately; the vectors of each spec's M20 are checked through the commands in `integration-tests/crates/engine/it/stencil/families/wireframes.rs`.

use diacraft_doc::{CellAddr, CellName, Owner, RowKey, ShapeRef, SheetRef};
use serde_json::json;

use crate::draw::actions::{Behaviour, Bound, Literal, Local, MAX_STEP};

use super::look::{Wf, Words};
use crate::Session;
use crate::stencil::family_general::figure::Kind;
use crate::stencil::family_general::figure::harness_tests::{self as harness, Built};
use crate::stencil::{catalogue, group_master};

/// Every master of the family, with its facts, in DiaCraft's order.
pub(in crate::stencil) fn all() -> impl Iterator<Item = &'static Wf> {
    super::FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}

/// Runs `check` over every master the family draws, built for a page of either units, and gathers what is wrong.
fn every(check: impl Fn(&Wf, &mut Built) -> Vec<String>) -> Vec<String> {
    let mut bad = Vec::new();
    for wf in all() {
        for us in [false, true] {
            let (mut built, report) = harness::build(&wf.facts, us);
            if report.budget_exhausted {
                bad.push(format!("{}: the work-out ran out of budget", wf.facts.id));
            }
            bad.extend(check(wf, &mut built).into_iter().map(|m| format!("{} ({}): {m}", wf.facts.id, if us { "US" } else { "metric" })));
        }
    }
    bad
}

#[track_caller]
fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_thirteen_stencils_hold_the_218_masters_the_specs_list_in_their_order() {
    let mut counts = std::collections::BTreeMap::new();
    let mut ids = std::collections::BTreeSet::new();
    for wf in all() {
        let stencil = wf.facts.id.split('.').next().unwrap();
        counts.entry(stencil).or_insert_with(Vec::new).push(wf.facts.place);
        assert!(ids.insert(wf.facts.id), "{}: twice", wf.facts.id);
    }
    let sizes: Vec<(&str, usize)> = counts.iter().map(|(k, v)| (*k, v.len())).collect();
    assert_eq!(
        sizes,
        [
            ("ui-controls", 16),
            ("ui-dialogs", 18),
            ("ui-toolbars", 19),
            ("wireframe-mobile-cards-and-containers", 22),
            ("wireframe-mobile-controls", 20),
            ("wireframe-mobile-media", 13),
            ("wireframe-mobile-navigation", 15),
            ("wireframe-mobile-text-and-annotations", 19),
            ("wireframe-web-containers", 15),
            ("wireframe-web-controls", 20),
            ("wireframe-web-media", 12),
            ("wireframe-web-navigation", 12),
            ("wireframe-web-text-and-annotations", 17),
        ]
    );
    for (stencil, places) in counts {
        assert_eq!(places, (1..=u16::try_from(places.len()).unwrap()).collect::<Vec<_>>(), "{stencil}: DiaCraft's order");
    }
    assert_eq!(ids.len(), 218);
}

#[test]
fn every_formula_of_every_figure_is_a_number() {
    // A field's value is its text (a calendar's dates, a date picker's date): the words are what it works out to.
    none(every(|_, b| b.unsettled().into_iter().filter(|m| !(m.contains(" Value = ") && m.contains(": Some(Value("))).collect()));
}

#[test]
fn every_filled_path_of_every_figure_comes_back_to_its_start() {
    none(every(|_, b| b.open_fills()));
}

#[test]
fn every_figure_draws_a_path() {
    none(every(|_, b| if b.vertices().is_empty() { vec!["nothing is drawn".to_owned()] } else { Vec::new() }));
}

/// The names of the members of the master's shape.
fn member_names(b: &Built) -> Vec<String> {
    let top = ShapeRef::top(Owner::Master(1), 0);
    b.doc.shape(&top).map(|s| s.children.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()).unwrap_or_default()
}

#[test]
fn a_group_master_is_a_group_of_named_parts_within_the_caps_of_a_master_and_sends_typing_to_its_last() {
    // And the others: each part has a name of its own, which a drawing keeps on a round trip; a group holds at most the members a master may hold.
    none(every(|wf, b| {
        let mut bad = Vec::new();
        let names = member_names(b);
        let group = matches!(wf.facts.kind, Kind::Group(_)) || !names.is_empty();
        if group {
            if names.iter().any(String::is_empty) {
                bad.push(format!("a member has no name: {names:?}"));
            }
            if names.len() > group_master::MAX_MEMBERS {
                bad.push(format!("{} members", names.len()));
            }
            if b.cell("IsTextEditTarget") != Some(0.0) {
                bad.push("typing does not go to a member".to_owned());
            }
        }
        bad
    }));
}

#[test]
fn a_groups_words_are_its_last_members() {
    // The words the spec records on drop stand on the last member, which typing reaches.
    for wf in all() {
        let Words::Text(words) = wf.look.words else { continue };
        let (b, _) = harness::build(&wf.facts, false);
        let top = ShapeRef::top(Owner::Master(1), 0);
        let shape = b.doc.shape(&top).unwrap();
        let Some(last) = shape.children.iter().next_back() else { continue };
        let text: String = last
            .text
            .iter()
            .flat_map(|t| t.parts.iter())
            .filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(c.to_string()) } else { None })
            .collect();
        assert_eq!(text, words, "{}", wf.facts.id);
    }
}

#[test]
fn every_master_holds_the_locks_its_spec_records() {
    none(every(|wf, b| wf.facts.locks.iter().filter(|lock| b.cell(lock) != Some(1.0)).map(|lock| format!("{lock} is not 1")).collect()));
}

#[test]
fn the_containers_and_lists_say_what_they_are() {
    // And the containers of WC and MC: `User.msvStructureType` is Container or List.
    for wf in all() {
        let Some(kind) = wf.look.structure else { continue };
        let (b, _) = harness::build(&wf.facts, false);
        let top = ShapeRef::top(Owner::Master(1), 0);
        let shape = b.doc.shape(&top).unwrap();
        let cell = shape
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "User")
            .flat_map(|s| s.rows.iter())
            .find(|r| r.name.as_deref() == Some("msvStructureType"))
            .and_then(|r| r.cells.get(&CellName::new("Value")))
            .and_then(|c| c.value.as_ref())
            .map(|v| v.text().to_owned());
        assert_eq!(cell.as_deref(), Some(kind), "{}", wf.facts.id);
    }
}

#[test]
fn every_master_is_registered_with_its_size() {
    for wf in all() {
        let spec = catalogue::current().find_exact(wf.facts.id).unwrap();
        let (w, h) = wf.size();
        assert!((spec.width - w).abs() < 1e-9 && (spec.height - h).abs() < 1e-9, "{}: {} × {}", wf.facts.id, spec.width, spec.height);
    }
}

/// The address of a local cell a menu row declares.
fn local_at(local: Local) -> CellAddr {
    match local {
        Local::User(row) => CellAddr::in_row("User", None, RowKey::name(row), "Value"),
        Local::Prop(row) => CellAddr::in_row("Property", None, RowKey::name(row), "Value"),
    }
}

/// The number a cell of the dropped shape `id` gives, through its master.
fn number_at(s: &Session, page: u32, id: u32, addr: &CellAddr) -> f64 {
    let doc = s.document().unwrap();
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return f64::NAN };
    let sheet = SheetRef::Shape(at);
    let res = diacraft_doc::Resolver::new(doc);
    let Some(found) = res.resolve(&sheet, addr) else { return f64::NAN };
    crate::draw::worked::Worked::new(doc).number_of(&sheet, addr, &found).unwrap_or(f64::NAN)
}

/// The value a cell of the dropped shape `id` holds.
fn value_at(s: &Session, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Value> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id)?;
    let sheet = SheetRef::Shape(at);
    diacraft_doc::Resolver::new(doc).resolve(&sheet, addr)?.value.cell?.value.clone()
}

/// What the row's declared effect leaves in its cell, worked out before the run: the literal it chooses, or a step moved and held or wrapped. `None` for a row that writes nothing.
fn declared_value(s: &Session, page: u32, id: u32, behaviour: Behaviour) -> Option<diacraft_doc::Value> {
    match behaviour {
        Behaviour::Choose { value, .. } => match value {
            Literal::Number(n) => diacraft_doc::Value::from_number(n),
            Literal::Bool(b) => diacraft_doc::Value::from_number(if b { 1.0 } else { 0.0 }),
            Literal::Text(text) => Some(diacraft_doc::Value::from_text(text)),
        },
        Behaviour::Toggle { .. } => None,
        Behaviour::Step { cell, by, low, high, wrap } => {
            let high = match high {
                Bound::Fixed(n) => f64::from(n.min(MAX_STEP)),
                Bound::Cell(other) => number_at(s, page, id, &local_at(other)).floor().min(f64::from(MAX_STEP)),
            };
            let low = f64::from(low.min(MAX_STEP));
            let now = number_at(s, page, id, &local_at(cell)).clamp(low, high).round();
            let moved = now + f64::from(by);
            diacraft_doc::Value::from_number(if wrap { low + (moved - low).rem_euclid(high - low + 1.0) } else { moved.clamp(low, high) })
        }
        _ => None,
    }
}

/// Every row of every master's menu that DiaCraft gives an effect, run on a fresh drop: a change is one undo step, an open names its dialog, a choice already made changes nothing.
#[test]
fn every_declared_menu_row_runs_as_one_undo_step_or_opens_a_dialog() {
    let mut bad = Vec::new();
    for wf in all() {
        let spec = catalogue::current().find_exact(wf.facts.id).unwrap();
        let Some(catalog) = spec.catalog() else { continue };
        for row in catalog.actions.iter().filter(|r| r.does.is_some()) {
            let mut s = Session::new();
            s.execute("file.new", &json!({"units": "metric"})).unwrap();
            let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
            let id = u32::try_from(
                s.execute("shape.drop", &json!({"master": wf.facts.id, "page": page, "x": 4.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap(),
            )
            .unwrap();
            let declared = row.does.unwrap();
            let before = match declared {
                Behaviour::Choose { cell, .. } | Behaviour::Step { cell, .. } => number_at(&s, page, id, &local_at(cell)),
                Behaviour::Toggle { cell } => number_at(&s, page, id, &local_at(cell)),
                _ => f64::NAN,
            };
            let expected = match declared {
                Behaviour::Toggle { .. } => diacraft_doc::Value::from_number(if before == 0.0 { 1.0 } else { 0.0 }),
                other => declared_value(&s, page, id, other),
            };
            let steps = s.history().map_or(0, |h| h.undo_len());
            match s.execute("shape.run_action", &json!({"id": id, "page": page, "row": row.row})) {
                Ok(answer) => {
                    let now = s.history().map_or(0, |h| h.undo_len());
                    let opens = answer.get("opens").is_some();
                    let changed = answer["changed"].as_bool().unwrap_or(false);
                    if answer["effect"] != json!(declared.word()) {
                        bad.push(format!("{} {}: effect {:?}, declared {}", wf.facts.id, row.row, answer["effect"], declared.word()));
                    }
                    if let (Some(want), Behaviour::Choose { cell, .. } | Behaviour::Toggle { cell } | Behaviour::Step { cell, .. }) =
                        (expected, declared)
                    {
                        let got = value_at(&s, page, id, &local_at(cell));
                        if got.as_ref() != Some(&want) {
                            bad.push(format!("{} {}: wrote {got:?} where the row declares {want:?}", wf.facts.id, row.row));
                        }
                    }
                    if opens && now != steps {
                        bad.push(format!("{} {}: a dialog row recorded a step", wf.facts.id, row.row));
                    }
                    if !opens && changed && now != steps + 1 {
                        bad.push(format!("{} {}: {} steps", wf.facts.id, row.row, now - steps));
                    }
                    if !opens && !changed && now != steps {
                        bad.push(format!("{} {}: no change but a step", wf.facts.id, row.row));
                    }
                }
                // A row greyed on drop (Decrease Indent, Remove Option at their least) is refused and records nothing.
                Err(e) => {
                    if s.history().map_or(0, |h| h.undo_len()) != steps {
                        bad.push(format!("{} {}: refused ({e}) but a step", wf.facts.id, row.row));
                    }
                }
            }
        }
    }
    none(bad);
}

#[test]
fn a_finish_whose_menu_row_a_drawing_deleted_reports_it_instead_of_panicking() {
    let spec = catalogue::current().find_exact("ui-controls.button").unwrap();
    let mut master = crate::stencil::build_master_in(spec, 1, crate::stencil::Units::Metric);
    let shape = std::sync::Arc::make_mut(master.shapes.get_mut(0).unwrap());
    {
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
        let row = std::sync::Arc::make_mut(section).rows.iter_mut().find(|r| r.name.as_deref() == Some("Row_2")).expect("Row_2");
        let row = std::sync::Arc::make_mut(row);
        row.del = true;
        row.cells.clear();
    }
    super::finish(spec, crate::stencil::Units::Metric, shape);
    let sheet = &shape.sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some("Row_2")).expect("Row_2");
    assert!(row.del, "the deleted row is left deleted");
    assert!(!row.cells.contains_key(&CellName::new("FlyoutChild")), "nothing was written into it");
}
