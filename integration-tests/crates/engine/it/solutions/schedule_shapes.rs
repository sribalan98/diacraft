//! A Gantt chart, a timeline and a calendar rebuilt after a copy or a drop from a master, inside a group, or with some of their settings left out.

use diacraft_doc::Owner;
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// The ways a copy of shapes is made.
const COPIES: [&str; 5] = ["paste", "duplicate", "copy to a page", "duplicate the page", "paste in another drawing"];

/// The ids of the page's own shapes, not of their members.
fn tops(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().filter(|shape| !shape.del).map(|shape| shape.id).collect()
}

/// Copies every shape of the page and pastes it on the same page. → the ids of the copies.
fn pasted(s: &mut Session) -> Vec<u32> {
    let all = tops(s);
    run(s, "edit.copy", json!({"ids": all, "page": 1}));
    run(s, "edit.paste", json!({"page": 1}));
    tops(s).into_iter().filter(|id| !all.contains(id)).collect()
}

/// The copies that are gone from the page.
fn gone(s: &Session, copies: &[u32]) -> Vec<u32> {
    let left = tops(s);
    copies.iter().copied().filter(|id| !left.contains(id)).collect()
}

#[test]
fn a_task_added_to_a_gantt_chart_leaves_the_parts_of_its_copy_alone() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let copies = pasted(&mut s);
    run(&mut s, "gantt.task", json!({"action": "new", "ids": [frame], "page": 1}));
    assert_eq!(gone(&s, &copies), Vec::<u32>::new(), "parts of the copy that the edit of the first chart deleted, of {}", copies.len());
}

#[test]
fn a_timeline_configured_again_leaves_the_marks_of_its_copy_alone() {
    let mut s = blank_session();
    let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
    let copies = pasted(&mut s);
    run(&mut s, "timeline.configure", json!({"id": line, "start": "2026-10-01", "finish": "2027-10-01", "page": 1}));
    assert_eq!(gone(&s, &copies), Vec::<u32>::new(), "parts of the copy that the edit of the first timeline deleted, of {}", copies.len());
}

/// The parts of a chart are found inside a group too: a rebuild changes them and puts no second chart on the page.
#[test]
fn a_gantt_chart_in_a_group_is_rebuilt_in_its_place() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let parts = tops(&s);
    run(&mut s, "shape.group", json!({"ids": parts, "page": 1}));
    assert_eq!(tops(&s).len(), 1, "the chart is one group");
    let _ = s.execute("gantt.chart", &json!({"id": frame, "page": 1}));
    assert_eq!(tops(&s).len(), 1, "the shapes of the page after the chart is built again");
}

/// What a call of the settings leaves out keeps what the shape holds.
#[test]
fn a_new_start_keeps_the_end_that_a_calendar_and_a_timeline_hold() {
    let cases: [(&str, &str, &str, &str, &str); 2] = [
        ("calendar.multiple-week", "calendar.configure", "end", "last", "2026-12-20"),
        ("timeline.block-timeline", "timeline.configure", "finish", "finish", "2028-10-01"),
    ];
    let mut kept: Vec<(&str, serde_json::Value)> = Vec::new();
    for (master, command, given, answered, end) in cases {
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 5.5, 4.0);
        run(&mut s, command, json!({"id": id, "start": "2026-11-02", given: end, "page": 1}));
        let answer = run(&mut s, command, json!({"id": id, "start": "2026-11-09", "page": 1}));
        kept.push((command, answer[answered].clone()));
    }
    assert_eq!(kept, [("calendar.configure", json!("2026-12-20")), ("timeline.configure", json!("2028-10-01"))], "the ends after a new start");
}

/// The task bars of the page's chart, the first task's first.
fn bars(s: &Session) -> Vec<u32> {
    let shapes = &doc(s).page(1).unwrap().shapes;
    shapes.iter().filter(|shape| shape.name_u.as_deref().is_some_and(|name| name.starts_with("Task bar"))).map(|shape| shape.id).collect()
}

/// The value of a row of a task bar's Shape Data.
fn data(s: &mut Session, id: u32, row: &str) -> serde_json::Value {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": format!("Prop.{row}")}))["value"].clone()
}

