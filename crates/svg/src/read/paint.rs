//! Paints: a colour, or a gradient of this drawing turned into one the shape's cells can hold.
//!
//! A linear gradient of the SVG language is, in the viewport, a share that grows evenly in one direction (any transform of an even gradient
//! is one), which is what the shape's own gradient is; so it is held exactly. A round gradient is the nearest round gradient from the middle
//! of the shape, and says so.

use std::collections::HashMap;
use std::rc::Rc;

use diacraft_color::Rgba;
use diacraft_container::xml::El;
use kurbo::{Affine, Point, Rect, Vec2};

use super::css::{self, Budget};
use super::error::{Feature, Note, NoteKind, ReadError};
use super::geometry::Frame;
use super::scene::{Colour, Ink};
use super::style::{Fallback, PaintSpec, Style, Tint};
use super::values::{Measure, colour, length, share, transform};

/// The most gradients one gradient may take its settings from, one from the next.
const MAX_CHAIN: usize = 16;
/// The most stops a gradient may hold.
const MAX_STOPS: usize = 256;
/// The most stops a shape's gradient holds.
const SHAPE_STOPS: usize = 10;

/// A gradient's coordinates in the units of the element's box: shares of 1.
const SHARE: Measure = Measure { percent_of: 1.0, font_size: 0.0 };

/// What a paint is resolved against.
pub(super) struct Target<'a> {
    pub style: &'a Style,
    /// The element's box in its own user units.
    pub box_: Rect,
    /// From the element's user units to the viewport's pixels.
    pub to_px: Affine,
    pub frame: Frame,
    /// The share of the paint that is seen, the element's and its groups' own opacity.
    pub alpha: f64,
}

/// The parts of the drawing a gradient is read from.
pub(super) struct Servers<'a, 't> {
    pub ids: &'a HashMap<&'t str, &'t El>,
    pub sheet: &'a css::Sheet,
    pub work: &'a mut Budget,
    /// The bytes of elements read: a gradient is read again for every shape that names it.
    pub walked: &'a mut Budget,
    pub notes: &'a mut Vec<Note>,
    pub unsupported: &'a mut Vec<Feature>,
}

