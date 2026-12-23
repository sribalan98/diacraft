//! **Our own geometry of the 19 Blocks With Perspective**, written from the words about each look (M18) and from the
//! handles, shape data and menu rows it records (`facts.rs`). A figure in perspective is a front face with, for each edge of it, a face that runs toward the vanishing point its first handle
//! holds: the far corner of a vertex is the vertex moved toward that point by the depth the `Depth` row chooses. A face shows while its edge faces the point. Nothing is traced from another
//! application's drawing.

use diacraft_doc::{Cell, Value};

use super::super::figure::{E, Member, Path, Pen, UserValue, Z, f, h, mirrored_place, mm, own_inches, w};

/// The ten depths of the `Depth` row, as a fixed list holds them.
pub(in crate::stencil) const DEPTHS: &str = "10%;20%;30%;40%;50%;60%;70%;80%;90%;100%";

/// How long the head of an arrow is: three quarters of the height, and at most half the length.
const HEAD: &str = "MIN(Height*0.75,Width*0.5)";

/// Which edges of an arrow each face member shows: five members for an arrow of seven edges.
const ARROW_GROUPS: &[&[usize]] = &[&[0], &[1, 6], &[2, 5], &[3], &[4]];

/// Six members for the ten edges of a double arrow.
const DOUBLE_GROUPS: &[&[usize]] = &[&[0, 5], &[1, 6], &[2, 7], &[3, 8], &[4], &[9]];

const FACE_NAMES: [&str; 6] = ["Face 1", "Face 2", "Face 3", "Face 4", "Face 5", "Face 6"];

/// A vertex of a front face: its place as formulas of the group and its shares at the drop, which say whether an edge lies level (the shade of its face).
#[derive(Clone)]
pub(super) struct Corner {
    x: String,
    y: String,
    share: (f64, f64),
}

/// Draws the Perspective master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.75);
    p.text_points(8.0);
    match id {
        "blocks-perspective.block" => solid(p, &block_outline(), &[&[0, 2], &[1, 3]], 0.0),
        "blocks-perspective.shallow-block" => solid(p, &block_outline(), &[&[0, 2], &[1, 3]], 0.0),
        "blocks-perspective.circle" => cylinder(p),
        "blocks-perspective.hole" => hole(p),
        // A left arrow is the right arrow mirrored; up and down are the right arrow turned a quarter.
        "blocks-perspective.arrow-left" => solid(p, &mirrored(&arrow_outline()), ARROW_GROUPS, 0.0),
        "blocks-perspective.arrow-right" => solid(p, &arrow_outline(), ARROW_GROUPS, 0.0),
        "blocks-perspective.arrow-up" => solid(p, &arrow_outline(), ARROW_GROUPS, 90.0),
        "blocks-perspective.arrow-down" => solid(p, &arrow_outline(), ARROW_GROUPS, -90.0),
        "blocks-perspective.left-right-arrow" => solid(p, &double_outline(), DOUBLE_GROUPS, 0.0),
        "blocks-perspective.up-down-arrow" => solid(p, &double_outline(), DOUBLE_GROUPS, 90.0),
        // The one-dimensional forms are laid from their begin to their end by the drop, so they hold no angle of their own.
        "blocks-perspective.1d-left-right-arrow" | "blocks-perspective.1d-up-down-arrow" => solid(p, &double_outline(), DOUBLE_GROUPS, 0.0),
        "blocks-perspective.elbow-1" => elbow(p, false, true),
        "blocks-perspective.elbow-2" => elbow(p, true, true),
        "blocks-perspective.elbow-3" => elbow(p, false, false),
        "blocks-perspective.elbow-4" => elbow(p, true, false),
        "blocks-perspective.wireframe-block-1" => wireframe(p, false),
        "blocks-perspective.wireframe-block-2" => wireframe(p, true),
        "blocks-perspective.vanishing-point" => vanishing_point(p),
        _ => {}
    }
}

fn held(value: &str, least: &str, most: &str) -> String {
    format!("MIN(MAX({value},{least}),{most})")
}

fn n9(v: f64) -> String {
    crate::stencil::number_text(v)
}

fn corner(x: impl Into<String>, y: impl Into<String>, share: (f64, f64)) -> Corner {
    Corner { x: x.into(), y: y.into(), share }
}

fn at(x: f64, y: f64) -> Corner {
    let part = |of: &str, k: f64| {
        if k == 0.0 {
            "0".to_owned()
        } else if k == 1.0 {
            of.to_owned()
        } else {
            format!("{of}*{}", n9(k))
        }
    };
    corner(part("Width", x), part("Height", y), (x, y))
}

/// A box, anticlockwise from its bottom left.
fn block_outline() -> Vec<Corner> {
    vec![at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]
}