/// A task that follows two others (finish to start) starts after the later of them ends, whichever link is made last.
#[test]
fn a_gantt_task_linked_to_a_second_task_still_starts_after_the_first_one_ends() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 4, "start": "2026-12-07", "finish": "2026-12-28", "page": 1}));
    let chain = bars(&s);
    run(&mut s, "gantt.task", json!({"action": "link", "ids": chain[1..], "page": 1}));
    let again = bars(&s);
    run(&mut s, "gantt.task", json!({"action": "link", "ids": [again[0], again[3]], "page": 1}));
    let last = bars(&s);
    let (ends, starts) = (data(&mut s, last[2], "EndDate"), data(&mut s, last[3], "StartDate"));
    assert!(starts.as_str() > ends.as_str(), "task 4 follows task 3 and starts on {starts}, task 3 ends on {ends}");
}

/// No task stands more than one outline level below the task above it, whatever is done to the one above.
#[test]
fn a_gantt_task_stays_at_most_one_level_below_the_one_above_it() {
    let mut deep = Vec::new();
    for action in ["outdent", "delete"] {
        let mut s = blank_session();
        let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
        run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 3, "page": 1}));
        for task in [1, 2, 2] {
            let id = bars(&s)[task];
            run(&mut s, "gantt.task", json!({"action": "indent", "ids": [id], "page": 1}));
        }
        let second = bars(&s)[1];
        run(&mut s, "gantt.task", json!({"action": action, "ids": [second], "page": 1}));
        let levels: Vec<f64> = bars(&s).into_iter().map(|id| data(&mut s, id, "OutlineLevel").as_f64().unwrap()).collect();
        if levels.windows(2).any(|pair| pair[1] > pair[0] + 1.0) {
            deep.push((action, levels));
        }
    }
    assert_eq!(deep, Vec::<(&str, Vec<f64>)>::new(), "the outline levels after each action on the second of three tasks, one below the other");
}

/// The list elements read by the drop of a milestone on a timeline, on a page that holds `side` rows of `side` rectangles before it.
fn reads_of_a_milestone(side: u32) -> u64 {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let spacing = json!({"ids": [first], "rows": side, "columns": side, "row_spacing": 0.1, "column_spacing": 0.1, "between": "centers", "match_rotation": false, "page": 1});
    run(&mut s, "shape.array", spacing);
    drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    diacraft_doc::work::reset();
    drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
    diacraft_doc::work::list_reads()
}

/// The timeline a milestone joins is found in a few passes over the page: the reads grow in step with the shapes, not with their square.
#[test]
fn a_milestone_dropped_on_a_page_of_four_times_the_shapes_reads_about_four_times_as_much() {
    let (few, many) = (reads_of_a_milestone(20), reads_of_a_milestone(40));
    assert!(many <= 8 * few, "a drop on a page of 400 shapes read {few} list elements, and one on a page of 1,600 read {many}");
}

/// The ids of page `page`'s own shapes.
fn tops_of(s: &Session, page: u32) -> Vec<u32> {
    doc(s).page(page).unwrap().shapes.iter().filter(|shape| !shape.del).map(|shape| shape.id).collect()
}

/// The number that the `User` row `row` of shape `id` of page `page` holds: its own, or its master's 0.
fn named(s: &mut Session, page: u32, id: u32, row: &str) -> u32 {
    let value = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": format!("User.{row}")}))["value"].as_f64().unwrap_or_default();
    format!("{value}").parse().unwrap()
}

/// Copies every shape of page 1 of `s` the way `how` says. → the drawing and page the copies are on and their ids, in the order of the originals.
fn copied(mut s: Session, how: &str) -> (Session, u32, Vec<u32>) {
    let all = tops(&s);
    let fresh = |s: &Session| tops(s).into_iter().filter(|id| !all.contains(id)).collect::<Vec<_>>();
    match how {
        "paste" => {
            let copies = pasted(&mut s);
            (s, 1, copies)
        }
        "duplicate" => {
            run(&mut s, "shape.duplicate", json!({"ids": all, "page": 1}));
            let copies = fresh(&s);
            (s, 1, copies)
        }
        "copy to a page" => {
            let page = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
            run(&mut s, "shape.transfer_page", json!({"ids": all, "to": page, "copy": true, "page": 1}));
            let copies = tops_of(&s, page);
            (s, page, copies)
        }
        "duplicate the page" => {
            let page = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
            let copies = tops_of(&s, page);
            (s, page, copies)
        }
        _ => {
            run(&mut s, "edit.copy", json!({"ids": all, "page": 1}));
            let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
            // A drawing that already uses the ids of the source.
            let mut other = blank_session();
            for k in 0..8 {
                drop_shape(&mut other, "rectangle", 1.0 + f64::from(k), 1.0);
            }
            let held = tops(&other);
            other.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
            run(&mut other, "edit.paste", json!({}));
            let copies = tops(&other).into_iter().filter(|id| !held.contains(id)).collect();
            (other, 1, copies)
        }
    }
}

