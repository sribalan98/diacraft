use diacraft_engine::theme::color_sets;

use super::*;
use crate::edit::geom::triangulate;

/// Twice the area of a polygon, by the shoelace rule.
fn doubled(points: &[(f64, f64)]) -> f64 {
    points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>().abs()
}

#[test]
fn every_set_of_the_catalogue_has_one_landscape_and_none_is_left_over() {
    let ids: Vec<&str> = color_sets().iter().map(|s| s.id()).collect();
    let held: Vec<&str> = MOTIFS.iter().map(|(id, _)| *id).collect();
    assert_eq!(held, ids);
    assert!(motif("nonesuch").is_none());
}

#[test]
fn every_piece_lies_in_the_design_box_names_an_ink_of_a_set_and_is_a_polygon_that_cuts_into_its_own_area() {
    for (id, pieces) in MOTIFS {
        assert!(pieces.len() >= 4, "{id}: {} pieces", pieces.len());
        for (n, piece) in pieces.iter().enumerate() {
            let (Area(accent, _) | Disc(accent, _, _) | Ring(accent, _, _, _)) = piece;
            assert!((1..=6).contains(accent), "{id} piece {n}: accent {accent}");
            match piece {
                Area(_, points) => {
                    assert!(points.len() >= 3, "{id} piece {n}");
                    let xy: Vec<(f64, f64)> = points.iter().map(|(x, y)| (f64::from(*x), f64::from(*y))).collect();
                    for (x, y) in &xy {
                        assert!((0.0..=f64::from(ART_WIDTH)).contains(x) && (0.0..=f64::from(ART_HEIGHT)).contains(y), "{id} piece {n}: ({x}, {y})");
                    }
                    // A simple polygon's triangles add up to its own area: a crossed edge does not.
                    let triangles: f64 = triangulate(&xy).iter().map(|t| doubled(&[xy[t[0]], xy[t[1]], xy[t[2]]])).sum();
                    let whole = doubled(&xy);
                    assert!((triangles - whole).abs() <= 1.0, "{id} piece {n}: {triangles} against {whole}");
                }
                Disc(_, (x, y), (rx, ry)) | Ring(_, (x, y), (rx, ry), _) => {
                    assert!(*rx > 0 && *ry > 0, "{id} piece {n}");
                    assert!(*x >= 0 && *x <= 1062 && *y >= 0 && *y <= 342, "{id} piece {n}: centre");
                }
            }
        }
        let inks: std::collections::BTreeSet<u8> = pieces
            .iter()
            .map(|p| match p {
                Area(a, _) | Disc(a, _, _) | Ring(a, _, _, _) => *a,
            })
            .collect();
        assert!(inks.len() >= 3, "{id}: {inks:?}");
    }
}
