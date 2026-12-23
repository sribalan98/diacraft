//! Fills, lines, see-through fills, gradients and clips.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write EMF record fields and use known small sizes and finite coordinates"
)]

use diacraft_color::Rgba;
use diacraft_metafile::{Cap as MCap, Drawn, Join as MJoin, Paint as MPaint, Seg};
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Target};
use kurbo::{BezPath, Cap, Join, Point};

use crate::r;
use crate::support::{area2, body, check_fixed_bytes, check_head, close, end, line, outline_figures, poly, polypoly16, pts16, read, records, target};

const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };
const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
const BLUE: Rgba = Rgba { r: 0, g: 0, b: 255, a: 255 };

fn v1_path() -> BezPath {
    poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true)
}

/// The points of a figure the reader gives, each within a thousandth of a pixel of the one wanted, the figure closed.
fn figure_is(segs: &[Seg], want: &[[f32; 2]]) {
    assert_eq!(segs.len(), want.len() + 1, "{segs:?}");
    for (k, (seg, w)) in segs.iter().zip(want).enumerate() {
        let (Seg::Move(p) | Seg::Line(p)) = seg else { panic!("a straight figure: {segs:?}") };
        assert!((p[0] - w[0]).abs() < 1.0e-3 && (p[1] - w[1]).abs() < 1.0e-3, "point {k}: {p:?}, not {w:?}");
        assert_eq!(matches!(seg, Seg::Move(_)), k == 0, "{segs:?}");
    }
    assert_eq!(segs.last(), Some(&Seg::Close));
}

/// The figures of a path the reader gives, each its segments from a start to its close.
fn read_figures(segs: &[Seg]) -> Vec<&[Seg]> {
    segs.chunk_by(|_, b| !matches!(b, Seg::Move(_))).collect()
}

/// As amended: a line with butt caps and a mitre join needs a geometric pen,
/// so it is its filled outline: the fill goes alone, then the line's outline in one `EMR_POLYPOLYGON16`, its outer edge
/// clockwise and its hole counterclockwise, with a black brush, `WINDING` and `NULL_PEN`; at the frame's true size.
#[test]
fn v1_a_fill_then_its_line_s_outline_at_the_true_size() {
    let mut t = target(2.0, 1.0);
    let path = v1_path();
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    check_head(&bytes, 192, 96);
    assert_eq!((records(&bytes).len(), bytes.len()), (26, 560));
    let outer: &[[i32; 2]] = &[[350, 350], [2530, 350], [2530, 1090], [350, 1090]];
    let hole: &[[i32; 2]] = &[[370, 370], [370, 1070], [2510, 1070], [2510, 370]];
    let mut want = vec![
        r!(19; 2),
        r!(39; 3, 0, 0x0000_00FF, 0),
        r!(37; 3),
        r!(59),
        r!(27; 360, 1080),
        r!(6; 360, 360, 2520, 1080, 3, 2520, 1080, 2520, 360, 360, 360),
        r!(61),
        r!(60),
        r!(62; 360, 360, 2520, 1080),
        r!(39; 4, 0, 0, 0),
        r!(37; 4),
        r!(40; 3),
        r!(37; 0x8000_0008u32),
        polypoly16([350, 350, 2530, 1090], &[outer, hole]),
    ];
    want.extend(end(None, Some(4), None));
    assert_eq!(body(&bytes), want);
    assert_eq!(records(&bytes).iter().find(|r| r.ty == 91).unwrap().body.len() + 8, 72, "a 72-byte EMR_POLYPOLYGON16");
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    for no in [95, 58, 63, 64, 38, 86] {
        assert!(!types.contains(&no), "no record {no}: {types:?}");
    }
    check_fixed_bytes(&outline_figures(&bytes));

    let pic = read(&bytes);
    assert_eq!((pic.width, pic.height), (192.0, 96.0), "frame");
    assert_eq!(pic.items.len(), 2, "the fill, then the line's outline");
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(p.path.segs, vec![Seg::Move([24.0, 72.0]), Seg::Line([168.0, 72.0]), Seg::Line([168.0, 24.0]), Seg::Line([24.0, 24.0]), Seg::Close]);
    let fill = p.fill.as_ref().unwrap();
    assert_eq!(fill.paint, MPaint::Solid([255, 0, 0, 255]));
    assert!(!fill.even_odd);
    assert!(p.stroke.is_none(), "the fill has no line");
    let Drawn::Path(o) = &pic.items[1].drawn else { panic!("a path") };
    assert!(o.stroke.is_none(), "the outline is filled, not stroked");
    let fill = o.fill.as_ref().unwrap();
    assert_eq!(fill.paint, MPaint::Solid([0, 0, 0, 255]));
    assert!(!fill.even_odd, "non-zero");
    let figures = read_figures(&o.path.segs);
    assert_eq!(figures.len(), 2);
    let (a, b, c, d) = (70.0 / 3.0, 506.0 / 3.0, 218.0 / 3.0, 74.0 / 3.0);
    figure_is(figures[0], &[[a, a], [b, a], [b, c], [a, c]]);
    let (e, f, g) = (502.0 / 3.0, 214.0 / 3.0, d);
    figure_is(figures[1], &[[g, g], [g, f], [e, f], [e, g]]);
}

