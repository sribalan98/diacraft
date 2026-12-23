//! Our own drawing of Matrix Diagram Shapes (M18): grids of cells a person writes in, with headings and
//! axis strips where the spec names them.

use super::build::Figure;
use super::kit::{self, block, cell_of, filled, oval, part, poly, rect, rounded, tint, words};
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member};

const CELL_NAMES: [&str; 9] = ["Cell 1", "Cell 2", "Cell 3", "Cell 4", "Cell 5", "Cell 6", "Cell 7", "Cell 8", "Cell 9"];

/// A cell of a matrix: a framed box in a tint of the accent `n`.
fn cell(name: &'static str, frame: (f64, f64, f64, f64), n: usize) -> Member {
    filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(n, 55))
}

/// The four cells of a two-by-two matrix over `frame`.
fn two_by_two(fig: &mut Figure, frame: (f64, f64, f64, f64), gap: f64) {
    for (k, name) in CELL_NAMES.into_iter().take(4).enumerate() {
        fig.pen.member(cell(name, cell_of(frame, 2, 2, k / 2, k % 2, gap), k + 1));
    }
}

/// The four named quadrants of a framework over `frame`, in reading order.
fn named(fig: &mut Figure, frame: (f64, f64, f64, f64), names: [&'static str; 4], gap: f64) {
    for (k, name) in names.into_iter().enumerate() {
        fig.pen.member(kit::label_handle(words(cell(name, cell_of(frame, 2, 2, k / 2, k % 2, gap), k + 1), name, 12.0)));
    }
}

/// An axis strip with its words.
fn strip(name: &'static str, frame: (f64, f64, f64, f64), text: &'static str) -> Member {
    words(filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(6, 50)), text, 10.0)
}

