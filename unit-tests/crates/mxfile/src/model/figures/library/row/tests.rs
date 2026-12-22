use super::super::tests::{arrow, drawn, row};
use super::super::{TABLE, box_values, choose, clauses, find, rows_of};
use super::*;

const VECTORS: &str = include_str!("tests.tsv");

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn pairs(case: &str) -> Vec<(&'static str, &'static str)> {
    diacraft_testkit_base::tsv::rows(VECTORS)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| (leak(r.get("name")), leak(r.get("value"))))
        .collect()
}

#[test]
fn every_row_of_the_table_is_read_and_a_key_is_found_exactly() {
    let keys: Vec<&str> = rows().iter().map(|r| r.key).collect();
    assert!(keys.contains(&"mxgraph.flowchart.annotation_1") && keys.contains(&"mxgraph.flowchart.annotation_2"), "{keys:?}");
    assert_eq!(TABLE.lines().skip(1).filter(|l| !l.trim().is_empty()).count(), rows().len(), "every line of the file is a row");
    for row in rows() {
        assert!(rows_of(row.key, None).any(|found| found == row), "{}", row.key);
    }
    assert_eq!(find("mxgraph.Flowchart.annotation_1", None), None, "case as written");
    assert_eq!(find("mxgraph.flowchart.annotation_1 ", None), None);
    assert_eq!(find("mxgraph.flowchart.loop_limit", None), None);
    assert_eq!(find("", None), None);
}

/// The flowchart library's rows, by name, with their targets; `start_1` and `start_2` are the figure `ellipse`, and the six names DiaCraft has no symbol of have no row.
#[test]
fn the_flowchart_librarys_rows_are_the_specs() {
    let masters = pairs("the_flowchart_librarys_rows_are_the_specs");
    let mut want: Vec<(String, &str, Kind)> = masters.iter().map(|(n, m)| (format!("mxgraph.flowchart.{n}"), *m, Kind::Master)).collect();
    want.extend(["start_1", "start_2"].map(|n| (format!("mxgraph.flowchart.{n}"), "ellipse", Kind::Figure)));
    for (key, target, kind) in &want {
        let row = find(key, None).unwrap_or_else(|| panic!("no row {key}"));
        assert_eq!((row.target, row.kind), (*target, *kind), "{key}");
    }
    assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.flowchart.")).count(), want.len(), "no row but these");
    for none in ["loop_limit", "sequential_data", "paper_tape", "parallel_mode", "card", "transfer"] {
        assert_eq!(find(&format!("mxgraph.flowchart.{none}"), None), None, "{none} is a stand-in");
    }
}

/// The basic library's rows, by name, with their targets; the names DiaCraft draws no figure of have no row, and a row has no condition.
#[test]
fn dlib_r21_the_basic_librarys_rows_are_the_specs() {
    let masters = pairs("dlib_r21_the_basic_librarys_rows_are_the_specs");
    for &(name, master) in &masters {
        let row = find(&format!("mxgraph.basic.{name}"), None).unwrap_or_else(|| panic!("no row {name}"));
        assert_eq!((row.target, row.kind, row.when), (master, Kind::Master, None), "{name}");
    }
    assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.basic.")).count(), masters.len(), "no row but these");
    for none in [
        "document",
        "layered_rect",
        "x",
        "tick",
        "polygon",
        "pie",
        "arc",
        "partConcEllipse",
        "cloud_rect",
        "banner",
        "obtuse_triangle",
        "three_corner_round_rect",
        "rounded_frame",
        "plaque_frame",
        "patternFillRect",
        "rectCallout",
        "roundRectCallout",
        "oval_callout",
        "cloud_callout",
        "loud_callout",
    ] {
        assert_eq!(find(&format!("mxgraph.basic.{none}"), None), None, "{none} is a stand-in");
    }
}

