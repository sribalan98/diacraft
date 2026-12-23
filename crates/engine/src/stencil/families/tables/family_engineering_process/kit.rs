//! The drawing words of the mechanical and process engineering figures: a figure is a short text of path words, read when the master is built and
//! turned into the `Geometry` sections of the General family's figure builder (`family_general::figure`).
//!
//! Every place is a share of the box (x from the left, y from the bottom), so a resize reshapes the figure; a one-dimensional master's places are
//! shares of its own frame (x along the line, y across it). The figures are DiaCraft's own drawings. The words are,
//! and [`paths`] reads them; the reader never fails: a word it does not know, or a number it cannot read, ends that path
//! where it stands, and `strict` (unit tests) says which.

use crate::stencil::family_general::figure::{E, Path, Seg, h, w};

/// The most paths and words one figure may hold: a figure is a text of our own, and the reader never goes past these.
const MAX_PATHS: usize = 48;
const MAX_WORDS: usize = 400;

/// The paths of the figure `text` for a box `aspect` times as wide as it is tall, the stroked ones merged.
pub(in crate::stencil) fn paths(text: &str, aspect: f64) -> Vec<Path> {
    merged(expanded(text, aspect).iter().take(MAX_PATHS).filter_map(|p| read(p).ok()).collect())
}

/// Our rule, a master of these families keeps few sections: the stroked paths under one condition are one `Geometry` section of several runs;
/// a filled path, a path that draws nothing, and a circle (an `Ellipse` row is a section's whole path), keep a section of their own.
fn merged(paths: Vec<Path>) -> Vec<Path> {
    let mut out: Vec<Path> = Vec::new();
    for path in paths {
        let alone = path.fill || path.segs.iter().any(|seg| matches!(seg, Seg::Ellipse { .. }));
        let with = if alone {
            None
        } else {
            // A path that draws nothing (the box of `^R`) takes no line: whether a section is stroked tells the two apart.
            out.iter_mut().find(|p| {
                !p.fill && p.stroke == path.stroke && p.hidden == path.hidden && !p.segs.iter().any(|seg| matches!(seg, Seg::Ellipse { .. }))
            })
        };
        match with {
            Some(group) => group.segs.extend(path.segs),
            None => out.push(path),
        }
    }
    out
}

/// The figure's paths as texts, a solid mark written out as the stroked paths that draw it. A solid mark is drawn in the
/// line's colour: `D cx cy r` is a disc (a circle, radius `r` of the width, with rings inside it) and `S x y x y ..` a solid polygon (the polygon
/// with smaller copies of itself about its middle), stroked only, so that a shape's one fill (white by default) never paints them over.
#[expect(clippy::cast_precision_loss, reason = "a solid mark in the family's style texts has at most five points, exact in f64")]
fn expanded(text: &str, aspect: f64) -> Vec<String> {
    // A circle as two arcs, which a stroked section can hold beside other runs: its radius `r` of the width is `r` times the aspect of the height.
    let ring = |condition: &str, cx: f64, cy: f64, r: f64| {
        let ry = r * if aspect.is_finite() && aspect > 0.0 { aspect } else { 1.0 };
        format!("{condition}M {} {cy} A {} {cy} {cx} {} A {} {cy} {cx} {}", cx + r, cx - r, cy + ry, cx + r, cy - ry)
    };
    let mut out = Vec::new();
    for part in text.split(';').filter(|p| !p.trim().is_empty()).take(MAX_PATHS) {
        let part = part.trim();
        let (condition, body) = match part.strip_prefix('{').and_then(|rest| rest.find('}').map(|end| (rest, end))) {
            Some((rest, end)) => (format!("{{{}}}", rest.get(..end).unwrap_or_default()), rest.get(end + 1..).unwrap_or_default().trim()),
            None => (String::new(), part),
        };
        let (tilde, body) = match body.strip_prefix('~') {
            Some(rest) => (true, rest.trim()),
            None => (false, body),
        };
        let words: Vec<f64> = body.split_whitespace().skip(1).map_while(|t| t.parse::<f64>().ok()).collect();
        let solid = |k: f64, points: &[f64]| -> String {
            let pairs: Vec<(f64, f64)> = points.as_chunks::<2>().0.iter().map(|[x, y]| (*x, *y)).collect();
            let n = pairs.len().max(1) as f64;
            let (mx, my) = pairs.iter().fold((0.0, 0.0), |(sx, sy), (x, y)| (sx + x / n, sy + y / n));
            let shrunk: Vec<String> = pairs.iter().map(|(x, y)| format!("{} {}", mx + (x - mx) * k, my + (y - my) * k)).collect();
            format!("{condition}~G {}", shrunk.join(" "))
        };
        match (body.split_whitespace().next(), words.as_slice()) {
            (Some("D"), [cx, cy, r]) => {
                for k in [1.0, 0.7, 0.4, 0.1] {
                    out.push(ring(&condition, *cx, *cy, r * k));
                }
            }
            // A stroked circle is drawn as a ring, so that it shares its section.
            (Some("C"), [cx, cy, r]) if tilde => out.push(ring(&condition, *cx, *cy, *r)),
            (Some("S"), points) if points.len() >= 6 && points.len() % 2 == 0 => {
                for k in [1.0, 0.7, 0.4, 0.15] {
                    out.push(solid(k, points));
                }
            }
            _ => out.push(part.to_owned()),
        }
    }
    out
}

