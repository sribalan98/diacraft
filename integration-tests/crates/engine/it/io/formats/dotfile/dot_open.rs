use diacraft_doc::{SectionKey, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::{run, snapshot, support::native_common::Dir};

/// A box on the page: left, bottom, right, top.
type Box4 = [f64; 4];

pub(crate) fn open_graph(source: &str) -> Session {
    let dir = Dir::new();
    let file = dir.path("graph.gv");
    std::fs::write(&file, source).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path":file}));
    s
}

#[test]
fn tiny_node_sizes_stay_positive_in_the_drawing() {
    let s = open_graph(r#"graph { graph [bb="0,0,9,9"]; a [pos="0,0",width="0.000000000001",height="0.000000000001"] }"#);
    let doc = s.document().unwrap();
    for cell in ["Width", "Height", "LocPinX", "LocPinY"] {
        assert!(crate::draw::shapes::edit::num(doc, 1, cell) > 0.0, "{cell}");
    }
}

/// The box of a connector's label on the page: left, bottom, right, top, for a label that stands upright.
fn label_box(doc: &diacraft_doc::Document, id: u32) -> [f64; 4] {
    let block = diacraft_engine::draw::text_block_place(doc, 1, id).unwrap();
    assert!(block.direction.abs() < 1e-6, "the label of {id} stands at {}", block.direction);
    let half = (crate::draw::shapes::edit::num(doc, id, "TxtWidth") / 2.0, 0.1);
    [block.pin.0 - half.0, block.pin.1 - half.1, block.pin.0 + half.0, block.pin.1 + half.1]
}

#[test]
fn parallel_edges_have_separate_paths_and_labels() {
    for direction in ["TB", "LR"] {
        let s = open_graph(&format!(
            "digraph {{ rankdir={direction}; splines=ortho; a -> b [label=\"the first\"]; a -> b [label=\"the second\"]; b -> a [label=\"the way back\"] }}"
        ));
        let doc = s.document().unwrap();
        let routes = [3, 4, 5].map(|id| crate::draw::shapes::edit::route(doc, id));
        let labels = [3, 4, 5].map(|id| label_box(doc, id));
        for (one, other) in [(0, 1), (0, 2), (1, 2)] {
            assert_ne!(routes[one], routes[other]);
            let (a, b) = (labels[one], labels[other]);
            let apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
            assert!(apart, "{direction}: the labels of {one} and {other} are at {a:?} and {b:?}");
        }
        assert_eq!((routes[0].first(), routes[0].last()), (routes[1].first(), routes[1].last()), "{direction}: the same two ends");
        assert_eq!(doc.page(1).unwrap().connects.len(), 6);
        let [width, height] = ["PageWidth", "PageHeight"].map(|cell| page_number(doc, cell));
        for [left, bottom, right, top] in labels {
            assert!(left >= 0.0 && bottom >= 0.0 && right <= width && top <= height, "{direction}: a label leaves the page of {width} by {height}");
        }
    }
}

fn page_number(doc: &diacraft_doc::Document, cell: &str) -> f64 {
    doc.page(1).unwrap().sheet.cell(cell).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// Curves are drawn beside each other too, and an edge with a port is beside one with the same port only.
#[test]
fn only_edges_between_the_same_two_places_are_drawn_beside_each_other() {
    let s = open_graph("digraph { a -> b; b -> a; a:s -> b:n; a -> c; a -> a; a -> a }");
    let doc = s.document().unwrap();
    let held = |id: u32| {
        let shape = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
        shape.sheet.cell("ConFixedCode").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()) == Some(1.0)
    };
    assert_eq!([4, 5, 6, 7, 8, 9].map(held), [false, true, false, false, false, true]);
    assert!(crate::draw::shapes::edit::geometry(doc, 5).iter().any(|row| row.0 == "NURBSTo"), "a curve beside the first");
}

#[test]
fn a_self_loop_leaves_its_node_and_comes_back_from_outside() {
    let s = open_graph("digraph { splines=ortho; a -> a; a -> a }");
    let doc = s.document().unwrap();
    let [x, y, w, h] = ["PinX", "PinY", "Width", "Height"].map(|cell| crate::draw::shapes::edit::num(doc, 1, cell));
    let farthest = [2, 3].map(|id| {
        let route = crate::draw::shapes::edit::route(doc, id);
        assert!(route.len() >= 3, "{route:?}");
        assert!(route.iter().all(|p| (p.0 - x).abs() >= w / 2.0 - 1e-6 || (p.1 - y).abs() >= h / 2.0 - 1e-6), "{route:?}");
        route.iter().map(|p| ((p.0 - x).abs() - w / 2.0).max((p.1 - y).abs() - h / 2.0)).fold(0.0, f64::max)
    });
    assert!(farthest[0] > 0.1 && farthest[1] > farthest[0] + 0.1, "the second loop is round the first: {farthest:?}");
}

#[test]
fn moving_nodes_keeps_loops_outside_and_parallel_edges_apart() {
    let mut s = open_graph("digraph { splines=ortho; a -> b [label=x]; a -> b [label=y]; a -> a [label=loop] }");
    for (id, dy) in [(2, -0.5), (1, 0.25)] {
        run(&mut s, "shape.move", json!({"page": 1, "ids": [id], "dx": 0.0, "dy": dy}));
        let doc = s.document().unwrap();
        let (straight, beside) = (crate::draw::shapes::edit::route(doc, 3), crate::draw::shapes::edit::route(doc, 4));
        assert!(beside.iter().any(|point| (point.0 - straight[0].0).abs() > 0.1), "{beside:?}");
        let round = crate::draw::shapes::edit::route(doc, 5);
        let (start, end) = (round.first().unwrap(), round.last().unwrap());
        assert!(round.iter().any(|p| p.0 > start.0 + 0.1 && p.1 > end.1 + 0.1), "{round:?}");
        for connector in 3..=5 {
            label_box(doc, connector);
        }
    }
}

#[test]
fn dot_open_makes_editable_shapes_glue_and_cubic_geometry() {
    let dir = Dir::new();
    let file = dir.path("placed.gv");
    std::fs::write(
        &file,
        br#"digraph {
          graph [bb="0,0,180,120"]
          node [shape=ellipse,style=filled,fillcolor=blue]
          a [label="One",pos="36,36",width=1,height=0.5]
          b [label=<<B>Two</B>>,pos="144,108",width=1,height=0.5]
          a -> b [label="connects",dir=both,arrowtail=diamond,pos="s,60,46 e,124,99 64,50 80,70 104,90 120,95"]
        }"#,
    )
    .unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "dot");
    assert_eq!(opened["file"]["new_from_import"], true);
    assert!(s.path().is_none());
    assert!(!s.is_dirty());
    let doc = s.document().unwrap();
    assert_eq!(doc.title.as_ref(), "placed");
    let page = doc.page(1).unwrap();
    let label = |index| match page.shapes.get(index).unwrap().text.as_ref().unwrap().parts.first() {
        Some(TextPart::Chars(text)) => text.to_string(),
        other => panic!("missing label: {other:?}"),
    };
    assert_eq!([label(0), label(1), label(2)], ["One", "Two", "connects"]);
    assert_eq!(page.shapes.len(), 3);
    assert_eq!(page.connects.iter().map(|r| (r.from_sheet, r.to_sheet)).collect::<Vec<_>>(), [(3, 1), (3, 2)]);
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("BeginArrow").unwrap().value.as_ref().unwrap().text(), "22");
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "4");
    let geometry = connector.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert!(geometry.rows.iter().any(|row| row.row_type.as_deref() == Some("NURBSTo")));
}

