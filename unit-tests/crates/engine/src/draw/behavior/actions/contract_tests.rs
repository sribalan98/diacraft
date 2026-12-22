//! The contract other tasks declare against: which shape a declaration reaches and which dialog a drop asks for.

use serde_json::{Value, json};

use super::own::probes::declared_row_of;
use super::testing::declare;
use super::{Behaviour, Dialog, RowBehaviour, drop_dialog};
use crate::Session;
use crate::stencil::synthetic;

/// The second master of the first synthetic family, a plain polygon of 1 by 0.75 inch.
pub(super) const MASTER: &str = "syn-00.m0001";

pub(super) static RESTORE: [RowBehaviour; 1] = [RowBehaviour { row: "SetDefaultSize", behaviour: Behaviour::RestoreDefaultSize, formula: None }];

pub(super) fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

pub(super) fn blank() -> Session {
    let mut s = Session::new();
    // US units: a blank drawing takes the system's measurement region, and this helper's page measures in inches.
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

pub(super) fn drop(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let out = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    assert!(out.get("opens").is_none(), "a program's drop opens nothing: {out}");
    u32::try_from(out["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_declaration_reaches_the_masters_own_instances_and_no_other_shape() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &RESTORE, Some(Dialog::ShapeData(&["Name"])));
    let mut s = blank();
    let ours = drop(&mut s, MASTER, 3.0, 3.0);
    let other = drop(&mut s, "syn-00.m0002", 5.0, 3.0);
    let plain = drop(&mut s, "rectangle", 7.0, 3.0);
    let doc = s.document().unwrap();
    assert_eq!(drop_dialog(doc, 1, ours), Some(Dialog::ShapeData(&["Name"])));
    assert_eq!(drop_dialog(doc, 1, other), None, "another master");
    assert_eq!(drop_dialog(doc, 1, plain), None, "an ordinary shape asks for no dialog");
    assert_eq!(drop_dialog(doc, 1, 999), None, "a shape that is not there");
    assert_eq!(drop_dialog(doc, 9, ours), None, "a page that is not there");
    assert!(declared_row_of(doc, 1, ours, "setdefaultsize").is_some(), "a row name in any letter case");
    assert!(declared_row_of(doc, 1, ours, "Resize").is_none());
    assert!(declared_row_of(doc, 1, other, "SetDefaultSize").is_none());
    assert!(declared_row_of(doc, 1, plain, "SetDefaultSize").is_none());
}

#[test]
fn a_declaration_ends_with_its_guard() {
    let _catalogue = synthetic::install();
    let mut s = blank();
    let ours = drop(&mut s, MASTER, 3.0, 3.0);
    {
        let _declared = declare(MASTER, &RESTORE, Some(Dialog::LineEnds));
        assert_eq!(drop_dialog(s.document().unwrap(), 1, ours), Some(Dialog::LineEnds));
    }
    assert_eq!(drop_dialog(s.document().unwrap(), 1, ours), None);
}

#[test]
fn a_member_of_a_group_takes_no_declaration_of_the_group_master() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &RESTORE, Some(Dialog::LineEnds));
    let mut s = blank();
    let ours = drop(&mut s, MASTER, 3.0, 3.0);
    let other = drop(&mut s, "rectangle", 5.0, 3.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [ours, other]}))["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    assert_eq!(drop_dialog(doc, 1, group), None, "a group made by hand is no instance");
    assert_eq!(drop_dialog(doc, 1, ours), Some(Dialog::LineEnds), "a master instance in a group keeps its master");
}
