//! Places: a model with no diagram is laid out, and one with a diagram is where it says.

use super::*;
use crate::draw::shapes::edit::{geometry, route};

/// The diagram, the shape of `s` at `x`, and its attributes.
fn v2(x: f64, more: &str) -> String {
    let body = [
        shape("s", [x, 100.0, 36.0, 36.0]),
        shape("t", [200.0, 78.0, 100.0, 80.0]),
        shape("e", [360.0, 200.0, 36.0, 36.0]),
        edge("f1", &[(136.0, 118.0), (200.0, 118.0)]),
        edge("f2", &[(300.0, 118.0), (330.0, 118.0), (330.0, 218.0), (360.0, 218.0)]),
    ];
    defs(&format!("{}{}", V1.replace("bpmn:task", "bpmn:userTask"), diagram_of("p", more, &body.concat())))
}

#[test]
fn v1_a_process_without_a_diagram_is_laid_out_from_left_to_right() {
    let o = open(&defs(V1));
    assert_eq!((o.doc().pages.len(), o.page_shapes(0).len(), o.connectors()), (1, 5, 2));
    let ids: Vec<_> = o.page_shapes(0).iter().map(|shape| o.data(shape.id, "BpmnId")).collect();
    assert_eq!(ids, ["s", "t", "e", "f1", "f2"]);
    assert_eq!(["s", "t", "e", "f1"].map(|of| o.master(o.of(of))), ["Start Event", "Task", "End Event", "Sequence Flow"]);
    assert_eq!(["s", "t", "e"].map(|of| o.text(of)), ["Order in", "Check", ""]);
    assert_eq!(o.rows("s", ["BpmnEventType", "BpmnTriggerOrResult"]), ["Start", "None"]);
    assert_eq!(o.rows("t", ["BpmnTaskType"]), ["None"]);
    assert_eq!(o.rows("e", ["BpmnEventType"]), ["End"]);
    for (flow, from, to) in [("f1", "s", "t"), ("f2", "t", "e")] {
        assert_eq!(o.ends(flow), o.whole(from, to));
        assert_eq!(o.rows(flow, ["BpmnConditionType"]), ["None"]);
        assert!(geometry(o.doc(), o.of(flow)).len() >= 2);
    }
    let [s, t, e] = ["s", "t", "e"].map(|of| o.nums(of, ["PinX", "PinY"]));
    assert!(s[0] < t[0] && t[0] < e[0], "{s:?} {t:?} {e:?}");
    assert!((s[1] - t[1]).abs() < 1.0e-9 && (t[1] - e[1]).abs() < 1.0e-9, "{s:?} {t:?} {e:?}");
    o.assert_noted("bpmn_layout_made", 1, &["no diagram"]);
    assert_eq!(o.classes(), ["bpmn_layout_made"]);
    for id in ["s", "t", "e"] {
        let [x, y, w, h] = o.nums(id, ["PinX", "PinY", "Width", "Height"]);
        assert!(x >= w / 2.0 && y >= h / 2.0 && x + w / 2.0 <= o.page("PageWidth") && y + h / 2.0 <= o.page("PageHeight"), "{id} is on the page");
    }
    o.doc().validate().unwrap();
}

#[test]
fn v2_a_diagram_is_drawn_where_it_says() {
    let o = open(&v2(100.0, ""));
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    o.assert_noted("bpmn_units_used", 1, &["96: no resolution"]);
    assert_all_near("the page", &[o.page("PageWidth"), o.page("PageHeight")], &[4.083_333_3, 2.645_833_3]);
    let places = ["PinX", "PinY", "Width", "Height"];
    assert_all_near("s", &o.nums("s", places), &[0.6875, 1.729_166_7, 0.375, 0.375]);
    assert_all_near("t", &o.nums("t", places), &[2.0625, 1.729_166_7, 1.041_666_7, 0.833_333_3]);
    assert_all_near("e", &o.nums("e", places), &[3.395_833_3, 0.6875, 0.375, 0.375]);
    assert_eq!(o.rows("t", ["BpmnTaskType"]), ["User"]);
    let f1 = [(0.875, 1.729_166_7), (1.541_666_7, 1.729_166_7)];
    let f2 = [(2.583_333_3, 1.729_166_7), (2.895_833_3, 1.729_166_7), (2.895_833_3, 0.6875), (3.208_333_3, 0.6875)];
    for (of, wanted) in [("f1", f1.as_slice()), ("f2", f2.as_slice())] {
        let id = o.of(of);
        let found = route(o.doc(), id);
        assert!(found.len() == wanted.len() && found.iter().zip(wanted).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "{of}: {found:?}");
        let kinds: Vec<_> = geometry(o.doc(), id).into_iter().map(|row| row.0).collect();
        assert!(kinds[0] == "MoveTo" && kinds[1..].iter().all(|kind| kind == "LineTo"), "{kinds:?}");
        assert_near("ConFixedCode", o.num(id, "ConFixedCode"), 3.0);
    }
    assert_eq!((o.ends("f1"), o.ends("f2")), (o.whole("s", "t"), o.whole("t", "e")));
}