#[test]
fn an_authored_dot_path_stays_visibly_glued_when_its_target_moves() {
    let dir = Dir::new();
    for marker in ["e,124,99 ", ""] {
        let file = dir.path("fixed.gv");
        let input = format!(
            r#"digraph {{
                graph [bb="0,0,180,126"]
                a [pos="36,36",width=1,height=0.5]
                b [pos="144,108",width=1,height=0.5]
                a -> b [pos="s,60,46 {marker}64,50 80,70 104,90 120,95"]
            }}"#,
        );
        std::fs::write(&file, input).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path":file}));
        run(&mut s, "shape.move", json!({"page": 1, "ids": [2], "dx": 0.75, "dy": 0.25}));
        let doc = s.document().unwrap();
        let last = *crate::draw::shapes::edit::route(doc, 3).last().unwrap();
        let glued = (crate::draw::shapes::edit::num(doc, 3, "EndX"), crate::draw::shapes::edit::num(doc, 3, "EndY"));
        // The target's box after the move: 1 by 0.5 inches round the place the file gives it, with the graph's margin of 4 points.
        let (across, up) = (glued.0 - (148.0 / 72.0 + 0.75), glued.1 - (112.0 / 72.0 + 0.25));
        assert!(across.abs() < 0.5 + 1e-6 && up.abs() < 0.25 + 1e-6, "the end at {glued:?} went with the target");
        assert!((last.0 - glued.0).abs() < 1e-6 && (last.1 - glued.1).abs() < 1e-6, "drawn end {last:?} is not glued at {glued:?}");
        assert!(crate::draw::shapes::edit::geometry(doc, 3).iter().any(|row| row.0 == "NURBSTo"), "the authored curve remains");
    }
}

