//! **Our own geometry of the 16 COM and OLE masters**, written from the words about each look (M18) and the handles
//! and points it records (`facts.rs`).
//!
//! * Our rule: the COM object is a box and eleven interface lollipops, each a member that its "Reposition Interface" handle places: the stem runs from the nearest
//!   place of the box to the circle, a lollipop whose handle lies inside the box is not drawn (where the reference parks the ten spare ones on drop), and the point of each follows its
//!   handle. COM Style 1 puts the circle at the handle; COM Style 2 (on drop) draws it nearer the box. Hide Control Handles turns the handles off (`NoCtlHandles`).
//! * Our rule: the vtable is a column of as many cells as its No. of Cells row says, 1 to 16, dividing its height.

use diacraft_doc::Cell;

use super::super::kit::{group, line_e, page, poly, rect};
use crate::stencil::family_general::figure::{Member, Path, Pen, UserValue, Z, f, h, inked, mm_member, w};
use crate::stencil::family_software_systems::look::Sys;

/// Draws the COM and OLE master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    match sys.facts.id {
        "com-ole.com-object" => com_object(p),
        "com-ole.reference" | "com-ole.weak-reference" => bent_line(p),
        "com-ole.vtable" => vtable(p),
        "com-ole.interface" => lollipop(p),
        "com-ole.process-boundary" => band(p),
        "com-ole.ole-server-app" => {
            p.path(rect(0.0, 0.0, 1.0, 1.0));
            p.path(line_e(vec![(Z, f(p.hy(0))), (w(1.0), f(p.hy(0)))]));
        }
        "com-ole.object-hierarchy" => {
            let collection = "NOT(STRSAME(Prop.subtype,\"Collection\"))";
            p.path(rect(0.08, 0.0, 1.08, 1.0).hidden_when(collection));
            p.path(rect(0.0, -0.2, 1.0, 0.8).hidden_when(collection));
            p.path(rect(0.0, 0.0, 1.0, 1.0).hidden_when(format!("NOT({collection})")));
        }
        "com-ole.object-model" => object_model(p),
        "com-ole.connector" => {
            let x = f(p.hx(0));
            p.path(line_e(vec![(Z, Z), (x.clone(), Z), (x, h(1.0)), (w(1.0), h(1.0))]));
        }
        "com-ole.document-file" => page(0.0, 0.0, 1.0, 1.0, 0.25).into_iter().for_each(|path| p.path(path)),
        "com-ole.embedded-document" => {
            page(0.0, 0.0, 1.0, 1.0, 0.25).into_iter().for_each(|path| p.path(path));
            p.path(rect(0.22, 0.25, 0.78, 0.6));
        }
        "com-ole.folder" => p.path(poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.8), (0.44, 0.8), (0.38, 1.0), (0.0, 1.0)])),
        "com-ole.data-store" => data_store(p),
        "com-ole.boundary" => p.path(rect(0.0, 0.0, 1.0, 1.0)),
        "com-ole.open-folder" => {
            p.path(poly(&[(0.0, 0.0), (0.0, 1.0), (0.34, 1.0), (0.4, 0.86), (0.9, 0.86), (0.9, 0.0)]));
            p.path(poly(&[(0.0, 0.0), (0.9, 0.0), (1.187, 0.75), (0.287, 0.75)]));
        }
        _ => {}
    }
}

/// The COM object.
fn com_object(p: &mut Pen) {
    p.path(rect(0.0, 0.0, 1.0, 1.0));
    p.user("HideHandles", UserValue::Flag(false));
    p.set("NoCtlHandles", Cell::with_formula("User.HideHandles", None));
    let style = format!("IF(STRSAME({},\"COM Style 1\"),1,0.6)", group("Prop.COMStyle"));
    let (gw, gh) = (group("Width"), group("Height"));
    let r = mm_member(0.9);
    for at in 0..11 {
        let hx = group(&p.hx(at));
        let hy = group(&p.hy(at));
        let inside = format!("AND({hx}>0,{hx}<{gw},{hy}>0,{hy}<{gh})");
        let (sx, sy) = (format!("MIN(MAX({hx},0),{gw})"), format!("MIN(MAX({hy},0),{gh})"));
        let (cx, cy) = (format!("{sx}+({hx}-{sx})*{style}"), format!("{sy}+({hy}-{sy})*{style}"));
        let stem = Path::from(f(sx), f(sy)).line(f(cx.clone()), f(cy.clone())).open().hidden_when(inside.clone());
        let circle = Path::ellipse((f(cx), f(cy)), f(r.clone()), f(r.clone())).hidden_when(inside);
        p.member(Member::new("Interface", vec![stem, circle]));
        // The interface's point is its handle's place.
        p.point_at(20 + at, f(p.hx(at)), f(p.hy(at)));
    }
}

