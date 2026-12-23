//! Clips combined with other clips: which points pass.

use diacraft_metafile::{Path, Picture, Seg, parse};

use crate::build::*;
use crate::inspect::*;

/// The signed crossings and the number of crossings of a ray from `at` to the right with a path of straight segments.
fn crossings(path: &Path, at: [f64; 2]) -> (i32, u32) {
    let (mut winding, mut count) = (0, 0);
    let (mut start, mut pen) = ([0.0f64; 2], [0.0f64; 2]);
    let mut edge = |a: [f64; 2], b: [f64; 2]| {
        if (a[1] <= at[1]) == (b[1] <= at[1]) {
            return;
        }
        let x = a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
        if x > at[0] {
            winding += if b[1] > a[1] { 1 } else { -1 };
            count += 1;
        }
    };
    let wide = |p: [f32; 2]| [f64::from(p[0]), f64::from(p[1])];
    for seg in &path.segs {
        match *seg {
            Seg::Move(p) => {
                edge(pen, start);
                (start, pen) = (wide(p), wide(p));
            }
            Seg::Line(p) => {
                edge(pen, wide(p));
                pen = wide(p);
            }
            Seg::Close => {
                edge(pen, start);
                pen = start;
            }
            Seg::Cubic(..) => panic!("these clips have straight edges"),
        }
    }
    edge(pen, start);
    (winding, count)
}

/// Whether the clip of the picture's last item lets the frame point `at` through.
fn passes(pic: &Picture, at: [f64; 2]) -> bool {
    let clip = pic.items.last().expect("an item").clip;
    pic.clips[usize::try_from(clip).unwrap()].parts.iter().all(|part| {
        let (winding, count) = crossings(&part.path, at);
        if part.even_odd { count % 2 == 1 } else { winding != 0 }
    })
}

/// `EMR_EXTSELECTCLIPRGN` of these rectangles, by `mode`.
fn region(mode: u32, rects: &[[i32; 4]]) -> Vec<u8> {
    let n = u32::try_from(rects.len()).unwrap();
    let mut f = u32s(&[32 + 16 * n, mode, 32, 1, n, 16 * n]);
    f.extend(i32s(&[0, 0, 80, 40]));
    f.extend(rects.iter().flat_map(|q| i32s(q)));
    r(75, &f)
}

/// The path of these rectangles taken as a clip by `mode`.
fn path_clip(mode: u32, rects: &[[i32; 4]]) -> Vec<Vec<u8>> {
    let mut recs = vec![r(59, &[])];
    recs.extend(rects.iter().map(|q| r(43, &i32s(q))));
    recs.extend([r(60, &[]), r(67, &u32s(&[mode]))]);
    recs
}

fn clipped_picture(clips: Vec<Vec<u8>>) -> Picture {
    let mut recs = clips;
    recs.push(r(43, &i32s(&[0, 0, 80, 40])));
    parse(&emf(&recs)).unwrap()
}

#[test]
fn a_clip_with_a_hole_keeps_its_hole_when_a_region_is_added() {
    // Alternate filling: the small rectangle is a hole in the large one. The region added lies apart from both.
    let mut clips = path_clip(5, &[[0, 0, 40, 40], [10, 10, 30, 30]]);
    clips.push(region(2, &[[60, 0, 80, 40]]));
    let pic = clipped_picture(clips);
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    assert!(passes(&pic, [5.0, 20.0]) && passes(&pic, [70.0, 20.0]), "the ring and the added region pass");
    assert!(!passes(&pic, [50.0, 20.0]), "between them nothing passes");
    assert!(!passes(&pic, [20.0, 20.0]), "the hole stays a hole");
}

#[test]
fn a_winding_path_cut_from_the_clip_is_cut_where_its_figures_overlap_too() {
    let mut clips = vec![r(19, &u32s(&[2])), region(5, &[[0, 0, 80, 40]])];
    clips.extend(path_clip(4, &[[0, 0, 40, 40], [20, 0, 60, 40]]));
    let pic = clipped_picture(clips);
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    assert!(passes(&pic, [70.0, 20.0]), "outside the path the clip stays");
    assert!(!passes(&pic, [10.0, 20.0]) && !passes(&pic, [50.0, 20.0]), "each figure is cut away");
    assert!(!passes(&pic, [30.0, 20.0]), "so is what both figures cover");
}

