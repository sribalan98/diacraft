//! **Our own geometry of the 19 Enterprise Application masters**, written from the words about each look
//! (M18) and the points and handles it records (`facts.rs`). The devices are DiaCraft's own generic machines, no maker's model; a
//! group of machines draws the single device three times.

use super::super::kit::{cylinder, dashed, line, line_e, member_in, oval, page, poly, rect};
use crate::stencil::family_general::figure::{Member, Path, Pen, Z, f, h, w};
use crate::stencil::family_software_systems::look::Sys;

/// A box in shares of the shape: left, bottom, right, top.
type Box4 = (f64, f64, f64, f64);

/// Draws the Enterprise Application master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    let whole = (0.0, 0.0, 1.0, 1.0);
    match sys.facts.id {
        "enterprise-application.server" => paths(p, server(whole, false)),
        "enterprise-application.spare" => paths(p, server(whole, true)),
        "enterprise-application.mainframe" => paths(p, mainframe(whole)),
        "enterprise-application.workstation" => paths(p, workstation(whole)),
        "enterprise-application.laptop" => paths(p, laptop(whole)),
        "enterprise-application.user" => user(p),
        "enterprise-application.servers" => three(p, server_boxes(), |b| server(b, false)),
        "enterprise-application.mainframes" => three(p, overlapping(), mainframe),
        "enterprise-application.workstations" => three(p, overlapping(), workstation),
        "enterprise-application.laptops" => three(p, overlapping(), laptop),
        "enterprise-application.boundary" => {
            p.member(dashed(Member::new("Edge", vec![rect(0.0, 0.0, 1.0, 1.0).open()])));
        }
        "enterprise-application.datastore" => paths(p, cylinder(0.0, 0.0, 1.0, 1.0, 0.3)),
        "enterprise-application.object" => p.path(rect(0.0, 0.0, 1.0, 1.0)),
        "enterprise-application.process" => p.path(rounded(0.2)),
        // A label is its text: a box that draws nothing holds it.
        "enterprise-application.label" => p.path(rect(0.0, 0.0, 1.0, 1.0).open().unlined()),
        "enterprise-application.document" => paths(p, page(0.0, 0.0, 1.0, 1.0, 0.25)),
        "enterprise-application.component" => {
            p.path(rect(0.206, 0.0, 1.0, 1.0));
            p.path(rect(0.0, 0.66, 0.41, 0.84));
            p.path(rect(0.0, 0.16, 0.41, 0.34));
        }
        "enterprise-application.interface" => {
            let x = p.hx(0);
            p.path(Path::ellipse((f(format!("{x}*0.5")), Z), f(format!("{x}*0.5")), f(format!("{x}*0.5"))).open());
            p.path(line_e(vec![(f(x), Z), (w(1.0), Z)]));
        }
        _ => {}
    }
}

fn paths(p: &mut Pen, paths: Vec<Path>) {
    for path in paths {
        p.path(path);
    }
}

/// The place `(x, y)` of the box `b`, in shares of the shape.
fn at((x0, y0, x1, y1): Box4, x: f64, y: f64) -> (f64, f64) {
    (x0 + (x1 - x0) * x, y0 + (y1 - y0) * y)
}

fn rect_in(b: Box4, x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    let (a, c) = (at(b, x0, y0), at(b, x1, y1));
    rect(a.0, a.1, c.0, c.1)
}

fn line_in(b: Box4, points: &[(f64, f64)]) -> Path {
    let placed: Vec<(f64, f64)> = points.iter().map(|(x, y)| at(b, *x, *y)).collect();
    line(&placed)
}

/// A tower server: a tall cabinet with drive bays and a power light. A spare is drawn in outline only.
fn server(b: Box4, spare: bool) -> Vec<Path> {
    let body = rect_in(b, 0.0, 0.0, 1.0, 1.0);
    let mut out = vec![if spare { body.open() } else { body }];
    for y in [0.86, 0.78, 0.7] {
        out.push(line_in(b, &[(0.2, y), (0.8, y)]));
    }
    out.push(line_in(b, &[(0.2, 0.2), (0.8, 0.2)]));
    let (cx, cy) = at(b, 0.5, 0.1);
    out.push(oval(cx, cy, (b.2 - b.0) * 0.12, (b.3 - b.1) * 0.03).open());
    out
}

