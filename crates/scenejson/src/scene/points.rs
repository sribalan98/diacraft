//! The points of a line, an arrow or a freehand stroke as the file saves them, and what is done to a path that cannot be drawn as saved.

use serde::de::{SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;

use super::{Element, points_box};
use crate::{ImportError, work::Budget};

/// The points the file saves for an element: each that is two numbers, and whether one was not. JSON has no number that is not one, so a
/// program that has such a value writes `null` for it.
#[derive(Debug, Default)]
pub(crate) struct SavedPoints {
    pub kept: Vec<[f64; 2]>,
    pub left_out: bool,
}

impl<'de> Deserialize<'de> for SavedPoints {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = SavedPoints;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of points")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut points: A) -> Result<SavedPoints, A::Error> {
                let mut saved = SavedPoints::default();
                while let Some(point) = points.next_element::<Option<[Option<f64>; 2]>>()? {
                    match point {
                        Some([Some(x), Some(y)]) => saved.kept.push([x, y]),
                        _ => saved.left_out = true,
                    }
                }
                Ok(saved)
            }
        }
        d.deserialize_seq(V)
    }
}

/// Mends the path of an element: a line or arrow with fewer than two points is given two, a freehand stroke with none has nothing to draw,
/// and the centre of the box of the points is found. One note is made for an element that is drawn, whatever was mended in it, a point
/// or an attach place left out included.
pub(super) fn repair(e: &mut Element, live: bool, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let unread = [&e.start_binding, &e.end_binding].into_iter().flatten().any(|b| b.fixed_point.is_some_and(|p| p.contains(&None)));
    let mut mended = unread || e.saved_points.left_out && matches!(e.kind.as_str(), "line" | "arrow" | "freedraw");
    match e.kind.as_str() {
        "line" | "arrow" if e.points.len() < 2 => {
            budget.report.work.points = budget.report.work.points.checked_add(2).ok_or_else(ImportError::limit)?;
            if budget.report.work.points > u64::try_from(budget.limits.max_points_total.min(1_000_000)).map_err(|_| ImportError::limit())? {
                return Err(ImportError::limit());
            }
            budget.charge(2, 128)?;
            e.points = vec![[0.0, 0.0], [e.width, e.height]];
            mended = true;
        }
        "freedraw" if e.points.is_empty() => {
            if live {
                budget.note("stroke_dropped", &e.id)?;
            }
            e.deleted = true;
        }
        _ => {}
    }
    if mended && live && !e.deleted {
        budget.note("path_repaired", &e.id)?;
    }
    if let Some((lo, hi)) = points_box(&e.points) {
        let ([lx, ly], [hx, hy]) = (lo, hi);
        e.point_centre = [(lx + hx) * 0.5, (ly + hy) * 0.5];
        if e.kind == "freedraw" && lo == hi {
            e.degenerate = true;
        }
    }
    Ok(())
}
