//! What reads the figures of `background` and `foreground`, with the paints that follow them.

use diacraft_container::xml::El;
use diacraft_doc::{MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET};

use super::{Command, Figure, MOST_OUT, P, Painted, number};

/// The most Geometry sections a stencil may make: what a sheet holds less a room for the shape's other sections.
pub(crate) const MAX_FIGURES: usize = MAX_SECTIONS_PER_SHEET - 64;

/// The most rows a stencil may make, over all its sections: what a section holds.
pub(crate) const MAX_STENCIL_ROWS: usize = MAX_ROWS_PER_SECTION;

/// What reads the figures of `background` and `foreground`, with the paints that follow them. Where the specification is silent it chooses: a `roundrect` has
/// its corners as arcs, not the shape's `Rounding`, which would round every other figure of the stencil too; `arcsize` is a percent of the shorter side, 15
/// when 0 or missing, and the corner is at most half of it; the commands of a `path` before its first `move` draw nothing, as an SVG path with no `M` draws
/// nothing; and a number that is none is 0, as a missing attribute is.
#[derive(Default)]
pub(super) struct Machine {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) figures: Vec<Painted>,
    /// The figure no paint has taken yet, and whether it is `background`'s.
    pub(super) waiting: Option<(Figure, bool)>,
    /// Whether the last figure is in `figures` already, for a second paint of it.
    pub(super) painted: bool,
    pub(super) dropped: bool,
    pub(super) rows: usize,
    pub(super) too_large: bool,
}

impl Machine {
    /// A coordinate held within [`MOST_OUT`] sizes of the stencil.
    fn x(&self, v: Option<f64>) -> f64 {
        v.unwrap_or(0.0).clamp(-MOST_OUT * self.w, MOST_OUT * self.w)
    }

    fn y(&self, v: Option<f64>) -> f64 {
        v.unwrap_or(0.0).clamp(-MOST_OUT * self.h, MOST_OUT * self.h)
    }

    fn at(&self, el: &El, x: &str, y: &str) -> P {
        (self.x(number(el, x)), self.y(number(el, y)))
    }

    fn command(&self, el: &El) -> Option<Command> {
        match el.name.as_str() {
            "move" => Some(Command::Move(self.at(el, "x", "y"))),
            "line" => Some(Command::Line(self.at(el, "x", "y"))),
            "quad" => Some(Command::Quad(self.at(el, "x1", "y1"), self.at(el, "x2", "y2"))),
            "curve" => Some(Command::Curve(self.at(el, "x1", "y1"), self.at(el, "x2", "y2"), self.at(el, "x3", "y3"))),
            "arc" => {
                let most = MOST_OUT * self.w.max(self.h);
                let radius = |name: &str| number(el, name).unwrap_or(0.0).abs().min(most);
                let flag = |name: &str| number(el, name).is_some_and(|n| n != 0.0);
                Some(Command::Arc {
                    rx: radius("rx"),
                    ry: radius("ry"),
                    rotation: number(el, "x-axis-rotation").unwrap_or(0.0) % 360.0,
                    large: flag("large-arc-flag"),
                    sweep: flag("sweep-flag"),
                    to: self.at(el, "x", "y"),
                })
            }
            "close" => Some(Command::Close),
            _ => None,
        }
    }

    fn figure(&self, el: &El) -> Option<Figure> {
        let rect = || {
            let (x, y) = self.at(el, "x", "y");
            let (w, h) = (self.x(number(el, "w")), self.y(number(el, "h")));
            (x, y, w, h)
        };
        match el.name.as_str() {
            "path" => Some(Figure::Path(el.elements().filter_map(|c| self.command(c)).collect())),
            "rect" => {
                let (x, y, w, h) = rect();
                Some(Figure::Rect { x, y, w, h })
            }
            "roundrect" => {
                let (x, y, w, h) = rect();
                // draw.io takes 15% for an `arcsize` of 0 or none.
                let percent = number(el, "arcsize").filter(|n| *n != 0.0).unwrap_or(15.0);
                Some(Figure::Round { x, y, w, h, share: (percent / 100.0).clamp(0.0, 0.5) })
            }
            "ellipse" => {
                let (x, y, w, h) = rect();
                Some(Figure::Ellipse { x, y, w, h })
            }
            _ => None,
        }
    }

    /// Puts a figure among those painted, if the model has room for it.
    pub(super) fn push(&mut self, figure: Figure, fill: bool, line: bool) {
        self.rows = self.rows.saturating_add(figure.rows());
        if self.figures.len() >= MAX_FIGURES || self.rows > MAX_STENCIL_ROWS {
            self.too_large = true;
            return;
        }
        self.figures.push(Painted { fill, line, figure });
    }

    /// One element of `background` or `foreground`.
    pub(super) fn element(&mut self, el: &El, background: bool) {
        match el.name.as_str() {
            "path" | "rect" | "roundrect" | "ellipse" => {
                // A figure of `background` that `foreground` replaces before a paint is drawn with `fillstroke` (M-STENCIL).
                if let Some((figure, true)) = self.waiting.take()
                    && !background
                {
                    self.push(figure, true, true);
                }
                self.waiting = self.figure(el).map(|f| (f, background));
                self.painted = false;
            }
            paint @ ("fill" | "stroke" | "fillstroke") => {
                let (fill, line) = (paint != "stroke", paint != "fill");
                if let Some((figure, _)) = self.waiting.take() {
                    self.push(figure, fill, line);
                    self.painted = true;
                } else if self.painted
                    && let Some(last) = self.figures.last_mut()
                {
                    last.fill |= fill;
                    last.line |= line;
                }
            }
            "strokecolor" | "fillcolor" | "fontcolor" | "alpha" | "fillalpha" | "strokealpha" | "strokewidth" | "dashed" | "dashpattern"
            | "linejoin" | "linecap" | "miterlimit" | "fontsize" | "fontstyle" | "fontfamily" | "text" | "image" | "include-shape" => {
                self.dropped = true;
            }
            _ => {}
        }
    }
}