/// A fill that a line on another path follows is written alone, then the line (here its outline).
#[test]
fn a_fill_and_a_line_on_another_path_are_two_items() {
    let mut t = target(2.0, 1.0);
    t.fill(&v1_path(), &Paint::Solid(RED), false);
    t.stroke(&poly(&[(0.25, 0.25), (1.75, 0.75)], false), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    assert!(types.contains(&62) && types.contains(&86) && !types.contains(&63) && !types.contains(&64), "{types:?}");
    assert_eq!(read(&bytes).items.len(), 2);
}

/// A fill and its round solid line on one closed path of lines are still one `EMR_POLYGON16` with the brush
/// and the `EMR_CREATEPEN` pen.
#[test]
fn a_fill_and_its_round_line_are_one_polygon() {
    let mut t = target(2.0, 1.0);
    let path = v1_path();
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let mut want = vec![
        r!(19; 2),
        r!(39; 3, 0, 0x0000_00FF, 0),
        r!(37; 3),
        r!(38; 1, 0, 20, 0, 0),
        r!(37; 1),
        pts16(86, [350, 350, 2530, 1090], &[[360, 1080], [2520, 1080], [2520, 360], [360, 360]]),
    ];
    want.extend(end(Some(1), Some(3), None));
    assert_eq!(body(&bytes), want);
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 1, "one item: a fill and a line together");
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert!(p.fill.is_some());
    let stroke = p.stroke.as_ref().unwrap();
    assert!(close(stroke.width, 20.0 / 15.0, 1.0e-6), "{}", stroke.width);
    assert_eq!((stroke.cap, stroke.join), (MCap::Round, MJoin::Round));
}

fn v2_path() -> BezPath {
    let mut p = BezPath::new();
    p.move_to((0.1, 0.1));
    p.curve_to((0.1, 0.9), (0.9, 0.9), (0.9, 0.1));
    p.move_to((0.1, 0.1));
    p.quad_to((0.5, 0.9), (0.9, 0.1));
    p
}

/// As amended: curves are `EMR_POLYBEZIER16` records, the brush deselected, with a round pen and no
/// mitre limit. The round pen is the 28-byte `EMR_CREATEPEN`: 24 bytes fewer than the
/// geometric pen it replaces, so 404 bytes and the same 17 records.
#[test]
fn v2_curves_and_a_raised_quadratic() {
    let mut t = target(1.0, 1.0);
    t.stroke(&v2_path(), &line(2.0, Cap::Round, Join::Round), &Paint::Solid(BLUE));
    let bytes = t.finish().unwrap();
    check_head(&bytes, 96, 96);
    assert_eq!((records(&bytes).len(), bytes.len()), (17, 404));
    let mut want = vec![
        r!(37; 0x8000_0005u32),
        r!(38; 1, 0, 40, 0, 0x00FF_0000),
        r!(37; 1),
        pts16(85, [124, 124, 1316, 1316], &[[144, 1296], [144, 144], [1296, 144], [1296, 1296]]),
        pts16(85, [124, 508, 1316, 1316], &[[144, 1296], [528, 528], [912, 528], [1296, 1296]]),
    ];
    want.extend(end(Some(1), None, None));
    assert_eq!(body(&bytes), want);
    // Two records, one a figure: the first curve, then the raised quadratic.
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 2);
    let Drawn::Path(first) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(first.path.segs, vec![Seg::Move([9.6, 86.4]), Seg::Cubic([9.6, 9.6], [86.4, 9.6], [86.4, 86.4])]);
    let Drawn::Path(second) = &pic.items[1].drawn else { panic!("a path") };
    assert_eq!(second.path.segs, vec![Seg::Move([9.6, 86.4]), Seg::Cubic([35.2, 35.2], [60.8, 35.2], [86.4, 86.4])]);
    for p in [first, second] {
        let s = p.stroke.as_ref().unwrap();
        assert!(close(s.width, 40.0 / 15.0, 1.0e-6));
        assert_eq!((s.cap, s.join), (MCap::Round, MJoin::Round));
    }
}

/// The points of each `EMR_POLYBEZIER16` and `EMR_POLYLINE16` of the file.
fn point_counts(bytes: &[u8], ty: u32) -> Vec<u32> {
    records(bytes).iter().filter(|r| r.ty == ty).map(|r| r.u32_at(16)).collect()
}

