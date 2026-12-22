use super::*;

/// The row a shape named `mxgraph.arrows2.<name>` with the style values `set` is drawn by.
pub(super) fn arrow(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
    let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    choose(&format!("mxgraph.arrows2.{name}"), None, value).map(|row| row.target)
}

/// A block arrow's master is chosen by the values of its style, an absent value being draw.io's own (`notch` 0, `dy` 0.6, `direction` east).
#[test]
fn dlib_r22_a_block_arrow_is_chosen_by_the_values_of_its_style() {
    // The plain arrow, by its direction.
    assert_eq!(arrow("arrow", &[]), Some("arrows.right"));
    assert_eq!(arrow("arrow", &[("direction", "east")]), Some("arrows.right"));
    assert_eq!(arrow("arrow", &[("direction", "west")]), Some("arrows.left"));
    assert_eq!(arrow("arrow", &[("direction", "north")]), Some("arrows.up"));
    assert_eq!(arrow("arrow", &[("direction", "south")]), Some("arrows.down"));
    assert_eq!(arrow("arrow", &[("dy", "0.6"), ("notch", "0"), ("direction", "north")]), Some("arrows.up"));
    assert_eq!(arrow("arrow", &[("dy", "12"), ("notch", "0.0")]), Some("arrows.right"));
    // A notch: the notched arrow, east only.
    assert_eq!(arrow("arrow", &[("notch", "15")]), Some("arrows.notched"));
    assert_eq!(arrow("arrow", &[("notch", "15"), ("direction", "south")]), None, "a notched arrow pointing down has no master");
    // No shaft: the chevron with a notch, and a stand-in (draw.io's Signal-In Arrow) without.
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30")]), Some("chevron"));
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30"), ("direction", "west")]), None);
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "0")]), None);
    assert_eq!(arrow("arrow", &[("dy", "0")]), None);
    // A value that is no number, or below zero, meets no row.
    assert_eq!(arrow("arrow", &[("notch", "deep")]), None);
    assert_eq!(arrow("arrow", &[("dy", "-1")]), None);
    assert_eq!(arrow("arrow", &[("notch", "-5")]), None);
}

#[test]
fn only_a_block_arrows_direction_and_numbers_are_kept_and_written() {
    let style = |key: &str| match key {
        "direction" => Some("south"),
        "dy" => Some("0.6"),
        "notch" => Some("deep"),
        _ => None,
    };
    assert_eq!(arrow_values("mxgraph.arrows2.arrow", style).as_deref(), Some("direction=south;dy=0.6"));
    assert_eq!(arrow_values("mxgraph.basic.rect", style), None, "no block arrow");
    assert_eq!(arrow_values("mxgraph.arrows2.arrow", |_| None), None, "nothing to keep");
    let written = |kept: &'static str| arrow_values_of(kept).collect::<Vec<_>>();
    assert_eq!(written("direction=south;dy=0.6;notch=15"), [("direction", "south"), ("dy", "0.6"), ("notch", "15")]);
    // A text a file made: no other key comes out of it, and no value a style could read as more than one.
    assert_eq!(written("fillColor=red;shape=image;image=a.png;direction=west;html=1"), [("direction", "west")]);
    assert_eq!(written("direction=up;dy=1 ;notch=nan;dyx=3;notch"), []);
    assert_eq!(written(""), []);
}

#[test]
fn a_condition_is_any_or_clauses_and_a_row_with_another_text_is_left_out() {
    assert_eq!(clauses("any"), Some(vec![]));
    assert_eq!(
        clauses("dy>0;notch=0;direction=east|west"),
        Some(vec![("dy", Test::AboveZero), ("notch", Test::Zero), ("direction", Test::OneOf("east|west"))])
    );
    assert_eq!(clauses("symbol=*Gw;bpmnShapeType absent"), Some(vec![("symbol", Test::EndsWith("Gw")), ("bpmnShapeType", Test::Absent)]));
    for bad in [
        "",
        "extra",
        "=1",
        ">0",
        "dy>",
        "dy>1",
        "dy=",
        "any;dy>0",
        "dy>0;",
        "a=b>0",
        "a=*",
        "a=*x|y",
        "a=x*",
        "a=x|*y",
        " absent",
        "a b absent",
        "a=b absent",
        "absent",
    ] {
        assert_eq!(clauses(bad), None, "{bad:?}");
    }
    assert!(Test::EndsWith("Gw").meets("parallelGw") && !Test::EndsWith("Gw").meets("parallel"));
    assert!(Test::Absent.meets("") && !Test::Absent.meets("call"));
    let table = parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tdy>0\nk\ttwo\tmaster\tnonsense\nk\tthree\tmaster\t\nk\tfour\tmaster\tdy=0\n");
    assert_eq!(
        table.rows.iter().map(|r| (r.target, r.when)).collect::<Vec<_>>(),
        [("one", Some("dy>0")), ("three", None)],
        "a bad condition and a row after one with none are left out"
    );
}