/// A reference: a line from its begin to its end, bent where its handle is.
fn bent_line(p: &mut Pen) {
    p.path(line_e(vec![(Z, Z), (f(p.hx(0)), f(p.hy(0))), (w(1.0), Z)]));
}

/// The vtable.
fn vtable(p: &mut Pen) {
    let items: Vec<String> = (1..=16).map(|n| n.to_string()).collect();
    p.user("Cells", UserValue::Number(f(format!("LOOKUP(Prop.step,\"{}\")+1", items.join(";")))));
    p.path(rect(0.0, 0.0, 1.0, 1.0));
    for k in 1..16 {
        let y = f(format!("Height*(1-{k}/MAX(User.Cells,1))"));
        p.path(line_e(vec![(Z, y.clone()), (w(1.0), y)]).hidden_when(format!("User.Cells<={k}")));
    }
}

/// An interface on its own: a circle at the begin, as wide as its handle is far, and a stem to the end.
fn lollipop(p: &mut Pen) {
    let x = p.hx(0);
    p.path(Path::ellipse((f(format!("{x}*0.5")), Z), f(format!("{x}*0.5")), f(format!("{x}*0.5"))).open());
    p.path(line_e(vec![(f(x), Z), (w(1.0), Z)]));
}

/// The process boundary: a heavy line, drawn as a band of three lines along it (a one-dimensional master has no fill of its own).
fn band(p: &mut Pen) {
    for y in [0.0, 0.5, 1.0] {
        p.path(line_e(vec![(Z, h(y)), (w(1.0), h(y))]));
    }
}

/// The object model: a collection's box, its name band above the division its handle sets, and the object inside.
fn object_model(p: &mut Pen) {
    let y = p.hy(0);
    // The line under the name is off with the shape's own (M13: LinePattern 0), so it is the member
    // "Divider", a band in the line's colour, and the box above and below leaves its place to it: a shape has one fill, which would paint over a member.
    let thick = "MIN(Width,Height)*0.025";
    let (above, below) = (f(format!("{y}+{thick}*0.5")), f(format!("{y}-{thick}*0.5")));
    p.path(Path::polygon(vec![(Z, above.clone()), (w(1.0), above), (w(1.0), h(1.0)), (Z, h(1.0))]));
    p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (w(1.0), below.clone()), (Z, below)]));
    for (name, formula) in [
        ("TxtPinX", "Width*0.5".to_owned()),
        ("TxtPinY", format!("({y}+Height)*0.5")),
        ("TxtWidth", "Width".to_owned()),
        ("TxtHeight", format!("MAX(Height-{y},0)")),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        p.length(name, formula);
    }
    let gy = group(&y);
    let frame = [group("Width*0.5"), format!("{gy}*0.5"), group("Width*0.7"), format!("MAX({gy}-{}*0.2,0)", group("Height"))];
    let object = Member { frame: Some(frame), text: Some("Object"), ..Member::new("Object", vec![rect(0.0, 0.0, 1.0, 1.0)]) };
    p.member(object.text_size(8.0));
    let height = format!("MIN({},{})*0.025", group("Width"), group("Height"));
    let frame = [group("Width*0.5"), gy, group("Width"), height];
    p.member(Member { frame: Some(frame), ..inked("Divider", vec![rect(0.0, 0.0, 1.0, 1.0).unlined()]) });
}

/// The data store: a cylinder whose top is as deep as its handle sets.
fn data_store(p: &mut Pen) {
    let depth = format!("MAX(Height-{},0)", p.hy(0));
    let ry = format!("({depth})*0.5");
    let ratio = f(format!("Width*0.5/MAX({ry},0.0001)"));
    let top = f(format!("Height-{ry}"));
    let bottom = f(ry.clone());
    p.path(
        Path::from(Z, top.clone())
            .line(Z, bottom.clone())
            .arc((w(1.0), bottom), (w(0.5), Z), ratio.clone())
            .line(w(1.0), top.clone())
            .arc((Z, top.clone()), (w(0.5), h(1.0)), ratio.clone())
            .line(Z, top.clone()),
    );
    p.path(Path::from(Z, top).arc((w(1.0), f(format!("Height-{ry}"))), (w(0.5), f(format!("Height-2*{ry}"))), ratio).open());
}