#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    match facts.id {
        "matrix.basic-matrix-2x2" => two_by_two(fig, (0.0, 0.0, 1.0, 1.0), 0.02),
        "matrix.matrix-1" => {
            fig.pen.member(filled(part("Frame", (0.0, 0.0, 1.0, 1.0), vec![rounded(0.0, 0.0, 1.0, 1.0, 0.06)]), &tint(1, 85)));
            two_by_two(fig, (0.05, 0.05, 0.95, 0.95), 0.03);
        }
        "matrix.matrix-2" => {
            fig.pen.member(filled(part("Backing", (0.0, 0.0, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(1, 85)));
            two_by_two(fig, (0.08, 0.08, 0.92, 0.92), 0.08);
        }
        "matrix.matrix-3" => {
            fig.pen.member(part("Frame", (0.0, 0.0, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]));
            two_by_two(fig, (0.08, 0.08, 0.92, 0.92), 0.04);
            for (k, frame) in [(0.0, 0.92, 0.2, 1.0), (0.8, 0.92, 1.0, 1.0), (0.0, 0.0, 0.2, 0.08), (0.8, 0.0, 1.0, 0.08)].into_iter().enumerate() {
                fig.pen.member(words(part(["Label 1", "Label 2", "Label 3", "Label 4"][k], frame, vec![kit::unpainted()]), "Text", 9.0));
            }
        }
        "matrix.basic-matrix-3x3" => {
            for (k, name) in CELL_NAMES.into_iter().enumerate() {
                fig.pen.member(cell(name, cell_of((0.0, 0.0, 1.0, 1.0), 3, 3, k / 3, k % 3, 0.02), k % 6 + 1));
            }
        }
        "matrix.matrix-3x3-with-labels" => {
            for (k, name) in CELL_NAMES.into_iter().enumerate() {
                fig.pen.member(cell(name, cell_of((0.16, 0.0, 1.0, 0.84), 3, 3, k / 3, k % 3, 0.02), k % 6 + 1));
            }
            for k in 0..3 {
                let row = cell_of((0.0, 0.0, 0.16, 0.84), 3, 1, k, 0, 0.02);
                fig.pen.member(words(part(["Row 1", "Row 2", "Row 3"][k], row, vec![kit::unpainted()]), "Text", 10.0));
            }
        }
        "matrix.matrix-with-labels" => {
            two_by_two(fig, (0.15, 0.13, 0.85, 0.87), 0.02);
            fig.pen.member(kit::upright(strip("Left", (0.0, 0.13, 0.13, 0.87), "Text")));
            fig.pen.member(strip("Top", (0.15, 0.89, 0.85, 1.0), "Text"));
            fig.pen.member(strip("Bottom", (0.15, 0.0, 0.85, 0.11), "Text"));
            fig.pen.member(kit::upright(strip("Right", (0.87, 0.13, 1.0, 0.87), "Text")));
        }
        "matrix.3-d-matrix" => {
            for (k, name) in CELL_NAMES.into_iter().take(4).enumerate() {
                let [top, side, front] = block(name, 0.15, &kit::accent(k + 1), cell_of((0.0, 0.0, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.04));
                fig.pen.member(top);
                fig.pen.member(side);
                fig.pen.member(words(front, "Text", 12.0));
            }
        }
        "matrix.swot-1" => named(fig, (0.0, 0.0, 1.0, 1.0), ["Strengths", "Weaknesses", "Opportunities", "Threats"], 0.02),
        "matrix.swot-2" => {
            named(fig, (0.0, 0.0, 1.0, 1.0), ["Strengths", "Weaknesses", "Opportunities", "Threats"], 0.02);
            fig.pen.member(words(filled(part("SWOT", (0.38, 0.3, 0.62, 0.7), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(5, 20)), "SWOT", 14.0));
        }
        "matrix.ansoff-matrix" => {
            two_by_two(fig, (0.15, 0.0, 1.0, 0.85), 0.02);
            fig.pen.member(strip("Products", (0.15, 0.92, 1.0, 1.0), "Products"));
            fig.pen.member(kit::upright(strip("Markets", (0.0, 0.0, 0.07, 0.85), "Markets")));
            for (name, frame, text) in [
                ("Present products", (0.15, 0.85, 0.575, 0.92), "Present"),
                ("New products", (0.575, 0.85, 1.0, 0.92), "New"),
                ("Present markets", (0.07, 0.425, 0.15, 0.85), "Present"),
                ("New markets", (0.07, 0.0, 0.15, 0.425), "New"),
            ] {
                fig.pen.member(words(part(name, frame, vec![kit::unpainted()]), text, 9.0));
            }
        }
        "matrix.boston-matrix" => {
            named(fig, (0.12, 0.12, 1.0, 1.0), ["Question Marks", "Stars", "Dogs", "Cash Cows"], 0.02);
            fig.pen.member(kit::upright(strip("Growth", (0.0, 0.12, 0.1, 1.0), "Markets growth rate")));
            fig.pen.member(strip("Share", (0.12, 0.0, 1.0, 0.1), "Relative market share"));
        }
        "matrix.position-map" => {
            two_by_two(fig, (0.06, 0.06, 0.94, 0.94), 0.0);
            fig.pen.member(part(
                "Axes",
                (0.0, 0.0, 1.0, 1.0),
                vec![kit::polyline(&[(0.5, 0.02), (0.5, 0.98)]), kit::polyline(&[(0.02, 0.5), (0.98, 0.5)])],
            ));
            for (name, frame, text) in [("High", (0.42, 0.95, 0.58, 1.0), "High"), ("Low", (0.42, 0.0, 0.58, 0.05), "Low")] {
                fig.pen.member(words(part(name, frame, vec![kit::unpainted()]), text, 9.0));
            }
        }
        "matrix.axis-1" => {
            fig.pen.member(part(
                "Frame",
                (0.0, 0.0, 1.0, 1.0),
                vec![rect(0.0, 0.0, 1.0, 1.0).open(), kit::polyline(&[(0.5, 0.0), (0.5, 1.0)]), kit::polyline(&[(0.0, 0.5), (1.0, 0.5)])],
            ));
            fig.pen.member(words(part("Label 1", (0.9, 0.45, 1.0, 0.5), vec![kit::unpainted()]), "Text", 9.0));
            fig.pen.member(words(part("Label 2", (0.5, 0.95, 0.6, 1.0), vec![kit::unpainted()]), "Text", 9.0));
        }
        "matrix.axis-2" => {
            // Two crossing double-headed arrows.
            fig.pen.path(poly(&[
                (0.0, 0.5),
                (0.08, 0.58),
                (0.08, 0.52),
                (0.48, 0.52),
                (0.48, 0.92),
                (0.42, 0.92),
                (0.5, 1.0),
                (0.58, 0.92),
                (0.52, 0.92),
                (0.52, 0.52),
                (0.92, 0.52),
                (0.92, 0.58),
                (1.0, 0.5),
                (0.92, 0.42),
                (0.92, 0.48),
                (0.52, 0.48),
                (0.52, 0.08),
                (0.58, 0.08),
                (0.5, 0.0),
                (0.42, 0.08),
                (0.48, 0.08),
                (0.48, 0.48),
                (0.08, 0.48),
                (0.08, 0.42),
            ]));
        }
        _ => two_by_two(fig, (0.0, 0.0, 1.0, 1.0), 0.02),
    }
}