impl<'t> Servers<'_, 't> {
    fn note(&mut self, kind: NoteKind) {
        super::walk::count(self.notes, kind);
    }

    fn refuse(&mut self, feature: Feature) {
        if !self.unsupported.contains(&feature) {
            self.unsupported.push(feature);
        }
    }

    /// The ink `paint` puts on the element `target` describes; `None` when it paints nothing.
    pub(super) fn ink(&mut self, paint: &PaintSpec, target: &Target<'_>) -> Result<Option<Ink>, ReadError> {
        let solid = |t: Tint| Some(tint(t, target.alpha)).filter(seen).map(Ink::Solid);
        match paint {
            PaintSpec::None => Ok(None),
            PaintSpec::Colour(t) => Ok(solid(*t)),
            PaintSpec::Current => Ok(solid(target.style.color)),
            PaintSpec::Server(id, fallback) => match self.ids.get(&**id).copied() {
                Some(el) => match el.local() {
                    "linearGradient" => self.gradient(el, target, *fallback),
                    "radialGradient" => self.radial(el, target, *fallback),
                    "pattern" => {
                        self.refuse(Feature::Pattern);
                        Ok(None)
                    }
                    "solidcolor" | "solidColor" => {
                        self.refuse(Feature::Gradient);
                        Ok(None)
                    }
                    _ => Ok(self.fall_back(*fallback, target)),
                },
                None => Ok(self.fall_back(*fallback, target)),
            },
        }
    }

    /// What a reference that cannot be used paints: its fallback, or (with none) nothing, which is reported.
    fn fall_back(&mut self, fallback: Option<Fallback>, target: &Target<'_>) -> Option<Ink> {
        match fallback {
            Some(f) => target.style.resolve(f).map(|t| tint(t, target.alpha)).filter(seen).map(Ink::Solid),
            None => {
                self.refuse(Feature::BrokenReference);
                None
            }
        }
    }

    /// The gradient and those it takes its settings from, itself first.
    fn chain(&mut self, first: &'t El) -> Result<Vec<&'t El>, ReadError> {
        self.walked.take(super::xml::read_cost(first))?;
        let mut chain = vec![first];
        let mut at = first;
        while let Some(href) = at.attr("href").or_else(|| at.attr_local("href")) {
            let Some(id) = href.trim().strip_prefix('#') else {
                self.refuse(Feature::ExternalReference);
                break;
            };
            let Some(next) = self.ids.get(id).copied().filter(|e| e.local().ends_with("Gradient")) else {
                self.refuse(Feature::BrokenReference);
                break;
            };
            if chain.iter().any(|e| std::ptr::eq(*e, next)) {
                break;
            }
            if chain.len() >= MAX_CHAIN {
                self.note(NoteKind::GradientStops);
                break;
            }
            self.walked.take(super::xml::read_cost(next))?;
            chain.push(next);
            at = next;
        }
        Ok(chain)
    }

    fn stops(&mut self, chain: &[&'t El], target: &Target<'_>) -> Result<Vec<(f64, Colour)>, ReadError> {
        let holder = chain.iter().find(|e| e.elements().any(|c| c.local() == "stop"));
        let Some(holder) = holder else { return Ok(Vec::new()) };
        let mut stops: Vec<(f64, Colour)> = Vec::new();
        let mut last = 0.0f64;
        for stop in holder.elements().filter(|c| c.local() == "stop") {
            self.walked.take(super::xml::read_cost(stop))?;
            if stops.len() >= MAX_STOPS {
                return Err(ReadError::TooLarge { what: "gradient stops", limit: MAX_STOPS as u64 });
            }
            let inline = match stop.attr("style") {
                Some(s) => css::declarations(s)?,
                None => Vec::new(),
            };
            let path = [*holder, stop];
            let declared = self.sheet.declared(&path, &inline, self.work)?;
            let value = |name: &str| declared.get(name).copied().or_else(|| stop.attr(name)).map(str::trim);
            let bad = |what| ReadError::Malformed { element: "stop", what };
            let offset = match stop.attr("offset") {
                Some(v) => share(v).ok_or_else(|| bad("an unreadable offset"))?,
                None => 0.0,
            };
            last = offset.clamp(0.0, 1.0).max(last);
            let (rgb, a) = match value("stop-color") {
                None => (Rgba::BLACK, 1.0),
                Some("currentColor") => match value("color") {
                    Some(v) => colour(v).ok_or_else(|| bad("an unreadable colour"))?,
                    None => target.style.color,
                },
                Some(v) => colour(v).ok_or_else(|| bad("an unreadable colour"))?,
            };
            let opacity = match value("stop-opacity") {
                None => 1.0,
                Some(v) => share(v).ok_or_else(|| bad("an unreadable opacity"))?.clamp(0.0, 1.0),
            };
            stops.push((last, tint((rgb, a * opacity), target.alpha)));
        }
        if stops.len() > SHAPE_STOPS {
            self.note(NoteKind::GradientStops);
            let n = stops.len();
            stops = (0..SHAPE_STOPS).filter_map(|i| stops.get(i * (n - 1) / (SHAPE_STOPS - 1)).copied()).collect();
        }
        Ok(stops)
    }

    /// One stop makes a colour, none makes nothing.
    fn few(stops: &[(f64, Colour)]) -> Option<Option<Ink>> {
        match stops {
            [] => Some(None),
            [(_, only)] => Some(Some(*only).filter(seen).map(Ink::Solid)),
            _ => None,
        }
    }

    fn radial(&mut self, el: &'t El, target: &Target<'_>, fallback: Option<Fallback>) -> Result<Option<Ink>, ReadError> {
        let chain = self.chain(el)?;
        let stops = self.stops(&chain, target)?;
        if let Some(done) = Self::few(&stops) {
            return Ok(done);
        }
        let user = chain.iter().find_map(|e| e.attr("gradientUnits")).map(str::trim) == Some("userSpaceOnUse");
        if !user && (target.box_.width() <= 0.0 || target.box_.height() <= 0.0) {
            return Ok(self.fall_back(fallback.or(Some(Fallback::None)), target));
        }
        self.note(NoteKind::RadialGradient);
        Ok(Some(Ink::Radial { stops: Rc::from(stops) }))
    }

    fn gradient(&mut self, el: &'t El, target: &Target<'_>, fallback: Option<Fallback>) -> Result<Option<Ink>, ReadError> {
        let chain = self.chain(el)?;
        let stops = self.stops(&chain, target)?;
        if let Some(done) = Self::few(&stops) {
            return Ok(done);
        }
        let value = |name: &str| chain.iter().find_map(|e| e.attr(name)).map(str::trim);
        let user = value("gradientUnits") == Some("userSpaceOnUse");
        let own = match value("gradientTransform") {
            Some(v) => transform(v).ok_or(ReadError::Malformed { element: "linearGradient", what: "an unreadable transform" })?,
            None => Affine::IDENTITY,
        };
        let b = target.box_;
        let (x_of, y_of) = if user { (target.frame.x(), target.frame.y()) } else { (SHARE, SHARE) };
        let at = |name: &str, m: Measure, absent: &str| {
            let v = value(name).unwrap_or(absent);
            length(v, m).ok_or(ReadError::Malformed { element: "linearGradient", what: "an unreadable coordinate" })
        };
        let from = Point::new(at("x1", x_of, "0%")?, at("y1", y_of, "0%")?);
        let to = Point::new(at("x2", x_of, "100%")?, at("y2", y_of, "0%")?);
        let space = if user {
            own
        } else if b.width() > 0.0 && b.height() > 0.0 {
            Affine::new([b.width(), 0.0, 0.0, b.height(), b.x0, b.y0]) * own
        } else {
            return Ok(self.fall_back(fallback.or(Some(Fallback::None)), target));
        };
        let map = target.to_px * space;
        let det = map.determinant();
        if !(det.is_finite() && det.abs() > 1.0e-12) {
            return Ok(self.fall_back(fallback.or(Some(Fallback::None)), target));
        }
        let v: Vec2 = to - from;
        let length2 = v.hypot2();
        if length2.is_nan() || length2 <= 1.0e-18 {
            // A gradient with no length is its last colour.
            return Ok(stops.last().map(|(_, c)| *c).filter(seen).map(Ink::Solid));
        }
        // share(P) = ((map⁻¹ P - from) · v) / |v|², so its direction is (map⁻¹)ᵀ v / |v|².
        let inverse = map.inverse().as_coeffs();
        let [a, b_, c, d, e, f] = inverse;
        let normal = Vec2::new(a * v.x + b_ * v.y, c * v.x + d * v.y) / length2;
        let offset = (Vec2::new(e, f) - from.to_vec2()).dot(v) / length2;
        if !(normal.x.is_finite() && normal.y.is_finite() && offset.is_finite()) {
            return Ok(self.fall_back(fallback.or(Some(Fallback::None)), target));
        }
        if !matches!(value("spreadMethod"), None | Some("pad")) {
            // A gradient that repeats is the same as a padded one only while the shape stays within it.
            let corners = [target.box_.origin(), Point::new(b.x1, b.y0), Point::new(b.x1, b.y1), Point::new(b.x0, b.y1)];
            let within =
                corners.into_iter().map(|p| normal.dot((target.to_px * p).to_vec2()) + offset).all(|t| (-1.0e-6..=1.0 + 1.0e-6).contains(&t));
            if !within {
                self.refuse(Feature::Gradient);
                return Ok(None);
            }
        }
        Ok(Some(Ink::Linear { normal, offset, stops: Rc::from(stops) }))
    }
}

fn tint(t: Tint, alpha: f64) -> Colour {
    Colour { rgb: t.0, trans: 1.0 - (t.1 * alpha).clamp(0.0, 1.0) }
}

/// Whether the colour shows at all.
fn seen(c: &Colour) -> bool {
    c.trans < 1.0 - 1.0e-9
}
