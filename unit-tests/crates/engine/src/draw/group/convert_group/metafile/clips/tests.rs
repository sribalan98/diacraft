use diacraft_metafile::{Clip, ClipPart, Kind, Path, Picture, Report, Seg};

use super::*;

fn path(points: &[[f32; 2]]) -> Path {
    let segs = points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(*p) } else { Seg::Line(*p) }).chain([Seg::Close]).collect();
    Path { segs }
}

pub(super) fn square(x0: f32, y0: f32, x1: f32, y1: f32) -> Path {
    path(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

/// A picture 400 by 200 with no items and the clips `parts`, one part each.
pub(super) fn picture(parts: Vec<Path>) -> Picture {
    let clips =
        std::iter::once(Clip::default()).chain(parts.into_iter().map(|path| Clip { parts: vec![ClipPart { path, even_odd: false }] })).collect();
    Picture { kind: Kind::Emf, width: 400.0, height: 200.0, items: Vec::new(), clips, report: Report::default() }
}

pub(super) fn region(x0: f64, y0: f64, x1: f64, y1: f64) -> Region {
    Region { path: Rect::new(x0, y0, x1, y1).to_path(0.1), rule: FillRule::NonZero }
}

#[test]
fn a_fill_is_whole_cut_or_gone() {
    let picture = picture(vec![square(0.0, 0.0, 200.0, 200.0), path(&[[0.0, 0.0], [200.0, 0.0], [0.0, 200.0]])]);
    let mut clips = Clips::new(&picture);
    let mut sweeps = Sweeps::default();
    assert!(matches!(clips.fill(1, &region(10.0, 10.0, 50.0, 50.0), &mut sweeps), Kept::Whole));
    assert!(matches!(clips.fill(1, &region(210.0, 10.0, 250.0, 50.0), &mut sweeps), Kept::Nothing));
    let Kept::Cut(cut) = clips.fill(1, &region(100.0, 0.0, 300.0, 100.0), &mut sweeps) else { panic!("cut") };
    let b = cut.bounding_box();
    assert!((b.x0 - 100.0).abs() < 1.0e-6 && (b.x1 - 200.0).abs() < 1.0e-6 && (b.y1 - 100.0).abs() < 1.0e-6, "{b:?}");
    // A clip that is no rectangle: inside it, across its slanted side, and in the corner of its box that it leaves out.
    assert!(matches!(clips.fill(2, &region(10.0, 10.0, 50.0, 50.0), &mut sweeps), Kept::Whole));
    assert!(matches!(clips.fill(2, &region(50.0, 50.0, 150.0, 150.0), &mut sweeps), Kept::Cut(_)));
    assert!(matches!(clips.fill(2, &region(150.0, 150.0, 190.0, 190.0), &mut sweeps), Kept::Nothing));
}

#[test]
fn what_reaches_past_a_clip_by_less_than_a_unit_is_inside_it() {
    let picture = picture(vec![square(0.0, 0.0, 200.0, 200.0)]);
    let mut clips = Clips::new(&picture);
    assert!(clips.holds(1, Rect::new(100.0, 0.0, 200.9, 100.0)));
    assert!(!clips.holds(1, Rect::new(100.0, 0.0, 201.1, 100.0)));
    // The edge of the frame is a clip too.
    assert!(clips.holds(0, Rect::new(-0.5, 0.0, 400.0, 200.0)));
    assert!(!clips.holds(0, Rect::new(-2.0, 0.0, 400.0, 200.0)));
}

#[test]
fn an_empty_part_of_a_clip_lets_nothing_through() {
    let picture = picture(vec![Path::default()]);
    let mut clips = Clips::new(&picture);
    assert!(matches!(clips.fill(1, &region(10.0, 10.0, 50.0, 50.0), &mut Sweeps::default()), Kept::Nothing));
}

#[test]
fn a_line_is_told_by_what_it_paints_and_not_by_its_box() {
    // A line across the corner that the clip's slanted side leaves out: its box meets the clip, it does not.
    let picture = picture(vec![path(&[[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]])]);
    let mut clips = Clips::new(&picture);
    let mut line = BezPath::new();
    line.move_to((20.0, 150.0));
    line.line_to((150.0, 20.0));
    let pen = mf::Stroke {
        paint: mf::Paint::Solid([0, 0, 0, 255]),
        width: 2.0,
        cap: mf::Cap::Butt,
        join: mf::Join::Miter,
        miter_limit: 10.0,
        dashes: Vec::new(),
        dash_offset: 0.0,
        dash_caps_inside: false,
    };
    let mut sweeps = Sweeps::default();
    let held = clips.other(1, line.bounding_box(), &mut sweeps, |clips, sweeps| clips.line(&line, &pen, sweeps).map(|r| vec![r]));
    assert_eq!(held, Held::Nothing);
}

#[test]
fn a_line_that_goes_nowhere_paints_no_area() {
    let picture = picture(vec![square(0.0, 0.0, 200.0, 200.0)]);
    let clips = Clips::new(&picture);
    let mut line = BezPath::new();
    line.move_to((50.0, 50.0));
    line.line_to((50.0, 50.0));
    line.move_to((80.0, 80.0));
    line.close_path();
    let pen = mf::Stroke {
        paint: mf::Paint::Solid([0, 0, 0, 255]),
        width: 6.0,
        cap: mf::Cap::Round,
        join: mf::Join::Round,
        miter_limit: 10.0,
        dashes: Vec::new(),
        dash_offset: 0.0,
        dash_caps_inside: false,
    };
    let area = clips.line(&line, &pen, &mut Sweeps::default());
    assert!(area.is_none(), "{:?}", area.map(|region| region.path.bounding_box()));
}
