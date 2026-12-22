use super::*;

/// The most a number is (`format.shape`'s own limit).
const MAX_NUMBER: u8 = 45;

/// How many units of a mark's size the farthest of its points lies behind the tip: what a picture of it must leave room for.
fn reach(art: &Art) -> f32 {
    let far = |points: &[At]| points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    art.pieces
        .iter()
        .map(|piece| match piece {
            Piece::Open(points) => far(points),
            Piece::Solid(form) | Piece::Ring(form) => match form {
                Form::Poly(points) => far(points),
                Form::Disc(x, r) | Form::Square(x, r) => x + r,
            },
        })
        .fold(0.0, f32::max)
}

/// Every number from 1 to 45 has art, 0 and anything past 45 has none, and each name is its own: a menu of the 46 rows tells them apart.
#[test]
fn every_line_end_has_a_name_and_a_picture_and_the_names_differ() {
    assert!(art(0).is_none() && art(46).is_none() && art(254).is_none());
    for n in 1..=MAX_NUMBER {
        assert!(art(n).is_some(), "no art for {n}");
    }
    assert_eq!(NAMES.len(), usize::from(MAX_NUMBER) + 1);
    let mut names: Vec<&str> = NAMES.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), NAMES.len(), "two numbers share a name");
    assert_eq!(NAMES[0], "None");
}

/// A picture leaves room for itself: no mark reaches more than 6 units back (the disc and a long diamond are the longest), and the shaft stops within the mark.
#[test]
fn no_picture_reaches_further_back_than_the_room_a_menu_row_gives() {
    for n in 1..=MAX_NUMBER {
        let Some(a) = art(n) else { continue };
        let r = reach(&a);
        assert!(r > 0.0 && r <= 6.0 + 1e-6, "{n} reaches {r}");
        assert!(a.stop() <= r + 1e-6, "{n}: the shaft stops at {} and the mark ends at {r}", a.stop());
    }
}

/// Every shape a [`paint`] of line end `number` made, with `fill` for the closed part of a hollow mark.
fn painted(number: u8, fill: Color32) -> Vec<Shape> {
    let art = art(number).expect("a picture");
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), pos2(60.0, 20.0), -1.0, 4.0, &art, crate::theme::Tokens::light().stencil_ink, fill);
    });
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// How many shapes are painted in this colour as a fill: polygons, rectangles and circles.
fn filled_with(shapes: &[Shape], colour: Color32) -> usize {
    shapes
        .iter()
        .filter(|s| match s {
            Shape::Path(p) => p.fill == colour,
            Shape::Rect(r) => r.fill == colour,
            Shape::Circle(c) => c.fill == colour,
            _ => false,
        })
        .count()
}

/// The picture of a hollow mark paints its closed part with the fill it is given (the theme's tile fill, transparent in both themes) before its outline; a solid mark is
/// ink and an open one has no closed part, so neither takes it.
#[test]
fn the_closed_part_of_a_hollow_marks_picture_takes_the_fill_it_is_given_and_a_solid_or_open_one_does_not() {
    let (green, clear) = (crate::theme::Tokens::light().accent, crate::theme::Tokens::light().stencil_fill);
    assert!(green.a() > 0 && clear.a() == 0 && green != crate::theme::Tokens::light().stencil_ink, "the tokens the test relies on");
    let hollow = [14, 15, 16, 17, 18, 19, 20, 21, 22, 29, 30, 31, 32, 33, 34, 40, 41];
    for number in hollow {
        let shapes = painted(number, green);
        assert!(filled_with(&shapes, green) >= 1, "number {number}: the closed part is painted");
        let outline = shapes.iter().position(|s| {
            matches!(s, Shape::Path(p) if p.closed && p.fill == clear)
                || matches!(s, Shape::Rect(r) if r.fill == clear && r.stroke.width > 0.0)
                || matches!(s, Shape::Circle(c) if c.fill == clear && c.stroke.width > 0.0)
        });
        let first_fill = shapes.iter().position(|s| match s {
            Shape::Path(p) => p.fill == green,
            Shape::Rect(r) => r.fill == green,
            Shape::Circle(c) => c.fill == green,
            _ => false,
        });
        assert!(first_fill < outline, "number {number}: the fill comes before the first outline");
        assert_eq!(filled_with(&painted(number, clear), green), 0);
    }
    for number in [2, 4, 5, 10, 11, 13, 39, 1, 3, 12, 24, 43] {
        assert_eq!(filled_with(&painted(number, green), green), 0, "number {number} has no hollow part");
    }
}
