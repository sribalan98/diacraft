//! A line whose caps
//! and join are all round and that has no dashes is a LOGPEN (`EMR_CREATEPEN`, 38), which the reference diagramming program keeps when it
//! ungroups the picture. Every other opaque line, any other cap or join or any dash pattern, needs a geometric pen, which that program's
//! Ungroup drops: it is its filled outline instead, in one polygon record with `NULL_PEN`, and the file holds no `EMR_EXTCREATEPEN` (95) and no
//! `EMR_SETMITERLIMIT` (58).

use diacraft_color::Rgba;
use diacraft_metafile::{Drawn, Paint as MPaint};
use diacraft_render::{Paint, Target};
use kurbo::{Cap, Join};

use crate::support::{body, check_fixed_bytes, line, outline_figures, poly, read, records, target, target_dual};

const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
const GREEN: Rgba = Rgba { r: 0, g: 128, b: 0, a: 255 };

fn types(bytes: &[u8]) -> Vec<u32> {
    body(bytes).iter().map(|p| p.0).collect()
}

/// A default line (round caps and join): a 28-byte `EMR_CREATEPEN`, its LOGPEN `PS_SOLID` with the width in twips and the same colour.
#[test]
fn a_round_line_is_a_log_pen() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.5), (1.75, 0.5)], false), &line(2.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let pens: Vec<(u32, Vec<u32>)> = body(&bytes).into_iter().filter(|p| p.0 == 38 || p.0 == 95).collect();
    assert_eq!(pens, vec![(38, vec![1, 0, 40, 0, 0])], "one LOGPEN: slot 1, PS_SOLID, a 40-twip width as a POINTL, black");
    assert_eq!(records(&bytes).iter().find(|p| p.ty == 38).unwrap().body.len(), 20, "the LOGPEN body of a 28-byte record");
    assert_eq!(types(&bytes).iter().filter(|t| **t == 87).count(), 1, "its line is one POLYLINE16");
}

/// A rectangle's outline with a round join: the same `EMR_CREATEPEN`, one `EMR_POLYGON16` drawn by it.
#[test]
fn a_rectangle_outline_is_a_log_pen() {
    let mut t = target(2.0, 1.0);
    let path = poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true);
    t.stroke(&path, &line(2.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    assert_eq!(types(&bytes).iter().filter(|t| **t == 86).count(), 1, "the outline is one POLYGON16: {:?}", types(&bytes));
    let pens: Vec<(u32, Vec<u32>)> = body(&bytes).into_iter().filter(|p| p.0 == 38 || p.0 == 95).collect();
    assert_eq!(pens, vec![(38, vec![1, 0, 40, 0, 0])]);
    assert!(body(&bytes).contains(&crate::r!(37; 0x8000_0005u32)), "NULL_BRUSH: the polygon is only outlined");
}

/// The line that needs a geometric pen: its outline in one `EMR_POLYGON16`, filled by a brush of its colour under `WINDING` with `NULL_PEN`
/// selected; no pen record of any kind and no mitre limit. Read back, one filled item with no line.
fn is_outline(bytes: &[u8], color: Rgba, why: &str) {
    let ty = types(bytes);
    for no in [38, 95, 58, 87, 85, 63, 64] {
        assert!(!ty.contains(&no), "{why}: no record {no}: {ty:?}");
    }
    assert_eq!(ty.iter().filter(|t| **t == 86).count(), 1, "{why}: one POLYGON16: {ty:?}");
    let recs = body(bytes);
    let at = ty.iter().position(|t| *t == 86).unwrap();
    assert_eq!(recs[at - 1], crate::r!(37; 0x8000_0008u32), "{why}: NULL_PEN before the polygon");
    let brush = u32::from(color.r) | (u32::from(color.g) << 8) | (u32::from(color.b) << 16);
    assert!(recs[..at].contains(&crate::r!(39; 3, 0, brush, 0)), "{why}: a brush of the line's colour");
    assert!(recs[..at].contains(&crate::r!(19; 2)), "{why}: WINDING");
    check_fixed_bytes(&outline_figures(bytes));
    let pic = read(bytes);
    assert_eq!(pic.items.len(), 1, "{why}");
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("{why}: a path") };
    assert!(p.stroke.is_none(), "{why}: no line");
    assert_eq!(p.fill.as_ref().map(|f| (&f.paint, f.even_odd)), Some((&MPaint::Solid([color.r, color.g, color.b, 255]), false)), "{why}");
}

/// A flat cap, even with a round join, needs a geometric pen: the outline, a rectangle of four points.
#[test]
fn a_flat_cap_is_an_outline() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.5), (1.75, 0.5)], false), &line(2.0, Cap::Butt, Join::Round), &Paint::Solid(GREEN));
    let bytes = t.finish().unwrap();
    is_outline(&bytes, GREEN, "flat cap, round join");
    assert_eq!(outline_figures(&bytes), vec![vec![[360, 700], [2520, 700], [2520, 740], [360, 740]]]);
}

