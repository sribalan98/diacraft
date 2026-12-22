//! Pools and lanes: where a diagram puts them, and where a layout does.

use super::*;

const DROP: f64 = 7.2677;

/// The model and the diagram, with more attributes for the shape of the first pool and for the edge.
fn v15(pool: &str, message: &str) -> Opened {
    let model = r#"<bpmn:collaboration id="col"><bpmn:participant id="P1" name="Shop" processRef="p"/><bpmn:participant id="P2" name="Bank"/>
        <bpmn:messageFlow id="m" sourceRef="b" targetRef="P2"/></bpmn:collaboration><bpmn:process id="p"><bpmn:laneSet>
        <bpmn:lane id="L1" name="Sales"><bpmn:flowNodeRef>a</bpmn:flowNodeRef></bpmn:lane><bpmn:lane id="L2" name="Stock"><bpmn:flowNodeRef>b</bpmn:flowNodeRef></bpmn:lane>
        </bpmn:laneSet><bpmn:task id="a"/><bpmn:task id="b"/></bpmn:process>"#;
    let body = [
        shape_with("P1", [50.0, 50.0, 600.0, 250.0], pool),
        shape("L1", [80.0, 50.0, 570.0, 125.0]),
        shape("L2", [80.0, 175.0, 570.0, 125.0]),
        shape("a", [150.0, 72.0, 100.0, 80.0]),
        shape("b", [150.0, 197.0, 100.0, 80.0]),
        shape("P2", [50.0, 350.0, 600.0, 60.0]),
        edge_with("m", &[(200.0, 277.0), (200.0, 350.0)], message),
    ];
    open(&defs(&format!("{model}{}", diagram_of("col", "", &body.concat()))))
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|number| number.as_f64().unwrap()).collect()
}

#[test]
fn v15_a_pool_is_where_the_diagram_puts_it_with_its_lanes() {
    let mut o = v15(r#"isHorizontal="true""#, "");
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[7.25, 4.75]);
    let pools = o.pools();
    assert_eq!(pools.len(), 2);
    let shop = o.of("P1");
    assert_eq!(pools[0]["frame"], shop);
    assert_all_near("the pool", &o.nums("P1", ["PinX", "PinY", "Width", "Height"]), &[3.625, 2.947_916_7, 6.25, 2.604_166_7]);
    assert_eq!((o.text("P1"), o.rows("P1", ["BpmnName"])), ("Shop".to_owned(), strings(["Shop"])));
    let frame = numbers(&pools[0]["rect"]);
    let held = lanes(&pools[0]);
    assert_eq!(held.iter().map(|lane| lane.1.as_str()).collect::<Vec<_>>(), ["Sales", "Stock"]);
    for (at, lane) in pools[0]["lanes"].as_array().unwrap().iter().enumerate() {
        assert_near("a lane's thickness", lane["thickness"].as_f64().unwrap(), 1.302_083_3);
        assert_near("the strip", numbers(&lane["rect"])[0] - frame[0], 0.3125);
        let id = u32::try_from(held[at].0).unwrap();
        assert_eq!(["BpmnPoolName", "BPMNPoolLanes", "BpmnId"].map(|row| o.data(id, row)), ["Shop", "2", ["L1", "L2"][at]]);
    }
    assert_all_near("a", &o.nums("a", ["PinX", "PinY"]), &[2.0625, 3.604_166_7]);
    assert_all_near("b", &o.nums("b", ["PinX", "PinY"]), &[2.0625, 2.302_083_3]);
    assert_eq!((o.members(held[0].0), o.members(held[1].0)), (vec![u64::from(o.of("a"))], vec![u64::from(o.of("b"))]));
    assert_eq!((o.text("P2"), lanes(&pools[1]).into_iter().map(|lane| lane.1).collect::<Vec<_>>()), ("Bank".to_owned(), vec![String::new()]));
    assert_all_near("P2", &o.nums("P2", ["PinY", "Height"]), &[0.8125, 0.625]);
    assert_eq!((o.master(o.of("m")), o.ends("m")), ("Message Flow".to_owned(), o.whole("b", "P2")));
    let ends = o.nums("m", ["BeginX", "BeginY", "EndX", "EndY"]);
    assert_all_near("m", &ends, &[2.0625, 1.885_416_7, 2.0625, 1.125]);
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    o.doc().validate().unwrap();
}

