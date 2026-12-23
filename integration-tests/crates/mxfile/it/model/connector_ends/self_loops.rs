//! A connector from a shape to itself, read from draw.io files: a loop out of the shape's right side, but no line where draw.io shows none.
//! Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{edge, glue_of, only_connector, route, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// One shape, 100 by 50 at (200, 200), and a connector from it to itself with `style` and `inside`.
fn loop_of(style: &str, inside: &str) -> Read {
    let cells = format!("{}{}", vtx("a", "1", "", 200.0, 200.0, 100.0, 50.0), edge("e", style, "a", "a", inside));
    read_cells(&cells)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= 0.5 && (a.1 - b.1).abs() <= 0.5
}

#[test]
fn a_loop_with_one_fixed_exit_point_and_orthogonal_loop_draws_no_line() {
    for (style, at) in [
        ("edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;exitX=0.5;exitY=1;", (250.0, 250.0)),
        ("edgeStyle=none;orthogonalLoop=1;exitX=0;exitY=1;exitDx=0;exitDy=-15;exitPerimeter=0;", (200.0, 235.0)),
    ] {
        let read = loop_of(style, "");
        let c = only_connector(&read);
        let path = route(&c);
        assert!(path.len() >= 2 && path.iter().all(|&p| near(p, at)), "{style}: {path:?} is not all at {at:?}");
        assert!(read.report.to_route.is_empty(), "{style}");
        let glue = glue_of(&read, c.id);
        assert_eq!(glue.len(), 2, "{style}: both ends glued");
        assert_eq!((glue[0].2, &glue[0].3, glue[0].4), (glue[1].2, &glue[1].3, glue[1].4), "{style}: both ends at one point");
    }
}

#[test]
fn a_loop_of_any_other_kind_is_still_drawn_out_of_the_right_side() {
    let free = loop_of("edgeStyle=none;curved=1;orthogonalLoop=1;", "");
    let want = [(300.0, 212.5), (320.0, 212.5), (320.0, 237.5), (300.0, 237.5)];
    let path = route(&only_connector(&free));
    assert!(path.len() == want.len() && path.iter().zip(want).all(|(&p, w)| near(p, w)), "both ends free: {path:?}");
    let waypoints = way(&[(250.0, 300.0), (350.0, 300.0)]);
    for (style, inside) in [
        ("orthogonalLoop=1;exitX=0.5;exitY=1;entryX=0;entryY=0.5;", ""),
        ("orthogonalLoop=1;exitX=0.5;exitY=1;", waypoints.as_str()),
        ("exitX=0.5;exitY=1;", ""),
    ] {
        let read = loop_of(style, inside);
        let path = route(&only_connector(&read));
        assert!(path.iter().any(|&p| !near(p, path[0])), "{style}: {path:?} draws a line");
    }
}
