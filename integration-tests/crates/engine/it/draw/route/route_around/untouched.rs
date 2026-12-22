//! No route a person or a file made changes until an edit moves something at its connector: a drawing saved in each format, opened, edited elsewhere and saved again keeps every
//! route, and a connector whose path is clear keeps its path.

use diacraft_engine::Session;
use serde_json::json;

use super::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

type P = (f64, f64);

/// Boxes P at (1, 4) and Q at (9, 4) joined by K from P's right point to Q's left point; a placeable box W across K's leg, which K went through when it was set never to reroute; a
/// box R far from both, and a connector J from Q to R, whose path is clear.
fn drawing() -> (Session, [u32; 4], [u32; 2]) {
    let mut s = blank_session();
    let p = drop_shape(&mut s, "legacy.rectangle", 1.0, 4.0);
    let q = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let w = drop_shape(&mut s, "legacy.rectangle", 5.0, 7.0);
    let r = drop_shape(&mut s, "legacy.rectangle", 9.0, 1.0);
    let k = id_of(&run(&mut s, "connector.add", json!({"from": {"id": p, "point": 3}, "to": {"id": q, "point": 1}})));
    let j = id_of(&run(&mut s, "connector.add", json!({"from": {"id": q}, "to": {"id": r}})));
    run(&mut s, "shape.set_behavior", json!({"ids": [w], "placement": "route_around"}));
    run(&mut s, "connector.reroute", json!({"ids": [k], "mode": "never"}));
    run(&mut s, "shape.move", json!({"ids": [w], "dx": 0.0, "dy": -3.0}));
    run(&mut s, "connector.reroute", json!({"ids": [k], "mode": "freely"}));
    (s, [p, q, w, r], [k, j])
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

fn routes(s: &Session, ids: [u32; 2]) -> [Vec<P>; 2] {
    ids.map(|id| route(doc(s), id))
}

/// Whether two sets of routes are the same, to a millionth of an inch (a file's units round the last digits).
fn same(a: &[Vec<P>; 2], b: &[Vec<P>; 2]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6))
}

#[test]
fn routes_through_a_shape_stay_through_an_open_an_edit_elsewhere_and_a_save_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, [p, _, w, _], wires) = drawing();
        let made = routes(&s, wires);
        assert!(enters(&made[0], box_of(doc(&s), w)).is_some(), "{ext}: K goes through W: {:?}", made[0]);
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = opened(&path);
        assert!(same(&routes(&back, wires), &made), "{ext}: opening routes nothing");
        // An edit that moves a shape no connector is glued to and that lands on no route.
        let far = drop_shape(&mut back, "legacy.rectangle", 1.0, 9.0);
        run(&mut back, "shape.move", json!({"ids": [far], "dx": 0.5, "dy": 0.0}));
        assert!(same(&routes(&back, wires), &made), "{ext}: an edit elsewhere routes nothing");
        run(&mut back, "file.save", json!({}));
        let again = opened(&path);
        assert!(same(&routes(&again, wires), &made), "{ext}: saved again as it was");
        // An edit at K: its shape P moves, and K, a connector of DiaCraft's, is routed again round W. An ODG drawing keeps no mark of that, and its connectors keep the routes
        // the file gave them.
        run(&mut back, "shape.move", json!({"ids": [p], "dx": 0.0, "dy": 0.25}));
        if ext != "odg" {
            assert!(enters(&route(doc(&back), wires[0]), box_of(doc(&back), w)).is_none(), "{ext}: K goes round W once P moves");
        }
    }
}
