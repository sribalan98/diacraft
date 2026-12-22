//! DiaCraft's own connector line ends and dash styles (the approved recipes of the 0.2.6 connector boards).
//!
//! **The list** ([`list`], the command `shape.line_styles`) holds the 30 line ends of [`designs`] and the 20 dash styles of [`diacraft_render::DASH_STYLES`], each with its stable id, name, board
//! position and recipe values. **Selecting** one is `shape.format`: `begin_marker` and `end_marker` copy the design's master into the drawing (`build`) and name it in the cell
//! `BeginArrow` or `EndArrow` (254 with `USE`); `dash_style` writes the stand-in `LinePattern`, the style's `LineCap` and the `User` row `DiaCraftDash`
//! (`diacraft-render`'s `dash_styles.rs`). **Which design a shape has** is read back from the drawing itself (`marker_of`, `dash_of`), so that it holds after a save and a reopen.

pub mod designs;

pub(crate) mod build;

pub use designs::{Cap, END_DESIGNS, EndDesign, Paint, Part, Shape, Step, end_design};
pub use diacraft_render::{BUTT, DASH_STYLES, DashStyle, ROUND, dash_style};

use diacraft_doc::{CellAddr, Document, FormulaSlot, Resolver, RowKey, SheetRef};
use diacraft_formula::Expr;
use serde_json::{Value, json};

/// The points of a figure in order, an arc and a circle flattened into short straight runs, and whether it is closed: what a picture of a design draws. Recipe pixels, the tip at the origin.
#[must_use]
pub fn outline(figure: &Shape) -> (Vec<(f64, f64)>, bool) {
    match *figure {
        Shape::Polygon(points) => (points.to_vec(), true),
        Shape::Line(points) => (points.to_vec(), false),
        Shape::Circle { x, y, r } => {
            let n = 32_u32;
            let at = |i: u32| {
                let a = f64::from(i) / f64::from(n) * std::f64::consts::TAU;
                (x + r * a.cos(), y + r * a.sin())
            };
            ((0..n).map(at).collect(), true)
        }
        Shape::Path(steps) => {
            let mut out: Vec<(f64, f64)> = Vec::new();
            let mut pen = (0.0, 0.0);
            for step in steps {
                match *step {
                    Step::Move(x, y) | Step::Line(x, y) => {
                        pen = (x, y);
                        out.push(pen);
                    }
                    Step::Arc { via, to } => {
                        out.extend(arc(pen, via, to));
                        pen = to;
                    }
                }
            }
            let closed = out.len() > 2 && out.first() == out.last();
            if closed {
                out.pop();
            }
            (out, closed)
        }
    }
}

/// Points along the circular arc from `from` through `via` to `to`, without `from`: the straight run to `to` when the three are on a line.
fn arc(from: (f64, f64), via: (f64, f64), to: (f64, f64)) -> Vec<(f64, f64)> {
    let (ax, ay) = from;
    let (bx, by) = via;
    let (cx, cy) = to;
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if !d.is_finite() || d.abs() < 1.0e-9 {
        return vec![to];
    }
    let (a2, b2, c2) = (ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy);
    let ox = (a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by)) / d;
    let oy = (a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax)) / d;
    let radius = ((ax - ox).powi(2) + (ay - oy).powi(2)).sqrt();
    let angle = |(x, y): (f64, f64)| (y - oy).atan2(x - ox);
    let (start, mid, end) = (angle(from), angle(via), angle(to));
    let ccw = |a: f64, b: f64| (b - a).rem_euclid(std::f64::consts::TAU);
    // The way round that passes `via`: counterclockwise when `via` comes before `to` that way.
    let sweep = if ccw(start, mid) <= ccw(start, end) { ccw(start, end) } else { ccw(start, end) - std::f64::consts::TAU };
    let n = 24_u32;
    (1..=n)
        .map(|i| {
            let a = start + sweep * f64::from(i) / f64::from(n);
            (ox + radius * a.cos(), oy + radius * a.sin())
        })
        .collect()
}

fn point((x, y): (f64, f64)) -> Value {
    json!([x, y])
}