/// A mainframe: a wide cabinet of three upright panels, each with a light.
fn mainframe(b: Box4) -> Vec<Path> {
    let mut out =
        vec![rect_in(b, 0.0, 0.0, 1.0, 1.0), line_in(b, &[(1.0 / 3.0, 0.0), (1.0 / 3.0, 1.0)]), line_in(b, &[(2.0 / 3.0, 0.0), (2.0 / 3.0, 1.0)])];
    for x in [1.0 / 6.0, 0.5, 5.0 / 6.0] {
        out.push(line_in(b, &[(x - 0.08, 0.85), (x + 0.08, 0.85)]));
    }
    out
}

/// A workstation: a monitor on a stand over a flat base unit, and a keyboard.
fn workstation(b: Box4) -> Vec<Path> {
    vec![
        rect_in(b, 0.15, 0.45, 0.85, 1.0),
        rect_in(b, 0.22, 0.52, 0.78, 0.93),
        rect_in(b, 0.42, 0.36, 0.58, 0.45),
        rect_in(b, 0.08, 0.2, 0.92, 0.36),
        poly(&[at(b, 0.05, 0.0), at(b, 0.95, 0.0), at(b, 0.88, 0.14), at(b, 0.12, 0.14)]),
    ]
}

/// A laptop seen from the front: its open screen over its keyboard.
fn laptop(b: Box4) -> Vec<Path> {
    vec![
        rect_in(b, 0.12, 0.32, 0.88, 1.0),
        rect_in(b, 0.18, 0.4, 0.82, 0.93),
        poly(&[at(b, 0.12, 0.32), at(b, 0.88, 0.32), at(b, 1.0, 0.0), at(b, 0.0, 0.0)]),
    ]
}

/// Three boxes of falling size side by side, for the group of servers.
fn server_boxes() -> [Box4; 3] {
    [(0.0, 0.0, 0.3, 1.0), (0.36, 0.0, 0.64, 0.9), (0.7, 0.0, 0.96, 0.8)]
}

/// Three overlapping boxes, back to front.
fn overlapping() -> [Box4; 3] {
    [(0.3, 0.3, 1.0, 1.0), (0.15, 0.15, 0.85, 0.85), (0.0, 0.0, 0.7, 0.7)]
}

/// A group of three devices: each a member that draws the single device in its box.
fn three(p: &mut Pen, boxes: [Box4; 3], device: fn(Box4) -> Vec<Path>) {
    for b in boxes {
        p.member(member_in("Device", device((0.0, 0.0, 1.0, 1.0)), b));
    }
}

/// A user: a head over a body.
fn user(p: &mut Pen) {
    p.path(oval(0.5, 0.86, 0.3, 0.11));
    p.path(poly(&[(0.12, 0.0), (0.88, 0.0), (0.88, 0.55), (0.7, 0.72), (0.3, 0.72), (0.12, 0.55)]));
}

/// A rectangle whose corners are rounded by `k` of the shorter side.
fn rounded(k: f64) -> Path {
    let r = format!("MIN(Width,Height)*{}", crate::stencil::number_text(k));
    let (rx, ry) = (f(r.clone()), f(r.clone()));
    let rw = f(format!("Width-{r}"));
    let rh = f(format!("Height-{r}"));
    let one = crate::stencil::family_general::figure::E::N(1.0);
    let k45 = |x: &str, y: &str| (f(x.to_owned()), f(y.to_owned()));
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let off = |base: &str, sign: &str| format!("{base}{sign}{r}*{}", crate::stencil::number_text(1.0 - c));
    Path::from(rx.clone(), Z)
        .line(rw.clone(), Z)
        .arc((w(1.0), ry.clone()), k45(&off("Width", "-"), &format!("{r}*{}", crate::stencil::number_text(1.0 - c))), one.clone())
        .line(w(1.0), rh.clone())
        .arc((rw, h(1.0)), k45(&off("Width", "-"), &off("Height", "-")), one.clone())
        .line(rx, h(1.0))
        .arc((Z, rh), k45(&format!("{r}*{}", crate::stencil::number_text(1.0 - c)), &off("Height", "-")), one.clone())
        .line(Z, ry)
        .arc(
            (f(r.clone()), Z),
            k45(&format!("{r}*{}", crate::stencil::number_text(1.0 - c)), &format!("{r}*{}", crate::stencil::number_text(1.0 - c))),
            one,
        )
        .line(f(r), Z)
}
