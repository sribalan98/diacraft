//! The text of one `d` attribute, read a byte at a time.

use super::{MAX_COORD, SAME, clip, decimal};
use crate::generators::icons::svg::builder::Builder;
use crate::generators::icons::svg::pen::Pen;
use crate::generators::icons::svg::pt::Pt;
use crate::generators::icons::svg::seg::Seg;

/// The text of one `d` attribute, read a byte at a time.
pub(super) struct PathData<'a> {
    pub(super) bytes: &'a [u8],
    next: usize,
}

impl<'a> PathData<'a> {
    pub(super) fn new(text: &'a str) -> PathData<'a> {
        PathData { bytes: text.as_bytes(), next: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.next).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0c)) {
            self.next += 1;
        }
    }

    /// Space and at most one comma. Whether there was a comma.
    fn separator(&mut self) -> bool {
        self.skip_space();
        let comma = self.peek() == Some(b',');
        if comma {
            self.next += 1;
            self.skip_space();
        }
        comma
    }

    fn at_number(&self) -> bool {
        matches!(self.peek(), Some(b'0'..=b'9' | b'.' | b'+' | b'-'))
    }

    fn digits(&mut self) -> usize {
        let from = self.next;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.next += 1;
        }
        self.next - from
    }

    /// The next number, which must be there.
    fn number(&mut self) -> Result<f64, String> {
        let from = self.next;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.next += 1;
        }
        let mut digits = self.digits();
        if self.peek() == Some(b'.') {
            self.next += 1;
            digits += self.digits();
        }
        if digits == 0 {
            return Err("path data: a number is missing".to_owned());
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.next += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.next += 1;
            }
            if self.digits() == 0 {
                return Err("path data: an exponent with no digits".to_owned());
            }
        }
        let text = self.bytes.get(from..self.next).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or_default();
        decimal(text).ok_or_else(|| "path data: a number out of range".to_owned())
    }

    /// The next number after the separator that must come before it (a comma is optional).
    fn then_number(&mut self) -> Result<f64, String> {
        self.separator();
        self.number()
    }

    /// An arc flag: one `0` or `1`, which may touch what follows.
    fn flag(&mut self) -> Result<bool, String> {
        self.separator();
        let flag = match self.peek() {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return Err("path data: an arc flag must be 0 or 1".to_owned()),
        };
        self.next += 1;
        Ok(flag)
    }

    /// A point, relative to `from` when `relative`.
    fn point(&mut self, first: bool, relative: bool, from: Pt) -> Result<Pt, String> {
        let x = if first { self.number()? } else { self.then_number()? };
        let y = self.then_number()?;
        Ok(if relative { Pt::new(from.x + x, from.y + y) } else { Pt::new(x, y) })
    }

    /// Reads the whole data into runs.
    pub(super) fn draw(mut self, builder: &mut Builder) -> Result<(), String> {
        let origin = Pt::new(0.0, 0.0);
        let mut pen = Pen { at: origin, start: origin, run: None, fresh: false, cubic: None, quad: None };
        let mut moved = false;
        loop {
            self.skip_space();
            let Some(command) = self.peek() else { break };
            if !command.is_ascii_alphabetic() {
                let found = if command == b',' { "a comma".to_owned() } else { format!("`{}`", clip(&char::from(command).to_string())) };
                return Err(format!("path data: a command is expected, found {found}"));
            }
            self.next += 1;
            if !moved && !matches!(command, b'M' | b'm') {
                return Err("path data must begin with a moveto".to_owned());
            }
            moved = true;
            if matches!(command, b'Z' | b'z') {
                pen.close(builder)?;
                (pen.cubic, pen.quad) = (None, None);
                continue;
            }
            if !matches!(command.to_ascii_uppercase(), b'M' | b'L' | b'H' | b'V' | b'C' | b'S' | b'Q' | b'T' | b'A') {
                return Err(format!("path data: unsupported command `{}`", char::from(command)));
            }
            self.skip_space();
            let mut command = command;
            loop {
                self.apply(command, &mut pen, builder)?;
                // Pairs after a moveto's first are lines of the same kind.
                command = match command {
                    b'M' => b'L',
                    b'm' => b'l',
                    other => other,
                };
                let comma = self.separator();
                if self.at_number() {
                    continue;
                }
                if comma {
                    return Err("path data: a comma with no number after it".to_owned());
                }
                break;
            }
        }
        pen.end(builder, false)
    }

    /// One command with one group of its numbers.
    fn apply(&mut self, command: u8, pen: &mut Pen, builder: &mut Builder) -> Result<(), String> {
        let relative = command.is_ascii_lowercase();
        let from = pen.at;
        let (mut cubic, mut quad) = (None, None);
        match command.to_ascii_uppercase() {
            b'M' => {
                let to = self.point(true, relative, from)?;
                if !(to.x.abs() <= MAX_COORD && to.y.abs() <= MAX_COORD) {
                    return Err("path data: a number out of range".to_owned());
                }
                pen.end(builder, false)?;
                (pen.at, pen.start, pen.fresh) = (to, to, true);
            }
            b'L' => {
                let to = self.point(true, relative, from)?;
                pen.add(Seg::Line(to), builder)?;
            }
            b'H' | b'V' => {
                let across = command.eq_ignore_ascii_case(&b'H');
                let n = self.number()?;
                let base = if across { from.x } else { from.y };
                let v = if relative { base + n } else { n };
                let to = if across { Pt::new(v, from.y) } else { Pt::new(from.x, v) };
                pen.add(Seg::Line(to), builder)?;
            }
            b'C' | b'S' => {
                let first = if command.eq_ignore_ascii_case(&b'C') {
                    let a = self.point(true, relative, from)?;
                    self.separator();
                    a
                } else {
                    pen.cubic.map_or(from, |c| c.mirrored(from))
                };
                let second = self.point(true, relative, from)?;
                let to = self.point(false, relative, from)?;
                pen.add(Seg::Cubic(first, second, to), builder)?;
                cubic = Some(second);
            }
            b'Q' | b'T' => {
                let control = if command.eq_ignore_ascii_case(&b'Q') {
                    let a = self.point(true, relative, from)?;
                    self.separator();
                    a
                } else {
                    pen.quad.map_or(from, |c| c.mirrored(from))
                };
                let to = self.point(true, relative, from)?;
                pen.add(Seg::Quad(control, to), builder)?;
                quad = Some(control);
            }
            b'A' => self.arc(relative, pen, builder)?,
            _ => return Err(format!("path data: unsupported command `{}`", char::from(command))),
        }
        (pen.cubic, pen.quad) = (cubic, quad);
        Ok(())
    }

    /// `A`: radii, the turn of the ellipse in degrees, two flags and the end. Drawn as cubic Beziers of at most a quarter turn each.
    fn arc(&mut self, relative: bool, pen: &mut Pen, builder: &mut Builder) -> Result<(), String> {
        let from = pen.at;
        let rx = self.number()?;
        let ry = self.then_number()?;
        let turn = self.then_number()?;
        let large = self.flag()?;
        let sweep = self.flag()?;
        let to = self.point(false, relative, from)?;
        if to.near(from) && (!large || to == from) {
            // SVG leaves out an arc that ends where it starts. A `large` arc that ends only within the tolerance still draws nearly a whole circle.
            return Ok(());
        }
        let (rx, ry) = (rx.abs(), ry.abs());
        if rx <= SAME || ry <= SAME {
            return pen.add(Seg::Line(to), builder);
        }
        for seg in arc_cubics(from, (rx, ry), turn, (large, sweep), to).ok_or("path data: an arc out of range")? {
            pen.add(seg, builder)?;
        }
        Ok(())
    }
}