/// The names of the `User` cells the figure's conditions read (`User.Name`), each once, in order.
pub(in crate::stencil) fn cells_read(text: &str) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for (at, _) in text.match_indices("User.").take(MAX_WORDS) {
        let rest = text.get(at + 5..).unwrap_or_default();
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        let name = rest.get(..end).unwrap_or_default();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// A share of the width or the height as an expression.
fn x(v: f64) -> E {
    w(v)
}

fn y(v: f64) -> E {
    h(v)
}

/// One path.
fn read(text: &str) -> Result<Path, String> {
    let (text, hidden, stroke_only, invisible) = read_flags(text.trim())?;
    let words: Vec<&str> = text.split_whitespace().take(MAX_WORDS).collect();
    read_words(&words, hidden, stroke_only, invisible)
}

/// The path's leading condition and flags, and the text of its words.
fn read_flags(text: &str) -> Result<(&str, Option<String>, bool, bool), String> {
    let mut text = text;
    let mut hidden = None;
    if let Some(rest) = text.strip_prefix('{') {
        let Some(end) = rest.find('}') else { return Err("an unclosed condition".to_owned()) };
        hidden = Some(rest.get(..end).unwrap_or_default().to_owned());
        text = rest.get(end + 1..).unwrap_or_default().trim();
    }
    let mut stroke_only = false;
    if let Some(rest) = text.strip_prefix('~') {
        stroke_only = true;
        text = rest.trim();
    }
    // `^`: a box that draws nothing, which gives a text-only figure its painted box.
    let mut invisible = false;
    if let Some(rest) = text.strip_prefix('^') {
        invisible = true;
        text = rest.trim();
    }
    Ok((text, hidden, stroke_only, invisible))
}

/// The path the words read, with its condition and flags. A figure's paths are apart at `;`. `M x y` moves, `L x y` draws a
/// line, `A x y vx vy` draws a circular arc (in the drawing's units) to `(x, y)` through `(vx, vy)`, and `Z` closes the path; `R x0 y0 x1 y1` is a
/// rectangle, `G x y x y ..` a closed polygon, `C cx cy r` a circle whose radius is `r` of the width, `O cx cy rx ry` an ellipse (half axes in
/// shares of the width and the height) and `E cx cy r` a circle whose radius is `r` of the height. A closed path is filled and stroked, an open
/// one stroked only. Before the words ([`read_flags`]), `{formula}` hides the path while the formula is true (`NoShow`, which is how a menu item
/// that writes a cell changes the figure), `~` strokes a closed path only, and `^R ..` is a box that draws nothing (a text-only figure's box).
fn read_words(words: &[&str], hidden: Option<String>, stroke_only: bool, invisible: bool) -> Result<Path, String> {
    let mut at = 0;
    let mut segs: Vec<Seg> = Vec::new();
    let mut closed = false;
    let mut start: Option<(f64, f64)> = None;
    let num = |i: usize| -> Result<f64, String> {
        words.get(i).and_then(|t| t.parse::<f64>().ok()).filter(|n| n.is_finite()).ok_or_else(|| format!("no number at word {i}"))
    };
    while let Some(word) = words.get(at) {
        match *word {
            "M" => {
                let (px, py) = (num(at + 1)?, num(at + 2)?);
                segs.push(Seg::Move(x(px), y(py)));
                start = Some((px, py));
                at += 3;
            }
            "L" => {
                segs.push(Seg::Line(x(num(at + 1)?), y(num(at + 2)?)));
                at += 3;
            }
            "A" => {
                let (tx, ty, vx, vy) = (num(at + 1)?, num(at + 2)?, num(at + 3)?, num(at + 4)?);
                segs.push(Seg::Arc { to: (x(tx), y(ty)), via: (x(vx), y(vy)), ratio: E::N(1.0) });
                at += 5;
            }
            "Z" => {
                let Some((sx, sy)) = start else { return Err("Z before M".to_owned()) };
                segs.push(Seg::Line(x(sx), y(sy)));
                closed = true;
                at += 1;
            }
            "R" => {
                let (x0, y0, x1, y1) = (num(at + 1)?, num(at + 2)?, num(at + 3)?, num(at + 4)?);
                let path = Path::shares(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
                let path = if invisible { Path { fill: false, stroke: false, ..path } } else { path };
                return finish(path, stroke_only, hidden, words.len() == at + 5);
            }
            "G" => {
                let mut points = Vec::new();
                let mut i = at + 1;
                while i + 1 < words.len() {
                    points.push((num(i)?, num(i + 1)?));
                    i += 2;
                }
                if points.len() < 2 || i != words.len() {
                    return Err("a polygon needs pairs of numbers".to_owned());
                }
                return finish(Path::shares(&points), stroke_only, hidden, true);
            }
            "C" | "E" => {
                let (cx, cy, r) = (num(at + 1)?, num(at + 2)?, num(at + 3)?);
                // A circle: one radius, of the width (`C`) or of the height (`E`), in both directions.
                let radius = if *word == "C" {
                    E::F(format!("Width*{}", crate::stencil::number_text(r)))
                } else {
                    E::F(format!("Height*{}", crate::stencil::number_text(r)))
                };
                let path = Path::ellipse((x(cx), y(cy)), radius.clone(), radius);
                return finish(path, stroke_only, hidden, words.len() == at + 4);
            }
            "O" => {
                let (cx, cy, rx, ry) = (num(at + 1)?, num(at + 2)?, num(at + 3)?, num(at + 4)?);
                return finish(Path::ellipse((x(cx), y(cy)), w(rx), h(ry)), stroke_only, hidden, words.len() == at + 5);
            }
            other => return Err(format!("the word {other:?}")),
        }
    }
    if !matches!(segs.first(), Some(Seg::Move(..))) {
        return Err("a path starts with M".to_owned());
    }
    let path = Path { segs, fill: closed && !stroke_only, stroke: true, hidden };
    Ok(path)
}

/// A closed figure word's path: stroked only where asked, hidden where a condition says so; a figure word is the whole path.
fn finish(path: Path, stroke_only: bool, hidden: Option<String>, alone: bool) -> Result<Path, String> {
    if !alone {
        return Err("words after a figure word".to_owned());
    }
    let path = if stroke_only { path.open() } else { path };
    Ok(Path { hidden, ..path })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_engineering_process/kit/tests.rs"]
pub(super) mod tests;
