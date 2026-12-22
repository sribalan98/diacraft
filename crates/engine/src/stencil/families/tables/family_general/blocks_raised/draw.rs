//! **Our own geometry of the 19 Blocks Raised**, written from the words about each look in (M18) and from the handles and menu rows it
//! records (`facts.rs`). A raised figure is a face with a shadow along the edges that face away from the light: for each edge of the face a quadrilateral reaches from the edge by the shadow's
//! offset, and shows only while the edge faces that way. Nothing is traced from, or measured on, another application's drawing.

use diacraft_doc::Cell;

use super::super::figure::{E, Member, Path, Pen, UserValue, Z, f, h, mirrored_place, mm, w};

/// How far the shadow reaches by default, as a share of the smaller side.
const SHADOW: f64 = 0.1;

/// A vertex of an outline: its place as formulas for the top shape.
#[derive(Clone)]
struct Corner {
    at: (E, E),
}

/// Draws the Blocks Raised master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.75);
    p.text_points(8.0);
    shadow_cells(p);
    match id {
        "blocks-raised.square-block" => square(p),
        "blocks-raised.circle" => circle(p),
        "blocks-raised.frame" => frame(p),
        "blocks-raised.horizontal-bar" => bar(p, ["Open Left End Only", "Open Right End Only"], 0.0),
        "blocks-raised.vertical-bar" => bar(p, ["Open Top End Only", "Open Bottom End Only"], -90.0),
        "blocks-raised.left-arrow" => arrow(p, 0.0, false, false),
        "blocks-raised.right-arrow" => arrow(p, 0.0, true, false),
        "blocks-raised.up-arrow" => arrow(p, -90.0, false, false),
        "blocks-raised.down-arrow" => arrow(p, 90.0, false, false),
        "blocks-raised.left-right-arrow" => double_arrow(p, 0.0),
        "blocks-raised.up-down-arrow" => double_arrow(p, -90.0),
        "blocks-raised.left-arrow-open" => arrow(p, 0.0, false, true),
        "blocks-raised.right-arrow-open" => arrow(p, 0.0, true, true),
        "blocks-raised.up-arrow-open" => arrow(p, -90.0, false, true),
        "blocks-raised.down-arrow-open" => arrow(p, 90.0, false, true),
        // The arms of elbow 2 are those of elbow 1 turned a quarter to the right.
        "blocks-raised.elbow-1" => elbow(p, ["Open Bottom End", "Open Right End"], false, false, 0.0),
        "blocks-raised.elbow-2" => elbow(p, ["Open Left End", "Open Bottom End"], false, false, -90.0),
        "blocks-raised.elbow-3" => elbow(p, ["Open Top End", "Open Right End"], true, false, 0.0),
        "blocks-raised.elbow-4" => elbow(p, ["Open Top End", "Open Left End"], true, true, 0.0),
        _ => {}
    }
}

fn held(value: &str, least: &str, most: &str) -> String {
    format!("MIN(MAX({value},{least}),{most})")
}

/// The shadow's offset and the menu that says whether the program or a person sets it. The automatic shadow falls down and to the right on the page (S-R7, a drawing-wide direction), so the
/// offset, which is written in the shape's own frame, is the page's turned back by the shape's angle and its flips. A manual shadow starts at the same place and is then the person's own.
fn shadow_cells(p: &mut Pen) {
    let depth = format!("MIN(Width,Height)*{}", crate::stencil::number_text(SHADOW));
    let right = format!("IF(FlipX,-1,1)*{depth}*(COS(Angle)-SIN(Angle))");
    let down = format!("-IF(FlipY,-1,1)*{depth}*(SIN(Angle)+COS(Angle))");
    p.user("AutoShadow", UserValue::Flag(true));
    p.user("ManualShadowX", UserValue::Length(f(right.clone())));
    p.user("ManualShadowY", UserValue::Length(f(down.clone())));
    p.user("ShadowX", UserValue::Length(f(format!("IF(User.AutoShadow,{right},User.ManualShadowX)"))));
    p.user("ShadowY", UserValue::Length(f(format!("IF(User.AutoShadow,{down},User.ManualShadowY)"))));
    p.tick("Automatic Shadow", "User.AutoShadow");
    p.tick("Manual Shadow", "NOT(User.AutoShadow)");
}