/// A right arrow, anticlockwise from the tail's bottom.
fn arrow_outline() -> Vec<Corner> {
    let x = format!("Width-{HEAD}");
    let share = 1.0 - 0.5;
    vec![
        corner("0", "Height*0.25", (0.0, 0.25)),
        corner(x.clone(), "Height*0.25", (share, 0.25)),
        corner(x.clone(), "0", (share, 0.0)),
        at(1.0, 0.5),
        corner(x.clone(), "Height", (share, 1.0)),
        corner(x, "Height*0.75", (share, 0.75)),
        corner("0", "Height*0.75", (0.0, 0.75)),
    ]
}

/// A face mirrored left to right, taken the other way round so that it stays anticlockwise.
fn mirrored(outline: &[Corner]) -> Vec<Corner> {
    outline.iter().rev().map(|c| corner(mirrored_place(&c.x, "Width").text(), c.y.clone(), (1.0 - c.share.0, c.share.1))).collect()
}

/// An arrow with heads at both ends, anticlockwise from the left tip.
fn double_outline() -> Vec<Corner> {
    let head = "MIN(Height*0.75,Width*0.3)";
    let far = format!("Width-{head}");
    vec![
        at(0.0, 0.5),
        corner(head, "0", (0.3, 0.0)),
        corner(head, "Height*0.25", (0.3, 0.25)),
        corner(far.clone(), "Height*0.25", (0.7, 0.25)),
        corner(far.clone(), "0", (0.7, 0.0)),
        at(1.0, 0.5),
        corner(far.clone(), "Height", (0.7, 1.0)),
        corner(far, "Height*0.75", (0.7, 0.75)),
        corner(head, "Height*0.75", (0.3, 0.75)),
        corner(head, "Height", (0.3, 1.0)),
    ]
}

/// The shared cells of a figure in perspective: its vanishing point, its depth, its shading and its menu.
fn perspective(p: &mut Pen) {
    p.handle_at(0, w(p.facts.handles.first().map_or(0.5, |k| k.x)), h(p.facts.handles.first().map_or(1.3, |k| k.y)));
    if p.facts.one_d() {
        let (x, y) = p.facts.handles.first().map_or((0.9, 1.3), |k| (k.x, k.y));
        p.handle_at(0, own_inches(x), own_inches(y));
    }
    p.user("Depth", UserValue::Number(f(format!("(LOOKUP(Prop.Depth,\"{DEPTHS}\")+1)*0.1"))));
    p.user("VanishX", UserValue::Length(f(p.hx(0))));
    p.user("VanishY", UserValue::Length(f(p.hy(0))));
    p.user("AutoShadow", UserValue::Flag(true));
    // The shades of a face, in percent: the program's while the shadow is automatic, the person's after.
    p.user("ManualShade", UserValue::Number(E::N(30.0)));
    p.tick("Automatic Shadow", "User.AutoShadow");
    p.tick("Manual Shadow", "NOT(User.AutoShadow)");
}

/// The place of a corner taken toward the vanishing point by the depth, read from a member of the group.
fn far(c: &Corner) -> (E, E) {
    let (x, y) = (from_group(&c.x), from_group(&c.y));
    (f(format!("{x}+Sheet.5!User.Depth*(Sheet.5!User.VanishX-({x}))")), f(format!("{y}+Sheet.5!User.Depth*(Sheet.5!User.VanishY-({y}))")))
}

fn from_group(text: &str) -> String {
    text.replace("User.", "Sheet.5!User.").replace("Controls.", "Sheet.5!Controls.")
}

fn near(c: &Corner) -> (E, E) {
    (f(from_group(&c.x)), f(from_group(&c.y)))
}

/// The face of edge `i` of the outline, shown while the edge faces the vanishing point.
fn face(outline: &[Corner], i: usize) -> Option<Path> {
    let n = outline.len();
    let (a, b) = (outline.get(i)?, outline.get((i + 1) % n.max(1))?);
    // The way the edge faces: its direction turned a quarter to the right, for an outline that goes anticlockwise. It is read from the drawn ends, since an arrow's head keeps its own
    // length while the box is sized.
    let (ax, ay, bx, by) = (from_group(&a.x), from_group(&a.y), from_group(&b.x), from_group(&b.y));
    let (mx, my) = (format!("(({ax})+({bx}))*0.5"), format!("(({ay})+({by}))*0.5"));
    let facing = format!("NOT(((({by})-({ay}))*(Sheet.5!User.VanishX-({mx}))+(({ax})-({bx}))*(Sheet.5!User.VanishY-({my})))>0)");
    let (na, nb, fb, fa) = (near(a), near(b), far(b), far(a));
    Some(Path::polygon(vec![na, nb, fb, fa]).hidden_when(facing))
}

