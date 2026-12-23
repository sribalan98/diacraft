//! **The steps** (S-R4, M18): ribbons, banners, arrow cards, right-angled treads, chained blocks,
//! bricks, a can, a frame block, a square with a shadow and two isometric blocks, alone and in sets.
//!
//! * M18, ours: each master is a group of members filled with the theme's accent and tints of it, drawn from the spec's words; a set is
//!   the single form two or three times, numbered 1 to 3.
//! * S-R4: a step's number shows `0` on drop (`00` where the reference shows two digits), and its words are a short hint of DiaCraft's
//!   own ([`HINT`]), never the reference's sentence. The group's words go to its last member, the step's text.
//! * H086: Isometric Block and Smart Isometric Block, top H1 → control + members: the handle at the
//!   right edge sets where the side faces end and the top face starts; the faces read it.
//! * The square block's Automatic Shadow and Manual Shadow items: what they do is not known, and they stay greyed (Automatic checked on drop).

use super::kit::{self, GROUP, Look};
use crate::stencil::family_general::figure::{E, Facts, Member, Path, Pen, f, h, w};
use crate::stencil::meta::ActionRow;

/// The words of a step's text on drop.
pub(super) const HINT: &str = "Describe this step";

/// The square block's two shadow items (M11): greyed, their effect not known; Automatic Shadow checked on drop.
pub(crate) static SHADOW_ACTIONS: [ActionRow; 2] =
    [ActionRow::new("AutomaticShadow", "Automatic Shadow").checked(), ActionRow::new("ManualShadow", "Manual Shadow")];

const WHOLE: Frame = (0.0, 0.0, 1.0, 1.0);

/// The numbers of a set's steps, and of a single step.
const NUMBERS: [&str; 3] = ["1", "2", "3"];

/// A box in shares of the group: left, bottom, right and top.
type Frame = (f64, f64, f64, f64);

/// The part `(x0, y0, x1, y1)` of the box `outer`, both in shares of the group.
fn sub(outer: Frame, (x0, y0, x1, y1): Frame) -> Frame {
    let (ox, oy, ow, oh) = (outer.0, outer.1, outer.2 - outer.0, outer.3 - outer.1);
    (kit::tidy(ox + x0 * ow), kit::tidy(oy + y0 * oh), kit::tidy(ox + x1 * ow), kit::tidy(oy + y1 * oh))
}

fn dark() -> String {
    format!("SHADE({},30)", kit::highlight())
}

fn mid() -> String {
    kit::tint(1, 40)
}

/// A filled member over `frame` of the group.
fn paint(name: &'static str, frame: Frame, paths: Vec<Path>, colour: &str) -> Member {
    kit::painted(name, frame, paths, colour)
}

/// A member over `frame` that paints nothing and shows `text`.
fn text(name: &'static str, frame: Frame, text: &'static str, pt: f64) -> Member {
    kit::words(kit::part(name, frame, vec![kit::unpainted()]), text, pt)
}