/// The condition `turns` stands alone, is met in every `direction`, writes no key, and ends the rows of its name like a row with no condition.
#[test]
fn dlib_r7_the_condition_turns_is_met_in_every_direction_and_ends_the_rows_of_its_name() {
    assert_eq!(clauses("turns"), Some(vec![]));
    for bad in ["turns;dy>0", "dy>0;turns", "any;turns", "turns;"] {
        assert_eq!(clauses(bad), None, "{bad:?}");
    }
    let table = parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tturns\nk\ttwo\tmaster\tdy>0\nj\tthree\tmaster\tdy>0\nj\tfour\tmaster\tturns\n");
    assert_eq!(table.rows.iter().map(|r| r.target).collect::<Vec<_>>(), ["one", "three", "four"], "a row after one that turns is left out");
    assert!(table.rows.iter().filter(|r| r.target == "one" || r.target == "four").all(Row::turns));
    let turning: Vec<&str> = rows().iter().filter(|r| r.turns()).map(|r| r.key).collect();
    assert_eq!(turning, ["mxgraph.flowchart.annotation_1", "mxgraph.flowchart.annotation_2"], "the two annotations, and no other row");
    for way in [None, Some("east"), Some("south"), Some("west"), Some("north"), Some("up")] {
        let found = choose("mxgraph.flowchart.annotation_2", None, |name| way.filter(|_| name == "direction"));
        assert_eq!(found.map(|r| r.target), Some("bpmn.text-annotation"), "{way:?}");
        assert_eq!(found.map(Row::written), Some(vec![]), "{way:?}: `direction` comes from the kept row, not from the condition");
    }
}

/// And M-KEEP: an annotation that stays a box keeps its `direction` when it is one of the three that turn, and `east` is nothing to keep.
#[test]
fn an_annotation_that_stays_a_box_keeps_a_direction_that_turns() {
    let style = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
    let kept = |way: &'static str| box_values("mxgraph.flowchart.annotation_1", style(way));
    assert_eq!(kept("west").as_deref(), Some("direction=west"));
    assert_eq!(kept("south").as_deref(), Some("direction=south"));
    assert_eq!(kept("north").as_deref(), Some("direction=north"));
    assert_eq!(kept("east"), None);
    assert_eq!(kept("up"), None);
    assert_eq!(values_of("mxgraph.flowchart.annotation_2", "direction=west").collect::<Vec<_>>(), [("direction", "west")]);
    assert_eq!(box_values("mxgraph.bpmn.task", style("east")).as_deref(), Some("direction=east"), "the other libraries keep it as they did");
}

/// The other block arrows are chosen by their name and, but for the four-way arrow, their `direction`; the names with no row are stand-ins.
#[test]
fn dlib_r22_the_other_block_arrows_are_chosen_by_their_name_and_direction() {
    for way in [&[][..], &[("direction", "west")]] {
        assert_eq!(arrow("twoWayArrow", way), Some("arrows.left-right"));
    }
    for way in ["north", "south"] {
        assert_eq!(arrow("twoWayArrow", &[("direction", way)]), Some("arrows.up-down"));
    }
    for (name, master) in
        [("stripedArrow", "arrows.striped"), ("bendArrow", "arrows.bent"), ("uTurnArrow", "arrows.u-turn"), ("triadArrow", "arrows.left-right-up")]
    {
        assert_eq!(arrow(name, &[]), Some(master));
        assert_eq!(arrow(name, &[("direction", "north")]), None, "{name} pointing up has no master");
    }
    for way in ["east", "north", "west", "south"] {
        assert_eq!(arrow("quadArrow", &[("direction", way)]), Some("arrows.four-way"), "{way}");
    }
    for none in [
        "stylisedArrow",
        "sharpArrow",
        "sharpArrow2",
        "calloutArrow",
        "calloutDoubleArrow",
        "calloutQuadArrow",
        "calloutDouble90Arrow",
        "bendDoubleArrow",
        "tailedArrow",
        "tailedNotchedArrow",
        "jumpInArrow",
        "wedgeArrow",
        "wedgeArrowDashed2",
    ] {
        assert_eq!(arrow(none, &[]), None, "{none} is a stand-in");
        assert_eq!(find(&format!("mxgraph.arrows2.{none}"), None), None);
    }
    assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.arrows2.")).count(), 13);
}

/// Item 3: a row with no condition is chosen only for a shape that `direction` does not turn.
#[test]
fn dlib_r8_a_row_with_no_condition_is_chosen_only_for_a_shape_that_is_not_turned() {
    let turned = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
    assert_eq!(choose("mxgraph.basic.rect", None, |_| None).map(|r| r.target), Some("rectangle"));
    assert_eq!(choose("mxgraph.basic.rect", None, turned("east")).map(|r| r.target), Some("rectangle"));
    for way in ["south", "west", "north"] {
        assert_eq!(choose("mxgraph.basic.rect", None, turned(way)), None, "{way}");
    }
}