/// As amended: a long run is cut at the points one record may hold, 1,360 to a `POLYBEZIER16` record (a start and
/// 453 curves) and 1,360 to a `POLYLINE16`, each going on from the last point.
#[test]
fn v2_long_runs_are_cut_at_the_record_caps() {
    let mut curves = BezPath::new();
    curves.move_to((0.1, 0.1));
    for i in 0..500 {
        let x = 0.1 + f64::from(i) * 0.001;
        curves.curve_to((x, 0.2), (x + 0.0005, 0.2), (x + 0.001, 0.1));
    }
    let mut t = target(1.0, 1.0);
    t.stroke(&curves, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!(point_counts(&bytes, 85), vec![1_360, 142]);
    let pic = read(&bytes);
    assert_eq!(
        pic.items
            .iter()
            .flat_map(|i| match &i.drawn {
                Drawn::Path(p) => p.path.segs.clone(),
                _ => Vec::new(),
            })
            .filter(|s| matches!(s, Seg::Cubic(..)))
            .count(),
        500
    );

    let points: Vec<(f64, f64)> = (0..3_001).map(|i| (0.1 + f64::from(i) * 0.0002, if i % 2 == 0 { 0.1 } else { 0.2 })).collect();
    let mut t = target(1.0, 1.0);
    t.stroke(&poly(&points, false), &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!(point_counts(&bytes, 87), vec![1_360, 1_360, 283]);
    let pic = read(&bytes);
    assert_eq!(
        pic.items
            .iter()
            .flat_map(|i| match &i.drawn {
                Drawn::Path(p) => p.path.segs.clone(),
                _ => Vec::new(),
            })
            .filter(|s| matches!(s, Seg::Line(..)))
            .count(),
        3_000
    );
}

/// A closed figure of `n` straight segments: `n` points on a circle of 0.4 in about (0.5, 0.5), each about 2.4 twips from the next.
fn many_sided(n: u32) -> BezPath {
    let points: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / f64::from(n);
            (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())
        })
        .collect();
    poly(&points, true)
}

/// The last point of the last `EMR_POLYLINE16` of the file, and the first point of the first.
fn polyline_ends(bytes: &[u8]) -> ([i32; 2], [i32; 2]) {
    let lines: Vec<_> = records(bytes).into_iter().filter(|r| r.ty == 87).collect();
    let first = lines.first().unwrap();
    let last = lines.last().unwrap();
    let point = |r: &crate::support::Rec, k: usize| {
        let at = 20 + 4 * k;
        [i32::from(i16::from_le_bytes([r.body[at], r.body[at + 1]])), i32::from(i16::from_le_bytes([r.body[at + 2], r.body[at + 3]]))]
    };
    let n = last.u32_at(16) as usize;
    (point(first, 0), point(last, n - 1))
}

/// A closed figure of straight lines of more than 1,360 points is never one `EMR_POLYGON16` (MS-EMF §2.3.5.22: a
/// device without wide lines may ignore the points past 1,360). Filled and stroked by a round line, its fill is `EMR_FILLPATH` and its outline
/// `EMR_POLYLINE16` records of 1,360 and 142 points, the last ending at the start; stroked alone, the same polylines.
#[test]
fn e15_a_closed_figure_past_1360_points_is_polylines_not_one_polygon() {
    let path = many_sided(1_500);
    let mut t = target(1.0, 1.0);
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    assert!(!types.contains(&86) && !types.contains(&3), "no polygon: {types:?}");
    assert_eq!(types.iter().filter(|t| **t == 62).count(), 1, "the fill is one EMR_FILLPATH: {types:?}");
    assert_eq!(point_counts(&bytes, 87), vec![1_360, 142]);
    let (first, last) = polyline_ends(&bytes);
    assert_eq!(first, last, "the outline ends at its start");
    let pic = read(&bytes);
    assert!(pic.items.iter().any(|i| matches!(&i.drawn, Drawn::Path(p) if p.fill.is_some())), "a fill");
    let lines: usize = pic
        .items
        .iter()
        .filter_map(|i| match &i.drawn {
            Drawn::Path(p) if p.stroke.is_some() => Some(p.path.segs.iter().filter(|s| matches!(s, Seg::Line(..))).count()),
            _ => None,
        })
        .sum();
    assert_eq!(lines, 1_500, "every side outlined once");

    let mut t = target(1.0, 1.0);
    t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    assert!(!types.contains(&86) && !types.contains(&3), "no polygon: {types:?}");
    assert_eq!(point_counts(&bytes, 87), vec![1_360, 142]);

    // 1,360 points is still one polygon, filled and outlined.
    let path = many_sided(1_360);
    let mut t = target(1.0, 1.0);
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!(point_counts(&bytes, 86), vec![1_360]);
}

fn v3_stroke(offset: f64) -> kurbo::Stroke {
    line(2.0, Cap::Butt, Join::Miter).with_dashes(offset, [14.0 / 72.0, 10.0 / 72.0])
}