/// A square cap: the rectangle half a width longer at each end.
#[test]
fn a_square_cap_is_an_outline() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.5), (1.75, 0.5)], false), &line(2.0, Cap::Square, Join::Round), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    is_outline(&bytes, BLACK, "square cap, round join");
    assert_eq!(outline_figures(&bytes), vec![vec![[340, 700], [2540, 700], [2540, 740], [340, 740]]]);
}

/// A mitre join, even with round caps: one figure, its corner a mitre.
#[test]
fn a_mitre_join_is_an_outline() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.75), (1.0, 0.25), (1.75, 0.75)], false), &line(2.0, Cap::Round, Join::Miter), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    is_outline(&bytes, BLACK, "round cap, mitre join");
    // The apex (1440, 1080), 20 twips from each side: the mitre's point lies 20 / sin(the half angle) below it, past the bevel's.
    let f = &outline_figures(&bytes)[0];
    let lowest = f.iter().map(|p| p[1]).max().unwrap();
    assert!(lowest > 1080 + 20, "a mitre reaches past the bevel: {lowest}");
}

/// A bevel join: the corner cut.
#[test]
fn a_bevel_join_is_an_outline() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.75), (1.0, 0.25), (1.75, 0.75)], false), &line(2.0, Cap::Round, Join::Bevel), &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    is_outline(&bytes, BLACK, "round cap, bevel join");
    let f = &outline_figures(&bytes)[0];
    let lowest = f.iter().map(|p| p[1]).max().unwrap();
    assert!(lowest <= 1080 + 20, "a bevel stays within half the width of the apex: {lowest}");
}

/// A dashed round line makes no pen: one `EMR_POLYPOLYGON16` of its 8 dashes, each with its round ends, which reads back as one filled item
/// of 8 figures.
#[test]
fn a_dashed_round_line_is_one_outline_of_its_dashes() {
    let mut t = target(3.0, 0.5);
    let stroke = line(2.0, Cap::Round, Join::Round).with_dashes(0.0, [14.0 / 72.0, 10.0 / 72.0]);
    t.stroke(&poly(&[(0.25, 0.25), (2.75, 0.25)], false), &stroke, &Paint::Solid(BLACK));
    let bytes = t.finish().unwrap();
    let ty = types(&bytes);
    for no in [38, 95, 58, 85, 86, 87] {
        assert!(!ty.contains(&no), "no record {no}: {ty:?}");
    }
    assert_eq!(ty.iter().filter(|t| **t == 91).count(), 1, "{ty:?}");
    let figures = outline_figures(&bytes);
    check_fixed_bytes(&figures);
    assert_eq!(figures.len(), 8);
    for f in &figures {
        assert!(f.len() > 8, "round ends are flattened arcs: {f:?}");
    }
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 1);
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert!(p.stroke.is_none() && p.fill.is_some());
    assert_eq!(p.path.segs.iter().filter(|s| matches!(s, diacraft_metafile::Seg::Move(_))).count(), 8);
}

/// No line of any cap, join, mitre limit or dash pattern writes a geometric pen or a mitre limit, in a file of the GDI records alone or in
/// an EMF+ Dual one; only round solid lines write a pen at all.
#[test]
fn no_line_writes_record_95_or_58() {
    let caps = [Cap::Butt, Cap::Square, Cap::Round];
    let joins = [Join::Miter, Join::Bevel, Join::Round];
    let path = poly(&[(0.25, 0.75), (1.0, 0.25), (1.75, 0.75), (1.75, 0.3)], false);
    for dual in [false, true] {
        for start in caps {
            for end in caps {
                for join in joins {
                    for dashes in [None, Some([7.0 / 72.0, 5.0 / 72.0])] {
                        let mut t = if dual { target_dual(2.0, 1.0) } else { target(2.0, 1.0) };
                        let mut s = line(2.0, start, join).with_miter_limit(1.5);
                        s.end_cap = end;
                        if let Some(d) = dashes {
                            s = s.with_dashes(0.0, d);
                        }
                        t.stroke(&path, &s, &Paint::Solid(BLACK));
                        let bytes = t.finish().unwrap();
                        let ty = types(&bytes);
                        assert!(!ty.contains(&95) && !ty.contains(&58), "{start:?} {end:?} {join:?} {dashes:?} dual {dual}: {ty:?}");
                        let round = start == Cap::Round && end == Cap::Round && join == Join::Round && dashes.is_none();
                        assert_eq!(ty.contains(&38), round, "{start:?} {end:?} {join:?} {dashes:?}: a pen only for a round solid line");
                    }
                }
            }
        }
    }
}