#[test]
fn v3_the_units_of_a_diagram_are_the_files_when_they_can_be() {
    let o = open(&v2(100.0, r#"resolution="72""#));
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    o.assert_noted("bpmn_units_used", 1, &["72: resolution"]);
    assert_all_near("t", &o.nums("t", ["Width", "Height"]), &[1.388_888_9, 1.111_111_1]);
    assert_near("PageWidth", o.page("PageWidth"), 5.111_111_1);
    let o = open(&v2(100.0, r#"resolution="0""#));
    assert_eq!(o.classes(), ["bpmn_units_used", "bpmn_resolution_ignored"]);
    o.assert_noted("bpmn_units_used", 1, &["96: resolution not usable"]);
    o.assert_noted("bpmn_resolution_ignored", 1, &["0"]);
    assert_all_near("t", &o.nums("t", ["Width", "Height"]), &[1.041_666_7, 0.833_333_3]);
}

#[test]
fn v18_a_boundary_event_is_where_the_diagram_puts_it_in_front_of_its_activity() {
    let body = r#"<bpmn:boundaryEvent id="b" attachedToRef="t"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:task id="t"/>"#;
    let placed = [shape("t", [100.0, 100.0, 100.0, 80.0]), shape("b", [132.0, 162.0, 36.0, 36.0])].concat();
    let o = open(&defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{}"#, diagram(&placed))));
    let t = o.nums("t", ["PinX", "PinY", "Height"]);
    assert_all_near("t", &t, &[1.020_833_3, 1.104_166_7, 0.833_333_3]);
    assert_near("its bottom edge", t[1] - t[2] / 2.0, 0.6875);
    assert_all_near("b", &o.nums("b", ["PinX", "PinY"]), &[1.020_833_3, 0.6875]);
    assert!(o.of("b") > o.of("t"), "in front of it");
    o.assert_noted("bpmn_boundary_unattached", 1, &["b"]);
}

#[test]
fn v19_each_diagram_is_a_page_of_its_name() {
    let body = r#"<bpmn:startEvent id="s"/><bpmn:subProcess id="sp"><bpmn:task id="x"/></bpmn:subProcess><bpmn:endEvent id="e"/>
        <bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="sp"/><bpmn:sequenceFlow id="f2" sourceRef="sp" targetRef="e"/>"#;
    let main = [
        shape("s", [0.0, 30.0, 36.0, 36.0]),
        shape_with("sp", [100.0, 8.0, 100.0, 80.0], r#"isExpanded="false""#),
        shape("e", [260.0, 30.0, 36.0, 36.0]),
        edge("f1", &[(36.0, 48.0), (100.0, 48.0)]),
        edge("f2", &[(200.0, 48.0), (260.0, 48.0)]),
    ];
    let file = |second: &str| {
        let pages = [
            diagram_of("p", r#"name="Main""#, &main.concat()),
            diagram_of("sp", &format!(r#"name="{second}""#), &shape("x", [0.0, 0.0, 100.0, 80.0])),
        ];
        open(&defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{}"#, pages.concat())))
    };
    let names = |o: &Opened| o.doc().pages.iter().map(|page| page.name.to_string()).collect::<Vec<_>>();
    let o = file("Detail");
    assert_eq!(names(&o), ["Main", "Detail"]);
    assert_eq!(o.master(o.of("sp")), "Sub-Process");
    assert!(o.try_of("x").is_none(), "what is inside is on its own page");
    let detail: Vec<_> = o.page_shapes(1).iter().map(|shape| shape.name.as_deref().unwrap_or_default().to_owned()).collect();
    assert_eq!(detail, ["Task"]);
    assert_eq!(o.noted("bpmn_not_depicted").0, 0);
    let o = file("Main");
    assert_eq!(o.doc().pages.len(), 2);
    assert_eq!(names(&o)[0], "Main");
    assert_ne!(names(&o)[1].to_lowercase(), "main", "a name is given to one page");
}

#[test]
fn v20_what_no_diagram_shows_is_not_drawn_and_is_counted() {
    let placed = [
        shape("s", [100.0, 100.0, 36.0, 36.0]),
        shape("t", [200.0, 78.0, 100.0, 80.0]),
        edge("f1", &[(136.0, 118.0), (200.0, 118.0)]),
        shape("nope", [0.0, 0.0, 10.0, 10.0]),
    ];
    for count in [3, 4] {
        let o = open(&defs(&format!("{V1}{}", diagram(&placed[..count].concat()))));
        assert_eq!((o.page_shapes(0).len(), o.connectors()), (3, 1));
        o.assert_noted("bpmn_not_depicted", 2, &["e", "f2"]);
        assert_eq!(o.noted("bpmn_di_unresolved").0, count as u64 - 3);
    }
}

#[test]
fn v34_a_negative_place_is_a_place() {
    let o = open(&v2(-50.0, ""));
    assert_all_near("s", &o.nums("s", ["PinX"]), &[0.6875]);
    assert_all_near("t", &o.nums("t", ["PinX"]), &[3.625]);
    assert_near("PageWidth", o.page("PageWidth"), 5.645_833_3);
    assert_eq!(o.classes(), ["bpmn_units_used"]);
}

#[test]
fn v35_a_shape_with_no_usable_size_has_its_masters() {
    let o = open(&v2(100.0, "").replace(r#"width="100""#, r#"width="NaN""#));
    let [x, y, w, h] = o.nums("t", ["PinX", "PinY", "Width", "Height"]);
    assert_all_near("the size", &[w, h], &[1.0, 0.75]);
    // Its upper left corner is at the page's point of (200, 78).
    let s = o.nums("s", ["PinX", "PinY"]);
    let at = |x: f64, y: f64| (s[0] + (x - 118.0) / 96.0, s[1] + (118.0 - y) / 96.0);
    let corner = at(200.0, 78.0);
    assert_all_near("the corner", &[x - w / 2.0, y + h / 2.0], &[corner.0, corner.1]);
    o.assert_noted("bpmn_bounds_invalid", 1, &["t"]);
}

#[test]
fn v38_another_programs_settings_are_left_out_and_counted() {
    let plain = open(&v2(100.0, ""));
    let text = v2(100.0, "")
        .replace("<bpmn:definitions ", r#"<bpmn:definitions xmlns:x="urn:vendor" "#)
        .replace(r#"bpmnElement="t" "#, r##"bpmnElement="t" x:colour="#f00" "##)
        .replace(r#"name="Check"/>"#, r#"name="Check"><bpmn:extensionElements><x:prop/></bpmn:extensionElements></bpmn:userTask>"#);
    let o = open(&text);
    assert!(text.contains("x:prop") && text.contains("x:colour"));
    o.assert_noted("bpmn_extension_ignored", 1, &["urn:vendor"]);
    assert_eq!(plain.doc().pages.get(0).unwrap(), o.doc().pages.get(0).unwrap(), "the drawing is the one without them");
}

/// And the same file with no diagram but the one that is left out: what is left has no positions, so it is laid out.
#[test]
fn v39_a_choreography_and_its_diagram_are_counted() {
    let choreography = format!(r#"<bpmn:choreography id="ch"/>{}</bpmn:definitions>"#, diagram_of("ch", "", ""));
    let plain = open(&v2(100.0, ""));
    let o = open(&v2(100.0, "").replace("</bpmn:definitions>", &choreography));
    assert_eq!(plain.doc().pages, o.doc().pages, "the first diagram is drawn on the one page");
    let alone = open(&defs(V1).replace("</bpmn:definitions>", &choreography));
    assert_eq!((alone.doc().pages.len(), alone.page_shapes(0).len()), (1, 5));
    alone.assert_noted("bpmn_layout_made", 1, &["no diagram"]);
    for o in [o, alone] {
        let (count, cases) = o.noted("bpmn_element_unsupported");
        assert!(count >= 1 && cases.contains(&"choreography".to_owned()), "{cases:?}");
    }
}

/// A flow from an activity to itself has two ends that are apart, so that it is drawn with its arrowhead: with a path that ends where it begins, and where DiaCraft makes the path.
#[test]
fn a_flow_from_an_activity_to_itself_has_two_ends() {
    let own = r#"<bpmn:task id="a" name="Try"/><bpmn:sequenceFlow id="f" sourceRef="a" targetRef="a"/>"#;
    let corner = (150.0, 100.0);
    let plane = [shape("a", [100.0, 100.0, 100.0, 80.0]), edge("f", &[corner, (150.0, 60.0), (80.0, 60.0), (80.0, 100.0), corner])].concat();
    let drawn = open(&defs(&format!(r#"<bpmn:process id="p">{own}</bpmn:process>{}"#, diagram(&plane))));
    let pool = r#"<bpmn:collaboration id="c"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration>"#;
    let in_pool = open(&defs(&format!(r#"{pool}<bpmn:process id="p">{own}</bpmn:process>"#)));
    for (of, o) in [("the file's path", drawn), ("a flowchart", open(&process(own))), ("a pool", in_pool)] {
        let path = route(o.doc(), o.of("f"));
        let (first, last) = (path[0], path[path.len() - 1]);
        let gap = (last.0 - first.0).hypot(last.1 - first.1);
        assert!(gap > 1.0e-5 && path.len() > 3, "{of}: {path:?}");
        assert_eq!(o.ends("f"), o.whole("a", "a"), "{of}");
    }
}

/// A line that meets another line, and one that a loop makes, where the diagram gives no path: each ends where its other end is drawn.
#[test]
fn the_end_of_a_line_on_another_line_is_at_the_middle_of_it() {
    let body = r#"<bpmn:task id="a"/><bpmn:task id="b"/><bpmn:textAnnotation id="n"><bpmn:text>Why</bpmn:text></bpmn:textAnnotation>
        <bpmn:sequenceFlow id="f" sourceRef="a" targetRef="b"/><bpmn:association id="g" sourceRef="n" targetRef="f"/>"#;
    let o = open(&process(body));
    let path = route(o.doc(), o.of("f"));
    let end = o.nums("g", ["EndX", "EndY"]);
    let on_path = path.windows(2).any(|leg| {
        let (a, b) = (leg[0], leg[1]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        length > 0.0 && ((a.0 - end[0]).hypot(a.1 - end[1]) + (b.0 - end[0]).hypot(b.1 - end[1]) - length).abs() < 1.0e-6
    });
    assert!(on_path, "{end:?} is not on {path:?}");
    assert_eq!(o.ends("g"), [("BeginX".to_owned(), o.of("n"), 3)]);
    o.assert_noted("bpmn_end_unglued", 1, &["g"]);
}

/// For a model with no diagram: half an inch of white space stands round what is drawn, on every side, as it does for one that has a diagram. Fitting the page to the drawing, which
/// keeps the page's quarter inch margins, takes a quarter of an inch from each side.
#[test]
fn a_model_with_no_diagram_has_half_an_inch_of_white_space_on_every_side() {
    let pool = r#"<bpmn:collaboration id="c"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration>"#;
    for (of, text) in [("a flowchart", defs(V1)), ("a pool", defs(&format!("{pool}{V1}")))] {
        let mut o = open(&text);
        let held = |o: &Opened| (o.nums("t", ["PinX", "PinY"]), [o.page("PageWidth"), o.page("PageHeight")]);
        let (pin, page) = held(&o);
        run(&mut o.s, "page.fit_to_drawing", json!({}));
        let (fitted_pin, fitted_page) = held(&o);
        for axis in 0..2 {
            let gone = (pin[axis] - fitted_pin[axis], page[axis] - fitted_page[axis]);
            assert!((gone.0 - 0.25).abs() < 1.0e-6 && (gone.1 - 0.5).abs() < 1.0e-6, "{of}: {gone:?} on axis {axis}, from the page {page:?}");
        }
    }
}