/// The figure of a straight dash of a level line with butt caps, from `x0` to `x1` twips between the edges `y0` and `y1`: its four corners
/// from the top left, clockwise on the page.
fn bar(x0: i32, x1: i32, y0: i32, y1: i32) -> Vec<[i32; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// The pen records of a file (`EMR_CREATEPEN` and `EMR_EXTCREATEPEN`): an outline has none.
fn pens(bytes: &[u8]) -> usize {
    body(bytes).iter().filter(|r| matches!(r.0, 38 | 95)).count()
}

/// The box of a figure in twips: left, top, right, bottom.
fn twip_box(f: &[[i32; 2]]) -> [i32; 4] {
    let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for p in f {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    b
}

/// The span on x of each figure of the file's outline, in twips.
fn spans(bytes: &[u8]) -> Vec<(i32, i32)> {
    outline_figures(bytes).iter().map(|f| twip_box(f)).map(|b| (b[0], b[2])).collect()
}

/// The box of a figure the reader gives, in pixels.
fn seg_box(segs: &[Seg]) -> [f64; 4] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for s in segs {
        if let Seg::Move(p) | Seg::Line(p) = s {
            let (x, y) = (f64::from(p[0]), f64::from(p[1]));
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
    }
    b
}

/// The one filled item of a file whose only drawing is a line's outline: its figures as the reader gives them, checked to be filled in
/// `color` by the non-zero rule, with no line.
fn outline_item(bytes: &[u8], color: [u8; 4]) -> Vec<Vec<Seg>> {
    let pic = read(bytes);
    assert_eq!(pic.items.len(), 1, "one item");
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert!(p.stroke.is_none(), "filled, not stroked");
    let fill = p.fill.as_ref().unwrap();
    assert_eq!(fill.paint, MPaint::Solid(color));
    assert!(!fill.even_odd, "non-zero");
    read_figures(&p.path.segs).into_iter().map(<[Seg]>::to_vec).collect()
}

/// As amended: a dashed line is one filled outline of all its dashes,
/// laid out by the writer as the renderer lays them out (kurbo's dashing, as the PNG has them), in one `EMR_POLYPOLYGON16` with a brush of the
/// line's colour, `WINDING` and `NULL_PEN`: no pen, and no record of a dash of its own.
#[test]
fn v3_a_dashed_line_is_one_outline_of_its_dashes() {
    let mut t = target(3.0, 0.5);
    t.stroke(&poly(&[(0.25, 0.25), (2.75, 0.25)], false), &v3_stroke(0.0), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    check_head(&bytes, 288, 48);
    assert_eq!((records(&bytes).len(), bytes.len()), (17, 516));
    // 8 dashes of 280 twips with gaps of 200, the last cut at the line's end, each 40 twips high about y 360.
    let spans = [(360, 640), (840, 1120), (1320, 1600), (1800, 2080), (2280, 2560), (2760, 3040), (3240, 3520), (3720, 3960)];
    let bars: Vec<Vec<[i32; 2]>> = spans.iter().map(|(a, b)| bar(*a, *b, 340, 380)).collect();
    let refs: Vec<&[[i32; 2]]> = bars.iter().map(Vec::as_slice).collect();
    let mut want = vec![r!(19; 2), r!(39; 3, 0, 0, 0), r!(37; 3), r!(37; 0x8000_0008u32), polypoly16([360, 340, 3960, 380], &refs)];
    want.extend(end(None, Some(3), None));
    assert_eq!(body(&bytes), want);
    assert_eq!(records(&bytes).iter().find(|r| r.ty == 91).unwrap().body.len() + 8, 192, "a 192-byte EMR_POLYPOLYGON16");
    assert_eq!(pens(&bytes), 0, "no pen");

    // Read back: one item of 8 figures, each 2.667 pixels high and 18.667 long with gaps of 13.333, the last 16 long.
    let figures = outline_item(&bytes, [0, 0, 0, 255]);
    assert_eq!(figures.len(), 8);
    let boxes: Vec<[f64; 4]> = figures.iter().map(|f| seg_box(f)).collect();
    for (i, b) in boxes.iter().enumerate() {
        assert!(close(b[3] - b[1], 40.0 / 15.0, 1.0e-4), "dash {i}: {b:?}");
        let length = if i == 7 { 16.0 } else { 280.0 / 15.0 };
        assert!(close(b[2] - b[0], length, 1.0e-4), "dash {i}: {b:?}");
        if let Some(next) = boxes.get(i + 1) {
            assert!(close(next[0] - b[2], 200.0 / 15.0, 1.0e-4), "gap {i}: {}", next[0] - b[2]);
        }
    }
}

/// Amended: a solid line with butt caps is one `EMR_POLYGON16` of its four corners, with `NULL_PEN`.
#[test]
fn v3_a_solid_flat_line_is_one_polygon_of_its_outline() {
    let mut t = target(3.0, 0.5);
    t.stroke(&poly(&[(0.25, 0.25), (2.75, 0.25)], false), &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let mut want =
        vec![r!(19; 2), r!(39; 3, 0, 0, 0), r!(37; 3), r!(37; 0x8000_0008u32), pts16(86, [360, 340, 3960, 380], &bar(360, 3960, 340, 380))];
    want.extend(end(None, Some(3), None));
    assert_eq!(body(&bytes), want);
    assert_eq!((records(&bytes).len(), bytes.len()), (17, 368));
    assert_eq!(records(&bytes).iter().find(|r| r.ty == 86).unwrap().body.len() + 8, 44, "a 44-byte EMR_POLYGON16");
    let figures = outline_item(&bytes, [0, 0, 0, 255]);
    assert_eq!(figures.len(), 1);
    figure_is(&figures[0], &[[24.0, 68.0 / 3.0], [264.0, 68.0 / 3.0], [264.0, 76.0 / 3.0], [24.0, 76.0 / 3.0]]);
}

/// Amended: a line with a dash offset is dashed the same way, SVG's meaning of the offset, all its dashes one outline.
#[test]
fn v3_a_dash_offset_is_dashed_by_the_writer() {
    let mut t = target(3.0, 0.5);
    t.stroke(&poly(&[(0.25, 0.25), (2.75, 0.25)], false), &v3_stroke(5.0 / 72.0), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (17, 516));
    assert_eq!(pens(&bytes), 0);
    assert_eq!(spans(&bytes), vec![(360, 540), (740, 1020), (1220, 1500), (1700, 1980), (2180, 2460), (2660, 2940), (3140, 3420), (3620, 3900)]);
    assert!(outline_figures(&bytes).iter().all(|f| twip_box(f)[1] == 340 && twip_box(f)[3] == 380 && f.len() == 4));
    assert_eq!(body(&bytes).iter().filter(|r| r.0 == 91).count(), 1, "one record of all the dashes");
}

/// The marks a pattern (twips, ready: an even number of entries, the dots made visible) lays on a line from 0 to `length`, as intervals.
fn laid(pattern: &[f64], length: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut at = 0.0;
    'periods: loop {
        for pair in pattern.chunks(2) {
            if at >= length {
                break 'periods;
            }
            out.push((at, (at + pair[0]).min(length)));
            at += pair[0] + pair[1];
        }
    }
    out
}

/// Amended: an odd pattern repeats as SVG repeats it, a dot under a round cap is a dash of 2 twips (the gap after it as much
/// shorter), and a round dashed line is its outline like any other: no pen, one `EMR_POLYPOLYGON16`, each figure a dash 20 twips wide with
/// half-round ends of radius 10 (the dot a figure 22 twips long), dashes that touch one figure, and the area within 1 % of the line's. A
/// pattern of 18 entries with butt caps is 45 figures of 4 points in one 932-byte record.
#[test]
fn v3_odd_patterns_dots_and_long_patterns() {
    let mut t = target(3.0, 0.5);
    let stroke = line(1.0, Cap::Round, Join::Round).with_dashes(0.0, [7.0 / 72.0, 5.0 / 72.0, 0.0]);
    t.stroke(&poly(&[(0.25, 0.25), (2.74, 0.25)], false), &stroke, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!(pens(&bytes), 0, "no pen: a dashed line is its outline whatever its caps");
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    assert_eq!(types.iter().filter(|t| **t == 91).count(), 1, "{types:?}");
    assert!(!types.iter().any(|t| matches!(t, 85 | 86 | 87 | 62)), "{types:?}");
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    // 7 on, 5 off, a dot, 7 off, 5 on, 0 off: in twips 140, 100, a dot of 2 (the gap after it 138), 100 on, and the next 140 at once, so
    // that those two dashes are one figure.
    let marks = laid(&[140.0, 100.0, 2.0, 138.0, 100.0, 0.0], 2.49 * 1440.0);
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (a, b) in marks {
        match merged.last_mut() {
            Some(last) if a - last.1 < 20.0 => last.1 = b,
            _ => merged.push((a, b)),
        }
    }
    assert_eq!(figures.len(), merged.len(), "{merged:?}");
    for (f, (a, b)) in figures.iter().zip(&merged) {
        let bx = twip_box(f);
        assert!((f64::from(bx[0]) - (360.0 + a - 10.0)).abs() <= 1.0 && (f64::from(bx[2]) - (360.0 + b + 10.0)).abs() <= 1.0, "{bx:?} for {a}..{b}");
        assert!(bx[1] >= 350 && bx[3] <= 370 && bx[3] - bx[1] >= 19, "{bx:?}");
    }
    assert!(
        figures.iter().any(|f| {
            let b = twip_box(f);
            (b[0], b[2]) == (590, 612)
        }),
        "the dot, 22 twips long"
    );
    let area: f64 = figures.iter().map(|f| area2(f) as f64 / 2.0).sum();
    let want: f64 = merged.iter().map(|(a, b)| (b - a) * 20.0 + std::f64::consts::PI * 100.0).sum();
    assert!((area - want).abs() < 0.01 * want, "{area} against {want}");
    let pic_figures = outline_item(&bytes, [0, 0, 0, 255]);
    assert_eq!(pic_figures.len(), figures.len());

    let mut t = target(3.0, 0.5);
    let stroke = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [2.0 / 72.0; 18]);
    t.stroke(&poly(&[(0.25, 0.25), (2.74, 0.25)], false), &stroke, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    // 40 twips on, 40 off over 3,585.6 twips: 45 dashes.
    let bars: Vec<Vec<[i32; 2]>> = (0..45).map(|i| bar(360 + 80 * i, 400 + 80 * i, 350, 370)).collect();
    let refs: Vec<&[[i32; 2]]> = bars.iter().map(Vec::as_slice).collect();
    let outline = body(&bytes).into_iter().find(|r| r.0 == 91).unwrap();
    assert_eq!(outline, polypoly16([360, 350, 3920, 370], &refs));
    assert_eq!(records(&bytes).iter().find(|r| r.ty == 91).unwrap().body.len() + 8, 932);
}

/// A dashed rectangle's dashes turn its corners with the line's join, all of
/// them one outline. A fill held for the same path is written alone first.
#[test]
fn a_dashed_rectangle_turns_its_corners_and_its_fill_goes_first() {
    let mut t = target(2.0, 1.0);
    let path = v1_path();
    t.fill(&path, &Paint::Solid(RED), false);
    // 1.5 in by 0.5 in from (360, 1080): a perimeter of 5,760 twips, dashes of 300 twips every 450, 13 of them, the figure closing in a gap.
    let stroke = line(1.0, Cap::Square, Join::Bevel).with_dashes(0.0, [300.0 / 1440.0, 150.0 / 1440.0]);
    t.stroke(&path, &stroke, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let recs = body(&bytes);
    let types: Vec<u32> = recs.iter().map(|r| r.0).collect();
    for no in [63, 64, 38, 95, 58, 85, 86, 87] {
        assert!(!types.contains(&no), "no record {no}: {types:?}");
    }
    assert_eq!(types.iter().filter(|t| **t == 62).count(), 1, "the fill alone");
    assert_eq!(types.iter().filter(|t| **t == 91).count(), 1, "one outline: {types:?}");
    let at = types.iter().position(|t| *t == 91).unwrap();
    assert!(types.iter().position(|t| *t == 62).unwrap() < at, "the fill first");
    assert_eq!(recs[at - 1], r!(37; 0x8000_0008u32), "NULL_PEN");
    assert!(recs[..at].contains(&r!(39; 4, 0, 0, 0)), "a black brush");
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    assert_eq!(figures.len(), 13);
    let boxes: Vec<[i32; 4]> = figures.iter().map(|f| twip_box(f)).collect();
    // The first dash, (360, 1080) to (660, 1080), with its square ends: (23.333, 71.333) to (44.667, 72.667) pixels.
    assert!(boxes.contains(&[350, 1070, 670, 1090]), "{boxes:?}");
    // The seventh, 2,700 to 3,000 twips along, turns the corner at (2520, 360) with a bevel: its outer corner (2530, 350) is cut.
    let corner = figures.iter().find(|f| f.contains(&[2530, 360]) && f.contains(&[2520, 350])).expect("the dash at the corner");
    assert!(!corner.contains(&[2530, 350]), "a bevel, not a mitre: {corner:?}");
    // The last, (360, 720) to (360, 1020), with its ends.
    assert!(boxes.contains(&[350, 710, 370, 1030]), "{boxes:?}");
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 2, "the fill, then the outline");
    let Drawn::Path(o) = &pic.items[1].drawn else { panic!("a path") };
    assert!(o.stroke.is_none() && o.fill.is_some());
    assert_eq!(read_figures(&o.path.segs).len(), 13);

    // Dashes of 300 every 500: 11 figures, one the dash through the start, from (360, 820) through (360, 1080) to (660, 1080), joined there
    // by a bevel.
    let mut t = target(2.0, 1.0);
    let stroke = line(1.0, Cap::Square, Join::Bevel).with_dashes(0.0, [300.0 / 1440.0, 200.0 / 1440.0]);
    t.stroke(&path, &stroke, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    assert_eq!(figures.len(), 11);
    let through = figures.iter().find(|f| twip_box(f) == [350, 810, 670, 1090]).expect("the dash through the start");
    assert!(through.contains(&[350, 1080]) && through.contains(&[360, 1090]) && !through.contains(&[350, 1090]), "{through:?}");
}

/// A see-through fill over nothing is one opaque piece, its colour mixed over white (source over
/// destination, per channel, rounded half away from zero): (0, 128, 0) at alpha 128 over white is (127, 191, 127). No clip and no
/// `EMR_ALPHABLEND`, which some programs drop: the fill shows in every program, and stays a plain shape when the picture is broken apart.
#[test]
fn v4_a_see_through_fill_over_nothing_is_its_colour_over_white() {
    let mut t = target(1.0, 1.0);
    let tri = poly(&[(0.5, 0.9), (0.9, 0.1), (0.1, 0.1)], true);
    t.fill(&tri, &Paint::Solid(Rgba { r: 0, g: 128, b: 0, a: 128 }), true);
    let bytes = t.finish().unwrap();
    check_head(&bytes, 96, 96);
    assert_eq!((records(&bytes).len(), bytes.len()), (21, 420));
    let mut want = vec![
        r!(19; 1),
        r!(39; 3, 0, 0x007F_BF7Fu32, 0),
        r!(37; 3),
        r!(59),
        r!(27; 720, 144),
        r!(6; 144, 144, 1296, 1296, 2, 1296, 1296, 144, 1296),
        r!(61),
        r!(60),
        r!(62; 144, 144, 1296, 1296),
    ];
    want.extend(end(None, Some(3), None));
    assert_eq!(body(&bytes), want);
    assert!(!body(&bytes).iter().any(|r| r.0 == 114 || r.0 == 67), "no blend and no clip");

    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 1);
    assert_eq!(pic.items[0].clip, 0);
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    let fill = p.fill.as_ref().unwrap();
    assert_eq!(fill.paint, MPaint::Solid([127, 191, 127, 255]));
    assert!(fill.even_odd);
    let pts: Vec<[f32; 2]> = p
        .path
        .segs
        .iter()
        .filter_map(|s| match s {
            Seg::Move(p) | Seg::Line(p) => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(pts, vec![[48.0, 9.6], [86.4, 86.4], [9.6, 86.4]]);
}

/// The blend of a see-through colour over white at the ends of its alpha, each channel rounded to the nearest (a blend over 255 never ends in
/// a half).
#[test]
fn a_see_through_colour_over_white_rounds_each_channel() {
    for (c, want) in [
        (Rgba { r: 0, g: 0, b: 0, a: 1 }, 0x00FE_FEFEu32),
        (Rgba { r: 0, g: 0, b: 0, a: 254 }, 0x0001_0101),
        (Rgba { r: 255, g: 0, b: 100, a: 51 }, 0x00E0_CCFF),
        (Rgba { r: 10, g: 20, b: 30, a: 128 }, 0x008E_8984),
    ] {
        let mut t = target(1.0, 1.0);
        t.fill(&poly(&[(0.2, 0.2), (0.8, 0.2), (0.5, 0.8)], true), &Paint::Solid(c), false);
        let bytes = t.finish().unwrap();
        let brush = body(&bytes).into_iter().find(|r| r.0 == 39).unwrap();
        assert_eq!(brush.1[2], want, "{c:?}");
    }
}

/// A linear gradient is 64 bands under the path's clip, each from its start to the far end.
///
/// One departure from the vector as written: the vector clips the non-zero square with `ALTERNATE` (`R(19; 1)`) and then sets `WINDING` for the
/// bands (`R(19; 2)`), 597 records and 10,896 bytes. The words clip with "the fill rule", the path's own: a non-zero path that crosses
/// itself would lose its inner part under an odd-crossings clip. So the clip here is `WINDING`, which the bands keep: 596 records, 10,884 bytes.
#[test]
fn v8_a_gradient_is_bands_under_the_path_s_clip() {
    let mut t = target(1.0, 1.0);
    let square = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true);
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.5), end: Point::new(1.0, 0.5) },
        stops: vec![GradientStop { offset: 0.0, color: BLACK }, GradientStop { offset: 1.0, color: Rgba::WHITE }],
    };
    t.fill(&square, &Paint::Gradient(g), false);
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (596, 10_884));
    let recs = body(&bytes);
    assert_eq!(recs[0], r!(33));
    assert_eq!(recs[1], r!(19; 2), "the path's own rule clips it");
    assert_eq!(recs[7], r!(67; 1));
    assert_eq!(recs[8].0, 39, "the bands keep the rule: the first band's brush follows");
    assert_eq!(recs.iter().filter(|r| r.0 == 19).count(), 1);
    let brushes: Vec<&(u32, Vec<u32>)> = recs.iter().filter(|r| r.0 == 39).collect();
    assert_eq!(brushes.len(), 64);
    for (i, b) in brushes.iter().enumerate() {
        let v = (255.0 * (i as f64 + 0.5) / 64.0).round() as u32;
        assert_eq!(b.1, vec![if i % 2 == 0 { 3 } else { 4 }, 0, v | (v << 8) | (v << 16), 0], "band {i}");
    }
    let starts: Vec<i32> = recs.iter().filter(|r| r.0 == 27).skip(1).map(|r| r.1[0] as i32).collect();
    let want: Vec<i32> = (0..64).map(|i| (1440.0 * f64::from(i) / 64.0).round() as i32).collect();
    assert_eq!(starts, want);
    let n = recs.len();
    assert_eq!(recs[n - 4..].to_vec(), vec![r!(37; 0x8000_0005u32), r!(40; 4), r!(34; -1), r!(14; 0, 16, 20)]);
    assert!(!recs.iter().any(|r| r.0 == 118), "no EMR_GRADIENTFILL");

    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 64);
    let clip = pic.items[0].clip;
    assert!(clip != 0 && pic.items.iter().all(|i| i.clip == clip), "all in one clip");
    let first_x = |k: usize| match &pic.items[k].drawn {
        Drawn::Path(p) => {
            let xs: Vec<f32> = p.path.segs.iter().filter_map(|s| if let Seg::Move(q) | Seg::Line(q) = s { Some(q[0]) } else { None }).collect();
            (xs.iter().copied().fold(f32::INFINITY, f32::min), p.fill.as_ref().unwrap().paint.clone())
        }
        _ => panic!("a path"),
    };
    assert_eq!(first_x(0), (0.0, MPaint::Solid([2, 2, 2, 255])));
    let (x, paint) = first_x(63);
    assert!(close(f64::from(x), 94.533, 1.0e-3), "{x}");
    assert_eq!(paint, MPaint::Solid([253, 253, 253, 255]));
}