#[test]
fn invalid_dot_leaves_the_current_drawing_unchanged() {
    let dir = Dir::new();
    let file = dir.path("bad.dot");
    std::fs::write(&file, b"digraph { a -- b }").unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    let refusal = s.execute("file.open", &json!({"path":file})).unwrap_err();
    assert!(refusal.to_string().contains("edge operator"));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

#[test]
fn dot_open_lays_out_an_unplaced_undirected_graph_without_arrowheads() {
    let dir = Dir::new();
    let file = dir.path("unplaced.dot");
    std::fs::write(&file, b"graph { rankdir=LR; subgraph cluster_x { a; }; a -- b [arrowhead=normal]; }").unwrap();
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(result["file"]["warning_count"], 1, "{result}");
    let page = s.document().unwrap().page(1).unwrap();
    let pin = |index| page.shapes.get(index).unwrap().sheet.cell("PinX").unwrap().value.as_ref().unwrap().text().parse::<f64>().unwrap();
    assert!(pin(0) < pin(1));
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "0");
    assert_eq!(page.connects.len(), 2);
}

#[test]
fn a_dot_extension_does_not_hide_a_drawing_package() {
    let dir = Dir::new();
    let bytes = crate::support::native_common::vsdx_drawing();
    let file = dir.write("plan.GV", &bytes);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "vsdx");
    assert_eq!(s.document().unwrap().pages.len(), 2);
    assert!(diacraft_engine::dotfile::read_unattended(&bytes, "plan.dot").unwrap().is_none());
}

#[test]
fn a_large_svg_with_a_dot_extension_is_an_svg() {
    let dir = Dir::new();
    let mut svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="8" height="8"/>"#.to_vec();
    svg.resize(5 << 20, b' ');
    svg.extend_from_slice(b"</svg>");
    let file = dir.write("picture.dot", &svg);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "svg");
}

#[test]
fn oversized_dot_is_refused_at_the_file_limit() {
    let dir = Dir::new();
    let file = dir.write("large.gv", b"digraph { a -> b }");
    std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_len(diacraft_dot::MAX_FILE_BYTES as u64 + 1).unwrap();
    let mut s = Session::isolated();
    let err = s.execute("file.open", &json!({"path":file})).unwrap_err();
    assert!(err.to_string().contains(&format!("larger than {} bytes", diacraft_dot::MAX_FILE_BYTES)), "{err}");
}

fn clear(a: Box4, b: Box4) -> bool {
    const TOUCH: f64 = 1.0e-6;
    a[2] <= b[0] + TOUCH || b[2] <= a[0] + TOUCH || a[3] <= b[1] + TOUCH || b[3] <= a[1] + TOUCH
}

/// The box round `points`, grown by `by` on every side.
fn round(points: &[(f64, f64)], by: f64) -> Box4 {
    points
        .iter()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0 - by), b[1].min(p.1 - by), b[2].max(p.0 + by), b[3].max(p.1 + by)])
}

