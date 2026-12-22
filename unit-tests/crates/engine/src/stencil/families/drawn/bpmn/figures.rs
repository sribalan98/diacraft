//! An event, a flow and a message look like the kind they are set to, whatever master they were dropped from (each menu item writes its row, and the figure
//! follows the row; M18).

use super::activity::choose;
use super::menus::menu;
use super::*;
use crate::stencil::flowchart_tests::Dir;

// ---- the event kinds ------------------------------------------------------------------------------------------------------------------

const EVENT_MASTERS: [&str; 3] = ["bpmn.start-event", "bpmn.intermediate-event", "bpmn.end-event"];

const NONE: (&str, &str) = ("NoTriggerResult", "None");
const MESSAGE: (&str, &str) = ("Message", "Message");
const TIMER: (&str, &str) = ("Timer", "Timer");
const ERROR: (&str, &str) = ("Error", "Error");
const CANCEL: (&str, &str) = ("Cancel", "Cancel");
const COMPENSATION: (&str, &str) = ("Compensation", "Compensation");
const CONDITIONAL: (&str, &str) = ("Conditional", "Conditional");
const LINK: (&str, &str) = ("Link", "Link");
const SIGNAL: (&str, &str) = ("Signal", "Signal");
const TERMINATE: (&str, &str) = ("Terminate", "Terminate");
const MULTIPLE: (&str, &str) = ("Multiple", "Multiple");
const ESCALATION: (&str, &str) = ("Escalation", "Escalation");
const PARALLEL_MULTIPLE: (&str, &str) = ("ParallelMultiple", "Parallel Multiple");

const START_ITEMS: &[(&str, &str)] = &[NONE, MESSAGE, TIMER, ERROR, COMPENSATION, CONDITIONAL, SIGNAL, MULTIPLE, ESCALATION, PARALLEL_MULTIPLE];
const NON_INTERRUPTING_ITEMS: &[(&str, &str)] = &[NONE, MESSAGE, TIMER, CONDITIONAL, SIGNAL, MULTIPLE, ESCALATION, PARALLEL_MULTIPLE];

const INTERMEDIATE_ITEMS: &[(&str, &str)] =
    &[NONE, MESSAGE, TIMER, ERROR, CANCEL, COMPENSATION, CONDITIONAL, LINK, SIGNAL, MULTIPLE, ESCALATION, PARALLEL_MULTIPLE];

const THROWING_ITEMS: &[(&str, &str)] = &[NONE, MESSAGE, COMPENSATION, LINK, SIGNAL, MULTIPLE, ESCALATION];
const END_ITEMS: &[(&str, &str)] = &[NONE, MESSAGE, ERROR, CANCEL, COMPENSATION, SIGNAL, TERMINATE, MULTIPLE, ESCALATION];

const KINDS: [Kind; 6] = [
    Kind {
        row: "Start",
        word: "Start",
        native: "bpmn.start-event",
        look: (false, false, false),
        triggers: START_ITEMS,
        data_row: "BpmnTriggerOrResult_Start",
    },
    Kind {
        row: "StartNonInterrupting",
        word: "Start (Non-Interrupting)",
        native: "bpmn.start-event",
        look: (false, true, false),
        triggers: NON_INTERRUPTING_ITEMS,
        data_row: "BpmnTriggerOrResult_Start",
    },
    Kind {
        row: "Intermediate",
        word: "Intermediate",
        native: "bpmn.intermediate-event",
        look: (false, false, true),
        triggers: INTERMEDIATE_ITEMS,
        data_row: "BpmnTriggerOrResult_Intermediate",
    },
    Kind {
        row: "IntermediateNonInterrupting",
        word: "Intermediate (Non-Interrupting)",
        native: "bpmn.intermediate-event",
        look: (false, true, true),
        triggers: NON_INTERRUPTING_ITEMS,
        data_row: "BpmnTriggerOrResult_Intermediate",
    },
    Kind {
        row: "IntermediateThrowing",
        word: "Intermediate (Throwing)",
        native: "bpmn.intermediate-event",
        look: (false, false, true),
        triggers: THROWING_ITEMS,
        data_row: "BpmnTriggerOrResult_End_Throwing",
    },
    Kind { row: "End", word: "End", native: "bpmn.end-event", look: (true, false, false), triggers: END_ITEMS, data_row: "BpmnTriggerOrResult_End" },
];

const FILES: [&str; 3] = ["kind.vsdx", "kind.diacraft", "kind.odg"];