/// A restore brings back the save's state, so the fill rule and a brush are written again after it.
#[test]
fn v10_after_a_restore_the_state_is_written_again() {
    let mut t = target(1.0, 1.0);
    t.push_clip(&poly(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], true));
    t.fill(&poly(&[(0.2, 0.2), (0.8, 0.2), (0.5, 0.8)], true), &Paint::Solid(RED), false);
    t.pop_clip();
    t.fill(&poly(&[(0.3, 0.3), (0.7, 0.3), (0.5, 0.6)], true), &Paint::Solid(RED), false);
    let bytes = t.finish().unwrap();
    let recs = body(&bytes);
    let types: Vec<u32> = recs.iter().map(|r| r.0).collect();
    // The clip: a save, the odd-crossings rule, its path, the clip.
    assert_eq!(&types[..8], &[33, 19, 59, 27, 6, 61, 60, 67]);
    assert_eq!(recs[1], r!(19; 1));
    assert_eq!(&recs[8..10], &[r!(19; 2), r!(39; 3, 0, 0xFF, 0)]);
    let restore = types.iter().position(|t| *t == 34).unwrap();
    assert_eq!(&recs[restore - 2..=restore], &[r!(37; 0x8000_0005u32), r!(40; 3), r!(34; -1)]);
    assert_eq!(&recs[restore + 1..restore + 3], &[r!(19; 2), r!(39; 3, 0, 0xFF, 0)]);
    let n = recs.len();
    assert_eq!(&recs[n - 3..], &end(None, Some(3), None)[..]);
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 2);
    assert_ne!(pic.items[0].clip, 0);
    assert_eq!(pic.items[1].clip, 0, "the second fill is not clipped");
}

