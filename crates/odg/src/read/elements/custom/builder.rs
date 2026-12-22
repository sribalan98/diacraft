//! What a path is made of, and the command that made the last row.

use crate::read::{Reader, cost};

use crate::read::values::cells::{self, round9};

use super::super::geometry::Budget;

use super::Ctx;

use super::Q;

use super::Space;

use crate::error::OdgError;

use crate::read::elements::custom::Axis;

use crate::read::elements::custom::PathFault;

use crate::read::elements::custom::RowOut;

use crate::read::elements::custom::error_cell;

use crate::read::elements::custom::formula_cell;

use crate::read::elements::custom::paren;

use diacraft_doc::Cell;

use std::f64::consts::PI;

/// What a path is made of, and the command that made the last row.
pub(super) struct Builder<'x, 'r, 'a> {
    pub(super) r: &'x mut Reader<'r>,
    pub(super) ctx: &'x mut Ctx<'a>,
    pub(super) budget: &'x mut Budget,
    pub(super) space: Space,
    pub(super) done: Vec<Sec>,
    pub(super) cur: Option<Sec>,
    /// Where the current set of subpaths begins in `done`, and the set's flags (`F`, `S`).
    pub(super) set_from: usize,
    pub(super) set_no_fill: bool,
    pub(super) set_no_line: bool,
    pub(super) pen: Pt,
}

/// A subpath being built.
pub(super) struct Sec {
    pub(super) rows: Vec<RowOut>,
    pub(super) start: Pt,
    /// A full ellipse that is the whole subpath: its centre and half-axes (one `Ellipse` row).
    ellipse: Option<(Pt, Pt)>,
    pub(super) no_fill: bool,
    pub(super) no_line: bool,
}

/// How an arc's move-or-line prologue starts.
enum ArcStart {
    /// A subpath of its own begins at the arc's start.
    Jump,
    /// The pen is already at the arc's start.
    FromPen,
    /// A line goes to the arc's start when the pen is elsewhere.
    LineTo,
}

/// One arc: its centre and half-axes, the ray it starts at and its sweep in radians, how it starts and whether a whole turn is one `Ellipse` row.
struct ArcSpec {
    c: Pt,
    rad: Pt,
    start: Q,
    sweep: Q,
    start_kind: ArcStart,
    whole_ellipse: bool,
}

/// A point of the geometry.
type Pt = (Q, Q);

