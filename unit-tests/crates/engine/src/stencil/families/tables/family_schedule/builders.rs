//! What the Schedule stencils build, through the public commands: a month of February 2028 from Monday, a Gantt chart of five tasks over two weeks and its task commands, a timeline over a
//! year with a milestone dropped on it, the synchronised forms refused on an empty page, every cap, and the round trips of a built calendar, chart and timeline.

use diacraft_doc::{CellAddr, Owner, RowKey};
use serde_json::{Value, json};

use super::{AT, cell, drawing, drawing_on, drop_at, held, run};
use crate::Session;

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The members of the group `id`: `(ID, User.CalPart, User.CalDay, text)`.
fn members(s: &Session, id: u32) -> Vec<(u32, f64, f64, String)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let user = |row: &str| CellAddr::in_row("User", None, RowKey::name(row), "Value");
    doc.shape(&at)
        .unwrap()
        .children
        .iter()
        .map(|m| {
            let text: String = m
                .text
                .as_ref()
                .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(c.as_ref()) } else { None }).collect())
                .unwrap_or_default();
            (m.id, held(s, m.id, &user("CalPart")).unwrap_or(0.0), held(s, m.id, &user("CalDay")).unwrap_or(0.0), text)
        })
        .collect()
}

fn fill_of(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell("FillForegnd").and_then(|c| c.value.as_ref().map(|v| v.text().to_owned())).unwrap_or_default()
}

/// The text of a Shape Data row as `shapedata.list` shows it.
fn data(s: &mut Session, id: u32, label: &str) -> String {
    let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    let found =
        fields["fields"].as_array().unwrap().iter().find(|f| f["label"] == label).unwrap_or_else(|| panic!("no row {label}: {fields}")).clone();
    found["value"].as_str().map(str::to_owned).unwrap_or_else(|| found["value"].to_string())
}

#[test]
fn a_month_of_february_2028_from_monday_holds_29_days_from_a_tuesday_with_its_weekends_shaded_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "calendar.month", AT);
    let before = undo_steps(&s);
    let answer = run(&mut s, "calendar.configure", json!({"id": id, "month": 2, "year": 2028, "first_weekday": "monday", "shade_weekends": true}));
    assert_eq!(undo_steps(&s), before + 1, "one undo step");
    assert_eq!(answer["days"], 29, "{answer}");
    assert_eq!(answer["first"], "2028-02-01");
    assert_eq!(answer["last"], "2028-02-29");
    let all = members(&s, id);
    let days: Vec<&(u32, f64, f64, String)> = all.iter().filter(|m| m.1 == 3.0).collect();
    assert_eq!(days.len(), 29, "a cell for each day");
    assert_eq!(all.iter().filter(|m| m.1 == 2.0).count(), 7, "a heading for each weekday");
    assert_eq!(all.last().map(|m| m.3.as_str()), Some("February 2028"), "the title is the last member");
    let first = days.first().unwrap();
    assert_eq!(first.3, "1");
    // 1 February 2028 is a Tuesday: the second of seven columns.
    let w = cell(&s, id, "Width");
    let x = cell(&s, first.0, "PinX");
    assert!((x - 1.5 * w / 7.0).abs() < 1e-6, "the 1st stands in Tuesday's column: {x} of {w}");
    let headings: Vec<&str> = all.iter().filter(|m| m.1 == 2.0).map(|m| m.3.as_str()).collect();
    assert_eq!(headings.first(), Some(&"Monday"));
    for (_, _, serial, text) in &days {
        let date = crate::schedule::dates::date_of(*serial).unwrap();
        assert_eq!(text, &date.day().to_string());
    }
    let saturday = days.iter().find(|m| m.3 == "5").unwrap();
    let monday = days.iter().find(|m| m.3 == "7").unwrap();
    assert_ne!(fill_of(&s, saturday.0), fill_of(&s, monday.0), "Saturday the 5th is shaded and Monday the 7th is not");
    assert_eq!(data(&mut s, id, "Month"), "02-February");
    // Undo puts the month of the drop back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(members(&s, id).iter().filter(|m| m.1 == 3.0).count(), 30, "November 2026, the month of the drop, has 30 days");
}