/// A clip with no figure clips everything away: nothing is written for it or under it.
#[test]
fn a_clip_of_nothing_writes_nothing_until_its_pop() {
    let mut t = target(1.0, 1.0);
    t.push_clip(&BezPath::new());
    t.fill(&poly(&[(0.2, 0.2), (0.8, 0.2), (0.5, 0.8)], true), &Paint::Solid(RED), false);
    t.pop_clip();
    t.fill(&poly(&[(0.3, 0.3), (0.7, 0.3), (0.5, 0.6)], true), &Paint::Solid(RED), false);
    let bytes = t.finish().unwrap();
    assert!(!body(&bytes).iter().any(|r| r.0 == 33 || r.0 == 67));
    assert_eq!(read(&bytes).items.len(), 1);
}

/// A line a pen cannot draw (see-through, or with two caps) is its outline, filled: the see-through one with its colour over what is under it.
#[test]
fn a_see_through_line_and_one_of_two_caps_are_outlines() {
    let mut t = target(1.0, 1.0);
    let path = poly(&[(0.1, 0.5), (0.9, 0.5)], false);
    t.stroke(&path, &line(4.0, Cap::Butt, Join::Miter), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 128 }));
    let mut two = line(4.0, Cap::Butt, Join::Miter);
    two.end_cap = Cap::Round;
    t.stroke(&path, &two, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    assert!(!types.contains(&38) && !types.contains(&95), "no pen: {types:?}");
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 2);
    let Drawn::Path(see) = &pic.items[0].drawn else { panic!("the see-through outline is a path") };
    assert_eq!(see.fill.as_ref().unwrap().paint, MPaint::Solid([127, 127, 127, 255]), "black at alpha 128 over white");
    let Drawn::Path(p) = &pic.items[1].drawn else { panic!("a path") };
    assert!(p.stroke.is_none() && p.fill.is_some());
}