impl Builder<'_, '_, '_> {
    fn new_section(&mut self, at: Pt) -> Result<(), PathFault> {
        self.close_section()?;
        if self.done.len() + 1 > diacraft_doc::MAX_SECTIONS_PER_SHEET.saturating_sub(4) {
            return Err(OdgError::TooComplex { what: "subpaths in one shape", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 }.into());
        }
        self.r.take_items(cost::SECTION)?;
        let mut sec = Sec { rows: Vec::new(), start: at.clone(), ellipse: None, no_fill: false, no_line: false };
        let cells = vec![("X", self.abs(Axis::X, &at.0)), ("Y", self.abs(Axis::Y, &at.1))];
        self.push_row_to(&mut sec, "MoveTo", cells)?;
        self.pen = at;
        self.cur = Some(sec);
        Ok(())
    }

    fn close_section(&mut self) -> Result<(), PathFault> {
        if let Some(mut sec) = self.cur.take() {
            if let Some((c, rad)) = sec.ellipse.take() {
                let a = (c.0.add(&rad.0), c.1.clone());
                let top = (c.0.clone(), c.1.sub(&rad.1));
                let cells = vec![
                    ("X", self.abs(Axis::X, &c.0)),
                    ("Y", self.abs(Axis::Y, &c.1)),
                    ("A", self.abs(Axis::X, &a.0)),
                    ("B", self.abs(Axis::Y, &a.1)),
                    ("C", self.abs(Axis::X, &top.0)),
                    ("D", self.abs(Axis::Y, &top.1)),
                ];
                sec.rows.clear();
                self.push_row_to(&mut sec, "Ellipse", cells)?;
            }
            self.done.push(sec);
        }
        Ok(())
    }

    /// Charges a row and its cells, then keeps it in `sec`.
    fn push_row_to(&mut self, sec: &mut Sec, ty: &'static str, cells: Vec<(&'static str, Cell)>) -> Result<(), PathFault> {
        if sec.rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
            return Err(OdgError::TooComplex { what: "rows in one subpath", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 }.into());
        }
        // The formulas the cells hold were parsed when the cells were made, and are charged by their nodes with these items.
        self.r.take_items(cost::ROW)?;
        self.r.take_cells(cells.len())?;
        sec.rows.push((ty, cells));
        Ok(())
    }

    fn push_row(&mut self, ty: &'static str, cells: Vec<(&'static str, Cell)>) -> Result<(), PathFault> {
        let Some(mut sec) = self.cur.take() else { return Ok(()) };
        sec.ellipse = None;
        let result = self.push_row_to(&mut sec, ty, cells);
        self.cur = Some(sec);
        result
    }

    /// The section the pen is in, one started at the pen when there is none.
    fn ensure(&mut self) -> Result<(), PathFault> {
        if self.cur.is_none() {
            let at = self.pen.clone();
            self.new_section(at)?;
        }
        Ok(())
    }

    /// The absolute cell of a coordinate: `Width*k`, `Height*k`, or the formula of R11.
    fn abs(&mut self, axis: Axis, q: &Q) -> Cell {
        let (size, unit) = (self.space.size(axis), self.space.unit(axis));
        if let Some(code) = q.err {
            return error_cell(code, unit);
        }
        let share = self.space.share(axis, q.v);
        match &q.e {
            None => cells::share(&mut self.r.forms, Space::word(axis), share, size, unit),
            Some(e) => {
                let word = Space::word(axis);
                let text = match axis {
                    Axis::X => format!("{word}*{}", self.space.share_text(axis, e)),
                    Axis::Y => format!("{word}*({})", self.space.share_text(axis, e)),
                };
                formula_cell(&mut self.r.forms, &text, share * size, unit)
            }
        }
    }

    /// The share cell of a coordinate, for the `Rel` rows.
    fn rel(&mut self, axis: Axis, q: &Q) -> Cell {
        if let Some(code) = q.err {
            return error_cell(code, None);
        }
        let share = self.space.share(axis, q.v);
        match &q.e {
            None => cells::plain(round9(share)),
            Some(e) => {
                let text = self.space.share_text(axis, e);
                formula_cell(&mut self.r.forms, &text, share, None)
            }
        }
    }

    pub(super) fn line_to(&mut self, p: &Pt) -> Result<(), PathFault> {
        let cells = vec![("X", self.abs(Axis::X, &p.0)), ("Y", self.abs(Axis::Y, &p.1))];
        self.push_row("LineTo", cells)?;
        self.pen = p.clone();
        Ok(())
    }

    /// Whether the pen is at `p` (within the view box's rounding).
    pub(super) fn at(&self, p: &Pt) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        near(self.pen.0.v, p.0.v) && near(self.pen.1.v, p.1.v)
    }

    /// The half-axis along `axis` as an absolute length for `D`: its expression and value in the frame.
    fn half_axis(&self, axis: Axis, q: &Q) -> (String, f64) {
        let extent = if axis == Axis::X { self.space.vb.width } else { self.space.vb.height };
        let word = Space::word(axis);
        let value = self.space.size(axis) * q.v / extent;
        match &q.e {
            None => {
                let k = round9(q.v / extent);
                (if k == 1.0 { word.to_owned() } else { format!("{word}*{}", cells::number(k).text()) }, value)
            }
            Some(e) => (format!("{word}*{}/{}", paren(e), cells::number(extent).text()), value),
        }
    }

    /// One arc, from the ray `start` (radians) sweeping `sweep` (radians, positive clockwise as seen) on the ellipse of half-axes `rad`
    /// about `c`: a line to its start (or a move, `Jump`), then one `EllipticalArcTo` for each piece of at most half a turn.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "the sweep is cut to at most one turn, so pieces is 1 or 2 and k is at most it"
    )]
    fn arc(&mut self, spec: ArcSpec) -> Result<(), PathFault> {
        let ArcSpec { c, rad, start, sweep, start_kind, whole_ellipse } = spec;
        // An arc of no radius or no sweep makes no row, and no point of it is worked out unless a section begins at it: its expressions are
        // not built for nothing (340,000 such arcs of long parameters would cost seconds the items never charge for).
        let degenerate = rad.0.v.abs() < 1e-12 || rad.1.v.abs() < 1e-12 || sweep.v == 0.0 || sweep.err.is_some() || start.err.is_some();
        match start_kind {
            ArcStart::Jump => self.new_section(ray_point(&c, &rad, &start))?,
            ArcStart::LineTo if !degenerate => {
                self.ensure()?;
                let first = ray_point(&c, &rad, &start);
                if !self.at(&first) {
                    self.line_to(&first)?;
                }
            }
            ArcStart::FromPen | ArcStart::LineTo => self.ensure()?,
        }
        if degenerate {
            return Ok(());
        }
        // A turn or more is one turn, cut into two halves; only a whole turn can be an `Ellipse` row.
        let whole = sweep.v.abs() >= 2.0 * PI - 1e-9;
        let sweep = if whole { Q::num(2.0 * PI.copysign(sweep.v)) } else { sweep.clone() };
        let pieces = ((sweep.v.abs() / PI) - 1e-9).ceil().max(1.0) as usize;
        let (ra, rb) = (self.half_axis(Axis::X, &rad.0), self.half_axis(Axis::Y, &rad.1));
        let ratio_text = format!("({})/({})", ra.0, rb.0);
        let ratio = if rb.1 != 0.0 { ra.1 / rb.1 } else { 0.0 };
        for k in 1..=pieces {
            let (end_angle, mid_angle) =
                (start.add(&sweep.scaled(k as f64 / pieces as f64)), start.add(&sweep.scaled((k as f64 - 0.5) / pieces as f64)));
            let (end, mid) = (ray_point(&c, &rad, &end_angle), ray_point(&c, &rad, &mid_angle));
            let cells = vec![
                ("X", self.abs(Axis::X, &end.0)),
                ("Y", self.abs(Axis::Y, &end.1)),
                ("A", self.abs(Axis::X, &mid.0)),
                ("B", self.abs(Axis::Y, &mid.1)),
                ("C", cells::plain(0.0)),
                ("D", formula_cell(&mut self.r.forms, &ratio_text, ratio, None)),
            ];
            self.push_row("EllipticalArcTo", cells)?;
            self.pen = end;
        }
        if whole_ellipse
            && whole
            && let Some(sec) = self.cur.as_mut()
        {
            sec.ellipse = Some((c.clone(), (rad.0.clone(), rad.1.clone())));
        }
        Ok(())
    }

    /// Ends the current set of subpaths: its flags go on its sections (`F` not filled, `S` not stroked, both not shown).
    pub(super) fn end_set(&mut self) -> Result<(), PathFault> {
        self.close_section()?;
        let (fill, line) = (self.set_no_fill, self.set_no_line);
        for sec in self.done.iter_mut().skip(self.set_from) {
            sec.no_fill = fill;
            sec.no_line = line;
        }
        self.set_from = self.done.len();
        self.set_no_fill = false;
        self.set_no_line = false;
        Ok(())
    }

    /// One group of parameters of `command`.
    pub(super) fn group(&mut self, command: char, args: &[Q]) -> Result<(), PathFault> {
        let p = |i: usize| args.get(i).cloned().unwrap_or_else(|| Q::num(0.0));
        match command {
            'M' => self.new_section((p(0), p(1)))?,
            'L' => {
                self.ensure()?;
                self.line_to(&(p(0), p(1)))?;
            }
            'C' => {
                self.ensure()?;
                let end = (p(4), p(5));
                let cells = vec![
                    ("X", self.rel(Axis::X, &end.0)),
                    ("Y", self.rel(Axis::Y, &end.1)),
                    ("A", self.rel(Axis::X, &p(0))),
                    ("B", self.rel(Axis::Y, &p(1))),
                    ("C", self.rel(Axis::X, &p(2))),
                    ("D", self.rel(Axis::Y, &p(3))),
                ];
                self.push_row("RelCubBezTo", cells)?;
                self.pen = end;
            }
            'Q' => {
                self.ensure()?;
                let end = (p(2), p(3));
                let cells = vec![
                    ("X", self.rel(Axis::X, &end.0)),
                    ("Y", self.rel(Axis::Y, &end.1)),
                    ("A", self.rel(Axis::X, &p(0))),
                    ("B", self.rel(Axis::Y, &p(1))),
                ];
                self.push_row("RelQuadBezTo", cells)?;
                self.pen = end;
            }
            'T' | 'U' => {
                let (c, rad) = ((p(0), p(1)), (p(2).clone_abs(), p(3).clone_abs()));
                let (t0, t1) = (p(4), p(5));
                // From the ray at t0 clockwise to the ray at t1, angles mod 360; equal rays draw a whole ellipse only when they are 360 apart.
                let full = (t1.v - t0.v).abs() == 360.0;
                let sweep_deg = t1.sub(&t0);
                let wrapped = Q { v: sweep_deg.v.rem_euclid(360.0), ..sweep_deg.clone() };
                let sweep = if full { Q::num(360.0).to_radians() } else { wrapped.to_radians() };
                let start_kind = if command == 'U' { ArcStart::Jump } else { ArcStart::LineTo };
                self.arc(ArcSpec { c, rad, start: t0.to_radians(), sweep, start_kind, whole_ellipse: command == 'U' })?;
            }
            'A' | 'B' | 'V' | 'W' => self.box_arc(command, args)?,
            'G' => self.swing(args)?,
            'X' | 'Y' => self.quarter(command, &(p(0), p(1)))?,
            _ => return Err(PathFault::Malformed),
        }
        Ok(())
    }

    /// `A`, `B`, `V`, `W`: the ellipse in a box, between the rays towards two points.
    fn box_arc(&mut self, command: char, args: &[Q]) -> Result<(), PathFault> {
        let p = |i: usize| args.get(i).cloned().unwrap_or_else(|| Q::num(0.0));
        let half = Q::num(0.5);
        let c = (p(0).add(&p(2)).mul(&half), p(1).add(&p(3)).mul(&half));
        let rad = (p(2).sub(&p(0)).mul(&half), p(3).sub(&p(1)).mul(&half));
        let rad = (rad.0.clone_abs(), rad.1.clone_abs());
        let start = p(5).sub(&c.1).atan2(&p(4).sub(&c.0));
        let end = p(7).sub(&c.1).atan2(&p(6).sub(&c.0));
        let clockwise = matches!(command, 'V' | 'W');
        // Between the two rays the way the command goes, as a share of a turn in [0, 2 pi).
        let turn = 2.0 * PI;
        let raw = if clockwise { end.sub(&start) } else { start.sub(&end) };
        let swing = Q { v: raw.v.rem_euclid(turn), ..raw };
        let sweep = if clockwise { swing } else { swing.neg() };
        let start_kind = if matches!(command, 'B' | 'V') { ArcStart::Jump } else { ArcStart::LineTo };
        self.arc(ArcSpec { c, rad, start, sweep, start_kind, whole_ellipse: false })
    }

    /// `G`: an arc starting at the pen, on the ellipse of half-axes `wR`, `hR`, the pen at ray angle `st`, sweeping `sw` degrees.
    fn swing(&mut self, args: &[Q]) -> Result<(), PathFault> {
        let p = |i: usize| args.get(i).cloned().unwrap_or_else(|| Q::num(0.0));
        let rad = (p(0), p(1));
        let start = p(2).to_radians();
        let origin = (Q::num(0.0), Q::num(0.0));
        let offset = ray_point(&origin, &rad, &start);
        let pen = self.pen.clone();
        let c = (pen.0.sub(&offset.0), pen.1.sub(&offset.1));
        self.ensure()?;
        self.arc(ArcSpec { c, rad, start, sweep: p(3).to_radians(), start_kind: ArcStart::FromPen, whole_ellipse: false })
    }

    /// `X` and `Y`: a quarter ellipse from the pen to `to`, the first tangent to the x axis (`X`) or the y axis (`Y`).
    fn quarter(&mut self, command: char, to: &Pt) -> Result<(), PathFault> {
        self.ensure()?;
        let pen = self.pen.clone();
        let c = if command == 'X' { (pen.0.clone(), to.1.clone()) } else { (to.0.clone(), pen.1.clone()) };
        let rad = (to.0.sub(&pen.0).clone_abs(), to.1.sub(&pen.1).clone_abs());
        let start = pen.1.sub(&c.1).atan2(&pen.0.sub(&c.0));
        let end = to.1.sub(&c.1).atan2(&to.0.sub(&c.0));
        // The short way round: a quarter, in the direction that takes the start to the end.
        let mut turn = end.v - start.v;
        while turn > PI {
            turn -= 2.0 * PI;
        }
        while turn < -PI {
            turn += 2.0 * PI;
        }
        self.arc(ArcSpec { c, rad, start, sweep: Q::num(turn), start_kind: ArcStart::FromPen, whole_ellipse: false })
    }
}

/// The point where the ray from `c` at angle `theta` (radians, the y axis down, so clockwise as seen) meets the ellipse of half-axes `r`.
/// It is worked out through the ellipse's parameter, `tau = ATAN2(wR*SIN(theta), hR*COS(theta))` (the parameter of the point on the ray), as
/// `c + (wR*COS(tau), hR*SIN(tau))`, which keeps the expression short (the angle is named once in each coordinate) and divides by nothing.
fn ray_point(c: &Pt, r: &Pt, theta: &Q) -> Pt {
    let tau = r.0.mul(&theta.sin()).atan2(&r.1.mul(&theta.cos()));
    (c.0.add(&r.0.mul(&tau.cos())), c.1.add(&r.1.mul(&tau.sin())))
}