/// The width of the text block of an edge called `label`, with its margins: up and down a page an edge is shorter than such a text, which sets the width then.
fn text_width(label: &str) -> f64 {
    let s = open_graph(&format!("digraph {{ a -> b [label=\"{label}\"] }}"));
    let [text, length] = ["TxtWidth", "Width"].map(|cell| crate::draw::shapes::edit::num(s.document().unwrap(), 3, cell));
    assert!(text > length, "{label} is wider than its edge is long");
    text
}

/// The arrowheads of connector `id`, each with the usual length of a graph's, 10 points, and no wider.
fn line_ends(doc: &diacraft_doc::Document, id: u32) -> Vec<Box4> {
    const LONG: f64 = 10.0 / 72.0;
    let route = crate::draw::shapes::edit::route(doc, id);
    let (&[first, second, ..], &[.., before, last]) = (&route[..], &route[..]) else { panic!("{route:?}") };
    [("BeginArrow", first, second), ("EndArrow", last, before)]
        .into_iter()
        .filter(|(cell, ..)| crate::draw::shapes::edit::num(doc, id, cell) != 0.0)
        .map(|(_, tip, inner)| {
            let (dx, dy) = (inner.0 - tip.0, inner.1 - tip.1);
            let long = dx.hypot(dy);
            let back = (tip.0 + dx / long * LONG, tip.1 + dy / long * LONG);
            round(&[tip, back], 0.0)
        })
        .collect()
}

/// Opens the graph of three nodes in a row with `edges` between the first two, a tail, a head and a label each, and holds every label clear of the nodes, the line ends, the other labels and
/// the lines of the other edges.
#[expect(clippy::cast_precision_loss, reason = "a test label's lines are a small count, exact in f64")]
fn hold_the_labels_clear(direction: &str, edges: &[(&str, &str, &str)]) {
    let body: String = edges.iter().map(|(tail, head, label)| format!("{tail} -> {head} [label=\"{label}\"]; ")).collect();
    let s = open_graph(&format!("digraph {{ rankdir={direction}; splines=ortho; a; b; c; {body} b -> c }}"));
    let doc = s.document().unwrap();
    let nodes = [1, 2, 3].map(|id| {
        let [x, y, w, h] = ["PinX", "PinY", "Width", "Height"].map(|cell| crate::draw::shapes::edit::num(doc, id, cell));
        round(&[(x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0)], 0.0)
    });
    let named: Vec<(u32, Box4)> = (4..)
        .zip(edges)
        .map(|(id, (.., label))| {
            let place = diacraft_engine::draw::text_block_place(doc, 1, id).unwrap();
            assert!(place.direction.abs() < 1e-6);
            let half = (text_width(label) / 2.0, label.split("\\n").count() as f64 * 14.0 / 72.0 / 2.0);
            let pin = place.pin;
            (id, round(&[(pin.0 - half.0, pin.1 - half.1), (pin.0 + half.0, pin.1 + half.1)], 0.0))
        })
        .collect();
    for (id, label) in &named {
        for node in nodes {
            assert!(clear(*label, node), "{direction}: the label of {id} at {label:?} meets the node at {node:?}");
        }
        for (other, beside) in &named {
            for end in line_ends(doc, *other) {
                assert!(clear(*label, end), "{direction}: the label of {id} at {label:?} meets the end of {other} at {end:?}");
            }
            if other != id {
                assert!(clear(*label, *beside), "{direction}: the labels of {id} and {other} meet");
                for leg in crate::draw::shapes::edit::route(doc, *other).windows(2) {
                    assert!(clear(*label, round(leg, 0.0)), "{direction}: the label of {id} at {label:?} is crossed by {other} at {leg:?}");
                }
            }
        }
    }
}

/// The space between ranks is at least what the file asks for, and more where the label of an edge needs it, along the way the ranks go.
#[test]
fn the_space_between_ranks_holds_the_width_of_an_edges_label() {
    for direction in ["LR", "RL"] {
        hold_the_labels_clear(direction, &[("a", "b", "a name wider than the space")]);
    }
}