#[test]
fn a_programmatic_drop_builds_each_calendar_with_its_defaults_and_opens_nothing() {
    for (master, days) in [
        ("calendar.month", 30),
        ("calendar.week", 7),
        ("calendar.multiple-week", 14),
        ("calendar.day", 1),
        ("calendar.thumbnail-month", 30),
        ("calendar.year", 365),
    ] {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, master, AT);
        assert_eq!(undo_steps(&s), 1, "{master}: the drop and its build are one undo step");
        let count = members(&s, id).iter().filter(|m| m.1 == 3.0).count()
            + members(&s, id).iter().map(|m| members(&s, m.0).iter().filter(|n| n.1 == 3.0).count()).sum::<usize>();
        assert_eq!(count, days, "{master}");
    }
}

#[test]
fn a_week_and_a_multiple_week_take_a_range_and_a_range_past_the_cap_is_refused_with_nothing_written() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "calendar.multiple-week", AT);
    run(&mut s, "calendar.configure", json!({"id": id, "start": "2028-02-01", "end": "2028-03-31"}));
    assert_eq!(members(&s, id).iter().filter(|m| m.1 == 3.0).count(), 60);
    let (doc, steps) = (s.document().unwrap().clone(), undo_steps(&s));
    let refused = s.execute("calendar.configure", &json!({"id": id, "start": "2028-01-01", "end": "2029-12-31"}));
    assert!(refused.unwrap_err().to_string().contains("at most 371 days"));
    assert_eq!(s.document().unwrap(), &doc, "nothing written");
    assert_eq!(undo_steps(&s), steps);
}

#[test]
fn an_appointment_dropped_on_a_day_takes_that_day() {
    let mut s = drawing("metric");
    let month = drop_at(&mut s, "calendar.month", AT);
    run(&mut s, "calendar.configure", json!({"id": month, "month": 2, "year": 2028}));
    let tenth = members(&s, month).into_iter().find(|m| m.1 == 3.0 && m.3 == "10").unwrap();
    let corners = crate::draw::shape_corners(s.document().unwrap(), 1, tenth.0).unwrap();
    let k = crate::draw::units_per_inch(s.document().unwrap(), 1);
    let (x, y) = ((corners[0].0 + corners[2].0) / 2.0 / k, (corners[0].1 + corners[2].1) / 2.0 / k);
    let appointment = drop_at(&mut s, "calendar.appointment", (x, y));
    assert!(
        data(&mut s, appointment, "Date").starts_with("2028-02-10") || data(&mut s, appointment, "Date").contains("2/10/2028"),
        "{}",
        data(&mut s, appointment, "Date")
    );
}

/// The parts of the chart of `frame`, by master id.
fn parts(s: &Session, frame: u32) -> std::collections::BTreeMap<String, Vec<u32>> {
    let doc = s.document().unwrap();
    let mut out: std::collections::BTreeMap<String, Vec<u32>> = std::collections::BTreeMap::new();
    for id in crate::schedule::parts::tied(doc, 1, "GanttChart", frame) {
        out.entry(crate::schedule::parts::master_id(doc, 1, id).unwrap_or("?").to_owned()).or_default().push(id);
    }
    out
}

fn count(map: &std::collections::BTreeMap<String, Vec<u32>>, master: &str) -> usize {
    map.get(master).map_or(0, Vec::len)
}