// ---- the flows -------------------------------------------------------------------------------------------------------------------------

const FLOW_MASTERS: [&str; 4] = ["bpmn.sequence-flow", "bpmn.message-flow", "bpmn.association", "bpmn.data-association"];

/// The menu row that sets each kind of flow, the word it writes and the master whose drop is of that kind.
const FLOW_KINDS: [(&str, &str, &str); 3] = [
    ("SequenceFlow", "Sequence Flow", "bpmn.sequence-flow"),
    ("MessageFlow", "Message Flow", "bpmn.message-flow"),
    ("Association", "Association", "bpmn.association"),
];

const CONDITIONS: [(&str, &str); 3] = [("ConditionNone", "None"), ("ConditionExpression", "Expression"), ("ConditionDefault", "Default")];
const DIRECTIONS: [(&str, &str); 3] = [("DirectionNone", "None"), ("DirectionOne", "One"), ("DirectionBoth", "Both")];

// ---- the message -----------------------------------------------------------------------------------------------------------------------

/// The message's box is 0.75 by 0.5 inch: a point of the lower half, one on the flap's line and one of the upper part.
const LOWER: (f64, f64) = (0.0, -0.15);
const BETWEEN: (f64, f64) = (0.0, -0.025);
const UPPER: (f64, f64) = (0.0, 0.17);

// ---- the Expanded Sub-Process centres the markers it shows -------------------------------------------------------------------------------

/// The markers along its bottom in their order, each with the row that shows it and the value that row takes.
const MARKERS: [(&str, &str); 3] = [("BpmnLoopType", "Standard"), ("BpmnIsForCompensation", "true"), ("BpmnAdHoc", "true")];

/// What an event of one kind looks like, offers and lists.
struct Kind {
    /// The menu row that sets the kind.
    row: &'static str,
    /// The word the row writes in `BpmnEventType`.
    word: &'static str,
    /// The master whose drop is of this kind.
    native: &'static str,
    /// The ring is thick, dashed, and there is a second ring inside it.
    look: (bool, bool, bool),
    /// The trigger items the Trigger/Result menu holds, each with its row, in the menu's order.
    triggers: &'static [(&'static str, &'static str)],
    /// The Shape Data row that holds the trigger the window shows.
    data_row: &'static str,
}

/// What the ring of a picture of an event with no trigger looks like: (thick, dashed, double). A thin ring is 0.72 point wide and a thick one 3 points, so that only the thick one has ink
/// 0.018 inch out from the ring's radius. A second ring stands 0.04 inch inside.
fn ring_look(r: &Rendered) -> (bool, bool, bool) {
    (ink_round(r, RADIUS + 0.018) >= 60, ink_round(r, RADIUS) <= 100, ink_round(r, RADIUS - 0.04) >= 30)
}

/// A new drawing with `master` set to `kind` by its menu item.
fn event_of(master: &str, kind: &Kind) -> (Session, u32) {
    let (mut s, shape) = one(master);
    choose(&mut s, shape, kind.row);
    (s, shape)
}

fn event_menu(kind: &Kind) -> Vec<(String, Vec<String>)> {
    let triggers: Vec<String> = kind.triggers.iter().map(|(_, label)| (*label).to_owned()).collect();
    let types = ["Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)", "Intermediate (Throwing)", "End"];
    vec![("Event Type".to_owned(), types.map(str::to_owned).to_vec()), ("Trigger/Result".to_owned(), triggers)]
}

/// The `row` of each field the Shape Data window lists with the label `TriggerOrResult`.
fn trigger_rows(s: &mut Session, id: u32) -> Vec<String> {
    let listed = run(s, "shapedata.list", json!({ "id": id }));
    let fields = listed["fields"].as_array().expect("fields");
    fields.iter().filter(|f| f["label"] == "TriggerOrResult").map(|f| f["row"].as_str().unwrap_or_default().to_owned()).collect()
}

#[test]
fn every_event_type_on_every_event_master_has_its_own_ring() {
    for master in EVENT_MASTERS {
        for kind in &KINDS {
            let (s, _) = event_of(master, kind);
            assert_eq!(ring_look(&picture(&s)), kind.look, "{master} set to {} (thick, dashed, double)", kind.word);
        }
    }
}

