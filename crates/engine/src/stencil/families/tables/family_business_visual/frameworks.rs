//! Our own drawing of Business Frameworks (M18): published ideas laid out as boxes, bands and circles a person
//! writes in. The reference's instruction sentences are not copied: a box shows its heading where the spec records a word or a short label, and nothing else. The Business Model
//! Canvas is not built.

use super::build::Figure;
use super::kit::{self, filled, oval, part, poly, rect, words};
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member};

/// A box of the framework that takes text: a framed rectangle in a light tint of an accent.
fn panel(name: &'static str, frame: (f64, f64, f64, f64), accent: usize) -> Member {
    filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(accent, 75))
}

/// A heading strip in a stronger tint.
fn heading(name: &'static str, frame: (f64, f64, f64, f64), accent: usize, text: &'static str) -> Member {
    words(filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(accent, 30)), text, 11.0)
}

/// A down arrow between two boxes.
fn down_arrow(name: &'static str, frame: (f64, f64, f64, f64)) -> Member {
    filled(part(name, frame, vec![poly(&[(0.3, 1.0), (0.7, 1.0), (0.7, 0.45), (1.0, 0.45), (0.5, 0.0), (0.0, 0.45), (0.3, 0.45)])]), &kit::accent(1))
}

#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    match facts.id {
        "business-frameworks.5-whys-one" => {
            fig.pen.member(heading("Problem", (0.3, 0.88, 0.7, 1.0), 2, "Problem"));
            for (n, name) in ["Why 1", "Why 2", "Why 3", "Why 4", "Why 5"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "five boxes")]
                let top = 0.84 - n as f64 * 0.15;
                fig.pen.member(panel(name, (0.12, top - 0.1, 0.88, top), 1));
                fig.pen.member(down_arrow("Arrow", (0.47, top - 0.15, 0.53, top - 0.1)));
            }
            fig.pen.member(heading("Root cause", (0.3, 0.0, 0.7, 0.08), 4, "Root cause"));
        }
        "business-frameworks.5-whys-two" => {
            fig.text_member(heading("Problem", (0.0, 0.86, 0.62, 1.0), 2, "Problem"));
            for (n, name) in ["Why 1", "Why 2", "Why 3", "Why 4", "Why 5"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "five boxes")]
                let (x0, top) = (0.06 + n as f64 * 0.075, 0.82 - n as f64 * 0.165);
                fig.pen.member(panel(name, (x0, top - 0.13, x0 + 0.62, top), 1));
            }
        }
        "business-frameworks.5-whys-three" => {
            fig.text_member(heading("Problem", (0.0, 0.88, 1.0, 1.0), 2, "Problem"));
            for (n, name) in ["Why 1", "Why 2", "Why 3", "Why 4", "Why 5"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "five bands")]
                let (inset, top) = (n as f64 * 0.06, 0.86 - n as f64 * 0.172);
                fig.pen.member(panel(name, (inset, top - 0.15, 1.0 - inset, top), 1));
            }
        }
        "business-frameworks.5-whys-four" => {
            fig.pen.member(heading("Why", (0.0, 0.9, 0.3, 1.0), 2, "WHY"));
            fig.pen.member(heading("Answer", (0.3, 0.9, 1.0, 1.0), 2, ""));
            for n in 0..5 {
                let top = 0.9 - n as f64 * 0.18;
                fig.pen.member(panel("Why", (0.0, top - 0.18, 0.3, top), 1));
                fig.pen.member(panel("Answer", (0.3, top - 0.18, 1.0, top), 1));
            }
        }
        "business-frameworks.pestle-analysis" => {
            for (n, (name, letter)) in
                [("Political", "P"), ("Economic", "E"), ("Social", "S"), ("Technological", "T"), ("Legal", "L"), ("Environmental", "E")]
                    .into_iter()
                    .enumerate()
            {
                #[expect(clippy::cast_precision_loss, reason = "six columns")]
                let x0 = n as f64 / 6.0;
                fig.pen.member(heading(name, (x0 + 0.005, 0.84, x0 + 1.0 / 6.0 - 0.005, 1.0), n + 1, letter));
                fig.pen.member(panel(name, (x0 + 0.005, 0.0, x0 + 1.0 / 6.0 - 0.005, 0.82), n + 1));
            }
        }
        "business-frameworks.porters-five-forces-one" => {
            let force = |name: &'static str, frame| words(panel(name, frame, 1), name, 10.0);
            fig.pen.member(force("Supplier Power", (0.0, 0.36, 0.28, 0.64)));
            fig.pen.member(force("Buyer Power", (0.72, 0.36, 1.0, 0.64)));
            fig.pen.member(force("Threat of New Entry", (0.36, 0.72, 0.64, 1.0)));
            fig.pen.member(force("Threat of Substitution", (0.36, 0.0, 0.64, 0.28)));
            fig.pen.member(part(
                "Arrows",
                (0.28, 0.28, 0.72, 0.72),
                vec![
                    kit::polyline(&[(0.0, 0.5), (0.18, 0.5)]),
                    kit::polyline(&[(1.0, 0.5), (0.82, 0.5)]),
                    kit::polyline(&[(0.5, 1.0), (0.5, 0.82)]),
                    kit::polyline(&[(0.5, 0.0), (0.5, 0.18)]),
                ],
            ));
            fig.text_member(words(
                filled(part("Competitive Rivalry", (0.33, 0.33, 0.67, 0.67), vec![rect(0.0, 0.0, 1.0, 1.0)]), &kit::tint(2, 40)),
                "Competitive Rivalry",
                11.0,
            ));
        }
        "business-frameworks.porters-five-forces-two" => {
            fig.pen.member(part("Ring", (0.1, 0.1, 0.9, 0.9), vec![oval(0.0, 0.0, 1.0, 1.0).open()]));
            let force = |name: &'static str, frame| words(filled(part(name, frame, vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::tint(1, 70)), name, 10.0);
            fig.pen.member(force("Supplier Power", (0.0, 0.36, 0.28, 0.64)));
            fig.pen.member(force("Buyer Power", (0.72, 0.36, 1.0, 0.64)));
            fig.pen.member(force("Threat of New Entry", (0.36, 0.72, 0.64, 1.0)));
            fig.pen.member(force("Threat of Substitution", (0.36, 0.0, 0.64, 0.28)));
            fig.text_member(words(
                filled(part("Competitive Rivalry", (0.32, 0.32, 0.68, 0.68), vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::tint(2, 40)),
                "Competitive Rivalry",
                11.0,
            ));
        }
        "business-frameworks.strategy-diamond" => {
            // Four triangles from the centre to two corners of the diamond each, one per quarter of the box.
            fig.pen.member(filled(part("Arenas", (0.0, 0.5, 0.5, 1.0), vec![poly(&[(1.0, 0.0), (0.0, 0.0), (1.0, 1.0)])]), &kit::tint(1, 70)));
            fig.pen.member(filled(part("Vehicles", (0.5, 0.5, 1.0, 1.0), vec![poly(&[(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)])]), &kit::tint(2, 70)));
            fig.pen.member(filled(part("Staging", (0.5, 0.0, 1.0, 0.5), vec![poly(&[(0.0, 1.0), (1.0, 1.0), (0.0, 0.0)])]), &kit::tint(3, 70)));
            fig.pen
                .member(filled(part("Differentiators", (0.0, 0.0, 0.5, 0.5), vec![poly(&[(1.0, 1.0), (1.0, 0.0), (0.0, 1.0)])]), &kit::tint(4, 70)));
            fig.text_member(words(
                filled(part("Economic Logic", (0.36, 0.36, 0.64, 0.64), vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::tint(5, 30)),
                "Economic Logic",
                11.0,
            ));
        }
        "business-frameworks.value-chain" => {
            for (n, name) in ["Firm infrastructure", "Human resources", "Technology", "Procurement"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "four bands")]
                let top = 1.0 - n as f64 * 0.14;
                fig.pen.member(panel(name, (0.0, top - 0.13, 0.82, top), 1));
            }
            for (n, name) in ["Inbound logistics", "Operations", "Outbound logistics", "Marketing and sales", "Service"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "five boxes")]
                let x0 = n as f64 * 0.164;
                fig.pen.member(panel(name, (x0, 0.0, x0 + 0.16, 0.42), 2));
            }
            fig.text_member(filled(part("Margin", (0.82, 0.0, 1.0, 1.0), vec![poly(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])]), &kit::tint(3, 50)));
        }
        "business-frameworks.4-ps-marketing-mix" => {
            for (name, frame, accent) in [
                ("Product", (0.0, 0.5, 0.5, 1.0), 1),
                ("Price", (0.5, 0.5, 1.0, 1.0), 2),
                ("Place", (0.0, 0.0, 0.5, 0.5), 3),
                ("Promotion", (0.5, 0.0, 1.0, 0.5), 4),
            ] {
                fig.pen.member(words(panel(name, frame, accent), name, 10.0));
            }
            fig.text_member(filled(part("Marketing Mix", (0.27, 0.32, 0.73, 0.68), vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::tint(5, 30)));
        }
        _ => fig.pen.member(panel("Box", (0.0, 0.0, 1.0, 1.0), 1)),
    }
}