/// A ribbon over `frame`: its folded end under the number square at the left, and the band with the step's words.
fn ribbon(pen: &mut Pen, frame: Frame, number: &'static str, pt: f64) {
    pen.member(paint("Fold", sub(frame, (0.0, 0.0, 0.21, 0.25)), vec![kit::poly(&[(0.0, 1.0), (1.0, 0.0), (1.0, 1.0)])], &dark()));
    pen.member(kit::words(paint("Number", sub(frame, (0.0, 0.25, 0.21, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()), number, pt));
    pen.member(kit::words(paint("Band", sub(frame, (0.21, 0.25, 1.0, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &mid()), HINT, pt));
}

/// A banner over `frame`: a cap with the number and a body with a swallowtail foot and the step's words.
fn banner(pen: &mut Pen, frame: Frame, number: &'static str, pt: f64) {
    pen.member(kit::words(paint("Cap", sub(frame, (0.0, 0.79, 1.0, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()), number, pt));
    let body = kit::poly(&[(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.5, 0.12), (0.0, 0.0)]);
    pen.member(kit::words(paint("Banner", sub(frame, (0.0, 0.0, 1.0, 0.79)), vec![body], &mid()), HINT, pt));
}

/// An arrow card over `frame`: a pointed tab at the right with the number, and the card with the step's words.
fn arrow_card(pen: &mut Pen, frame: Frame, number: &'static str, pt: f64) {
    let tab = kit::poly(&[(0.0, 0.0), (0.68, 0.0), (1.0, 0.5), (0.68, 1.0), (0.0, 1.0)]);
    pen.member(kit::words(paint("Tab", sub(frame, (0.62, 0.0, 1.0, 1.0)), vec![tab], &kit::highlight()), number, pt));
    pen.member(kit::words(paint("Card", sub(frame, (0.0, 0.0, 0.66, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::light()), HINT, pt));
}

/// A right-angled tread over `frame`: a riser and a tread round a corner square with the number, and the step's words in the angle.
fn right_angle(pen: &mut Pen, frame: Frame, number: &'static str, pt: f64) {
    pen.member(paint("Riser", sub(frame, (0.0, 0.35, 0.35, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &mid()));
    pen.member(paint("Tread", sub(frame, (0.35, 0.0, 1.0, 0.35)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &mid()));
    pen.member(kit::words(paint("Corner", sub(frame, (0.0, 0.0, 0.35, 0.35)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()), number, pt));
    pen.member(text("Text", sub(frame, (0.38, 0.38, 1.0, 1.0)), HINT, pt));
}

/// A rounded block over `frame` with the number.
fn block(pen: &mut Pen, frame: Frame, number: &'static str, pt: f64) {
    let shape = crate::stencil::family_business_visual::kit::rounded(0.0, 0.0, 1.0, 1.0, 0.12);
    pen.member(kit::words(paint("Block", frame, vec![shape], &kit::highlight()), number, pt));
}

/// A chain link over `frame`: two rings that hold each other, upright or level.
fn link(pen: &mut Pen, frame: Frame, upright: bool) {
    let (a, b) = if upright { ((0.15, 0.0, 0.85, 0.6), (0.15, 0.4, 0.85, 1.0)) } else { ((0.0, 0.15, 0.6, 0.85), (0.4, 0.15, 1.0, 0.85)) };
    let ring = |r: Frame| crate::stencil::family_business_visual::kit::oval(r.0, r.1, r.2, r.3).open();
    let member = kit::part("Link", frame, vec![ring(a), ring(b)]).cell("LineColor", diacraft_doc::Cell::with_formula(&dark(), None));
    pen.member(member.cell("LineWeight", kit::points(3.0)));
}

/// A text panel over `frame` with the step's words.
fn panel(pen: &mut Pen, frame: Frame, pt: f64) {
    pen.member(kit::words(paint("Text", frame, vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::light()), HINT, pt));
}

/// The studs on top of a brick, as paths in the brick's own box (its top `top` of its height).
fn studs(count: usize, top: f64) -> Vec<Path> {
    (0..count)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a few studs")]
            let (k, n) = (k as f64, count as f64);
            let x0 = kit::tidy((k + 0.2) / n);
            kit::rect(x0, 1.0 - top, kit::tidy(x0 + 0.6 / n), 1.0)
        })
        .collect()
}

/// A studded brick over `frame`, its body below its studs, with the number where `number` gives one.
fn brick(pen: &mut Pen, frame: Frame, number: Option<&'static str>, studs_across: usize, pt: f64) {
    let mut paths = vec![kit::rect(0.0, 0.0, 1.0, 0.86)];
    paths.extend(studs(studs_across, 0.14));
    let member = paint("Brick", frame, paths, &kit::highlight());
    pen.member(match number {
        Some(n) => kit::words(member, n, pt),
        None => member,
    });
}

/// A brick with a caption beside it.
fn brick_with_caption(pen: &mut Pen, frame: Frame, number: Option<&'static str>, split: f64, pt: f64) {
    brick(pen, sub(frame, (0.0, 0.0, split, 1.0)), number, 2, pt);
    panel(pen, sub(frame, (split + 0.03, 0.15, 1.0, 0.75)), pt);
}

/// An isometric block over the whole box: a top face, a left face and a right face, the side faces ending where the handle says.
fn isometric(pen: &mut Pen, look: &mut Look, shaded: bool) {
    look.user("Edge", "MAX(0.55,MIN(0.95,Controls.Row_1.Y/Height))");
    let s = format!("{GROUP}!User.Edge");
    let at = |share: &str| f(format!("Height*({share})"));
    let (a, c) = (format!("(1-{s})"), format!("(2*{s}-1)"));
    let top = Path::polygon(vec![(w(0.0), at(&s)), (w(0.5), at(&c)), (w(1.0), at(&s)), (w(0.5), h(1.0))]);
    let left = Path::polygon(vec![(w(0.0), at(&a)), (w(0.5), E::N(0.0)), (w(0.5), at(&c)), (w(0.0), at(&s))]);
    let right = Path::polygon(vec![(w(0.5), E::N(0.0)), (w(1.0), at(&a)), (w(1.0), at(&s)), (w(0.5), at(&c))]);
    let (side_l, side_r) =
        if shaded { (format!("SHADE({},20)", kit::highlight()), format!("SHADE({},40)", kit::highlight())) } else { (kit::highlight(), mid()) };
    pen.member(paint("Top", WHOLE, vec![top], &kit::light()));
    pen.member(paint("Left", WHOLE, vec![left], &side_l));
    pen.member(paint("Right", WHOLE, vec![right], &side_r));
}

/// The margins of a master whose text field states 0 pt (M6), on the shape and on the member that holds words.
fn no_margins(pen: &mut Pen) {
    for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        pen.number(side, 0.0);
        pen.members = std::mem::take(&mut pen.members).into_iter().map(|m| m.cell(side, kit::points(0.0))).collect();
    }
}

/// Draws a step master.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    look.no_words_member = true;
    let pt = look.text_pt;
    let three = |k: usize| NUMBERS.get(k).copied().unwrap_or("3");
    match facts.id.strip_prefix("step-infographic.").unwrap_or("") {
        "ribbon-step" => ribbon(pen, WHOLE, "0", pt),
        "3-set-ribbon-step" => {
            for k in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three steps")]
                let x = k as f64 * 0.306;
                ribbon(pen, (kit::tidy(x), kit::tidy(0.557 - x * 0.91), kit::tidy(x + 0.388), kit::tidy(1.0 - x * 0.91)), three(k), pt);
            }
        }
        "banner-step" => banner(pen, WHOLE, "00", pt),
        "3-set-banner-step" => {
            for k in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three steps")]
                let (x, tall) = (k as f64 * 0.34, 0.6 + k as f64 * 0.2);
                banner(pen, (kit::tidy(x), kit::tidy(1.0 - tall), kit::tidy(x + 0.32), 1.0), three(k), pt);
            }
        }
        "arrow-card-step" => arrow_card(pen, WHOLE, "0", pt),
        "3-set-arrow-card-step" => {
            for k in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three steps")]
                let at = k as f64;
                arrow_card(
                    pen,
                    (kit::tidy(at * 0.122), kit::tidy(1.0 - (at + 1.0) * 0.333), kit::tidy(at * 0.122 + 0.756), kit::tidy(1.0 - at * 0.333 - 0.022)),
                    three(k),
                    pt,
                );
            }
        }
        "right-angled-step" => right_angle(pen, WHOLE, "0", pt),
        "2-set-right-angled-step" => {
            right_angle(pen, (0.0, 0.0, 0.605, 0.5), "1", pt);
            right_angle(pen, (0.395, 0.5, 1.0, 1.0), "2", pt);
        }
        "vertical-chain-block" => {
            block(pen, (0.0, 0.3, 0.46, 1.0), "0", pt);
            link(pen, (0.15, 0.0, 0.31, 0.36), true);
            panel(pen, (0.5, 0.45, 1.0, 0.88), pt);
        }
        "2-set-vertical-chain-block" => {
            block(pen, (0.0, 0.56, 0.47, 1.0), "1", pt);
            block(pen, (0.0, 0.0, 0.47, 0.44), "2", pt);
            link(pen, (0.15, 0.38, 0.32, 0.62), true);
            panel(pen, (0.51, 0.62, 1.0, 0.94), pt);
            panel(pen, (0.51, 0.06, 1.0, 0.38), pt);
        }
        "horizontal-chain-block" => {
            block(pen, (0.0, 0.38, 0.72, 1.0), "0", pt);
            link(pen, (0.66, 0.6, 1.0, 0.8), false);
            panel(pen, (0.0, 0.0, 0.72, 0.34), pt);
        }
        "2-set-horizontal-chain-block" => {
            block(pen, (0.0, 0.4, 0.42, 1.0), "1", pt);
            block(pen, (0.58, 0.4, 1.0, 1.0), "2", pt);
            link(pen, (0.38, 0.62, 0.62, 0.8), false);
            panel(pen, (0.0, 0.0, 0.42, 0.34), pt);
            panel(pen, (0.58, 0.0, 1.0, 0.34), pt);
        }
        "numbered-brick-step-with-caption" => brick_with_caption(pen, WHOLE, Some("0"), 0.342, pt),
        "3-set-numbered-brick-step-with-caption" => {
            for k in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three steps")]
                let at = k as f64;
                brick_with_caption(
                    pen,
                    (kit::tidy(at * 0.203), kit::tidy(at * 0.2605), kit::tidy(at * 0.203 + 0.594), kit::tidy(at * 0.2605 + 0.479)),
                    Some(three(k)),
                    0.342,
                    pt,
                );
            }
        }
        "brick-step-with-caption" => brick_with_caption(pen, WHOLE, None, 0.495, pt),
        "3-set-brick-step-with-caption" => {
            for k in 0..3 {
                let at = k as f64;
                brick_with_caption(
                    pen,
                    (kit::tidy(at * 0.2155), kit::tidy(1.0 - (at + 1.0) / 3.0), kit::tidy(at * 0.2155 + 0.569), kit::tidy(1.0 - at / 3.0)),
                    None,
                    0.495,
                    pt,
                );
            }
        }
        "numbered-brick-step" => {
            brick(pen, WHOLE, Some("0"), 2, pt);
            no_margins(pen);
        }
        "3-set-numbered-brick-step" => {
            for k in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three steps")]
                let at = k as f64;
                brick(pen, (kit::tidy(at * 0.336), 0.0, kit::tidy(at * 0.336 + 0.328), kit::tidy(0.6 + at * 0.2)), Some(three(k)), 2, pt);
            }
        }
        "brick-block" => {
            pen.member(paint("Front", (0.0, 0.0, 0.75, 0.7), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()));
            pen.member(paint("Side", (0.75, 0.0, 1.0, 1.0), vec![kit::poly(&[(0.0, 0.0), (1.0, 0.3), (1.0, 1.0), (0.0, 0.7)])], &dark()));
            let mut top = vec![kit::poly(&[(0.0, 0.0), (0.75, 0.0), (1.0, 1.0), (0.25, 1.0)])];
            for (x, y) in [(0.2, 0.15), (0.5, 0.15), (0.35, 0.55), (0.65, 0.55)] {
                top.push(crate::stencil::family_business_visual::kit::oval(x, y, x + 0.18, y + 0.3).open());
            }
            pen.member(paint("Top", (0.0, 0.7, 1.0, 1.0), top, &mid()));
        }
        "smart-can" => {
            let ratio = f("Width*0.5/(Height*0.11)");
            let body = Path::from(w(0.0), h(0.89))
                .line(w(0.0), h(0.11))
                .arc((w(1.0), h(0.11)), (w(0.5), h(0.0)), ratio)
                .line(w(1.0), h(0.89))
                .line(w(0.0), h(0.89));
            pen.member(paint("Body", WHOLE, vec![body], &kit::highlight()));
            pen.member(paint("Lid", (0.0, 0.78, 1.0, 1.0), vec![crate::stencil::family_business_visual::kit::oval(0.0, 0.0, 1.0, 1.0)], &mid()));
        }
        "frame-block" => {
            pen.member(paint("Frame", (0.0, 0.0, 1.0, 0.91), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()));
            pen.member(text("Heading", (0.0, 0.72, 1.0, 0.91), "Heading", pt));
            pen.member(kit::words(paint("Number", (0.34, 0.91, 0.66, 1.0), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &dark()), "00", pt));
            pen.member(kit::words(paint("Text", (0.07, 0.07, 0.93, 0.7), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::light()), HINT, pt));
        }
        "smart-square-block" => {
            let shadow = kit::poly(&[(0.6, 0.0), (1.0, 0.0), (1.0, 0.4), (0.6, 1.0), (0.0, 1.0), (0.0, 0.6)]);
            pen.member(paint("Shadow", WHOLE, vec![shadow], &kit::tint(1, 80)));
            pen.member(paint("Square", (0.0, 0.4, 0.6, 1.0), vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::highlight()));
            look.no_words_member = false;
            look.locked = false;
        }
        "isometric-block" => {
            isometric(pen, look, false);
            no_margins(pen);
        }
        "smart-isometric-block" => {
            isometric(pen, look, true);
            no_margins(pen);
        }
        _ => {}
    }
}
