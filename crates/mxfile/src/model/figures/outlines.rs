//! Outlines: the `Geometry` sections a shape's name and style give it, as formulas of `Width` and `Height`, and
//! the corner `Rounding`.
//!
//! **The shapes are built in draw.io's own frame**, as shares of the box from its top-left corner with y down (the table of lists them so), and written in the model's: a share
//! `x` of the width is the formula `Width*x` (the bare `Width` for 1, the constant 0 for 0) and a share `y` down is `Height*(1 - y)` up, so that a resize in DiaCraft keeps the shape. A
//! `direction` of `south`, `west` or `north` turns the points a quarter, half or three quarters about the box's centre **after** the shape is built in a box of swapped sides when it
//! is a quarter (`south` and `north` fill the box again, the text stays upright); a group's `flipH` and `flipV` mirror them. The `size` of a shape is a share of
//! the side it runs along, or px with `fixedSize=1`, held to what keeps the outline inside its box.
//!
//! A path is closed by ending on its first point: no row closes a path. Rows are numbered from 1 and the sections from 0, as VSDX files number them.

mod ctx;
mod family;
mod path;
mod scale;

pub(in crate::model) use ctx::Ctx;
pub(in crate::model) use family::Family;
pub(in crate::model) use path::{Free, Path};
pub(in crate::model) use scale::Scale;
use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Value, round9};

use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::style::{Direction, Key, Radius, Style};

/// The box.
const BOX: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The rows a quadratic curve is drawn as: 16 lines to its points.
const CURVE_ROWS: u32 = 16;

/// The disc a full ellipse row draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum Disc {
    /// The ellipse that fills the box, less `inset` px on each side.
    Fill { inset: f64 },
    /// A disc of `radius` px about the centre.
    Dot { radius: f64 },
}

/// A piece of a path, in shares of the frame, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    /// An arc of an ellipse from the pen to `to` through `via`, whose half-axes along the frame's x and y are `rx` of its width and `ry` of its height.
    Arc {
        to: (f64, f64),
        via: (f64, f64),
        rx: f64,
        ry: f64,
    },
    Ellipse(Disc),
}

/// A coordinate of a stencil's point along a side of the box: `k` of that side, and `u` of the section's [`Scale`]. A stencil may draw outside its box, so neither is held to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Coord {
    pub(in crate::model) k: f64,
    pub(in crate::model) u: f64,
}

/// A point of a stencil in the model's own frame: `x` from the left, `y` up from the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Pnt {
    pub(in crate::model) x: Coord,
    pub(in crate::model) y: Coord,
}

/// The ratio `D` of a stencil's arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum Ratio {
    Constant(f64),
    /// Half-axes along the box's x and y that stretch with it, as shares of its width and height, with the value they give at the box's size: `(Width*x)/(Height*y)`.
    Sides(f64, f64, f64),
    /// An ellipse tilted against the box, which stretches with it: the angle and the ratio are both formulas of the size. With `s` the box's width over its height times `aspect`,
    /// it is the ellipse of the matrix [[s², cross·s], [cross·s, 1]]; `major` says whether the angle is that of the longer axis; `ratio` is the value at the box's size.
    Tilted {
        aspect: f64,
        cross: f64,
        major: bool,
        ratio: f64,
    },
}

/// A row of a stencil's section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum FreeRow {
    Move(Pnt),
    Line(Pnt),
    /// A `RelQuadBezTo`: its control point and its end.
    Quad {
        c: Pnt,
        to: Pnt,
    },
    /// A `RelCubBezTo`: the control point at its start, the one at its end, and its end.
    Cubic {
        c1: Pnt,
        c2: Pnt,
        to: Pnt,
    },
    /// An `EllipticalArcTo`: its end, a point on the way, the angle `C` of its axis in radians and its ratio.
    Arc {
        to: Pnt,
        via: Pnt,
        angle: f64,
        ratio: Ratio,
    },
    /// An `Ellipse`: its centre and a point on each of two axes.
    Ellipse {
        centre: Pnt,
        a: Pnt,
        b: Pnt,
    },
}

/// What the sections of a shape are marked with: the shape's style takes the fill or the line away (`NoFill` and `NoLine`), and the cell is hidden (`NoShow`).
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::model) struct Marks {
    pub(in crate::model) no_fill: bool,
    pub(in crate::model) no_line: bool,
    pub(in crate::model) hidden: bool,
}

