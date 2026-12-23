//! **Our own geometry of the 14 Memory Objects masters**, written from the words about each look (M18) and the
//! handles and points it records (`facts.rs`).
//!
//! * Our rule: a segment, block or chunk drawn in depth is DiaCraft's one depth figure: the front face, and a top and a right face that reach back to its
//!   "Set Depth" handle (the back of its bottom right corner), in a lighter and a darker tint of its fill.
//! * Our rule: an array or a stack is divided into cells as wide (as tall) as its handle sets, as many as fit, up to eight (sixteen).
//! * Our rule: a pointer's arrow runs from the dot of its cell to its handle, which may be glued to a memory item.

use super::super::kit::{filled, group, line_e, rect};
use crate::stencil::family_general::figure::{Member, Path, Pen, Z, f, h, mm, mm_member, w};
use crate::stencil::family_software_systems::look::Sys;

/// Draws the Memory Objects master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    match sys.facts.id {
        "memory-objects.3d-stack-top" | "memory-objects.data-block" | "memory-objects.data-chunk" => depth(p, true),
        "memory-objects.3d-stack-middle" => depth(p, false),
        "memory-objects.array" => cells(p, true, 8),
        "memory-objects.stack-or-heap" => cells(p, false, 16),
        "memory-objects.pointer" => pointer_cell(p, &[], &[(0.5, 0)]),
        "memory-objects.single-linked-list-node" => pointer_cell(p, &[0.7], &[(0.85, 0)]),
        "memory-objects.double-linked-list-node" => pointer_cell(p, &[0.25, 0.75], &[(0.875, 0), (0.125, 1)]),
        "memory-objects.stack-pointer" => p.path(line_e(vec![(Z, Z), (f(p.hx(0)), f(p.hy(0))), (w(1.0), h(1.0))])),
        "memory-objects.pointer-1-d" => p.path(line_e(vec![(Z, Z), (w(1.0), Z)])),
        "memory-objects.range-label" => {
            p.path(line_e(vec![(Z, h(0.25)), (Z, h(0.5)), (w(1.0), h(0.5)), (w(1.0), h(0.25))]));
        }
        "memory-objects.data-store" => {
            p.path(rect(0.0, 0.0, 1.0, 1.0).unlined());
            p.path(line_e(vec![(Z, Z), (w(1.0), Z)]));
            p.path(line_e(vec![(Z, h(1.0)), (w(1.0), h(1.0))]));
        }
        "memory-objects.byte-or-variable" => p.path(rect(0.0, 0.0, 1.0, 1.0)),
        _ => {}
    }
}

/// A figure in depth: the front face, the right face and, for a top segment, block or chunk, the top face.
fn depth(p: &mut Pen, top: bool) {
    let (gw, gh) = (group("Width"), group("Height"));
    let dx = format!("({}-{gw})", group(&p.hx(0)));
    let dy = group(&p.hy(0));
    let place = |x: String, y: String| (f(x), f(y));
    let right = Path::from(f(gw.clone()), Z)
        .line(f(format!("{gw}+{dx}")), f(dy.clone()))
        .line(f(format!("{gw}+{dx}")), f(format!("{gh}+{dy}")))
        .line(f(gw.clone()), f(gh.clone()))
        .line(f(gw.clone()), Z);
    p.member(Member::new("Right", vec![right]).tinted(-25));
    if top {
        let (a, b) = (place("0".to_owned(), gh.clone()), place(gw.clone(), gh.clone()));
        let face = Path::from(a.0.clone(), a.1.clone())
            .line(b.0, b.1)
            .line(f(format!("{gw}+{dx}")), f(format!("{gh}+{dy}")))
            .line(f(dx.clone()), f(format!("{gh}+{dy}")))
            .line(a.0, a.1);
        p.member(Member::new("Top", vec![face]).tinted(25));
    }
    p.member(Member::new("Front", vec![rect(0.0, 0.0, 1.0, 1.0)]));
}

/// An array (a row) or a stack (a column) of cells.
fn cells(p: &mut Pen, row: bool, most: u8) {
    p.path(rect(0.0, 0.0, 1.0, 1.0));
    let (side, size) = if row { (p.hx(0), "Width") } else { (p.hy(0), "Height") };
    for k in 1..most {
        let at = format!("{side}*{k}");
        let hidden = format!("OR({side}<=0,{at}>={size}-{})", mm(0.5));
        let path = if row { line_e(vec![(f(at.clone()), Z), (f(at), h(1.0))]) } else { line_e(vec![(Z, f(at.clone())), (w(1.0), f(at))]) };
        p.path(path.hidden_when(hidden));
    }
}

/// A cell holding pointers: its parts apart at `dividers`, and for each `(x, handle)` a dot at `x` of the width with an arrow to that handle.
fn pointer_cell(p: &mut Pen, dividers: &[f64], arrows: &[(f64, usize)]) {
    p.path(rect(0.0, 0.0, 1.0, 1.0));
    for x in dividers {
        p.path(line_e(vec![(w(*x), Z), (w(*x), h(1.0))]));
    }
    for (x, at) in arrows {
        let (hx, hy) = (group(&p.hx(*at)), group(&p.hy(*at)));
        let from = (format!("{}*{}", group("Width"), crate::stencil::number_text(*x)), format!("{}*0.5", group("Height")));
        let r = mm_member(0.5);
        let dot = Path::ellipse((f(from.0.clone()), f(from.1.clone())), f(r.clone()), f(r));
        p.member(filled(Member::new("Dot", vec![dot]), (0, 0, 0)));
        // The arrow, and a head of two strokes along its last stretch.
        let (ux, uy) = (format!("({hx}-{})", from.0), format!("({hy}-{})", from.1));
        let len = format!("MAX(SQRT({ux}^2+{uy}^2),0.0001)");
        let tip = mm_member(1.2);
        let back = |side: f64| {
            let s = crate::stencil::number_text(side * 0.5);
            (f(format!("{hx}-{tip}*({ux}/{len})+{tip}*{s}*(-{uy}/{len})")), f(format!("{hy}-{tip}*({uy}/{len})+{tip}*{s}*({ux}/{len})")))
        };
        let shaft = line_e(vec![(f(from.0.clone()), f(from.1.clone())), (f(hx.clone()), f(hy.clone()))]);
        let head = line_e(vec![back(1.0), (f(hx.clone()), f(hy.clone())), back(-1.0)]);
        p.member(Member::new("Arrow", vec![shaft, head]));
    }
}