/// The front of a figure.
fn front(outline: &[Corner]) -> Path {
    Path::polygon(outline.iter().map(near).collect())
}

/// A face member whose shade says whether its first edge looks up or down (lighter) or to a side (darker).
fn shaded(name: &'static str, paths: Vec<Path>, level: bool) -> Member {
    let automatic = if level { "TINT(Sheet.5!FillForegnd,30)" } else { "SHADE(Sheet.5!FillForegnd,30)" };
    let formula = format!("IF(Sheet.5!User.AutoShadow,{automatic},SHADE(Sheet.5!FillForegnd,Sheet.5!User.ManualShade))");
    Member::new(name, paths).cell("FillForegnd", Cell::with_formula(&formula, None))
}

/// A front face and the faces round it: `groups` says which edges each face member draws.
fn solid(p: &mut Pen, outline: &[Corner], groups: &[&[usize]], degrees: f64) {
    perspective(p);
    if degrees != 0.0 {
        p.set("Angle", Cell::with_formula(&format!("{} deg", n9(degrees)), None));
    }
    for (edges, name) in groups.iter().zip(FACE_NAMES) {
        let level = edges
            .first()
            .and_then(|&i| Some((outline.get(i)?, outline.get((i + 1) % outline.len())?)))
            .is_some_and(|(a, b)| (b.share.0 - a.share.0).abs() > (b.share.1 - a.share.1).abs());
        let paths = edges.iter().filter_map(|&i| face(outline, i)).collect();
        p.member(shaded(name, paths, level));
    }
    p.member(Member::new("Front", vec![front(outline)]));
}

/// A disc in front with the side of a cylinder running toward the vanishing point.
fn cylinder(p: &mut Pen) {
    perspective(p);
    let d = "Sheet.5!User.Depth";
    let (vx, vy) = ("Sheet.5!User.VanishX", "Sheet.5!User.VanishY");
    // The back disc: its middle moved toward the point, and its size less by the depth.
    let (cx, cy) = (format!("Width*0.5+{d}*({vx}-Width*0.5)"), format!("Height*0.5+{d}*({vy}-Height*0.5)"));
    let shrink = format!("(1-{d}*0.5)");
    let back = Path::ellipse((f(cx.clone()), f(cy.clone())), f(format!("Width*0.5*{shrink}")), f(format!("Height*0.5*{shrink}")));
    // The way the side runs and the two places it leaves the discs, a quarter turn either side of it.
    let turn = format!("ATAN2({cy}-Height*0.5,{cx}-Width*0.5)");
    let near_at = |side: i8| (f(format!("Width*0.5-({side})*Width*0.5*SIN({turn})")), f(format!("Height*0.5+({side})*Height*0.5*COS({turn})")));
    let far_at = |side: i8| (f(format!("{cx}-({side})*Width*0.5*{shrink}*SIN({turn})")), f(format!("{cy}+({side})*Height*0.5*{shrink}*COS({turn})")));
    let side = Path::polygon(vec![near_at(1), far_at(1), far_at(-1), near_at(-1)]).unlined();
    let edges = [1, -1].map(|s| Path::from(near_at(s).0, near_at(s).1).line(far_at(s).0, far_at(s).1).open()).to_vec();
    p.member(shaded("Back", vec![back], false));
    p.member(shaded("Side", vec![side], true));
    p.member(Member::new("Edges", edges));
    p.member(Member::new("Front", vec![Path::full_ellipse()]));
}

/// The inside of a rectangular pit: its floor is the front face moved toward the vanishing point, kept inside the opening, and its walls join the two.
fn hole(p: &mut Pen) {
    perspective(p);
    let (vx, vy) = ("Sheet.5!User.VanishX", "Sheet.5!User.VanishY");
    let d = "Sheet.5!User.Depth";
    // The floor's edges, moved toward the point and held inside the opening.
    let x0 = held(&format!("{d}*{vx}"), "0", "Width");
    let x1 = held(&format!("Width+{d}*({vx}-Width)"), "0", "Width");
    let y0 = held(&format!("{d}*{vy}"), "0", "Height");
    let y1 = held(&format!("Height+{d}*({vy}-Height)"), "0", "Height");
    let floor = Path::polygon(vec![
        (f(x0.clone()), f(y0.clone())),
        (f(x1.clone()), f(y0.clone())),
        (f(x1.clone()), f(y1.clone())),
        (f(x0.clone()), f(y1.clone())),
    ]);
    let level = vec![
        Path::polygon(vec![(Z, Z), (w(1.0), Z), (f(x1.clone()), f(y0.clone())), (f(x0.clone()), f(y0.clone()))]),
        Path::polygon(vec![(f(x0.clone()), f(y1.clone())), (f(x1.clone()), f(y1.clone())), (w(1.0), h(1.0)), (Z, h(1.0))]),
    ];
    let sides = vec![
        Path::polygon(vec![(Z, Z), (f(x0.clone()), f(y0.clone())), (f(x0.clone()), f(y1.clone())), (Z, h(1.0))]),
        Path::polygon(vec![(f(x1.clone()), f(y0)), (w(1.0), Z), (w(1.0), h(1.0)), (f(x1), f(y1))]),
    ];
    p.member(shaded("Floor and walls", level, true));
    p.member(shaded("Sides", sides, false));
    p.member(shaded("Floor", vec![floor], true));
}