fn corner(x: E, y: E) -> Corner {
    Corner { at: (x, y) }
}

/// A corner at shares of the box.
fn at(x: f64, y: f64) -> Corner {
    corner(w(x), h(y))
}

/// A coordinate of the top shape, read from a member: every `User.` reads the group's.
fn from_group(e: &E) -> String {
    e.text().replace("User.", "Sheet.5!User.").replace("Controls.", "Sheet.5!Controls.")
}

/// The face as a path of the group's own coordinates, read by a member.
fn face(corners: &[Corner]) -> Path {
    Path::polygon(corners.iter().map(|c| (f(from_group(&c.at.0)), f(from_group(&c.at.1)))).collect())
}

/// The shadow quadrilaterals of the edges `from..to` of a face whose corners go anticlockwise.
fn shadow(corners: &[Corner], edges: std::ops::Range<usize>) -> Vec<Path> {
    let n = corners.len();
    edges
        .filter(|&i| i < n)
        .filter_map(|i| {
            let (a, b) = (corners.get(i)?, corners.get((i + 1) % n)?);
            let (ax, ay) = (from_group(&a.at.0), from_group(&a.at.1));
            let (bx, by) = (from_group(&b.at.0), from_group(&b.at.1));
            // The way the edge faces, from its drawn ends: its direction turned a quarter to the right, for an outline that goes anticlockwise.
            let facing = format!("NOT(((({by})-({ay}))*Sheet.5!User.ShadowX+(({ax})-({bx}))*Sheet.5!User.ShadowY)>0)");
            let shifted = |x: &str, y: &str| (f(format!("{x}+Sheet.5!User.ShadowX")), f(format!("{y}+Sheet.5!User.ShadowY")));
            let (b2, a2) = (shifted(&bx, &by), shifted(&ax, &ay));
            Some(Path::polygon(vec![(f(ax), f(ay)), (f(bx), f(by)), (b2.0, b2.1), (a2.0, a2.1)]).hidden_when(facing).unlined())
        })
        .collect()
}

fn shaded(name: &'static str, paths: Vec<Path>) -> Member {
    Member::new(name, paths).tinted(-40)
}

fn square(p: &mut Pen) {
    let corners = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    p.member(shaded("Shadow", shadow(&corners, 0..4)));
    p.member(Member::new("Face", vec![face(&corners)]));
}

/// A disc and the crescent its shadow leaves: a second disc, offset by the shadow, behind it.
fn circle(p: &mut Pen) {
    let shade =
        Path::ellipse((f("Width*0.5+Sheet.5!User.ShadowX".to_owned()), f("Height*0.5+Sheet.5!User.ShadowY".to_owned())), w(0.5), h(0.5)).unlined();
    p.member(shaded("Shadow", vec![shade]));
    p.member(Member::new("Face", vec![Path::full_ellipse()]));
}

/// A square ring: the face is the ring, and each of its two outlines casts a shadow of its own.
fn frame(p: &mut Pen) {
    let (t0, t1) = (f(mm(6.0)), f(mm(6.0)));
    p.handle_at(0, t0, t1);
    p.user("Border", UserValue::Length(f(held(&p.hx(0), "MIN(Width,Height)*0.02", "MIN(Width,Height)*0.45"))));
    let t = "User.Border";
    let outer = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    // The hole goes the other way round, so that its edges face into it.
    let inner = [
        corner(f(t), f(t)),
        corner(f(t), f(format!("Height-{t}"))),
        corner(f(format!("Width-{t}")), f(format!("Height-{t}"))),
        corner(f(format!("Width-{t}")), f(t)),
    ];
    p.member(shaded("Outer shadow", shadow(&outer, 0..4)));
    p.member(shaded("Inner shadow", shadow(&inner, 0..4)));
    p.member(Member::new("Face", vec![face(&outer), face(&inner)]));
}

/// The end line of a face, shown unless the menu opened that end: `value` is the `OpenEnd` that opens it alone.
fn end_line(a: &Corner, b: &Corner, value: u8) -> Path {
    Path::from(f(from_group(&a.at.0)), f(from_group(&a.at.1)))
        .line(f(from_group(&b.at.0)), f(from_group(&b.at.1)))
        .open()
        .hidden_when(format!("OR(Sheet.5!User.OpenEnd=0,Sheet.5!User.OpenEnd={value})"))
}