#[test]
fn v16_a_pool_that_is_not_horizontal_has_its_lanes_side_by_side() {
    let mut o = v15(r#"isHorizontal="false""#, "");
    let pools = o.pools();
    assert_eq!((pools[0]["orientation"].as_str(), pools[1]["orientation"].as_str()), (Some("vertical"), Some("horizontal")));
    let boxes: Vec<_> = pools[0]["lanes"].as_array().unwrap().iter().map(|lane| numbers(&lane["rect"])).collect();
    assert!(near(boxes[0][2], boxes[1][0]) && near(boxes[0][1], boxes[1][1]) && near(boxes[0][3], boxes[1][3]), "{boxes:?}");
}

#[test]
fn v37_the_envelope_of_a_message_is_counted() {
    let o = v15(r#"isHorizontal="true""#, r#"messageVisibleKind="initiating""#);
    o.assert_noted("bpmn_message_decorator_dropped", 1, &["m"]);
}

/// One participant `P` of the process `p`, whose body is `body`.
fn shop(body: &str) -> String {
    defs(&format!(
        r#"<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration><bpmn:process id="p">{body}</bpmn:process>"#
    ))
}

#[test]
fn v17_the_innermost_lanes_are_the_pools() {
    let mut o = open(&shop(
        r#"<bpmn:laneSet><bpmn:lane id="L1" name="West"/><bpmn:lane id="L2" name="East"><bpmn:childLaneSet><bpmn:lane id="L2a" name="North"/>
        <bpmn:lane id="L2b" name="South"/></bpmn:childLaneSet></bpmn:lane></bpmn:laneSet><bpmn:task id="a"/>"#,
    ));
    let pools = o.pools();
    assert_eq!(lanes(&pools[0]).into_iter().map(|lane| lane.1).collect::<Vec<_>>(), ["West", "North", "South"]);
    o.assert_noted("bpmn_lane_nesting_flattened", 1, &["East"]);
}

#[test]
fn v26_a_cycle_is_laid_out_in_its_lanes_by_rank() {
    let body = r#"<bpmn:laneSet><bpmn:lane id="L1" name="One"><bpmn:flowNodeRef>a</bpmn:flowNodeRef><bpmn:flowNodeRef>c</bpmn:flowNodeRef></bpmn:lane>
        <bpmn:lane id="L2" name="Two"><bpmn:flowNodeRef>b</bpmn:flowNodeRef></bpmn:lane></bpmn:laneSet><bpmn:task id="a"/><bpmn:task id="b"/><bpmn:task id="c"/>
        <bpmn:sequenceFlow id="f1" sourceRef="a" targetRef="b"/><bpmn:sequenceFlow id="f2" sourceRef="b" targetRef="c"/><bpmn:sequenceFlow id="f3" sourceRef="c" targetRef="a"/>"#;
    for (more, flows) in [("", 3), (r#"<bpmn:sequenceFlow id="f4" sourceRef="a" targetRef="a"/>"#, 4)] {
        let mut o = open(&shop(&format!("{body}{more}")));
        let [a, b, c] = ["a", "b", "c"].map(|of| o.nums(of, ["PinX", "PinY"]));
        assert!(a[0] < b[0] && b[0] < c[0], "{a:?} {b:?} {c:?}");
        let pool = o.pools().remove(0);
        let bands: Vec<_> = pool["lanes"].as_array().unwrap().iter().map(|lane| numbers(&lane["rect"])).collect();
        let within = |at: [f64; 2], band: &[f64]| at[0] > band[0] && at[1] > band[1] && at[0] < band[2] && at[1] < band[3];
        assert!(within(a, &bands[0]) && within(c, &bands[0]) && within(b, &bands[1]), "{bands:?}");
        assert_eq!(o.connectors(), flows);
        if flows == 4 {
            assert_eq!(o.ends("f4"), o.whole("a", "a"));
        }
    }
}

#[test]
fn v41_lanes_with_no_participant_get_a_pool() {
    let mut o = open(&defs(
        r#"<bpmn:process id="p" name="Claims"><bpmn:laneSet><bpmn:lane id="A" name="A"><bpmn:flowNodeRef>a</bpmn:flowNodeRef></bpmn:lane>
        <bpmn:lane id="B" name="B"><bpmn:flowNodeRef>b</bpmn:flowNodeRef></bpmn:lane></bpmn:laneSet><bpmn:task id="a"/><bpmn:task id="b"/></bpmn:process>"#,
    ));
    let pools = o.pools();
    assert_eq!(pools.len(), 1);
    let frame = u32::try_from(pools[0]["frame"].as_u64().unwrap()).unwrap();
    assert_eq!(o.data(frame, "BpmnName"), "Claims");
    assert_eq!(lanes(&pools[0]).into_iter().map(|lane| lane.1).collect::<Vec<_>>(), ["A", "B"]);
    o.assert_noted("bpmn_pool_added", 1, &["p"]);
}

#[test]
fn v42_a_process_with_a_participant_is_laid_out_in_its_one_lane() {
    let collaboration = r#"<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration>"#;
    let mut o = open(&defs(&format!("{V1}{collaboration}")));
    let pools = o.pools();
    assert_eq!((pools.len(), o.text("P")), (1, "Shop".to_owned()));
    let held = lanes(&pools[0]);
    assert_eq!(held.iter().map(|lane| lane.1.as_str()).collect::<Vec<_>>(), [""]);
    let mut members = o.members(held[0].0);
    members.sort_unstable();
    assert_eq!(members, ["s", "t", "e"].map(|of| u64::from(o.of(of))));
    let [s, t, e] = ["s", "t", "e"].map(|of| o.nums(of, ["PinX"])[0]);
    assert!(s < t && t < e, "{s} {t} {e}");
    assert_eq!((o.ends("f1"), o.ends("f2")), (o.whole("s", "t"), o.whole("t", "e")));
    o.assert_noted("bpmn_layout_made", 1, &["no diagram"]);
}

/// Processes without positions stand under each other, each from the same left edge, those with a pool first, and nothing of one is on another.
#[test]
fn processes_stand_under_each_other_with_and_without_a_pool() {
    let process = |id: &str| {
        let flow = format!(r#"<bpmn:sequenceFlow id="{id}f" sourceRef="{id}1" targetRef="{id}2"/>"#);
        format!(r#"<bpmn:process id="{id}"><bpmn:task id="{id}1"/><bpmn:task id="{id}2"/>{flow}</bpmn:process>"#)
    };
    let collaboration = r#"<bpmn:collaboration id="c"><bpmn:participant id="P" name="One" processRef="a"/><bpmn:participant id="Q" name="Two" processRef="c"/></bpmn:collaboration>"#;
    let mut o = open(&defs(&format!("{}{}{}{collaboration}", process("a"), process("b"), process("c"))));
    let pools: Vec<Vec<f64>> = o.pools().iter().map(|pool| numbers(&pool["rect"])).collect();
    let loose = ["b1", "b2"].map(|of| o.nums(of, ["PinX", "PinY", "Width", "Height"]));
    let (high, low) =
        (loose.iter().map(|b| b[1] + b[3] / 2.0).fold(f64::MIN, f64::max), loose.iter().map(|b| b[1] - b[3] / 2.0).fold(f64::MAX, f64::min));
    assert_eq!(pools.len(), 2);
    assert!(pools[0][1] > pools[1][3] && pools[1][1] > high && high > low, "{pools:?} {loose:?}");
    let left = loose.iter().map(|b| b[0] - b[2] / 2.0).fold(f64::MAX, f64::min);
    assert!(near(pools[0][0], left) && near(pools[1][0], left), "{pools:?} {left}");
    for (one, pool) in [("a1", &pools[0]), ("a2", &pools[0]), ("c1", &pools[1]), ("c2", &pools[1])] {
        let [x, y] = o.nums(one, ["PinX", "PinY"]);
        assert!(pool[0] < x && x < pool[2] && pool[1] < y && y < pool[3], "{one} at {x}, {y} in {pool:?}");
    }
}

/// What an event on the edge of an activity leads to comes after the activity, in a pool and without one, and the flow stays glued to the event.
#[test]
fn what_an_event_on_an_activity_leads_to_comes_after_the_activity() {
    let body = r#"<bpmn:startEvent id="s"/><bpmn:task id="a"/><bpmn:task id="b"/><bpmn:boundaryEvent id="late" attachedToRef="b"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>
        <bpmn:task id="c"/><bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="a"/><bpmn:sequenceFlow id="f2" sourceRef="a" targetRef="b"/><bpmn:sequenceFlow id="f3" sourceRef="late" targetRef="c"/>"#;
    // The event leads back to its own activity too, which puts nothing after anything.
    let again = format!(r#"{body}<bpmn:sequenceFlow id="f4" sourceRef="late" targetRef="b"/>"#);
    for o in [body, &again].into_iter().flat_map(|body| [open(&process(body)), open(&shop(body))]) {
        let [a, b, c] = ["a", "b", "c"].map(|of| o.nums(of, ["PinX"])[0]);
        assert!(a < b && b < c, "{a} {b} {c}");
        assert_eq!(o.ends("f3"), o.whole("late", "c"));
        let ([x, y], [bx, by, high]) = (o.nums("late", ["PinX", "PinY"]), o.nums("b", ["PinX", "PinY", "Height"]));
        assert!(near(x, bx) && near(y, by - high / 2.0), "the event stands on its activity: {x}, {y}");
    }
}

/// The length of each pool, the first one first.
fn lengths(o: &mut Opened) -> Vec<f64> {
    o.pools().iter().map(|pool| numbers(&pool["rect"])).map(|rect| rect[2] - rect[0]).collect()
}

/// A pool in which nothing stands is as long as the longest other pool of the page, and at least as long as the Pool master's drop size.
#[test]
fn a_pool_that_holds_nothing_is_as_long_as_the_longest() {
    let least = |found: f64| (found - DROP).abs() < 1.0e-3;
    let mut o =
        open(&defs(r#"<bpmn:collaboration id="c"><bpmn:participant id="A" name="A"/><bpmn:participant id="B" name="B"/></bpmn:collaboration>"#));
    let found = lengths(&mut o);
    assert!(found.len() == 2 && found.iter().all(|length| least(*length)), "{found:?}");
    let message = r#"<bpmn:participant id="Q" name="Bank"/><bpmn:messageFlow id="m" sourceRef="last" targetRef="Q"/>"#;
    let chain = |count: usize| {
        let tasks: String = (1..count).map(|at| format!(r#"<bpmn:task id="t{at}"/>"#)).collect();
        let flows = (1..count).map(|at| {
            let next = if at + 1 == count { "last".to_owned() } else { format!("t{}", at + 1) };
            format!(r#"<bpmn:sequenceFlow id="f{at}" sourceRef="t{at}" targetRef="{next}"/>"#)
        });
        let body = format!(r#"{tasks}<bpmn:task id="last"/>{}"#, flows.collect::<String>());
        shop(&body).replace("</bpmn:collaboration>", &format!("{message}</bpmn:collaboration>"))
    };
    let mut short = open(&chain(2));
    let found = lengths(&mut short);
    assert!(found[0] < DROP - 1.0 && least(found[1]), "a short pool keeps its own length: {found:?}");
    let mut long = open(&chain(12));
    let found = lengths(&mut long);
    assert!(found[0] > DROP + 1.0 && near(found[0], found[1]), "{found:?}");
    let path = crate::draw::shapes::edit::route(long.doc(), long.of("m"));
    assert!(path.iter().all(|at| near(at.0, path[0].0)), "the message goes straight down: {path:?}");
}