/// Each trigger the menu offers for a kind draws what a drop of that kind draws with it, on all three masters.
#[test]
fn a_converted_event_draws_the_marker_of_its_kind_as_a_dropped_one_does() {
    for kind in &KINDS {
        for (row, label) in kind.triggers {
            let (mut native, shape) = event_of(kind.native, kind);
            choose(&mut native, shape, row);
            let want = picture(&native);
            if *label != "None" {
                let (mut bare, shape) = event_of(kind.native, kind);
                choose(&mut bare, shape, "NoTriggerResult");
                assert!(difference(&picture(&bare), &want).is_some(), "{} {label}: a marker is drawn", kind.word);
            }
            for master in EVENT_MASTERS {
                let (mut s, shape) = event_of(master, kind);
                choose(&mut s, shape, row);
                assert_eq!(difference(&want, &picture(&s)), None, "{master} set to {} with {label}", kind.word);
            }
        }
    }
}

#[test]
fn the_menu_and_the_trigger_row_of_an_event_follow_its_type() {
    for master in EVENT_MASTERS {
        for kind in &KINDS {
            let (mut s, shape) = event_of(master, kind);
            assert_eq!(menu(&s, shape), event_menu(kind), "{master} set to {}: the menu", kind.word);
            assert_eq!(trigger_rows(&mut s, shape), [kind.data_row], "{master} set to {}: the Shape Data row", kind.word);
        }
    }
}

/// Save `s` under `name` in `dir` and open it again → the opened session and its one shape.
fn reopened(s: &mut Session, dir: &Dir, name: &str) -> (Session, u32) {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({ "path": path }));
    let shape = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    (again, shape)
}

#[test]
fn a_converted_event_keeps_its_figure_through_a_save_and_can_be_converted_again() {
    let dir = Dir::new();
    let start = &KINDS[0];
    let end = &KINDS[5];
    let throwing = &KINDS[4];
    for name in FILES {
        let (mut s, shape) = event_of(start.native, end);
        choose(&mut s, shape, "Message");
        let want = {
            let (mut native, shape) = event_of(end.native, end);
            choose(&mut native, shape, "Message");
            picture(&native)
        };
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(difference(&want, &picture(&again)), None, "{name}: the end event");
        assert_eq!(menu(&again, shape), event_menu(end), "{name}: its menu");
        choose(&mut again, shape, throwing.row);
        let (mut native, other) = event_of(throwing.native, throwing);
        choose(&mut native, other, "Message");
        assert_eq!(difference(&picture(&native), &picture(&again)), None, "{name}: converted again after the reopen");
        assert_eq!(menu(&again, shape), event_menu(throwing), "{name}: its menu after the conversion");
    }
}

/// A line pattern a person puts on an event by hand wins over the ring of its kind, as on a gateway or an activity's border.
#[test]
fn a_line_pattern_put_on_an_event_by_hand_stays_through_a_change_of_kind() {
    let (mut s, shape) = one("bpmn.start-event");
    let page = first_page(&s);
    run(&mut s, "shape.format", json!({ "ids": [shape], "page": page, "pattern": 3 }));
    let ring = member_index("bpmn.start-event", "Ring");
    choose(&mut s, shape, "StartNonInterrupting");
    assert_eq!(member_number(s.document().unwrap(), page, shape, ring, "LinePattern"), Some(3.0), "the hand's dots, not the kind's dashes");
    choose(&mut s, shape, "End");
    let thick = member_index("bpmn.start-event", "Ring (thick)");
    assert_eq!(member_number(s.document().unwrap(), page, shape, thick, "LinePattern"), Some(3.0));
}

/// What `BeginArrow`, `EndArrow` and `LinePattern` hold for a flow of `kind` with `condition` and `direction` (M13 and M18).
fn flow_cells(kind: &str, condition: &str, direction: &str) -> (Option<f64>, Option<f64>, Option<f64>) {
    let (begin, end, pattern) = match kind {
        "Message Flow" => (20.0, 16.0, 2.0),
        "Association" => (if direction == "Both" { 3.0 } else { 0.0 }, if direction == "None" { 0.0 } else { 3.0 }, 3.0),
        _ => (
            match condition {
                "Expression" => 22.0,
                "Default" => 23.0,
                _ => 0.0,
            },
            4.0,
            1.0,
        ),
    };
    (Some(begin), Some(end), Some(pattern))
}