/// The size of the box the rows are written for, in inches, and whether it was turned a quarter.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Box2 {
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
    pub(in crate::model) quarter: bool,
}

/// A point in shares of the frame, y down.
type Share = (f64, f64);

/// A line from a point to a point.
type Line = (Share, Share);

/// `a` over `b` when `b` is above 0, else 0: a share of a side of no size is nothing.
fn over(a: f64, b: f64) -> f64 {
    if b > 0.0 && a.is_finite() { a / b } else { 0.0 }
}

/// The `size` of a shape as a share of `extent` (S-R11): the style's number as a share, or as px with `fixedSize=1`, the default of either when the style names none, held to
/// `0` to `most`.
fn size_share(style: &Style, default_share: f64, default_px: f64, extent: f64, most: f64) -> f64 {
    let share = if style.flag(Key::FixedSize) {
        over(style.num(Key::Size).unwrap_or(default_px), extent)
    } else {
        style.num(Key::Size).unwrap_or(default_share)
    };
    share.clamp(0.0, most)
}

/// A size in px that is always px (`note`, `card` and the cylinders), as a share of `extent`, at most the whole.
fn px_share(style: &Style, default_px: f64, extent: f64) -> f64 {
    over(style.num(Key::Size).unwrap_or(default_px).max(0.0), extent).min(1.0)
}

/// The point of a quadratic curve at `t`.
fn quad(p0: (f64, f64), c: (f64, f64), p2: (f64, f64), t: f64) -> (f64, f64) {
    let (a, b, d) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
    (a * p0.0 + b * c.0 + d * p2.0, a * p0.1 + b * c.1 + d * p2.1)
}

/// The wave of a `document`: two quadratic curves from the bottom right to the bottom left, drawn as 16 line rows each.
fn wave(h: f64) -> Vec<Seg> {
    let half = 1.0 - h / 2.0;
    let curves = [((1.0, half), (0.75, 1.0 - 1.4 * h), (0.5, half)), ((0.5, half), (0.25, 1.0 + 0.4 * h), (0.0, half))];
    let mut segs = Vec::new();
    for (p0, c, p2) in curves {
        for i in 1..=CURVE_ROWS {
            let p = quad(p0, c, p2, f64::from(i) / f64::from(CURVE_ROWS));
            segs.push(Seg::Line(p.0, p.1));
        }
    }
    segs
}

/// The lid and the body of a cylinder of depth `dh` (a share of the height): the outline from (0, d) up over the top half-ellipse to (1, d), down to (1, 1 - d), along the bottom
/// half-ellipse to (0, 1 - d) and up; and the front of the lid, the lower half of its ellipse, with no fill.
fn cylinder(dh: f64) -> Vec<Path> {
    if dh <= 0.0 {
        return vec![Path::polygon(&BOX)];
    }
    let arc = |to: (f64, f64), via: (f64, f64)| Seg::Arc { to, via, rx: 0.5, ry: dh };
    vec![
        Path::new(
            true,
            true,
            vec![Seg::Move(0.0, dh), arc((1.0, dh), (0.5, 0.0)), Seg::Line(1.0, 1.0 - dh), arc((0.0, 1.0 - dh), (0.5, 1.0)), Seg::Line(0.0, dh)],
        ),
        Path::new(false, true, vec![Seg::Move(1.0, dh), arc((0.0, dh), (0.5, 2.0 * dh))]),
    ]
}

/// A swimlane: the header, a box `startSize` px tall at the top (wide at the left with `horizontal=0`) with the fill; the whole box with no fill, outlining the body; and, when the
/// body's colour is the header's and the header leaves room, the body's fill past the header with no line. `swimlaneLine=0` drops the header's line.
fn swimlane(cx: &Ctx<'_>, (w, h): (f64, f64)) -> Vec<Path> {
    let start = cx.style.header_size().max(0.0);
    let horizontal = cx.style.flag(Key::Horizontal);
    let s = if horizontal { over(start, h).min(1.0) } else { over(start, w).min(1.0) };
    let header = if horizontal {
        Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, s), (0.0, s)])
    } else {
        Path::polygon(&[(0.0, 0.0), (s, 0.0), (s, 1.0), (0.0, 1.0)])
    };
    let header = Path { line: cx.style.flag(Key::SwimlaneLine), ..header };
    let outline = Path { fill: false, ..Path::polygon(&BOX) };
    let mut paths = vec![header, outline];
    if cx.body_filled && s < 1.0 {
        let body = if horizontal {
            Path::polygon(&[(0.0, s), (1.0, s), (1.0, 1.0), (0.0, 1.0)])
        } else {
            Path::polygon(&[(s, 0.0), (1.0, 0.0), (1.0, 1.0), (s, 1.0)])
        };
        paths.push(Path { line: false, ..body });
    }
    paths
}