/// The open ends of a bar or an elbow: 3 both closed (the start), 1 the first open, 2 the second open, 0 both open.
fn ends(p: &mut Pen, names: [&'static str; 2]) {
    p.user("OpenEnd", UserValue::Number(E::N(3.0)));
    let [first, second] = names;
    for (label, value) in [(first, 1), (second, 2), ("Open Both Ends", 0), ("Close Both Ends", 3)] {
        p.tick(label, format!("User.OpenEnd={value}"));
    }
}

/// The outline of the face without its edge lines `skip` (by their place), as open strokes.
fn rails(corners: &[Corner], skip: &[usize]) -> Vec<Path> {
    let n = corners.len();
    (0..n)
        .filter(|i| !skip.contains(i))
        .filter_map(|i| {
            let (a, b) = (corners.get(i)?, corners.get((i + 1) % n)?);
            Some(Path::from(f(from_group(&a.at.0)), f(from_group(&a.at.1))).line(f(from_group(&b.at.0)), f(from_group(&b.at.1))).open())
        })
        .collect()
}

fn turned(p: &mut Pen, degrees: f64) {
    if degrees != 0.0 {
        p.set("Angle", Cell::with_formula(&format!("{} deg", crate::stencil::number_text(degrees)), None));
    }
}

/// A long raised bar whose two ends are closed or open.
fn bar(p: &mut Pen, names: [&'static str; 2], degrees: f64) {
    ends(p, names);
    turned(p, degrees);
    let corners = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    // Edge 3 is the left end and edge 1 the right.
    let mut face_paths = vec![face(&corners).unlined()];
    face_paths.extend(rails(&corners, &[1, 3]));
    p.member(shaded("Shadow", shadow(&corners, 0..4)));
    p.member(Member::new("Face", face_paths));
    let left = end_line(&corners[3], &corners[0], 1);
    let right = end_line(&corners[1], &corners[2], 2);
    p.member(Member::new("Ends", vec![left, right]));
}

/// A thick arrow with its head at the left (or the right) and a shadow; the tail may be open.
fn arrow(p: &mut Pen, degrees: f64, points_right: bool, open: bool) {
    p.user("OpenTail", UserValue::Flag(open));
    turned(p, degrees);
    let head = "MIN(Height*0.75,Width*0.5)";
    // A left arrow, anticlockwise from the head's tip; a right arrow is its mirror, taken the other way round so that it stays anticlockwise.
    let mirror = |x: &str| if points_right { mirrored_place(x, "Width") } else { f(x.to_owned()) };
    let mut corners = vec![
        corner(mirror("0"), h(0.5)),
        corner(mirror(head), Z),
        corner(mirror(head), h(0.25)),
        corner(mirror("Width"), h(0.25)),
        corner(mirror("Width"), h(0.75)),
        corner(mirror(head), h(0.75)),
        corner(mirror(head), h(1.0)),
    ];
    // Edge 3, from corner 3 to 4, is the tail.
    let tail_edge = if points_right {
        corners.reverse();
        2
    } else {
        3
    };
    let mut paths = vec![face(&corners).unlined()];
    paths.extend(rails(&corners, &[tail_edge]));
    let tail = match (corners.get(tail_edge), corners.get(tail_edge + 1)) {
        (Some(a), Some(b)) => vec![
            Path::from(f(from_group(&a.at.0)), f(from_group(&a.at.1)))
                .line(f(from_group(&b.at.0)), f(from_group(&b.at.1)))
                .open()
                .hidden_when("Sheet.5!User.OpenTail"),
        ],
        _ => Vec::new(),
    };
    p.member(shaded("Shadow", shadow(&corners, 0..corners.len().min(4))));
    p.member(shaded("Shadow end", shadow(&corners, 4..corners.len())));
    p.member(Member::new("Face", paths));
    p.member(Member::new("Tail", tail));
}

/// A thick arrow with heads at both ends and a shadow.
fn double_arrow(p: &mut Pen, degrees: f64) {
    turned(p, degrees);
    let head = "MIN(Height*0.75,Width*0.4)";
    let right = format!("Width-{head}");
    let corners = vec![
        at(0.0, 0.5),
        corner(f(head), Z),
        corner(f(head), h(0.25)),
        corner(f(right.clone()), h(0.25)),
        corner(f(right.clone()), Z),
        at(1.0, 0.5),
        corner(f(right.clone()), h(1.0)),
        corner(f(right), h(0.75)),
        corner(f(head), h(0.75)),
        corner(f(head), h(1.0)),
    ];
    p.member(shaded("Shadow", shadow(&corners, 0..5)));
    p.member(shaded("Shadow end", shadow(&corners, 5..10)));
    p.member(Member::new("Face", vec![face(&corners)]));
}

/// A right-angled band: one arm reaches the bottom (or the top when `up`) and the other the right (or the left when `left`).
fn elbow(p: &mut Pen, names: [&'static str; 2], up: bool, left: bool, degrees: f64) {
    ends(p, names);
    turned(p, degrees);
    let t0 = f(mm(10.0));
    p.handle_at(0, t0.clone(), t0);
    p.user("Thickness", UserValue::Length(f(held(&p.hx(0), "MIN(Width,Height)*0.05", "MIN(Width,Height)*0.9"))));
    // Elbow 1 is drawn with its arms down and to the right, from the end of the first arm anticlockwise; the others mirror it.
    let t = "User.Thickness";
    let base: [(String, String); 6] = [
        ("0".to_owned(), "0".to_owned()),
        (t.to_owned(), "0".to_owned()),
        (t.to_owned(), format!("Height-{t}")),
        ("Width".to_owned(), format!("Height-{t}")),
        ("Width".to_owned(), "Height".to_owned()),
        ("0".to_owned(), "Height".to_owned()),
    ];
    let mut corners: Vec<Corner> = base
        .iter()
        .map(|(x, y)| {
            let x = if left { mirrored_place(x, "Width") } else { f(x.clone()) };
            let y = if up { mirrored_place(y, "Height") } else { f(y.clone()) };
            corner(x, y)
        })
        .collect();
    // The ends are the edges from corner 0 to 1 (the first arm) and from corner 3 to 4 (the second). A mirror in one direction turns the outline over, so it is taken the other way.
    let mut end_edges = [0, 3];
    if left != up {
        corners.reverse();
        // Reversed, the edge from old corner `i` to `i+1` runs from place `n-2-i` to the next one.
        end_edges = end_edges.map(|i| (corners.len() + corners.len() - 2 - i) % corners.len());
    }
    let end_of = |at: usize| (corners.get(at).cloned(), corners.get((at + 1) % corners.len()).cloned());
    let mut ends_of = Vec::new();
    for (value, at) in [(1_u8, end_edges[0]), (2, end_edges[1])] {
        if let (Some(a), Some(b)) = end_of(at) {
            ends_of.push(end_line(&a, &b, value));
        }
    }
    // The words stand on an arm, as thick as it (M6): the bottom one, but the left one for the second elbow, turned to run along it.
    let words: [(&str, &str); 4] = if p.facts.id == "blocks-raised.elbow-2" {
        [("TxtPinX", "User.Thickness*0.5"), ("TxtPinY", "Height*0.5"), ("TxtWidth", "Height"), ("TxtHeight", "User.Thickness")]
    } else {
        [("TxtPinX", "Width*0.5"), ("TxtPinY", "User.Thickness*0.5"), ("TxtWidth", "Width"), ("TxtHeight", "User.Thickness")]
    };
    for (name, value) in words {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    if p.facts.id == "blocks-raised.elbow-2" {
        p.set("TxtAngle", Cell::with_formula("270 deg", None));
    }
    let mut paths = vec![face(&corners).unlined()];
    paths.extend(rails(&corners, &end_edges));
    p.member(shaded("Shadow", shadow(&corners, 0..corners.len())));
    p.member(Member::new("Face", paths));
    // The reference's second elbow and third have a member for each end; the others one for both.
    if p.facts.kind == super::super::figure::Kind::Group(4) {
        for (n, path) in ends_of.into_iter().enumerate() {
            p.member(Member::new(if n == 0 { "First end" } else { "Second end" }, vec![path]));
        }
    } else {
        p.member(Member::new("Ends", ends_of));
    }
}