/// The choices a flow of `kind` offers besides its kind: the condition of a sequence flow, the direction of an association, nothing for a message flow. Each with the condition and the
/// direction it leaves set (`condition`, `direction`: what the flow holds before).
fn flow_choices(kind: &str, condition: &str, direction: &str) -> Vec<(Option<&'static str>, String, String)> {
    match kind {
        "Sequence Flow" => CONDITIONS.iter().map(|(row, word)| (Some(*row), (*word).to_owned(), direction.to_owned())).collect(),
        "Association" => DIRECTIONS.iter().map(|(row, word)| (Some(*row), condition.to_owned(), (*word).to_owned())).collect(),
        _ => vec![(None, condition.to_owned(), direction.to_owned())],
    }
}

/// The `Value` of the `Property` row `row` of the first shape.
fn prop(s: &mut Session, id: u32, row: &str) -> String {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": format!("Prop.{row}") }))["value"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn every_kind_of_flow_on_every_flow_master_has_its_line_and_its_ends() {
    for master in FLOW_MASTERS {
        for (row, word, native) in FLOW_KINDS {
            let (mut s, shape) = one(master);
            choose(&mut s, shape, row);
            let (condition, direction) = (prop(&mut s, shape, "BpmnConditionType"), prop(&mut s, shape, "BpmnDirection"));
            assert_eq!(ends(&s, shape), flow_cells(word, &condition, &direction), "{master} set to {word}");
            for (choice, condition, direction) in flow_choices(word, &condition, &direction) {
                if let Some(choice) = choice {
                    choose(&mut s, shape, choice);
                }
                let what = format!("{master} set to {word}, condition {condition}, direction {direction}");
                assert_eq!(ends(&s, shape), flow_cells(word, &condition, &direction), "{what}");
                // It draws what a flow dropped from the master of its kind draws with the same settings.
                let (mut drop, other) = one(native);
                if let Some(choice) = choice {
                    choose(&mut drop, other, choice);
                }
                assert_eq!(difference(&picture(&drop), &picture(&s)), None, "{what}: the picture");
            }
        }
    }
}

/// A solid line is one run of ink, a dashed or a dotted one many.
#[test]
fn a_message_flow_is_dashed_and_an_association_dotted_on_the_page() {
    let (mut s, shape) = one("bpmn.sequence-flow");
    let along = |s: &Session| runs_along(&picture(s), 0.0, (-0.3, 0.3));
    assert_eq!(along(&s), 1, "solid");
    choose(&mut s, shape, "MessageFlow");
    let dashed = along(&s);
    assert!(dashed >= 3, "dashed: {dashed} runs");
    choose(&mut s, shape, "Association");
    let dotted = along(&s);
    assert!(dotted > dashed, "dotted has more and shorter runs than dashed: {dotted} against {dashed}");
}

fn flow_menu(kind: &str) -> Vec<(String, Vec<String>)> {
    let mut items: Vec<(String, Vec<String>)> =
        ["Sequence Flow", "Message Flow", "Association"].iter().map(|label| ((*label).to_owned(), Vec::new())).collect();
    let inside = |labels: [&str; 3]| labels.map(str::to_owned).to_vec();
    match kind {
        "Sequence Flow" => items.push(("Condition Type".to_owned(), inside(["None", "Conditional", "Default"]))),
        "Association" => items.push(("Direction".to_owned(), inside(["None", "One", "Both"]))),
        _ => {}
    }
    items
}

/// The labels the Shape Data window lists for a flow of `kind`.
fn flow_fields(kind: &str) -> Vec<String> {
    let mut labels = vec!["Categories", "Documentation", "ConnectingObjectType"];
    match kind {
        "Sequence Flow" => labels.push("ConditionType"),
        "Association" => labels.push("Direction"),
        _ => {}
    }
    labels.into_iter().map(str::to_owned).collect()
}

fn field_labels(s: &mut Session, id: u32) -> Vec<String> {
    let listed = run(s, "shapedata.list", json!({ "id": id }));
    listed["fields"].as_array().expect("fields").iter().map(|f| f["label"].as_str().unwrap_or_default().to_owned()).collect()
}

#[test]
fn the_menu_and_the_shape_data_of_a_flow_follow_its_kind() {
    for master in FLOW_MASTERS {
        for (row, word, _) in FLOW_KINDS {
            let (mut s, shape) = one(master);
            choose(&mut s, shape, row);
            assert_eq!(menu(&s, shape), flow_menu(word), "{master} set to {word}: the menu");
            assert_eq!(field_labels(&mut s, shape), flow_fields(word), "{master} set to {word}: the Shape Data rows");
        }
    }
}

