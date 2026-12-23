//! A line that needs a geometric pen is its filled outline. These tests hold the outline's own
//! rules beside the vectors: the union under the non-zero rule and its fallback, the fixed bytes, the 32-bit forms, and the objects selected
//! around it (`NULL_PEN`, a live pen deleted, the state a restore or a GetDC section brings back).

use diacraft_color::Rgba;
use diacraft_metafile::{Drawn, Seg};
use diacraft_render::{Paint, Target};
use kurbo::{BezPath, Cap, Join};

use crate::r;
use crate::support::{area2, body, check_fixed_bytes, end, line, outline_figures, poly, pts16, read, records, target, target_dual};

const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };

fn types(bytes: &[u8]) -> Vec<u32> {
    body(bytes).iter().map(|r| r.0).collect()
}

/// Two lines that cross, one path: their outline is the union of both strokes under the non-zero rule, one figure of 12 points (a plus
/// sign), not two figures that overlap.
#[test]
fn crossing_lines_are_one_figure_of_their_union() {
    let mut t = target(1.0, 1.0);
    let mut p = poly(&[(0.5, 0.25), (0.5, 0.75)], false);
    p.extend(poly(&[(0.25, 0.5), (0.75, 0.5)], false));
    t.stroke(&p, &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let plus = [
        [700, 360],
        [740, 360],
        [740, 700],
        [1080, 700],
        [1080, 740],
        [740, 740],
        [740, 1080],
        [700, 1080],
        [700, 740],
        [360, 740],
        [360, 700],
        [700, 700],
    ];
    let mut want = vec![r!(19; 2), r!(39; 3, 0, 0, 0), r!(37; 3), r!(37; 0x8000_0008u32), pts16(86, [360, 360, 1080, 1080], &plus)];
    want.extend(end(None, Some(3), None));
    assert_eq!(body(&bytes), want);
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 1);
}

/// A closed figure stroked whole: its outline's outer edge runs clockwise on the page and its hole counterclockwise, so `WINDING` and odd
/// crossings fill the same ring.
#[test]
fn a_closed_figure_s_hole_is_wound_against_its_outer_edge() {
    let mut t = target(1.0, 1.0);
    let tri = poly(&[(0.5, 0.9), (0.9, 0.1), (0.1, 0.1)], true);
    t.stroke(&tri, &line(4.0, Cap::Butt, Join::Bevel), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    assert_eq!(figures.len(), 2, "an outer edge and a hole");
    let (outer, hole) = if area2(&figures[0]).abs() > area2(&figures[1]).abs() { (&figures[0], &figures[1]) } else { (&figures[1], &figures[0]) };
    assert!(area2(outer) > 0 && area2(hole) < 0, "outer clockwise, hole counterclockwise");
    assert_eq!(types(&bytes).iter().filter(|t| **t == 91).count(), 1);
}

/// A line whose stroke has more elements than one union may read (the 4,096) is written as kurbo strokes it, under `WINDING`: here a
/// closed figure of 1,500 sides gives two figures, one each way round, which `WINDING` fills as the ring.
#[test]
fn an_outline_past_the_union_s_budget_is_written_as_stroked_under_winding() {
    let points: Vec<(f64, f64)> = (0..1_500)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / 1_500.0;
            (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())
        })
        .collect();
    let mut t = target(1.0, 1.0);
    t.stroke(&poly(&points, true), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let ty = types(&bytes);
    assert!(body(&bytes).contains(&r!(19; 2)), "WINDING");
    assert_eq!(ty.iter().filter(|t| **t == 91).count(), 1, "{ty:?}");
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    assert_eq!(figures.len(), 2);
    assert!((area2(&figures[0]) > 0) != (area2(&figures[1]) > 0), "one figure each way round");
    let pic = read(&bytes);
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(p.fill.as_ref().map(|f| f.even_odd), Some(false));
}