/// Every copy of a part names the copy of the frame or timeline it came with, and a copy of a part copied without it names none.
#[test]
fn a_copy_of_a_gantt_chart_names_its_own_frame() {
    for how in COPIES {
        let mut s = blank_session();
        drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
        let originals = tops(&s).len();
        let (mut s, page, copies) = copied(s, how);
        assert_eq!(copies.len(), originals, "{how}");
        let of_frame: Vec<u32> = copies[1..].iter().map(|id| named(&mut s, page, *id, "GanttChart")).collect();
        assert_eq!(of_frame, vec![copies[0]; originals - 1], "{how}: the frame that each copied part names");
    }
}

#[test]
fn a_copy_of_a_timeline_names_its_own_line_and_the_shapes_it_follows() {
    for how in COPIES {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
        let follower = drop_shape(&mut s, "timeline.synchronized-milestone", 6.0, 4.0);
        let originals = tops(&s);
        let (mut s, page, copies) = copied(s, how);
        assert_eq!(copies.len(), originals.len(), "{how}");
        let copy_of = |id: u32| copies[originals.iter().position(|o| *o == id).unwrap()];
        assert_eq!(named(&mut s, page, copy_of(milestone), "Timeline"), copy_of(line), "{how}: the milestone's timeline");
        assert_eq!(named(&mut s, page, copy_of(follower), "Follows"), copy_of(milestone), "{how}: the shape that is followed");
    }
}

#[test]
fn a_part_copied_without_its_frame_or_timeline_names_none() {
    let mut s = blank_session();
    drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    drop_shape(&mut s, "timeline.block-timeline", 5.5, 1.0);
    let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 1.0);
    let bar = bars(&s)[0];
    let before = tops(&s);
    run(&mut s, "shape.duplicate", json!({"ids": [bar, milestone], "page": 1}));
    let copies: Vec<u32> = tops(&s).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(named(&mut s, 1, copies[0], "GanttChart"), 0);
    assert_eq!(named(&mut s, 1, copies[1], "Timeline"), 0);
}

#[test]
fn a_milestone_joins_a_timeline_that_stands_after_ten_thousand_shapes() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let spacing = json!({"ids": [first], "rows": 101, "columns": 100, "row_spacing": 0.05, "column_spacing": 0.05, "between": "centers", "match_rotation": false, "page": 1});
    run(&mut s, "shape.array", spacing);
    let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
    assert_eq!(named(&mut s, 1, milestone, "Timeline"), line);
}

/// The names (without their numbers) and pins of the shapes of page 1, in an order of their own.
fn pins(s: &mut Session) -> Vec<(String, i64, i64)> {
    let shapes: Vec<(u32, String)> = doc(s)
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .map(|shape| (shape.id, shape.name_u.as_deref().unwrap_or("").split('.').next().unwrap_or("").to_owned()))
        .collect();
    let mut out: Vec<(String, i64, i64)> = shapes
        .into_iter()
        .map(|(id, name)| {
            let mut at = |cell: &str| {
                let value = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}))["value"].as_f64().unwrap();
                format!("{:.0}", value * 1.0e6).parse::<i64>().unwrap()
            };
            let (x, y) = (at("PinX"), at("PinY"));
            (name, x, y)
        })
        .collect();
    out.sort();
    out
}

/// A chart in a group, moved with it and changed twice, is made where the same chart outside a group is made, and its parts stay members of the group.
#[test]
fn a_gantt_chart_in_a_group_is_built_where_the_same_chart_outside_a_group_is() {
    let [alone, grouped] = [false, true].map(|group| {
        let mut s = blank_session();
        let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
        let ids = tops(&s);
        let moved = if group { run(&mut s, "shape.group", json!({"ids": ids, "page": 1}))["id"].as_u64().unwrap() } else { u64::from(frame) };
        run(&mut s, "shape.move_by", json!({"ids": [moved], "dx": 1.0, "dy": -0.5, "page": 1}));
        for _ in 0..2 {
            run(&mut s, "gantt.task", json!({"action": "new", "ids": [frame], "page": 1}));
        }
        if group {
            assert_eq!(tops(&s), [u32::try_from(moved).unwrap()], "no shape is made on the page");
            run(&mut s, "shape.ungroup", json!({"ids": [moved], "page": 1}));
        }
        pins(&mut s)
    });
    assert_eq!(grouped, alone);
}