/// A fill of alpha 0 and a path with no figure write nothing; a picture that draws nothing is no EMF.
#[test]
fn nothing_drawn_is_no_picture() {
    let mut t = target(1.0, 1.0);
    t.fill(&v1_path(), &Paint::Solid(Rgba { r: 9, g: 9, b: 9, a: 0 }), false);
    let mut lone = BezPath::new();
    lone.move_to((0.5, 0.5));
    t.fill(&lone, &Paint::Solid(RED), false);
    let e = t.finish().unwrap_err();
    assert!(diacraft_emf::is_nothing_drawn(&e), "{e:?}");
}

/// A radial gradient and a see-through linear one read back with every band in the path's clip.
#[test]
fn radial_and_see_through_gradients_read_back_whole() {
    let square = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true);
    let radial = Gradient {
        kind: GradientKind::Radial { center: Point::new(0.5, 0.5), radius: 0.4 },
        stops: vec![GradientStop { offset: 0.0, color: RED }, GradientStop { offset: 1.0, color: BLUE }],
    };
    let see = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.2, 0.0), end: Point::new(0.8, 0.0) },
        stops: vec![GradientStop { offset: 0.0, color: Rgba { a: 40, ..RED } }, GradientStop { offset: 1.0, color: BLUE }],
    };
    for (g, opaque) in [
        (radial.clone(), true),
        (Gradient { stops: vec![GradientStop { offset: 0.5, color: Rgba { a: 99, ..RED } }], ..radial }, false),
        (see, false),
    ] {
        let mut t = target(1.0, 1.0);
        t.fill(&square, &Paint::Gradient(g), false);
        let bytes = t.finish().unwrap();
        let pic = read(&bytes);
        assert!(pic.items.len() >= 2, "{}", pic.items.len());
        assert!(pic.items.iter().all(|i| i.clip != 0));
        if opaque {
            assert!(pic.items.iter().all(|i| matches!(i.drawn, Drawn::Path(_))));
        }
    }
}

/// A gradient fill of a non-zero path that crosses itself is clipped by the non-zero rule: its middle is inside the clip.
#[test]
fn a_gradient_clip_keeps_the_path_s_own_rule() {
    // A pentagram: by odd crossings its middle is a hole, by the non-zero rule it is filled.
    let pts: Vec<(f64, f64)> = (0..5)
        .map(|k| {
            let a = std::f64::consts::FRAC_PI_2 + f64::from(k) * 4.0 * std::f64::consts::PI / 5.0;
            (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())
        })
        .collect();
    let star = poly(&pts, true);
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.5), end: Point::new(1.0, 0.5) },
        stops: vec![GradientStop { offset: 0.0, color: BLACK }, GradientStop { offset: 1.0, color: Rgba::WHITE }],
    };
    let mut t = target(1.0, 1.0);
    t.fill(&star, &Paint::Gradient(g), false);
    let bytes = t.finish().unwrap();
    let pic = read(&bytes);
    let clip = &pic.clips[pic.items[0].clip as usize];
    assert!(clip.parts.iter().all(|p| !p.even_odd), "non-zero");
}