/// The sides a `partialRectangle` or a `tableRow` keeps, each a line, in the order top, right, bottom, left.
fn sides(style: &Style) -> Option<Path> {
    let all = [
        (Key::Top, ((0.0, 0.0), (1.0, 0.0))),
        (Key::Right, ((1.0, 0.0), (1.0, 1.0))),
        (Key::Bottom, ((1.0, 1.0), (0.0, 1.0))),
        (Key::Left, ((0.0, 1.0), (0.0, 0.0))),
    ];
    let kept: Vec<Line> = all.iter().filter(|(key, _)| style.flag(*key)).map(|(_, line)| *line).collect();
    (!kept.is_empty()).then(|| Path::lines(&kept))
}

/// The paths of a shape of `family` in its frame, before the direction and the flips turn them (the table).
fn paths_of(family: Family, cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = cx.frame();
    let style = cx.style;
    match family {
        Family::Box | Family::Image | Family::Stencil | Family::Stand => vec![Path::polygon(&BOX)],
        Family::Ellipse => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })])],
        Family::DoubleEllipse => {
            let margin = style.num(Key::Margin).unwrap_or(4.0).clamp(0.0, w.min(h) / 2.0);
            vec![
                Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })]),
                Path::new(false, true, vec![Seg::Ellipse(Disc::Fill { inset: margin })]),
            ]
        }
        Family::Rhombus => vec![Path::polygon(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])],
        Family::Triangle => vec![Path::polygon(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])],
        Family::Hexagon => {
            let s = size_share(style, 0.25, 20.0, w, 0.5);
            vec![Path::polygon(&[(s, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (s, 1.0), (0.0, 0.5)])]
        }
        Family::Parallelogram => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0, 0.0), (1.0 - s, 1.0)])]
        }
        Family::Trapezoid => {
            let s = size_share(style, 0.2, 20.0, w, 0.5);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0 - s, 0.0), (1.0, 1.0)])]
        }
        Family::Step => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (0.0, 1.0), (s, 0.5)])]
        }
        Family::Process => {
            let s = size_share(style, 0.1, 20.0, w, 0.5);
            vec![Path::polygon(&BOX), Path::lines(&[((s, 0.0), (s, 1.0)), ((1.0 - s, 0.0), (1.0 - s, 1.0))])]
        }
        Family::Note => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![
                Path::polygon(&[(0.0, 0.0), (1.0 - dx, 0.0), (1.0, dy), (1.0, 1.0), (0.0, 1.0)]),
                Path::new(false, true, vec![Seg::Move(1.0 - dx, 0.0), Seg::Line(1.0 - dx, dy), Seg::Line(1.0, dy)]),
            ]
        }
        Family::Card => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![Path::polygon(&[(dx, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, dy)])]
        }
        Family::Cylinder => cylinder(px_share(style, 15.0, h).min(0.5)),
        Family::Document => {
            let hs = size_share(style, 0.3, 30.0, h, 1.0);
            let mut segs = vec![Seg::Move(0.0, 0.0), Seg::Line(1.0, 0.0), Seg::Line(1.0, 1.0 - hs / 2.0)];
            segs.extend(wave(hs));
            segs.push(Seg::Line(0.0, 0.0));
            vec![Path::new(true, true, segs)]
        }
        Family::Line => vec![Path::new(false, true, vec![Seg::Move(0.0, 0.5), Seg::Line(1.0, 0.5)])],
        Family::PartialRect => {
            let mut paths = vec![Path { line: false, ..Path::polygon(&BOX) }];
            paths.extend(sides(style));
            paths
        }
        Family::Waypoint => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Dot { radius: 3.0 })])],
        Family::Swimlane => swimlane(cx, (w, h)),
    }
}