/// Each row can be reached again by what a save writes of it, so a saved shape reads back as the master it was.
#[test]
fn what_a_save_writes_of_a_row_reads_back_as_that_row() {
    for row in rows() {
        let written = row.written();
        let value = |name: &str| written.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
        assert_eq!(choose(row.key, None, value), Some(row), "{} {:?} writes {written:?}", row.key, row.when);
    }
    // The first row of a name with the shape's master is the one a save writes.
    let of = |key: &str, target: &str| rows_of(key, None).find(|r| r.target == target).map(Row::written);
    assert_eq!(of("mxgraph.arrows2.arrow", "arrows.right"), Some(vec![]));
    assert_eq!(of("mxgraph.arrows2.arrow", "arrows.left"), Some(vec![("direction", "west")]));
    assert_eq!(of("mxgraph.arrows2.arrow", "arrows.up"), Some(vec![("direction", "north")]));
    assert_eq!(of("mxgraph.arrows2.arrow", "arrows.down"), Some(vec![("direction", "south")]));
    assert_eq!(of("mxgraph.arrows2.arrow", "chevron"), Some(vec![("dy", "0"), ("notch", "15")]));
    assert_eq!(of("mxgraph.arrows2.twoWayArrow", "arrows.left-right"), Some(vec![]));
    assert_eq!(of("mxgraph.arrows2.twoWayArrow", "arrows.up-down"), Some(vec![("direction", "north")]));
    assert_eq!(of("mxgraph.arrows2.quadArrow", "arrows.four-way"), Some(vec![]));
    assert_eq!(of("mxgraph.basic.rect", "rectangle"), Some(vec![]));
    let notched = rows_of("mxgraph.arrows2.arrow", None).find(|r| r.when == Some("dy>0;notch>0;direction=east")).map(Row::written);
    assert_eq!(notched, Some(vec![("notch", "15")]));
    // A `figure` row has no condition: it is the one thing the reader draws without the engine's step.
    assert!(rows().iter().filter(|r| r.kind == Kind::Figure).all(|r| r.when.is_none()));
}

/// A call activity is DiaCraft's Call Activity, though as first written gave it no row.
#[test]
fn a_tasks_shape_type_call_chooses_the_call_activity() {
    for name in ["bpmn.task", "bpmn.task2"] {
        assert_eq!(drawn(name, &[("bpmnShapeType", "call")]), Some("bpmn.call-activity"), "{name}");
        assert_eq!(drawn(name, &[("bpmnShapeType", "call"), ("direction", "north")]), None, "{name} turned");
        assert_eq!(row(name, "bpmn.call-activity").written_from(None), [("bpmnShapeType", "call".to_owned())], "{name}");
    }
}

/// The C4 library's person and containers.
#[test]
fn dlib_r24_the_c4_librarys_rows_are_the_specs() {
    let masters = pairs("dlib_r24_the_c4_librarys_rows_are_the_specs");
    for &(name, master) in &masters {
        assert_eq!(drawn(&format!("c4.{name}"), &[]), Some(master), "{name}");
        assert_eq!(drawn(&format!("c4.{name}"), &[("direction", "east")]), Some(master), "{name}");
        assert_eq!(drawn(&format!("c4.{name}"), &[("direction", "north")]), None, "{name} turned");
    }
    assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.c4.")).count(), masters.len(), "no row but these");
}