#[test]
fn the_space_between_ranks_holds_the_lines_of_an_edges_label() {
    for direction in ["TB", "BT"] {
        hold_the_labels_clear(direction, &[("a", "b", "the first line\\nthe second line\\nthe third line")]);
    }
}

#[test]
fn the_space_between_ranks_holds_the_widths_of_labels_beside_each_other() {
    for direction in ["LR", "RL"] {
        hold_the_labels_clear(direction, &[("a", "b", "the first"), ("a", "b", "the second one"), ("b", "a", "the way back")]);
    }
}

#[test]
fn the_space_between_ranks_holds_the_lines_of_labels_beside_each_other() {
    let lines = "the first line\\nthe second line\\nthe third line";
    for direction in ["TB", "BT"] {
        hold_the_labels_clear(direction, &[("a", "b", lines), ("a", "b", "just one line"), ("b", "a", lines)]);
    }
}

/// The spaces the page of `graph` is laid out with, across and up and down.
fn spaces(graph: &str) -> (f64, f64) {
    diacraft_engine::draw::relayout::current(open_graph(graph).document().unwrap(), 1).unwrap().avenue
}

#[test]
fn a_label_that_fits_leaves_the_spaces_as_the_file_asks() {
    assert_eq!(spaces("digraph { a -> b [label=yes] }"), (0.25, 0.5), "a line of the usual size fits the usual space");
    assert_eq!(spaces("digraph { rankdir=LR; ranksep=2; nodesep=0.3; a -> b [label=yes]; a -> b [label=no] }"), (2.0, 0.3));
    assert_eq!(
        spaces("digraph { rankdir=LR; a -> b; a -> a [label=\"a name far wider than the space\"] }"),
        (0.5, 0.25),
        "a loop is between no two ranks"
    );
    let (between, beside) = spaces("digraph { rankdir=LR; nodesep=0.3; a -> b [label=\"a name far wider than the space\"] }");
    assert!(between > text_width("a name far wider than the space") && beside == 0.3, "{between} {beside}");
}

/// Where a page cannot hold the space the labels need, the ranks stand as far apart as the file says. A label no page holds is told as it is for any drawing.
#[test]
fn a_label_no_page_has_room_for_leaves_the_space_to_the_file() {
    let dir = Dir::new();
    let opened = |body: String| {
        let file = dir.path("wide.gv");
        std::fs::write(&file, format!("digraph {{ rankdir=LR; edge [fontsize=1000]; {body} }}")).unwrap();
        let mut s = Session::isolated();
        let told = run(&mut s, "file.open", json!({"path": file}))["imported"]["notes"].clone();
        let doc = s.document().unwrap();
        let apart = crate::draw::shapes::edit::num(doc, 2, "PinX")
            - crate::draw::shapes::edit::num(doc, 1, "PinX")
            - crate::draw::shapes::edit::num(doc, 1, "Width");
        (diacraft_engine::draw::relayout::current(doc, 1).unwrap().avenue.0, apart, page_number(doc, "PageWidth"), told)
    };
    // Every label fits a page, and thirty of them in a row do not.
    let long = "m".repeat(50);
    let (space, apart, width, told) = opened((0..30).map(|at| format!("n{at} -> n{} [label=\"{long}\"]; ", at + 1)).collect());
    assert!(space == 0.5 && (apart - 0.5).abs() < 1e-6, "{space} {apart}");
    assert!(width > 400.0 && width < 10_000.0, "the page is fitted: {width}");
    assert_eq!(told, json!([]));
    let (space, apart, _, told) = opened(format!("a -> b [label=\"{}\"]", "m".repeat(5_000)));
    assert!(space == 0.5 && (apart - 0.5).abs() < 1e-6, "{space} {apart}");
    assert_eq!(
        (told[0]["class"].as_str(), told[0]["count"].as_u64(), told.as_array().unwrap().len()),
        (Some("dot_layout_refused"), Some(1), 1),
        "{told}"
    );
    assert!(told[0]["cases"][0].as_str().unwrap().contains("the drawing would need a page of"), "{told}");
}