#[test]
fn a_timeline_in_a_group_is_configured_where_the_same_timeline_outside_a_group_is() {
    let [alone, grouped] = [false, true].map(|group| {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        let ids = tops(&s);
        let moved = if group { run(&mut s, "shape.group", json!({"ids": ids, "page": 1}))["id"].as_u64().unwrap() } else { u64::from(line) };
        run(&mut s, "shape.move_by", json!({"ids": [moved], "dx": 1.0, "dy": -0.5, "page": 1}));
        run(&mut s, "timeline.configure", json!({"id": line, "start": "2026-10-01", "finish": "2027-10-01", "page": 1}));
        if group {
            assert_eq!(tops(&s), [u32::try_from(moved).unwrap()], "no shape is made on the page");
            run(&mut s, "shape.ungroup", json!({"ids": [moved], "page": 1}));
        }
        pins(&mut s)
    });
    assert_eq!(grouped, alone);
}

/// A milestone grouped apart from its timeline keeps its place when it is configured: the places of the two are told in different frames.
#[test]
fn a_milestone_grouped_apart_from_its_timeline_is_configured_where_it_stands() {
    let mut s = blank_session();
    drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
    let beside = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let group = run(&mut s, "shape.group", json!({"ids": [milestone, beside], "page": 1}))["id"].clone();
    run(&mut s, "shape.move_by", json!({"ids": [group], "dx": 0.0, "dy": 2.0, "page": 1}));
    let place =
        |s: &mut Session| ["PinX", "PinY"].map(|cell| run(s, "sheet.cell", json!({"id": milestone, "page": 1, "cell": cell}))["value"].clone());
    let before = place(&mut s);
    run(&mut s, "timeline.configure", json!({"id": milestone, "description": "Launch", "page": 1}));
    assert_eq!(place(&mut s), before);
}

/// A start after the end held takes the default length, and a calendar of one week stays one week.
#[test]
fn a_new_start_past_the_end_held_takes_the_default_length() {
    // The master, its command, the name of the end given, the end held, the name of the end answered, the new start past the end held, the end then.
    let cases = [
        ("calendar.multiple-week", "calendar.configure", "end", "2026-12-27", "last", "2027-01-04", "2027-01-17"),
        ("timeline.block-timeline", "timeline.configure", "finish", "2028-10-01", "finish", "2029-01-01", "2029-07-01"),
        ("calendar.week", "calendar.configure", "end", "2026-11-08", "last", "2026-11-09", "2026-11-15"),
    ];
    for (master, command, given, held, answered, start, last) in cases {
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 5.5, 4.0);
        run(&mut s, command, json!({"id": id, "start": "2026-11-02", given: held, "page": 1}));
        let answer = run(&mut s, command, json!({"id": id, "start": start, "page": 1}));
        assert_eq!(answer[answered], json!(last), "{master}");
    }
}

#[test]
fn an_undo_takes_back_an_outdent_and_the_levels_it_lifted() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 3, "page": 1}));
    for task in [1, 2, 2] {
        let id = bars(&s)[task];
        run(&mut s, "gantt.task", json!({"action": "indent", "ids": [id], "page": 1}));
    }
    let levels = |s: &mut Session| bars(s).into_iter().map(|id| data(s, id, "OutlineLevel").as_f64().unwrap()).collect::<Vec<_>>();
    let before = levels(&mut s);
    let second = bars(&s)[1];
    run(&mut s, "gantt.task", json!({"action": "outdent", "ids": [second], "page": 1}));
    assert_eq!(levels(&mut s), [1.0, 1.0, 2.0]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(levels(&mut s), before);
}

/// A rebuild makes every part again, so what holds is the level of each task: one that was right before an outdent and is right after it keeps it.
#[test]
fn an_outdent_keeps_the_level_of_each_task_that_stays_right() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 5, "page": 1}));
    for task in [1, 2, 2, 4] {
        let id = bars(&s)[task];
        run(&mut s, "gantt.task", json!({"action": "indent", "ids": [id], "page": 1}));
    }
    let levels = |s: &mut Session| bars(s).into_iter().map(|id| data(s, id, "OutlineLevel").as_f64().unwrap()).collect::<Vec<_>>();
    assert_eq!(levels(&mut s), [1.0, 2.0, 3.0, 1.0, 2.0]);
    let second = bars(&s)[1];
    run(&mut s, "gantt.task", json!({"action": "outdent", "ids": [second], "page": 1}));
    assert_eq!(levels(&mut s), [1.0, 1.0, 2.0, 1.0, 2.0], "the first, fourth and fifth were right before and after");
}