#[test]
fn a_converted_flow_keeps_its_look_through_a_save_and_can_be_converted_again() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, shape) = one("bpmn.sequence-flow");
        choose(&mut s, shape, "Association");
        choose(&mut s, shape, "DirectionBoth");
        let want = picture(&s);
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(ends(&again, shape), flow_cells("Association", "None", "Both"), "{name}");
        assert_eq!(difference(&want, &picture(&again)), None, "{name}: the picture");
        assert_eq!(menu(&again, shape), flow_menu("Association"), "{name}: the menu");
        choose(&mut again, shape, "MessageFlow");
        assert_eq!(ends(&again, shape), flow_cells("Message Flow", "None", "Both"), "{name}: after another kind");
        assert_eq!(menu(&again, shape), flow_menu("Message Flow"), "{name}: its menu");
        choose(&mut again, shape, "SequenceFlow");
        choose(&mut again, shape, "ConditionDefault");
        assert_eq!(ends(&again, shape), flow_cells("Sequence Flow", "Default", "Both"), "{name}: and back");
    }
}

/// A line end or a line pattern a person set by hand wins over the kind's own.
#[test]
fn a_line_end_or_a_pattern_set_by_hand_stays_through_a_change_of_kind() {
    let (mut s, shape) = one("bpmn.sequence-flow");
    let page = first_page(&s);
    run(&mut s, "shape.format", json!({ "ids": [shape], "page": page, "begin_arrow": 13, "end_arrow": 5 }));
    choose(&mut s, shape, "MessageFlow");
    assert_eq!(ends(&s, shape), (Some(13.0), Some(5.0), Some(2.0)), "the hand's ends, the kind's pattern");
    // The master guards the pattern, so the ShapeSheet replaces it only when told to.
    run(&mut s, "sheet.set_cell", json!({ "id": shape, "cell": "LinePattern", "formula": "4", "force": true }));
    choose(&mut s, shape, "Association");
    assert_eq!(ends(&s, shape), (Some(13.0), Some(5.0), Some(4.0)), "the hand's pattern too");
}

/// The points of the light envelope are paper; the dark one is ink below and above its flap and paper along it.
fn assert_envelope(r: &Rendered, dark: bool, what: &str) {
    assert_eq!(is_dark(pixel(r, LOWER)), dark, "{what}: the lower part");
    assert_eq!(is_dark(pixel(r, UPPER)), dark, "{what}: the upper part");
    if dark {
        assert!(is_light(pixel(r, BETWEEN)), "{what}: paper along the flap");
    } else {
        let flap = (-2..=2).any(|k| is_dark(pixel(r, (-0.1875 + f64::from(k) / PPI, 0.125))));
        assert!(flap, "{what}: the flap's line");
    }
}

#[test]
fn a_message_is_light_while_initiating_is_ticked_and_dark_while_it_is_not() {
    let (mut s, shape) = one("bpmn.message");
    let ticked = picture(&s);
    assert_envelope(&ticked, false, "as dropped");
    choose(&mut s, shape, "Initiating");
    assert_envelope(&picture(&s), true, "not initiating");
    choose(&mut s, shape, "Initiating");
    assert_eq!(difference(&ticked, &picture(&s)), None, "ticked again it is as it was");
    set_data(&mut s, shape, "BpmnInitiating", json!(false));
    assert_envelope(&picture(&s), true, "the Shape Data row decides too");
}

#[test]
fn a_message_keeps_its_fill_and_its_menu_through_a_save() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, shape) = one("bpmn.message");
        choose(&mut s, shape, "Initiating");
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_envelope(&picture(&again), true, name);
        choose(&mut again, shape, "Initiating");
        assert_envelope(&picture(&again), false, name);
    }
}

#[test]
fn a_fill_set_by_hand_on_a_message_stays_through_initiating() {
    let (mut s, shape) = one("bpmn.message");
    let page = first_page(&s);
    run(&mut s, "shape.format", json!({ "ids": [shape], "page": page, "fill": "#ff0000" }));
    choose(&mut s, shape, "Initiating");
    let red = pixel(&picture(&s), LOWER);
    assert!(red[0] > 200 && red[1] < 60 && red[2] < 60, "the hand's red, not the kind's dark: {red:?}");
}

/// The expanded sub-process with these of [`MARKERS`] on.
fn expanded(on: &[usize]) -> (Session, u32) {
    let (mut s, shape) = one("bpmn.expanded-sub-process");
    for &at in on {
        let (row, value) = MARKERS[at];
        let value = if value == "true" { json!(true) } else { json!(value) };
        set_data(&mut s, shape, row, value);
    }
    (s, shape)
}