/// The row a shape named `mxgraph.<name>` with the style values `set` is drawn by.
pub(super) fn drawn(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
    let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    choose(&format!("mxgraph.{name}"), None, value).map(|row| row.target)
}

/// An event's `outline` chooses its master, under either of its two names.
#[test]
fn dlib_r23_an_events_outline_chooses_its_master() {
    for name in ["bpmn.event", "bpmn.shape"] {
        assert_eq!(drawn(name, &[("outline", "standard")]), Some("bpmn.start-event"), "{name}");
        for outline in ["eventInt", "eventNonint", "catching", "boundInt", "boundNonint", "throwing"] {
            assert_eq!(drawn(name, &[("outline", outline)]), Some("bpmn.intermediate-event"), "{name} {outline}");
        }
        assert_eq!(drawn(name, &[("outline", "end"), ("symbol", "terminate2")]), Some("bpmn.end-event"), "{name}");
        for outline in ["Standard", "catch", "eventInt|catching", "endx", ""] {
            assert_eq!(drawn(name, &[("outline", outline)]), None, "{name} {outline:?}");
        }
        assert_eq!(drawn(name, &[]), None, "{name} with no outline");
        assert_eq!(drawn(name, &[("outline", "end"), ("direction", "south")]), None, "{name} turned");
    }
}

/// A gateway is `gateway2` with any values, or the older `shape` with `outline=none` and a `symbol` ending in `Gw`.
#[test]
fn dlib_r23_a_gateway_is_gateway2_or_the_older_form_whose_symbol_ends_in_gw() {
    for values in [&[][..], &[("outline", "none"), ("symbol", "none"), ("gwType", "exclusive")], &[("outline", "end"), ("gwType", "parallel")]] {
        assert_eq!(drawn("bpmn.gateway2", values), Some("bpmn.gateway"), "{values:?}");
    }
    for symbol in ["parallelGw", "exclusiveGw", "complexGw", "Gw"] {
        assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), Some("bpmn.gateway"), "{symbol}");
    }
    for symbol in ["message", "gw", "Gwx", "parallelGw2"] {
        assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), None, "{symbol}");
    }
    assert_eq!(drawn("bpmn.shape", &[("outline", "none")]), None, "no symbol");
    assert_eq!(drawn("bpmn.shape", &[("symbol", "parallelGw")]), None, "no outline");
    assert_eq!(drawn("bpmn.gateway2", &[("direction", "north")]), None, "turned");
}

/// A task is a Task with no `bpmnShapeType`, a Sub-Process with `subprocess`, and nothing else with another; the data objects; the names with no row.
#[test]
fn dlib_r23_a_tasks_shape_type_chooses_its_master_and_the_data_objects_have_rows() {
    for name in ["bpmn.task", "bpmn.task2"] {
        assert_eq!(drawn(name, &[]), Some("bpmn.task"), "{name}");
        assert_eq!(drawn(name, &[("taskMarker", "user"), ("outline", "end")]), Some("bpmn.task"), "{name}");
        assert_eq!(drawn(name, &[("bpmnShapeType", "subprocess")]), Some("bpmn.sub-process"), "{name}");
        for other in ["transaction", "Subprocess", "sub"] {
            assert_eq!(drawn(name, &[("bpmnShapeType", other)]), None, "{name} {other}");
        }
        assert_eq!(drawn(name, &[("direction", "west")]), None, "{name} turned");
    }
    for name in ["bpmn.data", "bpmn.data2"] {
        assert_eq!(drawn(name, &[]), Some("bpmn.data-object"), "{name}");
        assert_eq!(drawn(name, &[("direction", "south")]), None, "{name} turned");
    }
    for none in ["bpmn.conversation2", "bpmn.swimlane", "bpmn.timer_start", "bpmn.gateway", "bpmn.Event"] {
        assert_eq!(find(&format!("mxgraph.{none}"), None), None, "{none} is a stand-in");
    }
}

/// The rows of the key `mxgraph.<name>` for the master `target`.
pub(super) fn row(name: &str, target: &str) -> &'static Row {
    rows_of(&format!("mxgraph.{name}"), None).find(|r| r.target == target).unwrap_or_else(|| panic!("no row of {name} for {target}"))
}

#[test]
fn the_library_of_a_name_is_its_second_part() {
    assert_eq!(library_of("mxgraph.cisco19.router"), Some("mxgraph.cisco19"));
    assert_eq!(library_of("mxgraph.aws4.resourceIcon"), Some("mxgraph.aws4"));
    assert_eq!(library_of("mxgraph.flowchart.on-page_reference"), Some("mxgraph.flowchart"));
    for none in ["mxgraph.aws4", "mxgraph.", "mxgraph..x", "mxgraph.a.", "ellipse", "", "Mxgraph.a.b", "stencil(abc)"] {
        assert_eq!(library_of(none), None, "{none:?}");
    }
}