/// A figure as the list gives it.
fn shape_json(figure: &Shape) -> Value {
    match *figure {
        Shape::Polygon(points) => json!({"kind": "polygon", "points": points.iter().copied().map(point).collect::<Vec<_>>()}),
        Shape::Line(points) => json!({"kind": "line", "points": points.iter().copied().map(point).collect::<Vec<_>>()}),
        Shape::Circle { x, y, r } => json!({"kind": "circle", "x": x, "y": y, "r": r}),
        Shape::Path(steps) => {
            let mut points = Vec::new();
            let mut out = Vec::new();
            for step in steps {
                match *step {
                    Step::Move(x, y) => {
                        points.push(point((x, y)));
                        out.push(json!({"move": [x, y]}));
                    }
                    Step::Line(x, y) => {
                        points.push(point((x, y)));
                        out.push(json!({"line": [x, y]}));
                    }
                    Step::Arc { via, to } => {
                        points.extend([point(via), point(to)]);
                        out.push(json!({"arc": {"via": [via.0, via.1], "to": [to.0, to.1]}}));
                    }
                }
            }
            json!({"kind": "path", "points": points, "steps": out})
        }
    }
}

/// What `shape.line_styles` answers: `{line_ends: [{id, name, board, position, parts: [{paint, fill, width, cap, shapes}]}], dash_styles: [{id, name, board, position, array, cap,
/// stand_in_pattern}]}`. A design's points are in recipe pixels beside a 2 pixel shaft, the connector's end point at the origin, x along the connector toward it and y up.
#[must_use]
pub fn list() -> Value {
    let ends: Vec<Value> = END_DESIGNS
        .iter()
        .map(|d| {
            let parts: Vec<Value> = d
                .parts
                .iter()
                .map(|p| {
                    json!({
                        "paint": p.paint.word(),
                        "fill": p.stroke.is_none(),
                        "width": p.stroke.map(|(w, _)| w),
                        "cap": p.stroke.map(|(_, c)| c.word()),
                        "shapes": p.shapes.iter().map(shape_json).collect::<Vec<_>>(),
                    })
                })
                .collect();
            json!({"id": d.id, "name": d.name, "board": d.board, "position": d.position, "parts": parts})
        })
        .collect();
    let dashes: Vec<Value> = DASH_STYLES
        .iter()
        .map(|d| {
            json!({
                "id": d.id, "name": d.name, "board": d.board, "position": d.position, "array": d.array,
                "cap": if d.cap == diacraft_render::BUTT { "butt" } else { "round" }, "stand_in_pattern": d.stand_in,
            })
        })
        .collect();
    json!({"line_ends": ends, "dash_styles": dashes})
}

/// The design of the end the cell `cell` (`BeginArrow` or `EndArrow`) of the shape at `sheet` names: 254 whose formula is `USE` of a master that holds DiaCraft's design row. The cell is read
/// as the shape reads it, along its master and styles.
pub(crate) fn marker_of(doc: &Document, res: &Resolver<'_>, sheet: &SheetRef, cell: &str) -> Option<&'static EndDesign> {
    let found = res.resolve(sheet, &CellAddr::direct(cell))?;
    if found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) != Some(254.0) {
        return None;
    }
    let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
    let name = match formula.ast.as_ref().ok()? {
        Expr::Call(call) if call.is("USE") => match call.args.first() {
            Some(Some(Expr::Str(name) | Expr::Guid(name))) => name.clone(),
            _ => return None,
        },
        _ => return None,
    };
    let master = doc.masters.iter().find(|m| m.name_u.as_deref() == Some(&*name) || m.unique_id.as_deref() == Some(&*name))?;
    master_design(master)
}

/// The design a master is one of: the id its top shape's `User` row holds.
fn master_design(master: &diacraft_doc::Master) -> Option<&'static EndDesign> {
    let shape = master.shapes.get(0)?;
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = user.row(&RowKey::name(diacraft_render::END_ROW))?;
    end_design(row.cells.get(&diacraft_doc::CellName::new("Value"))?.value.as_ref()?.text())
}

/// The dash style the shape at `sheet` is drawn in: the id its `User.DiaCraftDash` row holds, **while its `LinePattern` reads the style's stand-in** (the cells win).
pub(crate) fn dash_of(res: &Resolver<'_>, sheet: &SheetRef, pattern: f64) -> Option<&'static DashStyle> {
    let addr = CellAddr::in_row("User", None, RowKey::name(diacraft_render::DASH_ROW), "Value");
    let found = res.resolve(sheet, &addr)?;
    let style = dash_style(found.value.cell?.value.as_ref()?.text())?;
    (pattern == f64::from(style.stand_in)).then_some(style)
}
