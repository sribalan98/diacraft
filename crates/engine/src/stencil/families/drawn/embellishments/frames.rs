//! Perimeter compositions of the nine approved printer's ornaments. Each side runs clockwise, with depth measured towards the open centre.
//! A corner is shared by its adjoining sides. The miter puts each end an equal distance along and in from the outer corner.

mod band;

use crate::stencil::{Factor, MasterSpec, UserRow, UserValue, drop_factor, flagged_section, length, length_formula, number_text, plain, put, row};
use band::Band;
pub(super) use band::control;
use diacraft_doc::{Cell, Row, Section, Shape, Sheet};
use std::sync::Arc;

const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

/// Point on a side, from its first outer corner. Along = side length × s + thickness × along. Inset = thickness × depth.
#[derive(Clone, Copy)]
struct P {
    s: f64,
    along: f64,
    depth: f64,
}

#[derive(Clone, Copy)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

/// All runs on one member that use the same fill/stroke flags share a single editable Geometry section.
struct Paths<'a> {
    band: &'a Band,
    fill: Section,
    stroke: Section,
    fill_start: Option<P>,
}

impl<'a> Paths<'a> {
    fn new(band: &'a Band) -> Self {
        let mut fill = flagged_section(0, true);
        put(&mut fill.cells, "NoLine", plain(1.0));
        Self { band, fill, stroke: flagged_section(1, false), fill_start: None }
    }
    fn vertices(&mut self, side: Side, vertices: &[P], closed: bool) {
        let Some(first) = vertices.first().copied() else {
            return;
        };
        if closed {
            let start = self.fill_start.get_or_insert(first);
            let continued = !self.fill.rows.is_empty();
            let points = vertices.iter().copied().chain([first]).chain(continued.then_some(*start));
            for (i, v) in points.enumerate() {
                let [x, y] = self.band.point(side, v);
                let ix = u32::try_from(self.fill.rows.len() + 1).unwrap_or(u32::MAX);
                self.fill.append_row(row(ix, Some(if i == 0 && !continued { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]));
            }
        } else {
            for (i, v) in vertices.iter().enumerate() {
                let [x, y] = self.band.point(side, *v);
                let ix = u32::try_from(self.stroke.rows.len() + 1).unwrap_or(u32::MAX);
                self.stroke.append_row(row(ix, Some(if i == 0 { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]));
            }
        }
    }
    fn strip(&mut self, side: Side, outer: f64, inner: f64) {
        self.vertices(side, &[miter(0.0, outer), miter(1.0, outer), miter(1.0, inner), miter(0.0, inner)], true);
    }
    fn rail(&mut self, side: Side, depth: f64) {
        self.vertices(side, &[miter(0.0, depth), miter(1.0, depth)], false);
    }
    /// A paper semicircle in the inner edge of the arcade. Its radius is in thickness units in both directions.
    fn opening(&mut self, side: Side, s: f64, r: f64) {
        let v = |along, depth| P { s, along, depth };
        let [x, y] = self.band.point(side, v(-r, 1.0));
        let ix = u32::try_from(self.fill.rows.len() + 1).unwrap_or(u32::MAX);
        let continued = !self.fill.rows.is_empty();
        let start = *self.fill_start.get_or_insert(v(-r, 1.0));
        self.fill.append_row(row(ix, Some(if continued { "LineTo" } else { "MoveTo" }), vec![("X", x), ("Y", y)]));
        let [x, y] = self.band.point(side, v(r, 1.0));
        let [a, b] = self.band.point(side, v(0.0, 1.0 - r));
        self.fill.append_row(row(
            ix.saturating_add(1),
            Some("EllipticalArcTo"),
            vec![("X", x), ("Y", y), ("A", a), ("B", b), ("C", plain(0.)), ("D", plain(1.))],
        ));
        let [x, y] = self.band.point(side, v(-r, 1.0));
        self.fill.append_row(row(ix.saturating_add(2), Some("LineTo"), vec![("X", x), ("Y", y)]));
        if continued {
            let [x, y] = self.band.point(side, start);
            self.fill.append_row(row(ix.saturating_add(3), Some("LineTo"), vec![("X", x), ("Y", y)]));
        }
    }
    fn install(self, sheet: &mut Sheet, index: &mut u32) {
        for mut section in [self.fill, self.stroke] {
            if !section.rows.is_empty() {
                section.ix = Some(*index);
                *index += 1;
                sheet.insert_section(sheet.sections.len(), Arc::new(section));
            }
        }
    }
}

pub(super) const fn is_frame(at: u16) -> bool {
    matches!(at, 20 | 26 | 30 | 33 | 34 | 35 | 38 | 39 | 41)
}

pub(super) const fn user_rows(at: u16) -> &'static [UserRow] {
    const ANTI: UserRow = UserRow { name: "AntiScale", value: UserValue::Formula("1") };
    const SCALE: UserRow = UserRow { name: "Scale", value: UserValue::Formula("1") };
    const M6: UserRow = UserRow { name: "PageMargin", value: UserValue::Formula("6 mm") };
    const M625: UserRow = UserRow { name: "PageMargin", value: UserValue::Formula("6.25 mm") };
    match at {
        18 => &[ANTI, SCALE],
        26 | 30 => &[M6, ANTI],
        34 | 35 | 41 => &[M625, ANTI, SCALE],
        20 | 33 | 38 | 39 => &[M625, ANTI],
        _ => &[],
    }
}

const fn p(s: f64, depth: f64) -> P {
    P { s, along: 0.0, depth }
}

const fn corner(along: f64, depth: f64) -> P {
    P { s: 0.0, along, depth }
}

const fn miter(s: f64, depth: f64) -> P {
    P { s, along: (1.0 - 2.0 * s) * depth, depth }
}

#[expect(clippy::cast_precision_loss, reason = "the comb has seven teeth, numbered 0 to 6, exact in f64")]
fn repeated(at: u16, part: usize, side: Side, paths: &mut Paths<'_>) {
    let repeats = if matches!(side, Side::Top | Side::Bottom) { 4 } else { 6 };
    let n = f64::from(repeats);
    for i in 0..repeats {
        let s = |u: f64| (f64::from(i) + u) / n;
        match (at, part) {
            (20, 1) => {
                for offset in [0.20, 0.50, 0.80] {
                    paths.opening(side, s(offset), 8.0 / 21.0);
                }
            }
            (26, 1) => {
                for offset in [0.25, 0.5, 0.75] {
                    paths.vertices(side, &[p(s(offset), 0.), p(s(offset), 1.)], false);
                }
            }
            (30, 0) => {
                for depth in [0.18, 0.82] {
                    paths.vertices(side, &[miter(s(0.), depth), miter(s(0.5), depth - 0.14), miter(s(1.), depth), miter(s(0.5), depth + 0.14)], true);
                }
            }
            (30, 1) => paths.vertices(side, &[miter(s(0.30), 0.5), miter(s(0.5), 0.28), miter(s(0.7), 0.5), miter(s(0.5), 0.72)], true),
            (33, 0) => {
                for (tooth, height) in [6., 9., 12., 16., 12., 9., 6.].into_iter().enumerate() {
                    let centre = 8.0 + 8.0 * tooth as f64;
                    let (l, r) = (s((centre - 1.5) / 64.), s((centre + 1.5) / 64.));
                    let (outer, inner) = (3. / 19., (3. + height) / 19.);
                    paths.vertices(side, &[p(l, outer), p(r, outer), p(r, inner), p(l, inner)], true);
                }
            }
            (34, 0) => {
                for pts in [[(0., 0.), (0.29, 0.), (0.37, 0.88), (0., 1.)], [(0.71, 0.), (1., 0.), (1., 1.), (0.63, 0.88)]] {
                    paths.vertices(side, &pts.map(|(u, d)| miter(s(u), d)), true);
                }
            }
            (34, 1) => {
                for pts in [[(0.29, 0.), (0.34, 0.), (0.42, 0.88), (0.37, 0.88)], [(0.66, 0.), (0.71, 0.), (0.63, 0.88), (0.58, 0.88)]] {
                    paths.vertices(side, &pts.map(|(u, d)| miter(s(u), d)), true);
                }
            }
            (34, 2) => paths.vertices(side, &[miter(s(0.34), 0.), miter(s(0.66), 0.), miter(s(0.58), 0.88), miter(s(0.42), 0.88)], true),
            (39, 0) => {
                for (u, d) in [(0.30, 0.35), (0.62, 0.73)] {
                    let mark = |x: f64, y: f64| P { s: s(u), along: y / 17., depth: d + x / 17. };
                    paths.vertices(
                        side,
                        &[(0., -1.), (7.79, -4.5), (2., -0.65), (9., 0.), (2., 0.65), (7.79, 4.5), (0., 1.)].map(|(y, x)| mark(x, y)),
                        true,
                    );
                    paths.vertices(side, &[mark(0., -4.), mark(0., 0.)], false);
                }
            }
            _ => {}
        }
    }
}

fn perimeter(at: u16, part: usize, band: &Band, sheet: &mut Sheet) {
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    let mut index = 0;
    for side in SIDES {
        let mut paths = Paths::new(band);
        match (at, part) {
            (20, 0) => paths.strip(side, 0., 1.),
            (20, 1) => paths.rail(side, 0.),
            (26, 0) => {
                paths.rail(side, 0.);
                paths.rail(side, 1.);
            }
            (30, 1) => paths.vertices(side, &[corner(0.1, 0.1), corner(1.0, 0.38), corner(1.28, 1.28), corner(0.38, 1.0)], true),
            (33, 1) => paths.strip(side, 0., 3. / 19.),
            (35, 0) => {
                paths.rail(side, 0.);
                paths.rail(side, 1.);
                paths.vertices(side, &[corner(2., 0.), corner(0., 2.)], false);
            }
            (35, 1) => {
                for d in [1.4, 1.7] {
                    paths.vertices(side, &[corner(d, 0.15), corner(0.15, d)], false);
                }
                paths.vertices(side, &[corner(0.22, 0.22), corner(1.03, 0.22), corner(0.22, 1.03)], true);
            }
            (38, 0) => match side {
                Side::Right => paths.vertices(side, &[p(0., 0.), P { s: 1., along: -1.2, depth: 0. }], false),
                Side::Bottom => {
                    paths.vertices(side, &[corner(1.2, 0.), p(1., 0.)], false);
                    paths.vertices(side, &[corner(0., 0.), corner(0.72, 0.), corner(0.72, 0.72), corner(0., 0.72)], true);
                    paths.vertices(side, &[corner(1.2, 0.), corner(1.7, 1.7), corner(0., 1.2)], false);
                }
                _ => paths.rail(side, 0.),
            },
            (41, 0) => {
                paths.rail(side, 0.);
                paths.rail(side, 1.);
                for x in [1.1, 2.35] {
                    paths.vertices(side, &[corner(x, 0.), corner(x, 1.)], false);
                }
                paths.vertices(side, &[corner(0.17, 0.17), corner(0.67, 0.17), corner(0.17, 0.67)], true);
            }
            _ => {}
        }
        repeated(at, part, side, &mut paths);
        paths.install(sheet, &mut index);
    }
    if let Some((_, units)) = super::looks(at).get(part).and_then(|l| l.line) {
        let nominal_depth = match at {
            20 => 21.,
            26 => 10.,
            35 => 17.,
            38 => 9.7,
            39 => 17.,
            41 => 17.,
            _ => 24.,
        };
        put(&mut sheet.cells, "LineWeight", length(units * band.t / nominal_depth));
    }
}

pub(super) fn build(spec: &MasterSpec, shape: &mut Shape) {
    let at = spec.identity.1;
    let grouped = !shape.children.is_empty();
    let band = Band::new(at, spec, grouped);
    if grouped {
        for i in 0..shape.children.len() {
            if let Some(child) = shape.children.get_mut(i) {
                perimeter(at, i, &band, Arc::make_mut(&mut Arc::make_mut(child).sheet));
            }
        }
    } else {
        perimeter(at, 0, &band, Arc::make_mut(&mut shape.sheet));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let pt = if matches!(at, 33 | 38 | 41) { 24.0 } else { 12.0 };
    let margin = if matches!(at, 30 | 33 | 38 | 41) { 0.0 } else { 4.0 / 72.0 };
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(&mut sheet.cells, name, length(margin));
    }
    put(&mut sheet.cells, "VerticalAlign", plain(1.0));
    if at == 33 {
        // Keep the observed initial label box. A deeper comb band reduces the writing field and shifts its placement.
        let delta = "(MAX(0,MIN(Controls.Thickness.X,MIN(Width,Height)*0.24))-Width*0.068)";
        for (cell, formula, value) in [
            ("TxtWidth", format!("MAX(0.001,Width*0.865-2*{delta})"), spec.width * 0.865),
            ("TxtHeight", format!("MAX(0.001,Height*0.908-2*{delta})"), spec.height * 0.908),
            ("TxtPinX", format!("Width*0.5+{delta}/2"), spec.width / 2.0),
            ("TxtPinY", format!("Height*0.5-{delta}/2"), spec.height / 2.0),
        ] {
            put(&mut sheet.cells, cell, length_formula(&formula, value));
        }
    }
    for (section, cell, value) in [("Character", "Size", length(pt / 72.).with_unit("PT")), ("Paragraph", "HorzAlign", plain(1.0))] {
        let mut sec = Section::new(section, None);
        let mut r = Row { ix: Some(0), ..Row::default() };
        put(&mut r.cells, cell, value);
        sec.append_row(Arc::new(r));
        sheet.insert_section(sheet.sections.len(), Arc::new(sec));
    }
}
