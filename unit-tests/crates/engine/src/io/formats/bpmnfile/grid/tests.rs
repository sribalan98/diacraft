use diacraft_bpmn::model::Drawing;

use super::*;

fn read(body: &str) -> Drawing {
    let text = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><collaboration id="c"><participant id="P" processRef="p"/></collaboration><process id="p">{body}</process></definitions>"#
    );
    diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap()
}

fn overlap(a: &Frame, b: &Frame) -> bool {
    (a.centre.0 - b.centre.0).abs() < (a.size.0 + b.size.0) / 2.0 - 1e-9 && (a.centre.1 - b.centre.1).abs() < (a.size.1 + b.size.1) / 2.0 - 1e-9
}

#[test]
fn steps_at_one_rank_of_a_lane_are_stacked_clear_of_each_other_and_inside_the_lane() {
    let steps = r#"<task id="a"/><exclusiveGateway id="g" name="Is it in stock?"/><task id="x"/><endEvent id="y" name="Done"/><task id="z"/>"#;
    let flows = [("a", "g"), ("g", "x"), ("g", "y"), ("g", "z")].map(|(from, to)| format!(r#"<sequenceFlow sourceRef="{from}" targetRef="{to}"/>"#));
    let drawing = read(&format!("{steps}{}", flows.concat()));
    let page = &drawing.pages[0];
    let made = frames(page);
    let lane = made.pools[0].lane(0).unwrap();
    for (at, node) in made.nodes.iter().enumerate() {
        assert!(node.left() > lane.left() && node.left() + node.size.0 < lane.left() + lane.size.0, "{node:?} in {lane:?}");
        assert!(node.top() < lane.top() && node.top() - node.size.1 > lane.top() - lane.size.1, "{node:?} in {lane:?}");
        assert!(made.nodes[at + 1..].iter().all(|other| !overlap(node, other)), "{:?}", made.nodes);
    }
    let [a, g, x, y, z] = made.nodes[..] else { panic!("five steps") };
    assert!((a.centre.1 - g.centre.1).abs() < 1e-9, "the flow along a lane is level");
    assert!((x.centre.0 - y.centre.0).abs() < 1e-9 && x.centre.1 > y.centre.1 && y.centre.1 > z.centre.1, "in the order of the file");
}

#[test]
fn events_on_one_activity_stand_beside_each_other_on_its_lower_edge() {
    let events = |count: usize| (0..count).map(|_| r#"<boundaryEvent attachedToRef="t"/>"#).collect::<String>();
    for (count, wanted) in [(1, vec![0.0]), (2, vec![-0.25, 0.25]), (3, vec![-0.5, 0.0, 0.5])] {
        let drawing = read(&format!(r#"<task id="t"/>{}"#, events(count)));
        let made = frames(&drawing.pages[0]);
        let task = made.nodes[0];
        let found: Vec<f64> = made.nodes[1..].iter().map(|event| event.centre.0 - task.centre.0).collect();
        assert!(found.iter().zip(&wanted).all(|(a, b)| (a - b).abs() < 1e-9) && found.len() == count, "{found:?}");
        assert!(made.nodes[1..].iter().all(|event| (event.centre.1 - (task.centre.1 - task.size.1 / 2.0)).abs() < 1e-9));
    }
}