/// The cubic Beziers of an SVG elliptical arc from `from` to `to`, two different points, with radii above 0 (the SVG specification's endpoint to
/// centre conversion, appendix B.2.4, with radii too small to reach scaled up). `None` when the arithmetic gives no finite curve.
fn arc_cubics(from: Pt, (rx, ry): (f64, f64), turn: f64, (large, sweep): (bool, bool), to: Pt) -> Option<Vec<Seg>> {
    let (sin, cos) = (turn % 360.0).to_radians().sin_cos();
    let (half_x, half_y) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let (x1, y1) = (cos * half_x + sin * half_y, -sin * half_x + cos * half_y);
    let reach = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    let grow = if reach > 1.0 { reach.sqrt() } else { 1.0 };
    let (rx, ry) = (rx * grow, ry * grow);
    let below = (rx * y1).powi(2) + (ry * x1).powi(2);
    if below.is_nan() || below <= 0.0 {
        return None;
    }
    let above = ((rx * ry).powi(2) - below).max(0.0);
    let side = if large == sweep { -1.0 } else { 1.0 };
    let factor = side * (above / below).sqrt();
    let (cx1, cy1) = (factor * rx * y1 / ry, -factor * ry * x1 / rx);
    let centre = Pt::new(cos * cx1 - sin * cy1 + (from.x + to.x) / 2.0, sin * cx1 + cos * cy1 + (from.y + to.y) / 2.0);
    let angle = |x: f64, y: f64| ((y - cy1) / ry).atan2((x - cx1) / rx);
    let start = angle(x1, y1);
    let mut delta = angle(-x1, -y1) - start;
    let full = std::f64::consts::TAU;
    if sweep && delta < 0.0 {
        delta += full;
    } else if !sweep && delta > 0.0 {
        delta -= full;
    }
    if !delta.is_finite() {
        return None;
    }
    let quarters = (delta.abs() / std::f64::consts::FRAC_PI_2 - 1.0e-6).ceil().clamp(1.0, 4.0);
    // `quarters` is 1, 2, 3 or 4.
    let count = quarters as u32;
    let step = delta / quarters;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |a: f64| {
        let (s, c) = a.sin_cos();
        let point = Pt::new(centre.x + rx * c * cos - ry * s * sin, centre.y + rx * c * sin + ry * s * cos);
        let slope = Pt::new(-rx * s * cos - ry * c * sin, -rx * s * sin + ry * c * cos);
        (point, slope)
    };
    let mut segs = Vec::new();
    for i in 0..count {
        let a = start + step * f64::from(i);
        let (p, dp) = at(a);
        let (q, dq) = at(a + step);
        // The first piece starts at the pen and the last ends at the end the file gives.
        let p = if i == 0 { from } else { p };
        let end = if i + 1 == count { to } else { q };
        let first = Pt::new(p.x + handle * dp.x, p.y + handle * dp.y);
        let second = Pt::new(end.x - handle * dq.x, end.y - handle * dq.y);
        if ![first, second, end].iter().all(|v| v.x.is_finite() && v.y.is_finite()) {
            return None;
        }
        segs.push(Seg::Cubic(first, second, end));
    }
    Some(segs)
}
