//! Rebuilds of a calendar, Gantt chart, timeline or data graphic refuse in words, and change nothing, when they would delete a member whose `LockDelete` is on.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::protect::protect::lock;
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run, snapshot};

fn name_of(s: &Session, id: u32) -> String {
    let d = s.document().unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let shape = d.shape(&at).unwrap();
    shape
        .name
        .as_deref()
        .filter(|n| !n.is_empty())
        .or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()))
        .map_or_else(|| format!("Sheet.{id}"), str::to_owned)
}

fn refused(s: &mut Session, cmd: &str, params: Value, member: u32) -> String {
    let before = snapshot(s);
    let name = name_of(s, member);
    let why = s.execute(cmd, &params).expect_err(&format!("{cmd} {params} is refused")).to_string();
    assert_eq!(snapshot(s), before, "{cmd}: a refusal changes nothing");
    assert!(why.contains("locked against deletion"), "{cmd}: {why}");
    assert!(why.contains(&name), "{cmd}: {why} does not name {name}");
    why
}

fn child_ids(s: &Session, id: u32) -> Vec<u32> {
    let d = s.document().unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().children.iter().filter(|c| !c.del).map(|c| c.id).collect()
}

fn other_top(s: &Session, except: u32) -> u32 {
    let d = s.document().unwrap();
    d.page(1).unwrap().shapes.iter().find(|shape| !shape.del && shape.id != except).map(|shape| shape.id).expect("another top-level shape")
}

fn chart_part(s: &Session, master: &str) -> u32 {
    let d = s.document().unwrap();
    d.page(1)
        .unwrap()
        .shapes
        .iter()
        .find(|shape| !shape.del && shape.master.and_then(|id| d.master(id)).and_then(|m| m.name.as_deref()).is_some_and(|name| name == master))
        .map(|shape| shape.id)
        .unwrap_or_else(|| panic!("no {master} on the chart"))
}

#[test]
fn calendar_configure_refuses_when_it_would_delete_a_locked_member() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "calendar.month", 4.0, 4.0);
    let member = {
        let d = s.document().unwrap();
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at)
            .unwrap()
            .children
            .iter()
            .find(|c| !c.del && c.master_shape.is_none())
            .map(|c| c.id)
            .expect("a calendar member the build replaces")
    };
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "calendar.configure", json!({"id": id, "month": 2, "year": 2028}), member);
}

#[test]
fn gantt_chart_refuses_when_it_would_delete_a_locked_part() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 4.0, 4.0);
    let member = other_top(&s, frame);
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "gantt.chart", json!({"id": frame, "tasks": 3}), member);
}

#[test]
fn gantt_chart_given_a_part_id_says_no_gantt_chart_frame_and_leaves_locked_members() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 4.0, 4.0);
    let member = other_top(&s, frame);
    lock(&mut s, member, "LockDelete", "1");
    let before = snapshot(&s);
    for part in [chart_part(&s, "Row"), chart_part(&s, "Task bar")] {
        let why = s.execute("gantt.chart", &json!({"id": part, "tasks": 3})).expect_err("gantt.chart given a chart part's id is refused").to_string();
        assert!(why.contains(&format!("shape {part} is no Gantt Chart frame")), "gantt.chart given part {part}: {why}");
        assert_eq!(snapshot(&s), before, "gantt.chart given part {part}: a refusal changes nothing");
    }
    let d = s.document().unwrap();
    assert!(d.find_shape(Owner::Page(1), member).is_some(), "the locked member is still on the page");
}

#[test]
fn gantt_task_refuses_when_it_would_delete_a_locked_part() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 4.0, 4.0);
    let member = other_top(&s, frame);
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "gantt.task", json!({"action": "new", "ids": [frame]}), member);
}

#[test]
fn gantt_shape_menu_refuses_when_it_would_delete_a_locked_part() {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 4.0, 4.0);
    let member = other_top(&s, frame);
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "shape.run_action", json!({"id": frame, "page": 1, "row": "NewTask"}), member);
}

#[test]
fn timeline_configure_refuses_when_it_would_delete_a_locked_mark() {
    let mut s = blank_session();
    let line = drop_shape(&mut s, "timeline.block-timeline", 4.0, 4.0);
    let member = other_top(&s, line);
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "timeline.configure", json!({"id": line, "start": "2027-01-01", "finish": "2027-07-01", "scale": "months"}), member);
}

fn with_progress(s: &mut Session, x: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
    id
}

#[test]
fn data_graphic_remove_refuses_when_it_would_delete_a_locked_member() {
    let mut s = blank_session();
    let host = with_progress(&mut s, 2.0);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [host]}));
    let member = child_ids(&s, host)[0];
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "data_graphic.remove", json!({"ids": [host]}), member);
}

#[test]
fn design_data_graphic_remove_refuses_when_it_would_delete_a_locked_member() {
    let mut s = blank_session();
    let host = with_progress(&mut s, 2.0);
    let said = run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [host]}));
    let graphic = u32::try_from(said["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
    let member = child_ids(&s, graphic)[0];
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "data_graphic.remove", json!({"ids": [host]}), member);
}

#[test]
fn data_graphic_position_refuses_when_it_would_delete_a_locked_member() {
    let mut s = blank_session();
    let first = with_progress(&mut s, 2.0);
    let second = with_progress(&mut s, 6.0);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    assert!(!child_ids(&s, second).is_empty());
    let member = child_ids(&s, first)[0];
    lock(&mut s, member, "LockDelete", "1");
    refused(&mut s, "data_graphic.position", json!({"field": "Progress", "vertical": "above", "ids": [first]}), member);
}

/// A shape that shows a design graphic, locked against deletion: the shape and the graphic.
fn with_locked_design(s: &mut Session) -> (u32, u32) {
    let host = with_progress(s, 2.0);
    let said = run(s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [host]}));
    let graphic = u32::try_from(said["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
    lock(s, graphic, "LockDelete", "1");
    (host, graphic)
}

#[test]
fn data_graphic_apply_refuses_when_it_would_delete_a_locked_design_graphic() {
    let mut s = blank_session();
    let (host, graphic) = with_locked_design(&mut s);
    run(&mut s, "data_graphic.define", json!({"name": "G", "items": [{"type": "text", "field": "{Progress}"}]}));
    refused(&mut s, "data_graphic.apply", json!({"design": "salt-horizon", "ids": [host]}), graphic);
    refused(&mut s, "data_graphic.apply", json!({"graphic": "G", "ids": [host]}), graphic);
}

#[test]
fn shape_delete_refuses_when_it_would_delete_the_locked_design_graphic_of_the_shape() {
    let mut s = blank_session();
    let (host, graphic) = with_locked_design(&mut s);
    refused(&mut s, "shape.delete", json!({"ids": [host]}), graphic);
}

#[test]
fn data_graphic_edit_refuses_when_it_would_delete_a_locked_part_of_a_member_that_stays() {
    let mut s = blank_session();
    let host = with_progress(&mut s, 2.0);
    run(&mut s, "data_graphic.define", json!({"name": "G", "items": [{"type": "text", "field": "{Progress}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "G", "ids": [host]}));
    let member = child_ids(&s, host)[0];
    let part = child_ids(&s, member)[0];
    lock(&mut s, part, "LockDelete", "1");
    refused(&mut s, "data_graphic.edit", json!({"name": "G", "default_position": {"vertical": "top"}}), part);
}