/// A point of a path turned by `direction` and mirrored by `flip`, in shares of the box: `south` is a quarter turn clockwise on the page, `west` a half and
/// `north` three quarters, about the centre of the box; the mirror follows the turn.
pub(in crate::model) fn orient(p: (f64, f64), direction: Direction, flip: (bool, bool)) -> (f64, f64) {
    let (u, v) = p;
    let (x, y) = match direction {
        Direction::East => (u, v),
        Direction::South => (1.0 - v, u),
        Direction::West => (1.0 - u, 1.0 - v),
        Direction::North => (v, 1.0 - u),
    };
    (if flip.0 { 1.0 - x } else { x }, if flip.1 { 1.0 - y } else { y })
}

/// The paths of a shape of `family`, turned and mirrored, in shares of the box.
pub(in crate::model) fn paths(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let mut paths = paths_of(family, cx);
    if cx.direction == Direction::East && flip == (false, false) {
        return paths;
    }
    for path in &mut paths {
        for seg in &mut path.segs {
            *seg = match *seg {
                Seg::Move(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Move(p.0, p.1)
                }
                Seg::Line(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Line(p.0, p.1)
                }
                Seg::Arc { to, via, rx, ry } => Seg::Arc { to: orient(to, cx.direction, flip), via: orient(via, cx.direction, flip), rx, ry },
                // A disc and an ellipse are the same turned and mirrored.
                ellipse @ Seg::Ellipse(_) => ellipse,
            };
        }
    }
    paths
}

/// The formula of a length of `inches` added to or taken off `base`.
fn plus(base: &str, inches: f64) -> String {
    if inches < 0.0 { format!("{base}-{}", Value::number9(-inches).text()) } else { format!("{base}+{}", Value::number9(inches).text()) }
}

/// The row of an ellipse: the centre and a point on the right and a point on top, as formulas of the box.
fn ellipse_row(forms: &mut Forms<'_>, ix: u32, disc: Disc, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let (a, d) = match disc {
        Disc::Fill { inset } if inset <= 0.0 => (forms.share("Width", 1.0, b.w)?, forms.share("Height", 1.0, b.h)?),
        Disc::Fill { inset } => {
            let inset = inset / 100.0;
            (
                forms.length(&format!("Width-{}", Value::number9(inset).text()), b.w - inset)?,
                forms.length(&format!("Height-{}", Value::number9(inset).text()), b.h - inset)?,
            )
        }
        Disc::Dot { radius } => {
            let r = radius / 100.0;
            (forms.length(&plus("Width*0.5", r), b.w * 0.5 + r)?, forms.length(&plus("Height*0.5", r), b.h * 0.5 + r)?)
        }
    };
    Ok(Row::indexed(
        ix,
        Some("Ellipse"),
        vec![
            ("X", forms.share("Width", 0.5, b.w)?),
            ("Y", forms.share("Height", 0.5, b.h)?),
            ("A", a),
            ("B", forms.share("Height", 0.5, b.h)?),
            ("C", forms.share("Width", 0.5, b.w)?),
            ("D", d),
        ],
    ))
}

/// The ratio `D` of an arc whose half-axes are `rx` of the frame's width and `ry` of its height (the axis along `C`, here the box's x, over the other). In a frame turned a
/// quarter the axes have changed places, so the half-axis along the box's x is `ry` of `Width`, and the one along its y `rx` of `Height`. A formula of the two, so that the arc stays a
/// half-ellipse as the box is resized.
fn ratio(forms: &mut Forms<'_>, rx: f64, ry: f64, b: Box2) -> Result<Cell, DrawioError> {
    let (xs, ys) = if b.quarter { (ry, rx) } else { (rx, ry) };
    let (along_x, along_y) = (xs * b.w, ys * b.h);
    if along_y <= 0.0 || along_x <= 0.0 {
        return Ok(Cell::number(1.0));
    }
    let source = format!("(Width*{})/(Height*{})", Value::number9(xs).text(), Value::number9(ys).text());
    forms.formula(&source, along_x / along_y, None)
}