#[test]
fn a_gantt_chart_of_5_tasks_over_two_weeks_holds_the_parts_s_r7_counts_and_its_tasks_link_outdent_and_undo() {
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    assert_eq!(undo_steps(&s), 1, "the drop builds the chart in its own undo step");
    let p = parts(&s, frame);
    // 6 columns, 5 rows with their bars, 20 text entries, 14 primary and 2 secondary scale cells and 2 non-working bands: 54 parts (S-R7).
    for (master, n) in [
        ("gantt.column", 6),
        ("gantt.row", 5),
        ("gantt.task-bar", 5),
        ("gantt.text-entry", 20),
        ("gantt.pri-scale-cell", 14),
        ("gantt.sec-scale-cell", 2),
        ("gantt.non-working-time", 2),
    ] {
        assert_eq!(count(&p, master), n, "{master}: {p:?}");
    }
    assert_eq!(p.values().map(Vec::len).sum::<usize>(), 54);
    let layers = run(&mut s, "layer.list", json!({"page": 1}));
    assert!(layers.to_string().contains("Gantt"), "{layers}");
    let bars = p.get("gantt.task-bar").unwrap().clone();
    let by_task = |s: &Session, k: f64| -> u32 {
        let p = parts(s, frame);
        *p.get("gantt.task-bar")
            .unwrap()
            .iter()
            .find(|b| held(s, **b, &CellAddr::in_row("Property", None, RowKey::name("TaskID"), "Value")) == Some(k))
            .unwrap()
    };
    assert_eq!(bars.len(), 5);
    let first = by_task(&s, 1.0);
    assert_eq!(data(&mut s, first, "Name"), "Task 1");
    assert!(data(&mut s, first, "Start Date").starts_with("2026-11-28"), "{}", data(&mut s, first, "Start Date"));
    assert_eq!(data(&mut s, first, "Duration"), "1d");
    // Task 1 runs three days, from the first day.
    run(&mut s, "shapedata.set", json!({"id": first, "page": 1, "row": "EndDate", "value": "2026-11-30"}));
    let first = by_task(&s, 1.0);
    let second = by_task(&s, 2.0);
    let steps = undo_steps(&s);
    let answer = run(&mut s, "gantt.task", json!({"action": "link", "ids": [first, second]}));
    assert_eq!(answer["links"], 1, "{answer}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let second = by_task(&s, 2.0);
    assert!(
        data(&mut s, second, "Start Date").starts_with("2026-12-01"),
        "task 2 starts the day after task 1 finishes: {}",
        data(&mut s, second, "Start Date")
    );
    assert_eq!(count(&parts(&s, frame), "gantt.link-lines"), 1);
    // Indent task 3 under task 2, then outdent it again.
    let third = by_task(&s, 3.0);
    run(&mut s, "gantt.task", json!({"action": "indent", "ids": [third]}));
    let third = by_task(&s, 3.0);
    assert_eq!(data(&mut s, third, "Outline Level"), "2");
    run(&mut s, "gantt.task", json!({"action": "outdent", "ids": [third]}));
    let third = by_task(&s, 3.0);
    assert_eq!(data(&mut s, third, "Outline Level"), "1");
    // Undo takes the outdent, the indent and the link back.
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(count(&parts(&s, frame), "gantt.link-lines"), 0);
    let second = by_task(&s, 2.0);
    assert!(data(&mut s, second, "Start Date").starts_with("2026-11-28"));
}

/// A link is a Link lines shape holding two task numbers: copies of one, as a file may hold them, are the one link, and the chart built again has one line for it. Read as a
/// link each, they would multiply the work of every task command.
#[test]
fn copies_of_a_link_line_are_the_one_link_and_the_chart_built_again_holds_one_line_for_it() {
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    let bars = parts(&s, frame).get("gantt.task-bar").unwrap().clone();
    run(&mut s, "gantt.task", json!({"action": "link", "ids": [bars[0], bars[1]]}));
    let line = parts(&s, frame).get("gantt.link-lines").unwrap()[0];
    for _ in 0..3 {
        let copy = run(&mut s, "shape.duplicate", json!({"ids": [line], "page": 1}))["ids"][0].clone();
        // A copy made without its chart names none. A file may hold copies that name it all the same.
        run(&mut s, "sheet.set_cell", json!({"id": copy, "cell": "User.GanttChart", "formula": frame.to_string()}));
    }
    assert_eq!(count(&parts(&s, frame), "gantt.link-lines"), 4, "the copies are parts of the chart");
    let bar = parts(&s, frame).get("gantt.task-bar").unwrap()[0];
    let answer = run(&mut s, "gantt.task", json!({"action": "new", "ids": [bar]}));
    assert_eq!(answer["links"], 1, "{answer}");
    assert_eq!(count(&parts(&s, frame), "gantt.link-lines"), 1);
}

#[test]
fn new_and_delete_task_and_the_menu_of_a_bar_work_on_the_chart() {
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    let bar = parts(&s, frame).get("gantt.task-bar").unwrap()[0];
    run(&mut s, "gantt.task", json!({"action": "new", "ids": [bar]}));
    assert_eq!(count(&parts(&s, frame), "gantt.row"), 6);
    let bar = parts(&s, frame).get("gantt.task-bar").unwrap()[0];
    run(&mut s, "gantt.task", json!({"action": "delete", "ids": [bar]}));
    assert_eq!(count(&parts(&s, frame), "gantt.row"), 5);
    let bar = *parts(&s, frame).get("gantt.task-bar").unwrap().last().unwrap();
    let answer = run(&mut s, "shape.run_action", json!({"id": bar, "page": 1, "row": "LinkTasks"}));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(count(&parts(&s, frame), "gantt.link-lines"), 1);
    // Scroll One Unit Right moves the timescale a day.
    let cell_ = *parts(&s, frame).get("gantt.pri-scale-cell").unwrap().first().unwrap();
    run(&mut s, "shape.run_action", json!({"id": cell_, "page": 1, "row": "ScrollOneUnitRight"}));
    let start = held(&s, frame, &CellAddr::in_row("User", None, RowKey::name("StartDate"), "Value")).unwrap();
    assert_eq!(crate::schedule::dates::date_of(start).map(crate::schedule::dates::iso).as_deref(), Some("2026-11-29"));
}

#[test]
fn the_gantt_caps_refuse_in_words_and_write_nothing() {
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    let (doc, steps) = (s.document().unwrap().clone(), undo_steps(&s));
    for (params, words) in [
        (json!({"id": frame, "tasks": 201}), "at most 200 tasks"),
        (json!({"id": frame, "start": "2026-01-01", "finish": "2028-01-01"}), "at most 400 cells"),
        (json!({"id": frame, "start": "2026-01-10", "finish": "2026-01-01"}), "after its start"),
    ] {
        let refused = s.execute("gantt.chart", &params).unwrap_err().to_string();
        assert!(refused.contains(words), "{params}: {refused}");
        assert_eq!(s.document().unwrap(), &doc, "nothing written");
        assert_eq!(undo_steps(&s), steps);
    }
}

#[test]
fn a_timeline_over_a_year_dates_a_milestone_by_where_it_lands_and_a_synchronised_milestone_on_an_empty_page_is_refused() {
    // Refused on an empty page, in words, with nothing changed.
    let mut s = drawing("metric");
    let (doc, steps) = (s.document().unwrap().clone(), undo_steps(&s));
    let refused =
        s.execute("shape.drop", &json!({"master": "timeline.synchronized-milestone", "page": 1, "x": AT.0, "y": AT.1})).unwrap_err().to_string();
    assert!(refused.contains("put a timeline and a milestone on the page first"), "{refused}");
    assert_eq!(s.document().unwrap(), &doc);
    assert_eq!(undo_steps(&s), steps);
    // A timeline over 2027, by months: 13 marks.
    let t = drop_at(&mut s, "timeline.block-timeline", AT);
    let answer = run(&mut s, "timeline.configure", json!({"id": t, "start": "2027-01-01", "finish": "2028-01-01", "scale": "months"}));
    assert_eq!(answer["marks"], 13, "{answer}");
    // A milestone dropped half way along lands on 2 July 2027 (182 days of 365).
    let (bx, ex, y) = (cell(&s, t, "BeginX"), cell(&s, t, "EndX"), cell(&s, t, "BeginY"));
    let x = bx + (ex - bx) * 182.0 / 365.0;
    let k = crate::draw::units_per_inch(s.document().unwrap(), 1);
    let m = drop_at(&mut s, "timeline.diamond-milestone", (x / k, y / k));
    assert!(data(&mut s, m, "Start").starts_with("2027-07-02"), "{}", data(&mut s, m, "Start"));
    // A moved timeline configured again puts the milestone back on its date.
    run(&mut s, "shape.move", json!({"ids": [t], "dx": 1.0, "dy": 0.0}));
    run(&mut s, "timeline.configure", json!({"id": t}));
    let moved = cell(&s, m, "PinX");
    assert!((moved - (x + k)).abs() < 1e-6, "{moved} after {x}");
    // A synchronised milestone now follows the milestone's date.
    let sync = drop_at(&mut s, "timeline.synchronized-milestone", (AT.0, AT.1 + 2.0));
    assert!(data(&mut s, sync, "Start").starts_with("2027-07-02"));
}

#[test]
fn a_timeline_past_the_cap_of_marks_is_refused_with_nothing_written() {
    let mut s = drawing("metric");
    let t = drop_at(&mut s, "timeline.line-timeline", AT);
    let (doc, steps) = (s.document().unwrap().clone(), undo_steps(&s));
    let refused =
        s.execute("timeline.configure", &json!({"id": t, "start": "2027-01-01", "finish": "2028-01-01", "scale": "days"})).unwrap_err().to_string();
    assert!(refused.contains("at most 100 interim marks"), "{refused}");
    assert_eq!(s.document().unwrap(), &doc);
    assert_eq!(undo_steps(&s), steps);
}

/// Saves `s` as `ext` and opens it again.
fn reopen(s: &mut Session, name: &str, ext: &str) -> Session {
    let dir = std::env::temp_dir().join(format!("schedule-built-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.{ext}"));
    run(s, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let mut t = Session::new();
    run(&mut t, "file.open", json!({"path": path.to_str().unwrap()}));
    let _ = std::fs::remove_file(&path);
    t
}

#[test]
fn a_built_calendar_gantt_chart_and_timeline_keep_their_members_and_dates_through_diacraft_and_vsdx() {
    for ext in ["diacraft", "vsdx"] {
        let mut s = drawing_on("metric", "2028-02-15");
        let month = drop_at(&mut s, "calendar.month", (6.0, 6.0));
        let frame = drop_at(&mut s, "gantt.gantt-chart-frame", (6.0, 14.0));
        let t = drop_at(&mut s, "timeline.block-timeline", (6.0, 2.0));
        let mut t2 = reopen(&mut s, "built", ext);
        assert_eq!(members(&t2, month).iter().filter(|m| m.1 == 3.0).count(), 29, ".{ext}: the month's days");
        assert_eq!(data(&mut t2, month, "Month"), "02-February", ".{ext}");
        assert_eq!(parts(&t2, frame).values().map(Vec::len).sum::<usize>(), 54, ".{ext}: the chart's parts");
        let start = held(&t2, t, &CellAddr::in_row("User", None, RowKey::name("BeginDate"), "Value")).unwrap();
        assert_eq!(crate::schedule::dates::date_of(start).map(crate::schedule::dates::iso).as_deref(), Some("2028-02-01"), ".{ext}");
        // A task command still works on the reopened chart.
        let bar = parts(&t2, frame).get("gantt.task-bar").unwrap()[0];
        let answer: Value = run(&mut t2, "gantt.task", json!({"action": "new", "ids": [bar]}));
        assert_eq!(answer["tasks"], 6, ".{ext}: {answer}");
    }
}

/// A task command reads its chart before it builds it again (`gantt::read`): the bars tied to the frame and the cells of each. A page of a file may tie thousands of bars to one
/// frame, which the command reads before it refuses more than 200 tasks, so the work of the read grows with the shapes of the page and not with the shapes times the bars:
/// each shape is looked up on the page a bounded number of times.
#[test]
fn a_task_command_on_a_chart_of_many_bars_looks_each_shape_of_the_page_up_a_bounded_number_of_times() {
    const COPIES: u32 = 1_500;
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    let bar = parts(&s, frame).get("gantt.task-bar").unwrap()[0];
    s.edit("Copies of a bar", |doc| {
        let at = doc.find_shape(Owner::Page(1), bar).unwrap();
        let shape: diacraft_doc::Shape = (**doc.shape(&at).unwrap()).clone();
        let page = crate::draw::page_mut(doc, 1).unwrap();
        for k in 0..COPIES {
            let mut copy = shape.clone();
            copy.id = 100_000 + k;
            page.push_shape(std::sync::Arc::new(copy));
        }
        Ok(())
    })
    .unwrap();
    let shapes = u64::try_from(s.document().unwrap().page(1).unwrap().shapes.len()).unwrap();
    diacraft_doc::work::reset();
    let refused = s.execute("gantt.task", &json!({"action": "scroll_to_start", "ids": [frame]}));
    assert!(refused.is_err(), "a chart of more than 200 tasks is refused: {refused:?}");
    let visits = diacraft_doc::work::finds_visited();
    let linear = 64 * shapes;
    assert!(
        visits <= linear,
        "the read of a chart of {COPIES} more bars on a page of {shapes} shapes visited {visits} shapes looking them up, more than {linear}"
    );
}

/// A Link lines shape whose task number is far below any task's (a file's `User.FromTask` of -1E300) names no task, so it is no link: the chart is read and built again without
/// it, and the reading of the number does not overflow.
#[test]
fn a_link_whose_task_number_is_far_below_zero_is_no_link_and_the_chart_builds_again() {
    let mut s = drawing("metric");
    let frame = drop_at(&mut s, "gantt.gantt-chart-frame", AT);
    let bars = parts(&s, frame).get("gantt.task-bar").unwrap().clone();
    run(&mut s, "gantt.task", json!({"action": "link", "ids": [bars[0], bars[1]]}));
    let line = parts(&s, frame).get("gantt.link-lines").unwrap()[0];
    run(&mut s, "sheet.set_cell", json!({"id": line, "cell": "User.FromTask", "formula": "-1E300"}));
    let bar = parts(&s, frame).get("gantt.task-bar").unwrap()[0];
    let answer = run(&mut s, "gantt.task", json!({"action": "new", "ids": [bar]}));
    assert_eq!(answer["links"], 0, "{answer}");
}

/// `timeline.configure` reads the milestones and intervals tied to the timeline and puts each on its date. A page of a file may tie thousands of them to one timeline,
/// so the work grows with the shapes of the page and not with the shapes times the milestones: each shape is looked up on the page a bounded number of times.
#[test]
fn configuring_a_timeline_of_many_milestones_looks_each_shape_of_the_page_up_a_bounded_number_of_times() {
    const COPIES: u32 = 800;
    let mut s = drawing("metric");
    let t = drop_at(&mut s, "timeline.block-timeline", AT);
    run(&mut s, "timeline.configure", json!({"id": t, "start": "2027-01-01", "finish": "2028-01-01", "scale": "months"}));
    let (bx, ex, y) = (cell(&s, t, "BeginX"), cell(&s, t, "EndX"), cell(&s, t, "BeginY"));
    let k = crate::draw::units_per_inch(s.document().unwrap(), 1);
    let m = drop_at(&mut s, "timeline.diamond-milestone", ((bx + (ex - bx) / 2.0) / k, y / k));
    s.edit("Copies of a milestone", |doc| {
        let at = doc.find_shape(Owner::Page(1), m).unwrap();
        let shape: diacraft_doc::Shape = (**doc.shape(&at).unwrap()).clone();
        let page = crate::draw::page_mut(doc, 1).unwrap();
        for k in 0..COPIES {
            let mut copy = shape.clone();
            copy.id = 100_000 + k;
            page.push_shape(std::sync::Arc::new(copy));
        }
        Ok(())
    })
    .unwrap();
    let mut doc = s.document().unwrap().clone();
    let shapes = u64::try_from(doc.page(1).unwrap().shapes.len()).unwrap();
    let today = crate::schedule::dates::parse("2026-11-28").unwrap();
    diacraft_doc::work::reset();
    crate::schedule::timeline::configure(&mut doc, 1, t, &crate::schedule::timeline::Request::default(), today, 0).unwrap();
    let visits = diacraft_doc::work::finds_visited();
    let linear = 64 * shapes;
    assert!(
        visits <= linear,
        "configuring a timeline of {} milestones on a page of {shapes} shapes visited {visits} shapes looking them up, more than {linear}",
        COPIES + 1
    );
}
