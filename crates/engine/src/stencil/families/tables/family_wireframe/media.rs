//! **Our own figures of the media wireframes**: Web Media and Mobile Media, written from the words
//! about each look (M18): picture places, players and their control bars, charts and a map, in DiaCraft's neutral wireframe style.
//!
//! * Our rule, M11's Show Dimension: Show Dimension shows the shape's width and height in words at its top, in the page's units, as fields of its own size.

use super::kit::{self, Bx, Kit, Member, Span, Style, WHOLE, fill, fill_when, hide, line, noline, part, rect, rounded};
use super::look::Wf;
use crate::stencil::bands::Ends;
use crate::stencil::family_general::figure::{Path, banded, mm_member};

const fn s(a: f64, b: f64) -> Span {
    Span::S(a, b)
}

/// Draws the media master of `wf`.
#[expect(clippy::cast_precision_loss, reason = "the carousel has five dots and the call bar three controls, exact in f64")]
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "audio-player" => player_bar(k, WHOLE, true),
        "background" => {
            k.add(fill(part("Background", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(244,245,247)"));
        }
        "banner" => {
            k.image("Banner", WHOLE);
        }
        "carousel" => {
            k.image("Picture", (s(0.0, 1.0), s(0.12, 1.0)));
            k.add(fill(
                part("Previous", (Span::Start(2.0, 7.0), Span::At(0.56, 7.0)), vec![kit::disc(), kit::chevron_left(Bx(0.2, 0.2, 0.8, 0.8))]),
                kit::PAPER,
            ));
            k.add(fill(
                part("Next", (Span::End(2.0, 7.0), Span::At(0.56, 7.0)), vec![kit::disc(), kit::chevron(Bx(0.2, 0.2, 0.8, 0.8))]),
                kit::PAPER,
            ));
            for (n, name) in ["Dot 1", "Dot 2", "Dot 3", "Dot 4", "Dot 5"].into_iter().enumerate() {
                let x = 0.5 + (n as f64 - 2.0) * 0.06;
                let dot =
                    noline(fill(part(name, (Span::At(x, 2.0), Span::At(0.05, 2.0)), vec![kit::disc()]), if n == 0 { kit::DARK } else { kit::SHADE }));
                k.add(dot);
            }
        }
        "charts" => {
            k.add(part("Axes", (s(0.06, 0.96), s(0.08, 0.94)), vec![line(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)])]));
            let pie = vec![kit::disc(), line(&[(0.5, 1.0), (0.5, 0.5), (0.95, 0.28)]), line(&[(0.5, 0.5), (0.1, 0.22)])];
            k.add(hide(fill(part("Pie", (s(0.28, 0.74), s(0.12, 0.9)), pie), kit::SHADE), "Sheet.5!User.Chart<>0"));
            k.add(hide(
                fill(part("Histogram", (s(0.1, 0.92), s(0.1, 0.9)), kit::bar_chart(Bx::ALL, &[0.45, 0.8, 0.6, 0.95])), kit::SHADE),
                "Sheet.5!User.Chart<>1",
            ));
            let points = [(0.0, 0.2), (0.25, 0.55), (0.5, 0.4), (0.75, 0.8), (1.0, 0.65)];
            k.add(hide(part("Line", (s(0.1, 0.92), s(0.12, 0.9)), vec![line(&points)]), "Sheet.5!User.Chart<>2"));
            k.dimension();
        }
        "circular-image" => {
            k.add(fill(part("Circle", WHOLE, vec![kit::disc()]), kit::SHADE));
            k.add(part("Person", (s(0.2, 0.8), s(0.12, 0.8)), kit::person(Bx::ALL)));
        }
        "icon" => {
            k.add(fill(part("Icon", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0), kit::star(Bx(0.1, 0.1, 0.9, 0.9))]), kit::PAPER));
        }
        "image" => {
            k.add(part("Frame", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
            k.add(part("Diagonals", WHOLE, vec![line(&[(0.0, 0.0), (1.0, 1.0)]), line(&[(0.0, 1.0), (1.0, 0.0)])]));
            k.add(fill(
                part(
                    "Mark",
                    (s(0.62, 0.92), s(0.08, 0.32)),
                    vec![kit::poly(&[(0.0, 0.0), (0.4, 0.6), (0.6, 0.4), (1.0, 0.0)]), kit::oval(0.8, 0.85, 0.12, 0.12)],
                ),
                kit::SHADE,
            ));
        }
        "map" => {
            k.add(fill(part("Ground", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(236,238,232)"));
            k.add(noline(fill(part("Park", (s(0.6, 0.95), s(0.62, 0.95)), vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(214,226,206)")));
            for (name, points) in [
                ("Road 1", [(0.0, 0.3), (1.0, 0.45)]),
                ("Road 2", [(0.35, 0.0), (0.45, 1.0)]),
                ("Road 3", [(0.0, 0.78), (0.55, 0.62)]),
                ("Road 4", [(0.7, 0.0), (0.95, 0.55)]),
            ] {
                k.add(kit::weight(part(name, WHOLE, vec![line(&points)]), 3.0));
            }
            k.add(fill(part("Pin", (Span::At(0.42, 8.0), Span::At(0.5, 10.0)), kit::pin(Bx::ALL)), "RGB(200,80,70)"));
        }
        "video" => {
            k.video("Video", WHOLE);
        }
        "video-player" => {
            k.video("Video", (s(0.0, 1.0), s(0.12, 1.0)));
            player_bar(k, (s(0.0, 1.0), s(0.0, 0.12)), false);
        }
        "webcam-window" => {
            k.add(fill(part("Picture", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(176,180,190)"));
            k.add(fill(part("Person", (s(0.3, 0.7), s(0.25, 0.85)), kit::person(Bx::ALL)), kit::SHADE));
            k.add(noline(fill(part("Bar", (s(0.25, 0.75), s(0.04, 0.2)), vec![rounded(2.0, true)]), kit::DARK)));
            for (n, (name, colour)) in [("Microphone", kit::PAPER), ("Camera", kit::PAPER), ("End call", "RGB(200,80,70)")].into_iter().enumerate() {
                let x = 0.38 + 0.12 * n as f64;
                k.add(noline(fill(part(name, (Span::At(x, 4.0), Span::At(0.12, 4.0)), vec![kit::disc()]), colour)));
            }
            k.add(fill(part("Own picture", (s(0.74, 0.96), s(0.66, 0.96)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
        }
        "mobile-camera" => camera(k),
        _ => k.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
    if !matches!(wf.kind(), "icon" | "charts" | "mobile-camera") {
        k.dimension();
    }
}

/// The figures `1:23` as strokes, in shares of a box 6.2 mm wide and 2.4 mm high: a time that no member holds as text (M4 of the players), so that nothing is typed over it.
fn time_strokes() -> Vec<Path> {
    // Each figure is drawn from its left edge in millimetres, then put in shares of the box.
    let stroke = |points: &[(f64, f64)]| line(&points.iter().map(|(x, y)| (x / 6.2, *y)).collect::<Vec<_>>());
    vec![
        // 1: a flag and an upright.
        stroke(&[(0.2, 0.76), (0.9, 1.0), (0.9, 0.0)]),
        // The colon: two short strokes.
        stroke(&[(2.1, 0.62), (2.1, 0.74)]),
        stroke(&[(2.1, 0.26), (2.1, 0.38)]),
        // 2.
        stroke(&[(2.8, 1.0), (4.2, 1.0), (4.2, 0.5), (2.8, 0.5), (2.8, 0.0), (4.2, 0.0)]),
        // 3: its outline and its middle bar.
        stroke(&[(4.8, 1.0), (6.2, 1.0), (6.2, 0.0), (4.8, 0.0)]),
        stroke(&[(4.8, 0.5), (6.2, 0.5)]),
    ]
}

/// A player's control bar: a play button, a track filled to its knob, and a volume mark; `alone` draws it as a rounded dark bar of its own (the audio player), with the time before the volume mark
/// (the audio player's M18; the video player's names none).
fn player_bar(k: &mut Kit, at: (Span, Span), alone: bool) {
    let (y0, y1) = match at.1 {
        Span::S(a, b) => (a, b),
        _ => (0.0, 1.0),
    };
    let bar = if alone { vec![rounded(2.0, true)] } else { vec![rect(0.0, 0.0, 1.0, 1.0)] };
    k.add(noline(fill(part("Bar", at, bar), kit::DARK)));
    let mid = (y0 + y1) / 2.0;
    let size = 4.0;
    k.add(noline(fill(part("Play", (Span::Start(2.0, size), Span::At(mid, size)), vec![kit::play(Bx::ALL)]), kit::PAPER)));
    // The track ends 12 mm before the end of the bar, or 17 mm where the time stands after it.
    let after = if alone { 17.0 } else { 12.0 };
    k.add(noline(fill(part("Track", (Span::In(9.0, after), Span::At(mid, 0.8)), vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(176,180,190)")));
    // The fill and the knob are measured on the track's own span, from 9 mm after the start to where the track ends.
    let played = 0.35;
    k.add(noline(fill(part("Progress", (Span::In(9.0, after), Span::At(mid, 0.8)), vec![rect(0.0, 0.0, played, 1.0)]), kit::PAPER)));
    if alone {
        k.add(part("Time", (Span::End(8.0, 6.2), Span::At(mid, 2.4)), time_strokes()).cell("LineColor", kit::cell_formula(kit::PAPER)));
    }
    k.add(noline(fill(part("Volume", (Span::End(2.0, size), Span::At(mid, size)), volume(size)), kit::PAPER)));
    let along = format!("{}+MAX({}-{},0)*{}", mm_member(9.0), kit::g("Width"), mm_member(9.0 + after), crate::stencil::number_text(played));
    let across = format!("{}*{}", kit::g("Height"), crate::stencil::number_text(mid));
    let knob = Member { frame: Some([along, across, mm_member(2.4), mm_member(2.4)]), ..part("Knob", WHOLE, vec![kit::disc()]) };
    k.add(noline(fill(knob, kit::PAPER)));
    let _ = (Member::new, fill_when, Style::TEXT);
}

/// The speaker of a player's bar, `size` mm square: its wave is a line and its own line is off, so the wave is a band in the member's fill.
fn volume(size: f64) -> Vec<Path> {
    let side = size / 25.4;
    let mut paths = kit::speaker(Bx::ALL);
    if let Some(wave) = paths.pop() {
        paths.extend(banded(&[wave], (side, side), side * 0.09, Ends::Round));
    }
    paths
}

/// The mobile camera: a dark screen with a frame mark, a shutter button and a switch mark; Video Call shows the other person's picture with an end-call button and one's own picture in
/// a corner.
fn camera(k: &mut Kit) {
    let video = "Sheet.5!User.Mode<>1";
    let still = "Sheet.5!User.Mode=1";
    k.add(fill(part("Screen", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(64,68,78)"));
    k.add(hide(
        part("Focus", (s(0.3, 0.7), s(0.4, 0.66)), vec![line(&[(0.0, 0.2), (0.0, 0.0), (0.2, 0.0)]), line(&[(0.8, 1.0), (1.0, 1.0), (1.0, 0.8)])])
            .cell("LineColor", kit::cell_formula(kit::PAPER)),
        still,
    ));
    k.add(hide(noline(fill(part("Shutter", (Span::At(0.5, 14.0), Span::Start(5.0, 14.0)), vec![kit::disc()]), kit::PAPER)), still));
    k.add(hide(
        part("Switch", (Span::End(8.0, 8.0), Span::Start(8.0, 8.0)), kit::camera(Bx::ALL)).cell("LineColor", kit::cell_formula(kit::PAPER)),
        still,
    ));
    k.add(hide(fill(part("Gallery", (Span::Start(8.0, 9.0), Span::Start(7.5, 9.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE), still));
    k.add(hide(fill(part("Caller", (s(0.25, 0.75), s(0.4, 0.75)), kit::person(Bx::ALL)), kit::SHADE), video));
    k.add(hide(fill(part("Own picture", (Span::End(4.0, 22.0), Span::End(4.0, 32.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE), video));
    k.add(hide(noline(fill(part("End call", (Span::At(0.5, 14.0), Span::Start(5.0, 14.0)), vec![kit::disc()]), "RGB(200,80,70)")), video));
    k.add(hide(noline(fill(part("Mute", (Span::At(0.25, 10.0), Span::Start(7.0, 10.0)), vec![kit::disc()]), kit::SHADE)), video));
    k.add(hide(noline(fill(part("Speaker", (Span::At(0.75, 10.0), Span::Start(7.0, 10.0)), vec![kit::disc()]), kit::SHADE)), video));
}