/// The row of one piece of a path.
fn seg_row(forms: &mut Forms<'_>, ix: u32, seg: &Seg, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    // The model's y grows up: a share down is a share up from the bottom of what is left.
    let at = |forms: &mut Forms<'_>, (x, y): (f64, f64)| -> Result<_, DrawioError> {
        Ok((forms.share("Width", x, b.w)?, forms.share("Height", 1.0 - y, b.h)?))
    };
    match *seg {
        Seg::Move(x, y) | Seg::Line(x, y) => {
            let (cx, cy) = at(forms, (x, y))?;
            Ok(Row::indexed(ix, Some(if matches!(seg, Seg::Move(..)) { "MoveTo" } else { "LineTo" }), vec![("X", cx), ("Y", cy)]))
        }
        Seg::Arc { to, via, rx, ry } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let d = ratio(forms, rx, ry, b)?;
            Ok(Row::indexed(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", Cell::number(0.0)), ("D", d)]))
        }
        Seg::Ellipse(disc) => ellipse_row(forms, ix, disc, b),
    }
}

/// The scale of a section as text and as the value it has in a box of `b`, both with the numbers the formula writes.
fn scale_of(scale: Scale, b: Box2) -> (String, f64) {
    let (w, h) = (round9(scale.w), round9(scale.h));
    (format!("MIN(Width*{},Height*{})", Value::number9(w).text(), Value::number9(h).text()), (b.w * w).min(b.h * h))
}

/// The cell of a coordinate of a stencil's point along `side` (`Width` or `Height`) of a box `size` inches long.
fn coord(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (round9(c.k), round9(c.u));
    let base = if k == 0.0 {
        None
    } else if k == 1.0 {
        Some(side.to_owned())
    } else if k < 0.0 {
        Some(format!("-{side}*{}", Value::number9(-k).text()))
    } else {
        Some(format!("{side}*{}", Value::number9(k).text()))
    };
    let term = (u != 0.0).then(|| if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, Value::number9(u.abs()).text()) });
    let total = k * size + u * scale.1;
    match (base, term) {
        (None, None) => Ok(Cell::inches(0.0)),
        (Some(base), None) => forms.length(&base, total),
        (None, Some(term)) => forms.length(&if u < 0.0 { format!("-{term}") } else { term }, total),
        (Some(base), Some(term)) => forms.length(&format!("{base}{}{term}", if u < 0.0 { '-' } else { '+' }), total),
    }
}

/// The angle `C` and the ratio `D` of a tilted ellipse as formulas of the box ([`Ratio::Tilted`]), so that a resize draws the stretched ellipse; `None` where the numbers or a box
/// of no height give no formula.
fn tilted(forms: &mut Forms<'_>, (aspect, cross, major): (f64, f64, bool), b: Box2) -> Result<Option<(Cell, Cell)>, DrawioError> {
    // The constants as the formulas write them, so that the cached values are what the formulas give.
    let (aspect, twice, minor) = (round9(aspect), round9(2.0 * cross), round9(2.0 * (1.0 - cross * cross).max(0.0).sqrt()));
    let s = b.w / b.h * aspect;
    if !(s.is_finite() && s > 0.0 && twice != 0.0 && minor > 0.0) {
        return Ok(None);
    }
    let (lean, even) = (twice * s, s * s - 1.0);
    let sum = s * s + 1.0 + (even * even + lean * lean).sqrt();
    let text = format!("(Width/Height*{})", Value::number9(aspect).text());
    let lean_text = format!("({}*{text})", Value::number9(twice).text());
    let sum_text = format!("({text}^2+1+SQRT(({text}^2-1)^2+{lean_text}^2))");
    let minor_text = format!("({}*{text})", Value::number9(minor).text());
    let (c, angle, d, ratio) = if major {
        (format!("ATAN2({lean_text},{text}^2-1)/2"), lean.atan2(even) / 2.0, format!("{sum_text}/{minor_text}"), sum / (minor * s))
    } else {
        (format!("ATAN2(-{lean_text},1-{text}^2)/2"), (-lean).atan2(-even) / 2.0, format!("{minor_text}/{sum_text}"), minor * s / sum)
    };
    Ok(Some((forms.formula(&c, angle, Some("DEG"))?, forms.formula(&d, ratio, None)?)))
}

/// The cell of a coordinate of a stencil's point as a share of `side`, `size` inches long, as the relative rows have it: a plain number, or for a stencil that keeps its ratio the
/// formula that gives the share at any size. A side of no size gives the share of the box alone.
fn rel(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (round9(c.k), round9(c.u));
    if u == 0.0 || size <= 0.0 {
        return Ok(Cell::number(k));
    }
    let term = if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, Value::number9(u.abs()).text()) };
    let base = if k == 0.0 { None } else { Some(Value::number9(k).text().to_owned()) };
    let sign = match (&base, u < 0.0) {
        (_, true) => "-",
        (Some(_), false) => "+",
        (None, false) => "",
    };
    let source = format!("{}{sign}{term}/{side}", base.unwrap_or_default());
    forms.formula(&source, k + u * scale.1 / size, None)
}

