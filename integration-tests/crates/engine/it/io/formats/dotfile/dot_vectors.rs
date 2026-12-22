//! The drawing a DOT file opens as: the test vectors of that end in shapes, cells and glue. The reader's own tests (`crates/dot`) hold the language and the values.

use diacraft_doc::{Document, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{geometry, route};
use crate::support::native_common::Dir;
use crate::support::opened::{Opened, assert_near, assert_white_space, near};
use crate::{run, snapshot};

fn open_bytes(bytes: &[u8]) -> Opened {
    Opened::file("graph.gv", bytes)
}

fn open(text: &str) -> Opened {
    open_bytes(text.as_bytes())
}

#[test]
fn v1_two_nodes_and_an_edge_are_laid_out_down_a_page_fitted_round_them() {
    let o = open("digraph { a -> b }");
    let (a, b, edge) = (o.node("a"), o.node("b"), o.connectors()[0]);
    assert_eq!((a, b, edge), (1, 2, 3));
    assert_eq!(o.doc().pages.len(), 1);
    for id in [a, b] {
        assert_eq!((o.num(id, "Width"), o.num(id, "Height")), (0.75, 0.5));
        assert_eq!((o.text_cell(id, "LineColor"), o.num(id, "LinePattern"), o.num(id, "FillPattern")), ("#000000".to_owned(), 1.0, 0.0));
        assert_near("LineWeight", o.num(id, "LineWeight"), 1.0 / 72.0);
        assert_eq!((o.letter(id, "Font"), o.letter(id, "Color"), o.letter(id, "Style")), ("Times".to_owned(), "#000000".to_owned(), "0".to_owned()));
        assert_near("Size", o.letter(id, "Size").parse().unwrap(), 14.0 / 72.0);
    }
    assert_eq!(o.paragraphs(a), [("1".to_owned(), "a".to_owned())]);
    assert_eq!(o.glue(), [(edge, "BeginX".to_owned(), a, 3), (edge, "EndX".to_owned(), b, 3)]);
    assert_eq!(["EndArrow", "BeginArrow", "EndArrowSize"].map(|cell| o.num(edge, cell)), [4.0, 0.0, 4.0]);
    assert_near("LineWeight", o.num(edge, "LineWeight"), 1.0 / 72.0);
    assert!(o.shape(edge).text.is_none());
    assert_near("a above b", o.num(a, "PinX"), o.num(b, "PinX"));
    assert!(o.num(a, "PinY") - o.num(b, "PinY") >= 1.0 - 1.0e-9);
    let (low, high) = (o.bounds(b), o.bounds(a));
    assert!(low[0] >= 0.0 && low[1] >= 0.0 && high[2] <= o.page("PageWidth") && high[3] <= o.page("PageHeight"));
    assert!(o.page("PageWidth") < 2.0 && o.page("PageHeight") < 3.0, "the page is fitted round the two");
    assert_eq!(o.result["imported"]["notes"], json!([]));
    assert!(!o.s.is_dirty() && o.s.path().is_none());
    o.doc().validate().unwrap();
}

#[test]
fn v3_a_layout_is_kept_to_the_point() {
    let o = open(
        "digraph {
          graph [bb=\"0,0,144,108\"];
          a [pos=\"36,90\", width=1, height=0.5];
          b [pos=\"108,18\", width=0.75, height=0.5, shape=box];
          a -> b [pos=\"e,99,36.1 45,72 63,60 81,48 92,40\"];
        }",
    );
    assert_near("PageWidth", o.page("PageWidth"), 152.0 / 72.0);
    assert_near("PageHeight", o.page("PageHeight"), 116.0 / 72.0);
    let (a, b, edge) = (o.node("a"), o.node("b"), o.connectors()[0]);
    for (id, x, y, w) in [(a, 0.555_556, 1.305_556, 1.0), (b, 1.555_556, 0.305_556, 0.75)] {
        assert_near("PinX", o.num(id, "PinX"), x);
        assert_near("PinY", o.num(id, "PinY"), y);
        assert_eq!((o.num(id, "Width"), o.num(id, "Height")), (w, 0.5));
    }
    assert_eq!(geometry(o.doc(), a)[0].0, "Ellipse");
    assert_eq!(geometry(o.doc(), b).len(), 5);
    for (cell, wanted) in [("BeginX", 0.680_556), ("BeginY", 1.055_556), ("EndX", 1.430_556), ("EndY", 0.556_944)] {
        assert_near(cell, o.num(edge, cell), wanted);
    }
    let drawn: Vec<_> = geometry(o.doc(), edge).into_iter().map(|row| row.0).collect();
    assert_eq!(drawn, ["MoveTo", "NURBSTo", "LineTo"]);
    let corners = route(o.doc(), edge);
    let wanted = [(0.680_556, 1.055_556), (1.333_333, 0.611_111), (1.430_556, 0.556_944)];
    assert!(corners.iter().zip(wanted).all(|(found, wanted)| near(found.0, wanted.0) && near(found.1, wanted.1)), "{corners:?}");
    assert_eq!(
        (control_points(&o, edge), o.num(edge, "ConFixedCode"), o.num(edge, "EndArrow")),
        (vec![(0.930_556, 0.888_889), (1.180_556, 0.722_222)], 3.0, 4.0)
    );
    assert_eq!(o.glue(), [(edge, "BeginX".to_owned(), a, 3), (edge, "EndX".to_owned(), b, 3)]);
    assert_eq!(o.result["imported"]["notes"], json!([]));
}

/// The control points of the curves connector `id` draws, on the page, to six places.
fn control_points(o: &Opened, id: u32) -> Vec<(f64, f64)> {
    let (x, y, angle) = (o.num(id, "BeginX"), o.num(id, "BeginY"), o.num(id, "Angle"));
    let section = o.shape(id).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    let six = |n: f64| (n * 1.0e6).round() / 1.0e6;
    let mut found = Vec::new();
    for row in section.rows.iter().filter(|row| row.row_type.as_deref() == Some("NURBSTo")) {
        let text = row.cells.get("E").unwrap().value.as_ref().unwrap().text().to_owned();
        let numbers: Vec<f64> = text.trim_start_matches("NURBS(").trim_end_matches(')').split(',').map(|n| n.parse().unwrap()).collect();
        for at in [4, 8] {
            let (lx, ly) = (numbers[at], numbers[at + 1]);
            found.push((six(x + lx * angle.cos() - ly * angle.sin()), six(y + lx * angle.sin() + ly * angle.cos())));
        }
    }
    found
}

#[test]
fn v4_the_arrows_of_both_ends_start_and_end_the_path() {
    for ends in ["e,162,20 s,38,20", "s,38,20 e,162,20"] {
        let o = open(&format!(
            "digraph {{ graph [bb=\"0,0,200,40\"]; a [pos=\"20,20\", width=0.5, height=0.5]; b [pos=\"180,20\", width=0.5, height=0.5];
                a -> b [dir=both, pos=\"{ends} 48,20 80,20 120,20 152,20\"] }}"
        ));
        assert_near("PageWidth", o.page("PageWidth"), 208.0 / 72.0);
        assert_near("PageHeight", o.page("PageHeight"), 48.0 / 72.0);
        let edge = o.connectors()[0];
        for (cell, wanted) in
            [("BeginX", 0.583_333), ("BeginY", 0.333_333), ("EndX", 2.305_556), ("EndY", 0.333_333), ("BeginArrow", 4.0), ("EndArrow", 4.0)]
        {
            assert_near(cell, o.num(edge, cell), wanted);
        }
        let rows: Vec<_> = geometry(o.doc(), edge).into_iter().map(|row| row.0).collect();
        assert_eq!(rows, ["MoveTo", "LineTo", "NURBSTo", "LineTo"]);
        let corners = route(o.doc(), edge);
        assert!(near(corners[1].0, 0.722_222) && near(corners[2].0, 2.166_667), "{corners:?}");
    }
}

#[test]
fn v5_a_path_that_is_none_is_routed_and_the_first_of_several_is_kept() {
    let o = open(
        "digraph { graph [bb=\"0,0,144,108\"]; a [pos=\"36,90\", width=1, height=0.5]; b [pos=\"108,18\", width=0.75, height=0.5, shape=box];
            a -> b [pos=\"45,72 63,60 81,48 92,40;45,70 60,60 80,50 92,42\"]; a -> b [pos=\"45,72 63,60 81,48 92,40 95,38\"];
            a -> b [pos=\"45,72 63,60 81,48 nan,40\"] }",
    );
    let edges = o.connectors();
    assert_near("the first path's end", o.num(edges[0], "EndX"), 96.0 / 72.0);
    assert_eq!(o.num(edges[0], "ConFixedCode"), 3.0);
    for edge in &edges[1..] {
        assert_eq!(["ShapeRouteStyle", "ConLineRouteExt"].map(|cell| o.num(*edge, cell)), [1.0, 2.0]);
        assert_ne!(o.text_cell(*edge, "ConFixedCode"), "3", "its route follows its shapes");
        assert!(geometry(o.doc(), *edge).len() >= 2);
    }
    assert_eq!((o.count("dot_edge_path_extra"), o.count("dot_edge_path_invalid")), (1, 2));
    assert_near("a stays", o.num(o.node("a"), "PinX"), 40.0 / 72.0);
}

/// A loop goes round a corner of its node, whichever node it is and whichever of its ends has a port.
#[test]
fn a_loop_goes_round_its_node_wherever_the_layout_puts_it() {
    let o = open("digraph { a -> b; b -> b; b -> c; c:s -> c; c -> c:e; c -> c:n }");
    let edges = o.connectors();
    let end = |id: u32, cells: [&str; 2]| (o.num(id, cells[0]), o.num(id, cells[1]));
    for (edge, node) in [(1, "b"), (3, "c"), (4, "c"), (5, "c")] {
        let (id, [left, bottom, right, top]) = (edges[edge], o.bounds(o.node(node)));
        let middles = [(right, (bottom + top) / 2.0), ((left + right) / 2.0, top), (left, (bottom + top) / 2.0), ((left + right) / 2.0, bottom)];
        let sides = [["BeginX", "BeginY"], ["EndX", "EndY"]].map(|cells| {
            let at = end(id, cells);
            middles.iter().position(|side| (side.0 - at.0).hypot(side.1 - at.1) < 1e-6)
        });
        assert!(sides[0].is_some() && sides[1].is_some() && sides[0] != sides[1], "edge {edge} joins the sides {sides:?}");
        assert!(geometry(o.doc(), id).len() >= 2, "edge {edge}");
        if edge == 1 {
            assert_eq!(sides, [Some(0), Some(1)], "from the right to the top");
        }
    }
}

/// The label of an edge is upright whichever way the edge goes and however it is drawn.
#[test]
fn the_text_of_an_edge_is_upright_both_ways() {
    for routes in ["", "splines=ortho;", "splines=line;"] {
        for direction in ["TB", "LR", "BT", "RL"] {
            let o = open(&format!(
                "digraph {{ {routes} rankdir={direction}; a -> b [label=there]; c -> b [label=here]; b -> a [label=back]; c -> c [label=round] }}"
            ));
            for id in o.connectors() {
                let block = diacraft_engine::draw::text_block_place(o.doc(), 1, id).unwrap();
                assert!(block.direction.abs() < 1e-6, "{routes} {direction}: the text of {id} stands at {}", block.direction);
            }
        }
    }
}

/// The label of an edge that keeps the file's path stands upright, at the place the file gives it, or half way along the path on a ground that covers the line.
#[test]
fn a_label_on_a_path_of_the_file_is_upright_at_its_place() {
    let o = open(
        "digraph { graph [bb=\"0,0,216,108\"]; a [pos=\"36,90\"]; b [pos=\"180,18\"]; edge [pos=\"36,72 84,72 132,36 180,36\"];
            a -> b [label=placed, lp=\"120,80\"]; a -> b [label=middle]; b -> a [label=lost, lp=\"here\", pos=\"s,180,36 180,36 132,36 84,72 36,72\"]; a -> b }",
    );
    let [placed, middle, lost, bare] = o.connectors()[..] else { panic!("four edges") };
    let block = |id: u32| diacraft_engine::draw::text_block_place(o.doc(), 1, id).unwrap();
    // The page starts 4 points left of and below the graph's box.
    for (id, (x, y)) in [(placed, (124.0, 84.0)), (middle, (112.0, 58.0)), (lost, (112.0, 58.0))] {
        let found = block(id);
        assert!((found.pin.0 - x / 72.0).abs() < 1e-3 && (found.pin.1 - y / 72.0).abs() < 1e-3, "{id}: {:?}", found.pin);
        assert!(found.direction.abs() < 1e-6, "{id} stands at {}", found.direction);
    }
    let ground = |id: u32| o.shape(id).sheet.cell("TextBkgnd").map(|cell| cell.value.as_ref().unwrap().text().to_owned());
    assert_eq!([placed, middle, lost, bare].map(ground), [None, Some("#FFFFFF".to_owned()), Some("#FFFFFF".to_owned()), None]);
    assert_eq!(o.count("dot_value_invalid"), 1, "a place that is no point");
}

/// A name shown as a label has the line ends of a label, and is the shape's name as it is written.
#[test]
fn a_name_shown_as_a_label_has_its_lines() {
    let o = open(r#"digraph { "Read the\nfile" -> "left\lright\r" [label="\T"]; n [label="\N"]; "a\nb" [label="\N"]; "c\nd" [label="(\N)"] }"#);
    let centred = |lines: &[&str]| lines.iter().map(|line| ("1".to_owned(), (*line).to_owned())).collect::<Vec<_>>();
    assert_eq!(o.paragraphs(o.node(r"Read the\nfile")), centred(&["Read the", "file"]));
    assert_eq!(o.paragraphs(o.node(r"left\lright\r")), [("0".to_owned(), "left".to_owned()), ("2".to_owned(), "right".to_owned())]);
    assert_eq!(o.paragraphs(o.node("n")), centred(&["n"]));
    assert_eq!(o.paragraphs(o.node(r"a\nb")), centred(&["a", "b"]), "a label that is the name and nothing else shows the name");
    assert_eq!(o.paragraphs(o.node(r"c\nd")), centred(&[r"(c\nd)"]), "inside a label the name keeps its characters");
    assert_eq!(o.paragraphs(o.connectors()[0]), centred(&[r"Read the\nfile"]));
}

#[test]
fn v6_a_graph_placed_in_part_is_laid_out_whole() {
    let box_ = "graph [bb=\"0,0,144,108\"];";
    let o = open(&format!("digraph {{ {box_} a [pos=\"36,90\"]; b }}"));
    assert_eq!(o.count("dot_layout_partial"), 1);
    let (a, b) = (o.bounds(o.node("a")), o.bounds(o.node("b")));
    assert!(a[2] <= b[0] || b[2] <= a[0] || a[1] >= b[3] || b[1] >= a[3], "the two do not overlap: {a:?} {b:?}");
    let unboxed = open("digraph { a [pos=\"36,90\"]; b }");
    assert_eq!(unboxed.result["imported"]["notes"], json!([]));
    assert_eq!(unboxed.bounds(1), a, "the same layout");
}

#[test]
fn v7_v8_a_chain_and_its_sets_make_their_connectors_in_order() {
    let o = open("digraph { a -> b -> c [color=red, style=dashed] }");
    assert_eq!((o.nodes().len(), o.connectors().len()), (3, 2));
    for edge in o.connectors() {
        assert_eq!((o.text_cell(edge, "LineColor"), o.num(edge, "LinePattern")), ("#FF0000".to_owned(), 2.0));
    }
    let o = open("digraph { {a b} -> {c d}; e, f -> g; subgraph s { h } -> i }");
    let names: Vec<_> = o.shapes().take(9).map(|shape| shape.name.as_deref().unwrap().to_owned()).collect();
    assert_eq!(names, ["a", "b", "c", "d", "e", "f", "g", "h", "i"]);
    let pairs: Vec<_> = o.glue().chunks(2).map(|ends| (ends[0].2, ends[1].2)).collect();
    assert_eq!(pairs, [(1, 3), (1, 4), (2, 3), (2, 4), (5, 7), (6, 7), (8, 9)]);
}

#[test]
fn v11_v12_v13_labels_are_paragraphs_with_their_side() {
    let p = |side: u8, text: &str| (side.to_string(), text.to_owned());
    let o = open(
        "digraph { h [shape=plaintext, label=<<B>Bold</B> &amp; <I>it</I><BR ALIGN=\"LEFT\"/>next &#946;>];
            t [shape=none, label=<<TABLE><TR><TD>x</TD><TD>y</TD></TR><TR><TD></TD><TD>z<BR/>w</TD></TR></TABLE>>] }",
    );
    assert_eq!(o.paragraphs(o.node("h")), [p(0, "Bold & it"), p(1, "next \u{3b2}")]);
    assert_eq!((o.num(o.node("h"), "LinePattern"), o.num(o.node("h"), "FillPattern")), (0.0, 0.0));
    assert_eq!(o.paragraphs(o.node("t")), [p(1, "x"), p(1, "y"), p(1, "z"), p(1, "w")]);
    assert_eq!(o.count("dot_label_html_as_text"), 2);
    let o = open(
        r#"digraph { r [shape=record, label="<f0> left|<f1> mid\ dle|{ a | <p> b }"]; m [shape=Mrecord, label="one"]; r:f1 -> m; r:p:s -> m:n }"#,
    );
    assert_eq!(o.paragraphs(1), [p(1, "left"), p(1, "mid dle"), p(1, "a"), p(1, "b")]);
    assert_near("Rounding", o.num(2, "Rounding"), 0.125);
    assert_eq!((o.num(2, "Width"), o.num(2, "Height")), (0.75, 0.5));
    assert!(o.num(1, "Height") > 0.8, "the record grows round its four lines");
    let parts: Vec<_> = o.glue().iter().map(|glue| (glue.2, glue.3)).collect();
    assert_eq!(parts, [(1, 3), (2, 3), (1, 3), (2, 100)]);
    assert_eq!((o.count("dot_port_unsupported"), o.count("dot_label_record_as_text")), (2, 2));
    let o =
        open(r#"digraph G { n1 [label="\N in \G\lsecond\rthird"]; n1 -> n2 [label="\E: \T to \H"]; n3 [label="a\\b \q end\l"]; n4 [label="\L"] }"#);
    assert_eq!(o.paragraphs(1), [p(0, "n1 in G"), p(2, "second"), p(1, "third")]);
    assert_eq!(o.paragraphs(2), [p(1, "n2")]);
    assert_eq!(o.paragraphs(3), [p(0, r"a\b q end")]);
    assert!(o.shape(4).text.is_none());
    assert_eq!(o.paragraphs(5), [p(1, "n1->n2: n1 to n2")]);
}

/// The cells.
#[test]
fn v16_v17_colours_fills_and_lines_are_cells() {
    let o = open(
        r##"graph { c1 [color="#ff000080"] c10 [color=transparent] f1 [style=filled] f3 [style=filled, color=blue, fillcolor="#ffff0000"] f5 [style=bold]
            f7 [penwidth=0] f9 [shape=box, style="rounded,filled,diagonals"] hid [style=invis] t [fontcolor=transparent] }"##,
    );
    let at = |name: &str| o.node(name);
    assert_eq!(o.text_cell(at("c1"), "LineColor"), "#FF0000");
    assert_near("LineColorTrans", o.num(at("c1"), "LineColorTrans"), 0.498);
    assert_eq!(o.num(at("c10"), "LinePattern"), 0.0);
    assert_eq!((o.num(at("f1"), "FillPattern"), o.text_cell(at("f1"), "FillForegnd")), (1.0, "#D3D3D3".to_owned()));
    assert_eq!((o.text_cell(at("f3"), "FillForegnd"), o.num(at("f3"), "FillForegndTrans")), ("#FFFF00".to_owned(), 1.0));
    assert_near("bold", o.num(at("f5"), "LineWeight"), 2.0 / 72.0);
    assert_eq!(o.num(at("f7"), "LinePattern"), 0.0);
    assert_near("Rounding", o.num(at("f9"), "Rounding"), 0.125);
    assert_eq!(["LinePattern", "FillPattern", "HideText"].map(|cell| o.num(at("hid"), cell)), [0.0, 0.0, 1.0]);
    assert_eq!((o.letter(at("t"), "Color"), o.letter(at("t"), "ColorTrans")), ("#000000".to_owned(), "1".to_owned()));
    assert_eq!(o.count("dot_style_unsupported"), 1);
}

/// The outlines, and the four connection points of every shape.
#[test]
fn v18_every_shape_has_its_outline_and_four_connection_points() {
    let o = open(
        "graph { node [label=\"\"]; b1 [shape=box] e1 [shape=oval] ci [shape=circle] cb [shape=circle, width=1, height=2] di [shape=diamond] hx [shape=hexagon] }",
    );
    for (name, w, h) in [("b1", 0.75, 0.5), ("e1", 0.75, 0.5), ("ci", 0.5, 0.5), ("cb", 2.0, 2.0), ("di", 0.75, 0.5), ("hx", 0.75, 0.5)] {
        let id = o.node(name);
        assert_eq!((o.num(id, "Width"), o.num(id, "Height")), (w, h), "{name}");
        let section = o.shape(id).sheet.section(&SectionKey::new("Connection", None)).unwrap();
        let at = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).unwrap().value.as_ref().unwrap().number().unwrap();
        let points: Vec<_> = section.rows.iter().map(|row| (row.ix.unwrap(), at(row, "X") / w, at(row, "Y") / h)).collect();
        assert_eq!(points, [(0, 0.5, 1.0), (1, 0.0, 0.5), (2, 0.5, 0.0), (3, 1.0, 0.5)], "{name}");
    }
    let corners = |name: &str| geometry(o.doc(), o.node(name)).into_iter().map(|(_, x, y)| (x, y)).collect::<Vec<_>>();
    assert_eq!(corners("di"), [(0.375, 0.0), (0.75, 0.25), (0.375, 0.5), (0.0, 0.25), (0.375, 0.0)]);
    assert_eq!(corners("hx"), corners("b1"));
    assert_eq!(corners("b1"), [(0.0, 0.0), (0.75, 0.0), (0.75, 0.5), (0.0, 0.5), (0.0, 0.0)]);
    assert_eq!(o.count("dot_shape_approximated"), 1);
}

#[test]
fn v19_compass_points_are_glued_to_and_corners_are_added_once() {
    let o = open("digraph { a:n -> b:se; a:w -> b:c; a:_ -> b; a -> b:ne; a -> b:se }");
    let parts: Vec<_> = o.glue().iter().map(|glue| glue.3).collect();
    assert_eq!(parts, [100, 104, 101, 3, 3, 3, 3, 105, 3, 104]);
    let b = o.node("b");
    let [left, bottom, right, top] = o.bounds(b);
    let edges = o.connectors();
    for (edge, corner) in [(edges[0], (right, bottom)), (edges[3], (right, top))] {
        assert_near("the corner across", o.num(edge, "EndX"), corner.0);
        assert_near("the corner up", o.num(edge, "EndY"), corner.1);
    }
    let middle = (left + right) / 2.0;
    assert!(o.num(edges[0], "BeginY") > o.bounds(o.node("a"))[1] && middle.is_finite());
    assert_eq!(o.shape(b).sheet.section(&SectionKey::new("Connection", None)).unwrap().rows.len(), 6);
    assert_eq!(o.count("dot_port_unsupported"), 0);
}

#[test]
fn v21_the_length_of_a_mark_is_the_nearest_class() {
    let o = open("digraph { a -> b [arrowsize=1]; a -> b [arrowsize=2]; a -> b [arrowsize=0.5]; a -> b [arrowsize=1, penwidth=3] }");
    let sizes: Vec<_> = o.connectors().into_iter().map(|edge| o.num(edge, "EndArrowSize")).collect();
    assert_eq!(sizes, [4.0, 5.0, 0.0, 1.0]);
}

/// The fonts.
#[test]
fn v22_a_font_is_a_family_and_a_style() {
    let o = open("graph { t2 [fontname=\"Helvetica-BoldOblique\"] t6 [fontname=\"Comic Sans MS\", fontsize=\"30pt\"] }");
    assert_eq!((o.letter(1, "Font"), o.letter(1, "Style")), ("Helvetica".to_owned(), "3".to_owned()));
    assert_eq!((o.letter(2, "Font"), o.letter(2, "Style")), ("Comic Sans MS".to_owned(), "0".to_owned()));
    assert_near("Size", o.letter(2, "Size").parse().unwrap(), 30.0 / 72.0);
    assert_eq!(o.doc().fonts.iter().map(|face| face.name_u.as_ref()).collect::<Vec<_>>(), ["Comic Sans MS", "Helvetica"]);
}

/// What the person is told.
#[test]
fn v23_v24_the_card_says_what_was_left_out() {
    let o = open("digraph { subgraph cluster_x { a b } subgraph y { cluster=true; c } subgraph z { d } }");
    assert_eq!(o.shapes().count(), 4);
    assert_eq!(o.result["imported"]["notes"], json!([{"class": "dot_clusters_unframed", "count": 2, "cases": ["cluster_x", "y"]}]));
    assert_eq!(o.result["file"]["warnings"], json!(["2 clusters are drawn without their frames (cluster_x, y)."]));
    assert_eq!((o.result["file"]["variant"].as_str(), o.result["file"]["warning_count"].as_u64()), (Some("dot"), Some(2)));
}

#[test]
fn v25_ranks_go_the_way_the_graph_says_with_its_spaces() {
    let o = open("digraph { rankdir=LR; nodesep=0.4; ranksep=1; a -> b -> c }");
    let boxes = ["a", "b", "c"].map(|name| o.bounds(o.node(name)));
    assert!(near(boxes[0][1], boxes[1][1]) && near(boxes[1][1], boxes[2][1]), "{boxes:?}");
    assert!(boxes[1][0] - boxes[0][2] >= 1.0 - 1e-9 && boxes[2][0] - boxes[1][2] >= 1.0 - 1e-9, "{boxes:?}");
    assert_near("AvenueSizeX", o.page("AvenueSizeX"), 1.0);
    assert_near("AvenueSizeY", o.page("AvenueSizeY"), 0.4);
    let up = open("digraph { rankdir=BT; a -> b }");
    assert!(up.num(1, "PinY") < up.num(2, "PinY"));
}

/// How edges are drawn.
#[test]
fn edges_are_drawn_as_the_graph_says() {
    for (splines, cells) in
        [("ortho", [1.0, 1.0, 1.0, 4.0]), ("false", [2.0, 1.0, 1.0, 4.0]), ("none", [2.0, 1.0, 0.0, 0.0]), ("true", [1.0, 2.0, 1.0, 4.0])]
    {
        let o = open(&format!("digraph {{ splines={splines}; a -> b }}"));
        let edge = o.connectors()[0];
        assert_eq!(["ShapeRouteStyle", "ConLineRouteExt", "LinePattern", "EndArrow"].map(|cell| o.num(edge, cell)), cells, "{splines}");
        assert_eq!(o.glue().len(), 2, "{splines}");
    }
}

/// A refused file leaves the open drawing as it is.
#[test]
fn v26_a_refused_file_names_its_line_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    for (text, words) in [
        (&b"graph {\n a -> b\n}"[..], ["line 2", "edge operator"]),
        (b"digraph { a [label=\"x }", ["line 1", "quotation mark"]),
        (b"digraph { a\0 }", ["line 1", "not a text file"]),
        (b"", ["line 1", "not a graph"]),
        (b"hello { }", ["line 1", "not a graph"]),
    ] {
        let file = dir.path("bad.dot");
        std::fs::write(&file, text).unwrap();
        let refused = s.execute("file.open", &json!({"path": file})).unwrap_err().to_string();
        assert!(words.iter().all(|word| refused.contains(word)), "{refused}");
        let after = snapshot(&s);
        assert_eq!((after.document, after.undo_steps), (before.document.clone(), before.undo_steps));
    }
}

/// The second half: every edge keeps the long path it inherits.
#[test]
fn v30_twenty_edges_keep_the_path_of_ten_thousand_points_they_inherit() {
    let path = (0..9_997).map(|at| format!("{},5", at % 10)).collect::<Vec<_>>().join(" ");
    let body = (0..20).map(|at| format!("n{at} [pos=\"5,5\"]; n{at} -> n0;")).collect::<String>();
    let o = open(&format!("digraph {{ graph [bb=\"0,0,10,10\"]; edge [pos=\"{path}\"]; {body} }}"));
    let edges = o.connectors();
    assert_eq!(edges.len(), 20);
    for edge in edges {
        let section = o.shape(edge).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
        assert_eq!(section.rows.iter().filter(|row| row.row_type.as_deref() == Some("NURBSTo")).count(), 3_332);
    }
}

#[test]
fn v31_a_label_is_cut_and_told() {
    let o = open(&format!("digraph {{ {} [label=\"{}\"] }}", "x".repeat(10_000), r"\N".repeat(1_000)));
    assert_eq!(o.paragraphs(1), [("1".to_owned(), "x".repeat(8_192))]);
    assert_eq!(o.count("dot_label_cut"), 1);
    assert_eq!(o.shape(1).name, None, "a name of ten thousand letters is none the drawing holds");
}

#[test]
fn v32_v35_text_and_numbers_are_read_as_the_file_means_them() {
    let o = open_bytes(b"digraph { graph [charset=latin1]; a [label=\"caf\xE9\"] }");
    assert_eq!(o.paragraphs(1)[0].1, "caf\u{e9}");
    let o = open_bytes(b"\xEF\xBB\xBFdigraph { a [label=\"caf\xE9\"] }");
    assert_eq!((o.paragraphs(1)[0].1.as_str(), o.count("dot_text_not_utf8")), ("caf\u{fffd}", 1));
    let o = open("digraph { a [width=\"1e999\"]; b [width=\"2in\"] }");
    assert_eq!((o.num(1, "Width"), o.num(2, "Width"), o.count("dot_value_invalid")), (0.75, 2.0, 1));
}

/// A node's name is its shape's when the drawing can hold it.
#[test]
fn a_name_the_drawing_cannot_hold_is_left_to_it() {
    let long = "y".repeat(256);
    let o = open(&format!(
        "digraph {{ \"\"; \"two\nlines\"; {long}; \"Sheet.4\"; \"Connector.9\"; \"right\u{202e}left\"; \"fine name\"; \"fine name\" -> \"\" }}"
    ));
    let names: Vec<_> = o.shapes().take(7).map(|shape| shape.name.as_deref().map(str::to_owned)).collect();
    assert_eq!(names, [None, None, None, None, None, None, Some("fine name".to_owned())]);
    o.doc().validate().unwrap();
}

#[test]
fn a_graph_of_no_node_is_the_page_of_a_new_drawing() {
    let o = open("digraph { graph [bb=\"0,0,9,9\"] }");
    let mut new = Session::isolated();
    run(&mut new, "file.new", json!({}));
    let size = |doc: &Document| {
        let resolver = Resolver::new(doc);
        ["PageWidth", "PageHeight"].map(|cell| {
            let found = resolver.resolve(&SheetRef::Page(1), &diacraft_doc::CellAddr::direct(cell)).unwrap();
            found.value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
        })
    };
    assert_eq!(size(o.doc()), size(new.document().unwrap()));
    assert_eq!(o.shapes().count(), 0);
}

/// A graph with loops, marks, ports and every kind of label is the same drawing after a save in each drawing format.
#[test]
fn the_drawing_is_saved_and_read_again() {
    let mut o = open(
        "digraph { rankdir=LR; a [shape=diamond, style=filled, fillcolor=gold, label=\"one\\ltwo\\r\"]; a -> a; a:ne -> b [label=\"say\", color=red, arrowhead=odot]; b -> c [dir=both] }",
    );
    let dir = Dir::new();
    let wanted: Vec<_> = o.glue().iter().map(|glue| (glue.2, glue.3)).collect();
    assert_eq!(wanted.len(), 6);
    for name in ["g.diacraft", "g.vsdx"] {
        let file = dir.path(name);
        run(&mut o.s, "file.save_as", json!({"path": file}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": file}));
        let page = again.document().unwrap().pages.get(0).unwrap();
        let found: Vec<_> = page.connects.iter().map(|c| (c.to_sheet, c.to_part.unwrap())).collect();
        assert_eq!(found, wanted, "{name}");
        assert_eq!(page.shapes.len(), o.shapes().count(), "{name}");
    }
}

/// A shape moved after the open takes its connectors with it, whatever they are glued by.
#[test]
fn a_moved_shape_takes_its_edges_with_it() {
    let mut o = open("digraph { a:s -> b:n; a -> b }");
    let b = o.node("b");
    run(&mut o.s, "shape.move", json!({"page": 1, "ids": [b], "dx": 2.0, "dy": -1.0}));
    let [left, _, right, top] = o.bounds(b);
    for edge in o.connectors() {
        let (x, y) = (o.num(edge, "EndX"), o.num(edge, "EndY"));
        assert!(x >= left - 1e-6 && x <= right + 1e-6 && y <= top + 1e-6, "{edge}: {x}, {y} is not on {:?}", o.bounds(b));
        let last = *route(o.doc(), edge).last().unwrap();
        assert!(near(last.0, x) && near(last.1, y), "{edge}: the line ends at {last:?}");
    }
    run(&mut o.s, "edit.undo", json!({}));
    assert!(!o.s.is_dirty());
}

/// The text of a connector that runs along the edge of the drawing is on the page: the page goes round the text as well as the line.
#[test]
fn the_page_holds_the_text_of_the_edges() {
    let o = open("digraph { rankdir=LR; a -> b -> c -> d; d:s -> a:s [label=\"a long way back\\nand down\", fontsize=30] }");
    let edge = *o.connectors().last().unwrap();
    let block = diacraft_engine::draw::text_block_place(o.doc(), 1, edge).unwrap();
    let middle = (block.corners[0].1 + block.corners[2].1) / 2.0;
    assert!(middle > 30.0 / 72.0, "two lines of 30 points do not fit below the middle of the text, {middle} in from the page's edge");
    assert!(block.width > 2.0, "the block is as wide as its text: {}", block.width);
}

/// The label of an edge shorter than its text stays on one line.
#[test]
fn the_text_of_a_short_edge_is_not_broken() {
    let o = open("digraph { a -> b [label=\"a longer label\"]; b -> c }");
    let [named, bare] = o.connectors()[..] else { panic!("two edges") };
    assert!(o.num(named, "TxtWidth") > o.num(named, "Width") && o.num(named, "Width") < 1.0);
    assert_eq!(o.num(bare, "TxtWidth"), o.num(bare, "Width"));
}

/// A loop whose path ends where it begins is drawn with its arrowhead, so its two ends are apart.
#[test]
fn a_loop_whose_path_ends_where_it_begins_has_two_ends() {
    let o = open(
        "digraph { graph [bb=\"0,0,144,108\"]; a [pos=\"72,54\", width=1, height=0.5]; a -> a [pos=\"e,108,54 108,54 140,80 140,28 108,54\"]; }",
    );
    let (a, id) = (o.node("a"), o.connectors()[0]);
    let line = route(o.doc(), id);
    let (first, last) = (line[0], line[line.len() - 1]);
    assert!((last.0 - first.0).hypot(last.1 - first.1) > 1.0e-5, "{line:?}");
    assert_eq!(o.glue(), [(id, "BeginX".to_owned(), a, 3), (id, "EndX".to_owned(), a, 3)]);
    assert_eq!(o.num(id, "EndArrow"), 4.0);
}

/// A loop from a port to the same port has its head on a connection point of its own beside the port's, so that it has two ends and its arrowhead.
#[test]
fn a_loop_from_a_port_to_the_same_port_has_two_ends() {
    let o = open(
        "digraph { graph [bb=\"0,0,144,108\"]; a [pos=\"72,54\", width=1, height=0.5]; a:e -> a:e [pos=\"e,108,54 108,54 140,80 140,28 108,54\"]; }",
    );
    let id = o.connectors()[0];
    let line = route(o.doc(), id);
    let (first, last) = (line[0], line[line.len() - 1]);
    assert!((last.0 - first.0).hypot(last.1 - first.1) > 1.0e-5, "{line:?}");
    assert_eq!(o.glue().iter().map(|end| end.3).collect::<Vec<_>>(), [103, 104]);
    assert_eq!(o.num(id, "EndArrow"), 4.0);
}

/// For a graph with no layout: half an inch of white space stands round what is drawn, on every side, whichever way it runs.
#[test]
fn a_graph_laid_out_has_half_an_inch_of_white_space_on_every_side() {
    for direction in ["TB", "LR", "BT", "RL"] {
        let o = open(&format!("digraph {{ rankdir={direction}; a -> b; a -> c; c -> d }}"));
        let boxes: Vec<_> = o.nodes().into_iter().map(|id| o.bounds(id)).collect();
        assert_white_space(direction, &boxes, [o.page("PageWidth"), o.page("PageHeight")]);
    }
}
