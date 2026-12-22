//! What the edges of a section are collected in.

use diacraft_geom::is_closed;
use diacraft_geom::kurbo::{ParamCurve, ParamCurveArea, Point, Rect, Vec2};

use super::{Edge, EdgeKind, Flow, OutlineWork, Piece, Raw, Section, SectionCost, Skip, is_line, piece_len, seg_box, tangent};

/// An edge shorter than this, in inches of the shape's own frame, is no edge.
pub(crate) const MIN_EDGE: f64 = 1.0e-6;

/// How far, in degrees, two curved pieces may turn at their join for the join to be smooth: a run of curved rows is one closed edge only when every join is.
pub(crate) const CORNER_TURN: f64 = 1.0;

/// The most edges one shape lists or changes: past it the query says `truncated`.
pub const MAX_EDGES_PER_SHAPE: usize = 4_096;

/// What the edges of a section are collected in.
pub(super) struct Builder {
    pub(super) edges: Vec<Edge>,
    pub(super) truncated: bool,
    pub(super) sections: Vec<SectionCost>,
}

impl Builder {
    /// The first and last row of the draws the pieces came from.
    fn rows_of(pieces: &[Raw], sect: &Section<'_>) -> (u32, u32) {
        let number = |index: Option<usize>| index.and_then(|i| sect.numbers.get(i)).copied().unwrap_or(0);
        let first = pieces.first().and_then(|p| sect.draws.get(p.draw)).map(|d| d.first);
        let last = pieces.last().and_then(|p| sect.draws.get(p.draw)).map(|d| d.first.saturating_add(d.rows).saturating_sub(1));
        (number(first), number(last))
    }

    /// Whether the run is one closed edge (§1.2 rule 3): an `Ellipse` row, or only curved pieces that end where they began and turn nowhere.
    fn closed_curve(run: &[Raw], sect: &Section<'_>) -> bool {
        let (Some(first), Some(last)) = (run.first(), run.last()) else { return false };
        if run.iter().any(|p| is_line(&p.seg)) || !is_closed(first.seg.start(), last.seg.end()) {
            return false;
        }
        let is_ellipse = |p: &Raw| sect.draws.get(p.draw).and_then(|d| sect.ellipse.get(d.first)).copied().unwrap_or(false);
        run.iter().all(is_ellipse) || smooth_all_round(run, 1.0e-12 * sect.extent)
    }

    /// Makes the edges of one run: a closed curve, or each straight step and each row's curved steps.
    pub(super) fn emit_run(&mut self, run: &[Raw], sect: &Section<'_>, work: &mut OutlineWork) -> Result<Flow, Skip> {
        // Which way the run turns, when it ends where it began: the side that is outside, for a point's way out.
        let area = match (run.first(), run.last()) {
            (Some(first), Some(last)) if is_closed(first.seg.start(), last.seg.end()) => Some(run.iter().map(|p| p.seg.signed_area()).sum::<f64>()),
            _ => None,
        };
        if Self::closed_curve(run, sect) {
            return self.emit(EdgeKind::Closed, run, sect, work, area);
        }
        let mut i = 0;
        while let Some(piece) = run.get(i) {
            let line = is_line(&piece.seg);
            let mut end = i + 1;
            while !line && run.get(end).is_some_and(|next| !is_line(&next.seg) && next.draw == piece.draw) {
                end += 1;
            }
            let kind = if line { EdgeKind::Straight } else { EdgeKind::Curved };
            if self.emit(kind, run.get(i..end).unwrap_or_default(), sect, work, area)? == Flow::Stop {
                return Ok(Flow::Stop);
            }
            i = end;
        }
        Ok(Flow::Go)
    }

    /// Adds the edge the pieces make, unless it is shorter than [`MIN_EDGE`]; stops at [`MAX_EDGES_PER_SHAPE`] with `truncated` set.
    fn emit(&mut self, kind: EdgeKind, pieces: &[Raw], sect: &Section<'_>, work: &mut OutlineWork, run_area: Option<f64>) -> Result<Flow, Skip> {
        work.charge_arcs(pieces.iter().filter(|p| !is_line(&p.seg)).count())?;
        let mut measured: Vec<Piece> = Vec::with_capacity(pieces.len());
        let mut at = 0.0_f64;
        let mut bounds: Option<Rect> = None;
        for raw in pieces {
            let len = piece_len(&raw.seg, sect.accuracy);
            if !len.is_finite() || len < 0.0 {
                return Err(Skip::Shape(format!("shape {}: a length of its outline is not a number", sect.id)));
            }
            measured.push(Piece { seg: raw.seg, start: at, len, segment: sect.segments.get(raw.draw).copied().unwrap_or(0) });
            at += len;
            let b = seg_box(&raw.seg);
            bounds = Some(bounds.map_or(b, |u| u.union(b)));
        }
        if !at.is_finite() {
            return Err(Skip::Shape(format!("shape {}: a length of its outline is not a number", sect.id)));
        }
        if at < MIN_EDGE {
            return Ok(Flow::Go);
        }
        if self.edges.len() >= MAX_EDGES_PER_SHAPE {
            self.truncated = true;
            return Ok(Flow::Stop);
        }
        self.edges.push(Edge {
            number: u32::try_from(self.edges.len()).unwrap_or(u32::MAX),
            kind,
            section_ix: sect.ix,
            rows: Self::rows_of(pieces, sect),
            steps: pieces.len(),
            length: at,
            pen_row: pieces.first().and_then(|p| sect.before.get(p.draw)).copied().flatten(),
            step: pieces.first().map_or(0, |p| u32::try_from(p.step).unwrap_or(u32::MAX)),
            run_area: run_area.filter(|a| a.is_finite()),
            pieces: measured,
            bounds: bounds.unwrap_or_else(|| Rect::from_points(Point::ORIGIN, Point::ORIGIN)),
            accuracy: sect.accuracy,
        });
        Ok(Flow::Go)
    }
}

/// Whether every join of a run of curved pieces, the closing one too, turns by no more than [`CORNER_TURN`]. A piece with no direction (a curve that stops at a point)
/// is passed over; a run of such pieces only is not smooth.
fn smooth_all_round(run: &[Raw], floor: f64) -> bool {
    let ends: Vec<(Vec2, Vec2)> = run.iter().filter_map(|p| Some((tangent(&p.seg, true, floor)?, tangent(&p.seg, false, floor)?))).collect();
    let cos_turn = CORNER_TURN.to_radians().cos();
    !ends.is_empty() && ends.iter().zip(ends.iter().cycle().skip(1)).all(|((_, end), (start, _))| end.dot(*start) >= cos_turn)
}