/// How many pixels of the marker's square, `dx` inches right of the middle of the box, differ between `r` and the marker's square at the middle of `alone`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the marker is rounded inside the frame, within usize")]
fn unlike_at(r: &Rendered, alone: &Rendered, dx: f64) -> usize {
    let col = |x: f64| ((HALF + x) * PPI).round() as usize;
    let row = |y: f64| ((HALF - y) * PPI).round() as usize;
    let (first, middle) = (col(dx), col(0.0));
    let mut count = 0;
    // The band of the markers: 0.06 to 0.22 inch above the bottom of the 4 inch tall box.
    for y in row(-1.77)..=row(-1.95) {
        for k in 0..=34 {
            let at = |r: &Rendered, x: usize| r.rgba_premul[(y * r.width as usize + x - 17 + k) * 4..][..4].to_vec();
            count += usize::from(at(r, first).iter().zip(at(alone, middle)).any(|(a, b)| (i32::from(*a) - i32::from(b)).abs() > 24));
        }
    }
    count
}

/// Each marker stands in its slot, the row as wide as the markers shown and centred.
#[expect(clippy::cast_precision_loss, reason = "the test's marker index and count are small counts, exact in f64")]
fn assert_row(r: &Rendered, on: &[usize], what: &str) {
    for (at, &marker) in on.iter().enumerate() {
        let (alone, _) = expanded(&[marker]);
        let alone = picture(&alone);
        let dx = (at as f64 - (on.len() as f64 - 1.0) / 2.0) * 0.2;
        assert_eq!(unlike_at(r, &alone, dx), 0, "{what}: marker {marker} stands {dx} inch from the middle");
    }
}

#[test]
fn the_expanded_sub_process_centres_the_markers_it_shows() {
    // One marker alone is at the middle of the box.
    for marker in 0..MARKERS.len() {
        let (bare, _) = expanded(&[]);
        let (s, _) = expanded(&[marker]);
        let shown = difference(&picture(&bare), &picture(&s)).expect("the marker shows");
        assert!(((shown.0 + shown.2) / 2.0).abs() < 0.015, "marker {marker} is at the middle: {shown:?}");
    }
    for on in [vec![0, 1], vec![0, 2], vec![1, 2], vec![0, 1, 2]] {
        let (s, _) = expanded(&on);
        assert_row(&picture(&s), &on, &format!("{on:?}"));
    }
}

#[test]
fn the_markers_of_an_expanded_sub_process_stay_centred_through_a_save() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, _) = expanded(&[0, 1]);
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_row(&picture(&again), &[0, 1], name);
        set_data(&mut again, shape, "BpmnAdHoc", json!(true));
        assert_row(&picture(&again), &[0, 1, 2], name);
        set_data(&mut again, shape, "BpmnLoopType", json!("None"));
        assert_row(&picture(&again), &[1, 2], name);
    }
}

// ---- every choice of every menu --------------------------------------------------------------------------------------------------------

/// The leaf items of `items` that can be chosen and are not the one already ticked.
fn choices(items: &[draw::actions::Item], into: &mut Vec<String>) {
    for item in items {
        if !item.submenu.is_empty() {
            choices(&item.submenu, into);
        } else if item.why.is_none() && !item.checked {
            into.push(item.row.clone());
        }
    }
}

/// Every item a freshly dropped master offers and can run changes what it draws. The exceptions are named: with no trigger an intermediate event that throws looks like one that catches (its
/// marker is what is filled), and a lane's Multi-Instance has no marker in the lane's look (M18).
#[test]
fn every_choice_of_every_menu_changes_the_picture() {
    let mut unchanged = Vec::new();
    let mut tried = 0;
    for (id, ..) in BPMN {
        if master(id).makes_structure() {
            continue;
        }
        let (s, shape) = one(id);
        let items = draw::actions::menu(s.document().unwrap(), first_page(&s), shape).unwrap();
        let bare = picture(&s);
        let mut rows = Vec::new();
        choices(&items, &mut rows);
        for row in rows {
            let (mut s, shape) = one(id);
            choose(&mut s, shape, &row);
            tried += 1;
            if difference(&bare, &picture(&s)).is_none() {
                unchanged.push(format!("{id} {row}"));
            }
        }
    }
    assert!(tried >= 100, "the menus were walked: {tried} choices");
    assert_eq!(unchanged, ["bpmn.intermediate-event IntermediateThrowing", "bpmn.lane Row_1"]);
}
