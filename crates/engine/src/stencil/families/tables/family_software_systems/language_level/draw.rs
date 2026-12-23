//! **Our own geometry of the 12 Language Level Shapes**, written from the words about each look (M18) and the
//! handles and points it records (`facts.rs`). A one-dimensional figure is drawn in the line's own frame: x along it from the begin, y across it.
//!
//! * Our rule: Flowchart shapes holds `User.Kind` (0 Process, 1 Decision, 2 Document, 3 Input/Output), which its four menu rows choose as one undoable write; the
//!   outline of that kind is drawn and the others are hidden.

use super::super::kit::{line, line_e, poly, rect};
use crate::stencil::family_general::figure::{E, Member, Path, Pen, UserValue, Z, f, h, mm, mm_member, w};
use crate::stencil::family_software_systems::look::Sys;

/// Draws the Language Level master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    match sys.facts.id {
        "language-level.function-subroutine" => p.path(rect(0.0, 0.0, 1.0, 1.0)),
        "language-level.function-with-invocation" => invocation_marks(p),
        "language-level.switch" => switch(p),
        "language-level.cloud" => p.path(super::super::kit::cloud(0.0, 0.0, 1.0, 1.0, 9)),
        "language-level.conditional-invocation" => conditional(p),
        "language-level.lexical-inclusion" => {
            p.path(line(&[(0.0, 0.5), (1.0, 0.5)]));
            p.path(line(&[(0.55, 0.3), (1.0, 0.3), (1.0, 0.7), (0.55, 0.7)]));
        }
        "language-level.invocation" => p.path(line_e(vec![(Z, Z), (w(1.0), Z)])),
        "language-level.invocation-with-jump" => jump(p),
        "language-level.data-flow" => couple(p, false),
        "language-level.flag-flow" => couple(p, true),
        "language-level.bracket" => bracket(p),
        "language-level.flowchart-shapes" => kinds(p),
        _ => {}
    }
}

/// The module with invocation points: its box, and a small mark at each "Reposition Connection" handle that lies on or beyond its edge (a handle inside the box, where the four start, draws none).
fn invocation_marks(p: &mut Pen) {
    p.path(rect(0.0, 0.0, 1.0, 1.0));
    let g = super::super::kit::group;
    let (gw, gh) = (g("Width"), g("Height"));
    let r = mm_member(0.6);
    for at in 0..4 {
        let (hx, hy) = (g(&p.hx(at)), g(&p.hy(at)));
        let inside = format!("AND({hx}>0,{hx}<{gw},{hy}>0,{hy}<{gh})");
        let mark = Path::ellipse((f(hx), f(hy)), f(r.clone()), f(r.clone())).hidden_when(inside);
        p.member(Member::new("Invocation", vec![mark]));
    }
}

/// The switch: the module's stem, a bar through the alternatives' handles and a stub through the other two; each point follows its handle.
fn switch(p: &mut Pen) {
    let place = |p: &Pen, at: usize| (f(p.hx(at)), f(p.hy(at)));
    p.path(line_e(vec![(Z, Z), (w(1.0), Z)]));
    p.path(line_e(vec![place(p, 0), place(p, 1), place(p, 3)]));
    p.path(line_e(vec![place(p, 4), place(p, 2)]));
    for at in 0..5 {
        let (x, y) = place(p, at);
        p.point_at(at, x, y);
    }
}

/// A conditional invocation: a small diamond at the call's start, which Fill Black (`User.FillBlack`) fills with close hatching (a one-dimensional master has no fill of its own).
fn conditional(p: &mut Pen) {
    p.user("FillBlack", UserValue::Flag(false));
    p.path(poly(&[(0.0, 0.5), (0.5, 0.75), (1.0, 0.5), (0.5, 0.25)]).open());
    for k in 1..8 {
        let t = f64::from(k) / 8.0;
        // A line across the diamond at `t` of its length, between its two sides.
        let half = 0.25 * (1.0 - (2.0 * t - 1.0).abs());
        p.path(line(&[(t, 0.5 - half), (t, 0.5 + half)]).hidden_when("NOT(User.FillBlack)"));
    }
}

/// An invocation that hops over another line: a half circle as high as its "Resize Jump" handle, where its "Reposition Jump" handle is.
fn jump(p: &mut Pen) {
    let r = format!("MAX({},0.001)", p.hy(0));
    let x = p.hx(1);
    p.path(
        Path::from(Z, Z)
            .line(f(format!("{x}-{r}")), Z)
            .arc((f(format!("{x}+{r}")), Z), (f(x.clone()), f(r.clone())), E::N(1.0))
            .line(w(1.0), Z)
            .open(),
    );
}

/// A data or flag couple: a short arrow beside the invocation, as far from it as its "Resize Offset" handle and centred on its "Reposition Arrow" handle, with a circle at its tail
/// (hollow for data, filled for a flag).
fn couple(p: &mut Pen, flag: bool) {
    let y = p.hy(0);
    let x = p.hx(1);
    let half = "Width*0.2";
    let tail = format!("{x}-{half}");
    let head = format!("{x}+{half}");
    let tip = mm(1.2);
    p.path(line_e(vec![(f(tail.clone()), f(y.clone())), (f(head.clone()), f(y.clone()))]));
    p.path(line_e(vec![
        (f(format!("{head}-{tip}")), f(format!("{y}+{tip}*0.5"))),
        (f(head.clone()), f(y.clone())),
        (f(format!("{head}-{tip}")), f(format!("{y}-{tip}*0.5"))),
    ]));
    // The tail's circle, hollow for data; a flag's is filled with rings, as a line has no fill of its own.
    let r = mm(0.6);
    p.path(Path::ellipse((f(tail.clone()), f(y.clone())), f(r.clone()), f(r.clone())).open());
    if flag {
        for k in [0.66, 0.33] {
            let rk = format!("{r}*{k}");
            p.path(Path::ellipse((f(tail.clone()), f(y.clone())), f(rk.clone()), f(rk)).open());
        }
    }
}

/// A bracket along the line, as deep as its "Resize Bracket" handle, with a tick where its offset handle is.
fn bracket(p: &mut Pen) {
    let d = f(p.hy(0));
    p.path(line_e(vec![(Z, Z), (Z, d.clone()), (w(1.0), d.clone()), (w(1.0), Z)]));
    let x = f(p.hx(1));
    p.path(line_e(vec![(x.clone(), d.clone()), (x, f(format!("{}+{}", p.hy(0), mm(1.5))))]));
}

/// Flowchart shapes.
fn kinds(p: &mut Pen) {
    p.user("Kind", UserValue::Number(Z));
    let shown = |k: u8| format!("User.Kind<>{k}");
    p.path(rect(0.0, 0.0, 1.0, 1.0).hidden_when(shown(0)));
    p.path(poly(&[(0.0, 0.5), (0.5, 1.0), (1.0, 0.5), (0.5, 0.0)]).hidden_when(shown(1)));
    p.path(
        Path::from(Z, h(0.12))
            .line(Z, h(1.0))
            .line(w(1.0), h(1.0))
            .line(w(1.0), h(0.12))
            .arc((w(0.5), h(0.12)), (w(0.75), h(0.0)), E::N(1.0))
            .arc((Z, h(0.12)), (w(0.25), h(0.24)), E::N(1.0))
            .line(Z, h(0.12))
            .hidden_when(shown(2)),
    );
    p.path(poly(&[(0.0, 0.0), (0.8, 0.0), (1.0, 1.0), (0.2, 1.0)]).hidden_when(shown(3)));
}