/// The row of a stencil's section.
fn free_row(forms: &mut Forms<'_>, ix: u32, free: &FreeRow, scale: &(String, f64), b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let at = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((coord(forms, "Width", b.w, p.x, scale)?, coord(forms, "Height", b.h, p.y, scale)?))
    };
    let share = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((rel(forms, "Width", b.w, p.x, scale)?, rel(forms, "Height", b.h, p.y, scale)?))
    };
    match *free {
        FreeRow::Move(p) | FreeRow::Line(p) => {
            let (x, y) = at(forms, p)?;
            Ok(Row::indexed(ix, Some(if matches!(free, FreeRow::Move(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        FreeRow::Quad { c, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c)?;
            Ok(Row::indexed(ix, Some("RelQuadBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb)]))
        }
        FreeRow::Cubic { c1, c2, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c1)?;
            let (c, d) = share(forms, c2)?;
            Ok(Row::indexed(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Arc { to, via, angle, ratio } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let kept = if angle == 0.0 { Cell::number(0.0) } else { Cell::angle(angle) };
            let (c, d) = match ratio {
                Ratio::Constant(d) => (kept, Cell::number(d)),
                Ratio::Sides(xs, ys, d) => {
                    let (xs, ys) = (round9(xs), round9(ys));
                    if xs > 0.0 && ys > 0.0 {
                        let source = format!("(Width*{})/(Height*{})", Value::number9(xs).text(), Value::number9(ys).text());
                        (kept, forms.formula(&source, (b.w * xs) / (b.h * ys), None)?)
                    } else {
                        (kept, Cell::number(d))
                    }
                }
                Ratio::Tilted { aspect, cross, major, ratio } => {
                    tilted(forms, (aspect, cross, major), b)?.unwrap_or_else(|| (kept, Cell::number(ratio)))
                }
            };
            Ok(Row::indexed(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Ellipse { centre, a, b: top } => {
            let (x, y) = at(forms, centre)?;
            let (ax, ay) = at(forms, a)?;
            let (cx, cy) = at(forms, top)?;
            Ok(Row::indexed(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", ax), ("B", ay), ("C", cx), ("D", cy)]))
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` from 0, each with its flags (written only when 1, as the `.odg` reader writes them) and its rows from 1.
pub(in crate::model) fn sections(forms: &mut Forms<'_>, paths: &[Path], b: Box2, marks: Marks) -> Result<Vec<Arc<Section>>, DrawioError> {
    let mut out = Vec::with_capacity(paths.len());
    for (n, path) in paths.iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        for (flag, on) in [("NoFill", marks.no_fill || !path.fill), ("NoLine", marks.no_line || !path.line), ("NoShow", marks.hidden)] {
            if on {
                section.cells.put(flag, Cell::number(1.0));
            }
        }
        for (i, seg) in path.segs.iter().enumerate() {
            section.rows.push(seg_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), seg, b)?);
        }
        if let Some(free) = &path.free {
            let scale = scale_of(free.scale, b);
            for (i, drawn) in free.rows.iter().enumerate() {
                section.rows.push(free_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), drawn, &scale, b)?);
            }
        }
        out.push(Arc::new(section));
    }
    Ok(out)
}

/// The corner `Rounding` of a shape of `family` with `style`: for the box-shaped outlines a share of the shorter side as a formula, `MIN(Width,Height)*0.15`, or
/// half the `arcSize` in px as a length with `absoluteArcSize=1`; for the polygons half the `arcSize` in px, 10 by default. `None` for no rounding.
pub(in crate::model) fn rounding(forms: &mut Forms<'_>, family: Family, style: &Style, w: f64, h: f64) -> Result<Option<Cell>, DrawioError> {
    let Some(radius) = family.corners().and_then(|corners| style.corner(corners)) else { return Ok(None) };
    Ok(Some(match radius {
        Radius::Percent(p) => {
            let share = p / 100.0;
            forms.length(&format!("MIN(Width,Height)*{}", Value::number9(share).text()), w.min(h) * share)?
        }
        Radius::Px(px) => Cell::inches(px / 100.0),
    }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/outlines/tests.rs"]
mod tests;