#[test]
fn a_rectangle_clip_lets_its_inside_through() {
    let pic = clipped_picture(vec![region(5, &[[0, 0, 40, 40]])]);
    assert!(passes(&pic, [20.0, 20.0]) && !passes(&pic, [60.0, 20.0]));
    assert!(clip_bbox(&pic, pic.items[0].clip).is_some());
}

#[test]
fn an_exclusive_or_keeps_what_figures_that_overlap_cover_in_a_winding_path() {
    // The winding path covers x 0 to 60, its figures overlapping from 20 to 40. The region covers x 50 to 80.
    let mut clips = vec![r(19, &u32s(&[2]))];
    clips.extend(path_clip(5, &[[0, 0, 40, 40], [20, 0, 60, 40]]));
    clips.push(region(3, &[[50, 0, 80, 40]]));
    let pic = clipped_picture(clips);
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    assert!(passes(&pic, [10.0, 20.0]) && passes(&pic, [30.0, 20.0]) && passes(&pic, [70.0, 20.0]), "each side alone passes");
    assert!(!passes(&pic, [55.0, 20.0]), "what both sides cover does not");
}

#[test]
fn a_complement_cuts_away_every_figure_of_a_union() {
    // EMF+: the clip is the union of (0, 0, 40, 40) and (20, 0, 40, 40), and the complement takes (0, 0, 80, 40) less it.
    let clip_rect = |mode: u16, rect: [f32; 4]| p(0x4032, mode << 8, &f32s(&rect));
    let mut fill = u32s(&[argb(0, 0, 255, 255), 1]);
    fill.extend(f32s(&[0.0, 0.0, 80.0, 40.0]));
    let records =
        [clip_rect(0, [0.0, 0.0, 40.0, 40.0]), clip_rect(2, [20.0, 0.0, 40.0, 40.0]), clip_rect(5, [0.0, 0.0, 80.0, 40.0]), p(0x400A, 0x8000, &fill)];
    let pic = parse(&emf(&[hp(), c(&records)])).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    assert!(passes(&pic, [70.0, 20.0]), "outside the union the rectangle passes");
    assert!(!passes(&pic, [10.0, 20.0]) && !passes(&pic, [50.0, 20.0]), "each figure is cut away");
    assert!(!passes(&pic, [30.0, 20.0]), "so is what both figures cover");
}

/// A ring that goes twice round a diamond and once, the other way, round a loop of ten thousand turns of less than a thousandth of a radian
/// each, so that its turning adds up to one round. Every coordinate is one an `f32` holds exactly.
fn ring_with_a_gentle_loop_the_other_way() -> Vec<[f32; 2]> {
    let mut at = [-3_125_000.0_f32, 3_125_000.0];
    let mut points = vec![at];
    for _ in 0..2 {
        for side in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
            at = [at[0] + 500_000.0 * side[0], at[1] + 500_000.0 * side[1]];
            points.push(at);
        }
    }
    // Four arcs of parabolas, each a quarter of a round.
    for quarter in 0..4 {
        let from = at;
        for k in (-1249_i16..=1250).map(f32::from) {
            let mut run = [(k + 1250.0) * 2500.0, 1250.0 * 1250.0 - k * k];
            for _ in 0..quarter {
                run = [run[1], -run[0]];
            }
            at = [from[0] + run[0], from[1] + run[1]];
            points.push(at);
        }
    }
    points
}

#[test]
fn a_ring_with_a_gentle_loop_the_other_way_keeps_its_own_filling_when_a_rectangle_is_added() {
    // EMF+: the clip is the ring, which fills by the alternate rule, and a rectangle far from it is added. The diamond is gone round twice,
    // so it is not filled.
    let mut fill = u32s(&[argb(0, 0, 255, 255), 1]);
    fill.extend(f32s(&[0.0, 0.0, 80.0, 40.0]));
    let records = [
        p(0x4008, 0x0301, &path_data(&ring_with_a_gentle_loop_the_other_way())),
        p(0x4033, 0x0001, &[]),
        p(0x4032, 2 << 8, &f32s(&[-9_000_000.0, -9_000_000.0, 1_000_000.0, 1_000_000.0])),
        p(0x400A, 0x8000, &fill),
    ];
    let pic = parse(&emf(&[hp(), c(&records)])).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report);
    assert!(passes(&pic, [0.0, 0.0]) && passes(&pic, [-8_500_000.0, -8_500_000.0]), "the loop and the added rectangle pass");
    assert!(!passes(&pic, [-3_125_000.0, 3_625_000.0]), "the diamond the ring goes round twice does not");
}