/// Where each of the shapes `ids` of page 1 is, or nothing for one that is gone.
fn places(s: &mut Session, ids: &[u32]) -> Vec<Option<(i64, i64)>> {
    ids.iter()
        .map(|&id| {
            doc(s).find_shape(Owner::Page(1), id)?;
            let mut at = |cell: &str| {
                let value = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}))["value"].as_f64().unwrap();
                format!("{:.0}", value * 1.0e6).parse::<i64>().unwrap()
            };
            Some((at("PinX"), at("PinY")))
        })
        .collect()
}

/// Drops the drawing's own master `master` on page 1. → the shape the drop made.
fn dropped_master(s: &mut Session, master: &str) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "document", "page": 1, "x": 5.5, "y": 1.5})))
}

/// Makes a master of the shapes `held`, drops it and runs `edit` on the first chart or timeline, `owner`. Each member of the dropped group names in the row `tie` the copy of `owner` dropped with
/// it, or none, and the edit neither moves nor takes a member.
fn assert_a_drop_is_its_own(mut s: Session, held: &[u32], owner: u32, tie: &str, (command, params): (&str, Value)) {
    let names: Vec<u32> = held.iter().map(|&id| named(&mut s, 1, id, tie)).collect();
    assert!(names.contains(&owner), "the shapes of the master name their {tie}");
    let master = run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": held}))["name"].as_str().unwrap().to_owned();
    let group = dropped_master(&mut s, &master);
    let d = doc(&s);
    let members: Vec<u32> = d.shape(&d.find_shape(Owner::Page(1), group).unwrap()).unwrap().children.iter().map(|member| member.id).collect();
    assert_eq!(members.len(), held.len(), "a member for each shape of the master, in their order");
    let own = held.iter().position(|&id| id == owner).map_or(0, |at| members[at]);
    let expected: Vec<u32> = names.iter().map(|&name| if name == owner { own } else { 0 }).collect();
    let got: Vec<u32> = members.iter().map(|&id| named(&mut s, 1, id, tie)).collect();
    assert_eq!(got, expected, "the {tie} each dropped shape names");
    let before = places(&mut s, &members);
    run(&mut s, command, params);
    assert_eq!(places(&mut s, &members), before, "the dropped shapes after the first one is built again");
}

/// The parts a master holds with their frame are dropped as the parts of the dropped frame, and parts it holds without their frame as parts of none.
#[test]
fn the_parts_of_a_gantt_chart_dropped_from_a_master_belong_to_the_dropped_frame_or_to_none() {
    for with_frame in [true, false] {
        let mut s = blank_session();
        let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
        let held: Vec<u32> = tops(&s).into_iter().filter(|&id| with_frame || id != frame).collect();
        assert_a_drop_is_its_own(s, &held, frame, "GanttChart", ("gantt.task", json!({"action": "new", "ids": [frame], "page": 1})));
    }
}

#[test]
fn the_marks_of_a_timeline_dropped_from_a_master_belong_to_the_dropped_line_or_to_none() {
    for with_line in [true, false] {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
        let held: Vec<u32> = tops(&s).into_iter().filter(|&id| with_line || id != line).collect();
        let configure = json!({"id": line, "start": "2026-10-01", "finish": "2027-10-01", "page": 1});
        assert_a_drop_is_its_own(s, &held, line, "Timeline", ("timeline.configure", configure));
    }
}

/// A master written elsewhere may hold the number of a shape it does not hold, and that number may be a frame's on the page: the dropped part names none, and stays when the chart is built again.
#[test]
fn a_part_of_a_master_that_names_a_shape_the_master_does_not_hold_is_dropped_naming_none() {
    let mut s = blank_session();
    for k in 0..20 {
        drop_shape(&mut s, "rectangle", 0.4 * f64::from(k), 1.0);
    }
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let one = bars(&s)[..1].to_vec();
    let made = run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": one}));
    let (master, name) = (u32::try_from(made["id"].as_u64().unwrap()).unwrap(), made["name"].as_str().unwrap().to_owned());
    let part = doc(&s).master(master).unwrap().shapes.iter().next().unwrap().clone();
    assert!(part.id < frame && part.children.iter().all(|child| child.id < frame), "the frame's number is no shape of the master");
    run(&mut s, "sheet.set_cell", json!({"master": master, "id": part.id, "cell": "User.GanttChart", "formula": frame.to_string()}));
    let dropped = dropped_master(&mut s, &name);
    let got = named(&mut s, 1, dropped, "GanttChart");
    let before = places(&mut s, &[dropped]);
    run(&mut s, "gantt.task", json!({"action": "new", "ids": [frame], "page": 1}));
    assert_eq!((got, places(&mut s, &[dropped])), (0, before), "what the dropped part names, and where it is after the chart is built again");
}