/// An outline with a point past 16 bits is the 32-bit form: `EMR_POLYGON` (3) for one figure, `EMR_POLYPOLYGON` (8) for more.
#[test]
fn an_outline_past_16_bits_is_the_32_bit_form() {
    // 30 in wide: 43,200 twips.
    let mut t = target(30.0, 1.0);
    t.stroke(&poly(&[(1.0, 0.5), (29.0, 0.5)], false), &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let ty = types(&bytes);
    assert!(ty.contains(&3) && !ty.contains(&86), "{ty:?}");
    let rec = records(&bytes).into_iter().find(|r| r.ty == 3).unwrap();
    assert_eq!(rec.body.len() + 8, 28 + 8 * 4, "a box, a count and four points of two i32");
    assert_eq!(outline_figures(&bytes), vec![vec![[1440, 700], [41_760, 700], [41_760, 740], [1440, 740]]]);
    read(&bytes);

    let mut t = target(30.0, 1.0);
    let dashed = line(2.0, Cap::Butt, Join::Miter).with_dashes(0.0, [5.0, 3.0]);
    t.stroke(&poly(&[(1.0, 0.5), (29.0, 0.5)], false), &dashed, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let ty = types(&bytes);
    assert!(ty.contains(&8) && !ty.contains(&91), "{ty:?}");
    // 28 in of dashes 5 in long every 8: 4 dashes, the last cut at the line's end (29 in, 41,760 twips).
    let figures = outline_figures(&bytes);
    assert_eq!(figures.len(), 4);
    assert_eq!(figures[3], vec![[36_000, 700], [41_760, 700], [41_760, 740], [36_000, 740]]);
    let pic = read(&bytes);
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(p.path.segs.iter().filter(|s| matches!(s, Seg::Move(_))).count(), 4);
}

/// The objects around an outline: the stock `NULL_PEN` is selected before it and the live pen then deleted; a round
/// line after it makes its pen again; and an outline after another selects nothing again.
#[test]
fn an_outline_selects_null_pen_and_deletes_the_live_pen() {
    let mut t = target(2.0, 1.0);
    let a = poly(&[(0.25, 0.25), (1.75, 0.25)], false);
    let b = poly(&[(0.25, 0.75), (1.75, 0.75)], false);
    t.stroke(&a, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    t.stroke(&b, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    t.stroke(&a, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    t.stroke(&b, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let recs = body(&bytes);
    let polygons: Vec<usize> = recs.iter().enumerate().filter(|(_, r)| r.0 == 86).map(|(i, _)| i).collect();
    assert_eq!(polygons.len(), 2);
    // Before the first outline: the brush, NULL_PEN, then the round line's pen deleted.
    assert_eq!(&recs[polygons[0] - 2..polygons[0]], &[r!(37; 0x8000_0008u32), r!(40; 1)]);
    // The second outline selects nothing again: the brush and NULL_PEN are its already.
    assert_eq!(polygons[1], polygons[0] + 1, "nothing selected again: {recs:?}");
    // The round line after makes its pen again and the brush gives way to NULL_BRUSH.
    let pens = recs.iter().filter(|r| r.0 == 38).count();
    assert_eq!(pens, 2, "{recs:?}");
    read(&bytes);
}

/// A restore brings back the objects selected at its save (MS-EMF §2.3.11.6): a fill under a clip leaves `NULL_BRUSH` selected only until the
/// clip's restore, so a round outline after it selects `NULL_BRUSH` again and its polygon is not filled by the player's own brush.
#[test]
fn after_a_restore_null_brush_and_null_pen_are_selected_again() {
    let mut t = target(2.0, 1.0);
    let square = poly(&[(0.1, 0.1), (1.9, 0.1), (1.9, 0.9), (0.1, 0.9)], true);
    t.push_clip(&square);
    t.fill(&poly(&[(0.2, 0.2), (0.4, 0.2), (0.4, 0.4)], true), &Paint::Solid(RED), false);
    t.stroke(&poly(&[(0.5, 0.5), (1.5, 0.5)], false), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    t.pop_clip();
    let rect = poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true);
    t.stroke(&rect, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    t.stroke(&poly(&[(0.5, 0.6), (1.5, 0.6)], false), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let recs = body(&bytes);
    let restore = recs.iter().position(|r| r.0 == 34).unwrap();
    let after = &recs[restore..];
    let polygon = after.iter().position(|r| r.0 == 86).unwrap();
    assert!(after[..polygon].contains(&r!(37; 0x8000_0005u32)), "NULL_BRUSH again after the restore: {after:?}");
    let outline = after.iter().rposition(|r| r.0 == 86).unwrap();
    assert!(outline > polygon);
    assert!(after[polygon..outline].contains(&r!(37; 0x8000_0008u32)), "NULL_PEN again for the outline: {after:?}");
    let pic = read(&bytes);
    let Drawn::Path(round) = &pic.items[2].drawn else { panic!("a path") };
    assert!(round.fill.is_none() && round.stroke.is_some(), "the round outline is not filled");
}

/// In an EMF+ Dual file an outline drawn by GDI only (under a clip the EMF+ records do not hold) is in a GetDC section, which a player of
/// EMF+ starts in its own state: the section selects `NULL_PEN` again, though the GDI records before it had it selected.
#[test]
fn an_outline_in_a_get_dc_section_selects_null_pen_again() {
    let ring: BezPath = {
        let pts: Vec<(f64, f64)> = (0..8_000)
            .map(|i| {
                let a = f64::from(i) * std::f64::consts::TAU / 8_000.0;
                (1.0 + 0.45 * a.cos(), 0.5 + 0.45 * a.sin())
            })
            .collect();
        poly(&pts, true)
    };
    let mut t = target_dual(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.2), (1.75, 0.2)], false), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    t.push_clip(&ring);
    t.stroke(&poly(&[(0.75, 0.5), (1.25, 0.5)], false), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
    t.pop_clip();
    let bytes = t.finish().unwrap();
    let recs = records(&bytes);
    let polygons: Vec<usize> = recs.iter().enumerate().filter(|(_, r)| r.ty == 86).map(|(i, _)| i).collect();
    assert_eq!(polygons.len(), 2);
    let section = recs.iter().rposition(|r| r.ty == 75).unwrap();
    assert!(section < polygons[1], "the second outline is in a section");
    let null_pen = recs[section..polygons[1]].iter().any(|r| r.ty == 37 && r.u32_at(0) == 0x8000_0008);
    assert!(null_pen, "NULL_PEN selected in the section");
}