/// A save writes the values that chose the master, and where several would, the file's own, which the shape keeps.
#[test]
fn a_save_writes_the_files_own_value_of_a_row_that_has_several() {
    let intermediate = row("bpmn.event", "bpmn.intermediate-event");
    let gateway = row("bpmn.shape", "bpmn.gateway");
    let owned = |list: &[(&'static str, &str)]| list.iter().map(|(k, v)| (*k, (*v).to_owned())).collect::<Vec<_>>();
    // What the reader keeps: only what the row itself cannot say.
    let catching = |key: &str| (key == "outline").then_some("catching");
    assert_eq!(intermediate.kept_values(catching).as_deref(), Some("outline=catching"));
    let parallel = |key: &str| match key {
        "outline" => Some("none"),
        "symbol" => Some("parallelGw"),
        _ => None,
    };
    assert_eq!(gateway.kept_values(parallel).as_deref(), Some("symbol=parallelGw"));
    assert_eq!(row("bpmn.event", "bpmn.end-event").kept_values(|_| Some("end")), None);
    assert_eq!(row("bpmn.task", "bpmn.task").kept_values(|_| None), None);
    assert_eq!(row("arrows2.twoWayArrow", "arrows.left-right").kept_values(|_| Some("west")), None, "a block arrow keeps nothing");
    // What a save writes.
    assert_eq!(intermediate.written_from(Some("outline=catching")), owned(&[("outline", "catching")]));
    assert_eq!(intermediate.written_from(None), owned(&[("outline", "eventInt")]), "a shape with none kept has the first");
    assert_eq!(
        intermediate.written_from(Some("outline=end")),
        owned(&[("outline", "eventInt")]),
        "a kept value the row does not meet is not written"
    );
    assert_eq!(gateway.written_from(Some("symbol=parallelGw")), owned(&[("outline", "none"), ("symbol", "parallelGw")]));
    assert_eq!(gateway.written_from(None), owned(&[("outline", "none"), ("symbol", "exclusiveGw")]));
    assert_eq!(gateway.written_from(Some("symbol=a;fillColor=red")), owned(&[("outline", "none"), ("symbol", "exclusiveGw")]));
    assert_eq!(row("bpmn.event", "bpmn.start-event").written_from(None), owned(&[("outline", "standard")]));
    assert_eq!(row("bpmn.task2", "bpmn.sub-process").written_from(None), owned(&[("bpmnShapeType", "subprocess")]));
    assert_eq!(row("bpmn.task2", "bpmn.task").written_from(None), owned(&[]));
    assert_eq!(row("bpmn.gateway2", "bpmn.gateway").written_from(None), owned(&[]));
    assert_eq!(row("c4.person2", "c4.person").written_from(None), owned(&[]));
    assert_eq!(row("arrows2.arrow", "arrows.left").written_from(None), owned(&[("direction", "west")]));
}

/// A BPMN or C4 shape left as a box keeps the values that drew it, and a save writes back only those keys with such values.
#[test]
fn only_the_values_that_drew_a_bpmn_or_c4_box_are_kept_and_written() {
    let style = |key: &str| match key {
        "direction" => Some("south"),
        "outline" => Some("none"),
        "symbol" => Some("message"),
        "bpmnShapeType" => Some("call"),
        "taskMarker" => Some("user"),
        "gwType" => Some("a b"),
        _ => Some("red"),
    };
    assert_eq!(
        box_values("mxgraph.bpmn.shape", style).as_deref(),
        Some("direction=south;outline=none;symbol=message;bpmnShapeType=call;taskMarker=user")
    );
    assert_eq!(box_values("mxgraph.c4.person2", style).as_deref(), Some("direction=south"));
    assert_eq!(box_values("mxgraph.basic.rect", style), None, "another library");
    assert_eq!(box_values("mxgraph.bpmn.shape", |_| None), None, "nothing to keep");
    let written = |name: &str, kept: &str| values_of(name, kept).map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>();
    assert_eq!(written("mxgraph.bpmn.event", "outline=end;direction=north"), ["direction=north", "outline=end"], "in the order a save writes them");
    assert_eq!(written("mxgraph.c4.person", "outline=end;direction=west"), ["direction=west"]);
    // A text a file made: no other key comes out of it, and no value a style could read as more than one.
    for (name, kept) in pairs("only_the_values_that_drew_a_bpmn_or_c4_box_are_kept_and_written") {
        assert!(written(name, kept).is_empty(), "{name} {kept}");
    }
}

#[test]
fn a_row_is_found_by_its_shape_and_icon_then_by_its_icon_then_by_its_shape() {
    let table = parse(
        "key\tmaster\tkind\nmxgraph.a.shape|pod\tone\tmaster\nmxgraph.a.lambda\ttwo\tmaster\nmxgraph.a.shape\tthree\tmaster\nmxgraph.a.shape\tfour\tmaster\textra\tcolumns\nbad\tonly\nbad2\tx\tcircle\n",
    );
    assert_eq!(
        table.rows.iter().map(|r| r.target).collect::<Vec<_>>(),
        ["one", "two", "three"],
        "a short row, an unknown kind and a repeated key are left out"
    );
    let row = |key: &str| table.by_key.get(key).and_then(|at| at.first()).and_then(|at| table.rows.get(*at)).map(|r| r.target);
    assert_eq!(row("mxgraph.a.shape|pod"), Some("one"));
    assert_eq!(row("mxgraph.a.shape"), Some("three"));
}