/// A right-angled band in perspective: its upright arm on the left (or the right) and its lying arm at the top (or the bottom).
fn elbow(p: &mut Pen, right: bool, top: bool) {
    p.handle_at(1, f(mm(6.0)), Z);
    p.user("Thickness", UserValue::Length(f(held(&p.hx(1), "Width*0.05", "MIN(Width,Height)*0.95"))));
    let t = "User.Thickness";
    let share = 6.0 / 40.0;
    // Arms up the left and along the top, anticlockwise from the bottom left; the others are its mirrors.
    let base: [(String, String, (f64, f64)); 6] = [
        ("0".to_owned(), "0".to_owned(), (0.0, 0.0)),
        (t.to_owned(), "0".to_owned(), (share, 0.0)),
        (t.to_owned(), format!("Height-{t}"), (share, 1.0 - share)),
        ("Width".to_owned(), format!("Height-{t}"), (1.0, 1.0 - share)),
        ("Width".to_owned(), "Height".to_owned(), (1.0, 1.0)),
        ("0".to_owned(), "Height".to_owned(), (0.0, 1.0)),
    ];
    let mut outline: Vec<Corner> = base
        .iter()
        .map(|(x, y, (sx, sy))| {
            let (x, sx) = if right { (mirrored_place(x, "Width").text(), 1.0 - sx) } else { (x.clone(), *sx) };
            let (y, sy) = if top { (y.clone(), *sy) } else { (mirrored_place(y, "Height").text(), 1.0 - sy) };
            corner(x, y, (sx, sy))
        })
        .collect();
    // A mirror in one direction turns the outline over, so it is taken the other way.
    if right == top {
        outline.reverse();
    }
    const GROUPS: &[&[usize]] = &[&[0], &[1], &[2], &[3], &[4], &[5]];
    solid(p, &outline, GROUPS, 0.0);
}

/// The edges of a box in perspective with no fill. The second form dashes the far face, which a box that hid nothing would not.
fn wireframe(p: &mut Pen, dashed: bool) {
    perspective(p);
    let outline = block_outline();
    let front_edges = front(&outline);
    let back = Path::polygon(outline.iter().map(far).collect());
    let joins = outline
        .iter()
        .map(|c| {
            let (n, f_) = (near(c), far(c));
            Path::from(n.0, n.1).line(f_.0, f_.1).open()
        })
        .collect::<Vec<_>>();
    let empty = Cell::constant(Value::from_text("0"));
    let mut back = Member::new("Back", vec![back]).cell("FillPattern", empty.clone());
    if dashed {
        back = back.cell("LinePattern", Cell::constant(Value::from_text("2")));
    }
    p.member(back);
    p.member(Member::new("Edges", joins).cell("FillPattern", empty.clone()));
    p.member(Member::new("Front", vec![front_edges]).cell("FillPattern", empty));
}

/// The mark of a vanishing point: a cross about its pin with its letters beside it, which no print shows.
fn vanishing_point(p: &mut Pen) {
    let arm = mm(2.0);
    p.path(Path::from(f(format!("-{arm}")), Z).line(f(arm.clone()), Z).open());
    p.path(Path::from(Z, f(format!("-{arm}"))).line(Z, f(arm.clone())).open());
    p.path(Path::ellipse((Z, Z), f(mm(1.0)), f(mm(1.0))).open());
    p.user("Locked", UserValue::Flag(true));
    p.set("LockDelete", Cell::with_formula("User.Locked", None));
    p.set("NonPrinting", Cell::constant(Value::from_text("1")));
    p.set("ObjType", Cell::constant(Value::from_text("4")));
    // No dynamic glue to it (M12), and no margins (M6).
    p.number("GlueType", 8.0);
    for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        p.number(side, 0.0);
    }
    for (name, value) in [("TxtPinX", mm(5.0)), ("TxtPinY", mm(2.0)), ("TxtWidth", mm(7.0)), ("TxtHeight", mm(4.0))] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    p.words("V.P.");
}
