use diacraft_metafile::{Cap, Clip, ClipPart, Drawn, Fill, Item, Join, Kind, Paint, Path, PathItem, Picture, Report, Seg, Stroke};

use super::*;

fn triangle(x: f32) -> Path {
    Path { segs: vec![Seg::Move([x, 0.0]), Seg::Line([x + 10.0, 0.0]), Seg::Line([x, 10.0]), Seg::Close] }
}

fn fill(alpha: u8) -> Option<Fill> {
    Some(Fill { paint: Paint::Solid([1, 2, 3, alpha]), even_odd: false })
}

fn stroke(width: f64) -> Option<Stroke> {
    let paint = Paint::Solid([0, 0, 0, 255]);
    Some(Stroke { paint, width, cap: Cap::Butt, join: Join::Miter, miter_limit: 10.0, dashes: Vec::new(), dash_offset: 0.0, dash_caps_inside: false })
}

fn item(clip: u32, path: Path, fill: Option<Fill>, stroke: Option<Stroke>) -> Item {
    Item { clip, drawn: Drawn::Path(Box::new(PathItem { path, fill, stroke })) }
}

/// For each piece of a picture of `items`, whether it has a fill and whether it has a line. Clips 1 and 2 hold the same path, 3 another.
fn made(items: Vec<Item>) -> Vec<(bool, bool)> {
    let clip = |x: f32| Clip { parts: vec![ClipPart { path: triangle(x), even_odd: false }] };
    let clips = vec![Clip::default(), clip(0.0), clip(0.0), clip(5.0)];
    let picture = Picture { kind: Kind::Emf, width: 100.0, height: 100.0, items, clips, report: Report::default() };
    let of = |piece: &Piece<'_>| match &piece.what {
        What::Outline { fill, line, .. } => (fill.is_some(), line.is_some()),
        _ => (false, false),
    };
    pieces(&picture).iter().map(of).collect()
}

#[test]
fn a_fill_and_the_line_round_it_at_once_are_one_piece() {
    assert_eq!(made(vec![item(0, triangle(0.0), fill(255), None), item(0, triangle(0.0), None, stroke(1.0))]), [(true, true)]);
    assert_eq!(
        made(vec![item(1, triangle(0.0), fill(255), None), item(2, triangle(0.0), None, stroke(1.0))]),
        [(true, true)],
        "two clips of one path"
    );
}

#[test]
fn another_path_another_clip_or_something_between_keeps_them_apart() {
    let two = [(true, false), (false, true)];
    assert_eq!(made(vec![item(0, triangle(0.0), fill(255), None), item(0, triangle(1.0), None, stroke(1.0))]), two);
    assert_eq!(made(vec![item(1, triangle(0.0), fill(255), None), item(3, triangle(0.0), None, stroke(1.0))]), two);
    let between = vec![item(0, triangle(0.0), fill(255), None), item(0, triangle(0.0), fill(0), None), item(0, triangle(0.0), None, stroke(1.0))];
    assert_eq!(made(between), two, "an item that shows nothing is between them all the same");
    // A second line round it is a shape of its own.
    let twice = vec![item(0, triangle(0.0), fill(255), None), item(0, triangle(0.0), None, stroke(3.0)), item(0, triangle(0.0), None, stroke(1.0))];
    assert_eq!(made(twice), [(true, true), (false, true)]);
}

#[test]
fn a_paint_that_is_see_through_and_a_line_of_no_width_are_none() {
    assert_eq!(
        made(vec![item(0, triangle(0.0), fill(0), stroke(1.0)), item(0, triangle(0.0), fill(255), stroke(0.0))]),
        [(false, true), (true, false)]
    );
    assert!(made(vec![item(0, triangle(0.0), fill(0), stroke(0.0))]).is_empty());
}
