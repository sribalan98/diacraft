//! Kani harnesses of the sizes of the Text styles: the square a picture is drawn in ([`picture_side`]), the room a style keeps round its words
//! ([`room`]), and that no style but a Heading stands above or below its place ([`lift`]).
//!
//! **Not proved here:** that [`picture_side`] is finite for every finite number of points. It is not: from about 1.87e306 points the product in `line_of` is infinite.
//! Its one caller holds the points to 1 to 200 (`settings::points`), and below 1e300 it is proved finite here; the harness that finds the infinity is kept apart, as a
//! finding.
//!
//! **Out of reach:** the move of a Heading itself, what its Vertical Offset says (`step`, through `settings::choice`). One harness with the style's name and the word
//! both picked from lists ran past 600 s. Its smaller form, one harness per name with the word still picked from [`WORDS`], verifies every other name in 8 to 17 s,
//! but for Heading 1 it ran past 600 s alone, and for Heading 2 and 3 it ran CBMC out of memory. A harness per Heading and word is the next form to try.

use super::icons::Icon;
use super::{Style, UP, lift, picture_side, room};
use crate::draw::data_graphic::definition::{ColoringMethod, Item, ItemType, Position};

/// The move of an item of the style `$name` for every Vertical Offset word of [`WORDS`] and for none: what the word says when `$heading`, else none. So the move is always
/// 0 or one step either way, and only a Heading moves.
macro_rules! only_a_heading_moves {
    ($($harness:ident: $name:literal, $heading:literal;)*) => {$(
        #[kani::proof]
        #[kani::unwind(20)]
        fn $harness() {
            let w: usize = kani::any();
            kani::assume(w <= WORDS.len());
            let (word, said) = WORDS.get(w).map_or((None, 0.0), |(text, by)| (Some(*text), *by));
            let lifted = lift(&item($name, word));
            assert!(lifted == if $heading { said } else { 0.0 });
            assert!((lifted == 0.0) | (lifted == 1.0) | (lifted == -1.0));
            kani::cover!(word.is_none(), "no Vertical Offset");
            kani::cover!(said != 0.0, "a word that says Up or Down");
        }
    )*};
}

only_a_heading_moves! {
    a_bubble_callout_never_moves_up_or_down: "Bubble callout", false;
    a_circle_callout_never_moves_up_or_down: "Circle callout", false;
    a_currency_callout_never_moves_up_or_down: "Currency callout", false;
    a_date_callout_never_moves_up_or_down: "Date callout", false;
    a_dollar_callout_never_moves_up_or_down: "Dollar callout", false;
    an_email_callout_never_moves_up_or_down: "Email callout", false;
    a_euro_callout_never_moves_up_or_down: "Euro callout", false;
    icon_callout_1_never_moves_up_or_down: "Icon callout 1", false;
    icon_callout_2_never_moves_up_or_down: "Icon callout 2", false;
    icon_callout_3_never_moves_up_or_down: "Icon callout 3", false;
    icon_callout_4_never_moves_up_or_down: "Icon callout 4", false;
    a_location_callout_never_moves_up_or_down: "Location callout", false;
    a_mobile_callout_never_moves_up_or_down: "Mobile callout", false;
    an_oval_callout_never_moves_up_or_down: "Oval callout", false;
    a_phone_callout_never_moves_up_or_down: "Phone callout", false;
    text_callout_2_never_moves_up_or_down: "Text callout 2", false;
    text_callout_3_never_moves_up_or_down: "Text callout 3", false;
    a_time_callout_never_moves_up_or_down: "Time callout", false;
    a_triangle_callout_never_moves_up_or_down: "Triangle callout", false;
    a_value_label_never_moves_up_or_down: "Value label", false;
    the_text_callout_never_moves_up_or_down: "Text callout", false;
    a_heading_4_is_no_heading_and_never_moves: "Heading 4", false;
    a_heading_in_small_letters_is_no_heading_and_never_moves: "heading 1", false;
}

/// Every style but the Headings, whose number [`any_style`] leaves free.
const STYLES: [Style; 20] = [
    Style::Picture(Icon::Mobile),
    Style::Picture(Icon::Email),
    Style::Picture(Icon::Phone),
    Style::Picture(Icon::Pin),
    Style::Picture(Icon::Dollar),
    Style::Picture(Icon::Euro),
    Style::Picture(Icon::Date),
    Style::Picture(Icon::Currency),
    Style::Picture(Icon::Clock),
    Style::Picture(Icon::Dot),
    Style::Picture(Icon::Square),
    Style::Picture(Icon::Diamond),
    Style::Picture(Icon::Star),
    Style::Marked,
    Style::Tinted,
    Style::Pill,
    Style::Bubble,
    Style::Oval,
    Style::Circle,
    Style::Triangle,
];

/// What a Vertical Offset may say, with how many steps it moves a Heading: the three choices in any letter case and with blanks round them, a word that is none of them, and
/// nothing.
const WORDS: [(&str, f64); 7] = [("Up", 1.0), ("up", 1.0), (" DOWN ", -1.0), ("Down", -1.0), ("None", 0.0), ("Sideways", 0.0), ("", 0.0)];

/// Any style: one of [`STYLES`], or a Heading of any number.
fn any_style() -> Style {
    let pick: usize = kani::any();
    kani::assume(pick <= STYLES.len());
    STYLES.get(pick).copied().unwrap_or(Style::Heading(kani::any()))
}

/// Whether a length of room is one a drawing can use: a number, not infinite, and not below 0.
fn usable(length: f64) -> bool {
    length.is_finite() & (length >= 0.0)
}

/// The square of a picture is at least 14 units across for **every** number of points, NaN and the infinities included: it is never NaN.
#[kani::proof]
fn a_picture_is_never_less_than_fourteen_units_across() {
    let points: f64 = kani::any();
    let side = picture_side(points);
    assert!(side >= 14.0);
    kani::cover!(points.is_nan(), "no number of points");
    kani::cover!(side > 14.0, "a picture larger than the least");
}

/// The square of a picture is finite for every number of points up to 1e300 either way, and for the 1 to 200 points its setting can say it is at most 337 units across.
#[kani::proof]
fn a_picture_of_every_size_a_setting_gives_is_finite() {
    let points: f64 = kani::any();
    kani::assume(points.abs() <= 1.0e300);
    let side = picture_side(points);
    assert!(side.is_finite());
    if (1.0..=200.0).contains(&points) {
        assert!(side <= 337.0);
    }
    kani::cover!(points == 200.0, "the largest size a setting gives");
    kani::cover!(points > 1.0e299, "a size far past any setting");
}

/// The room every style keeps round its words is finite and not below 0 on every side, for every finite width and picture side that are not below 0.
#[kani::proof]
fn the_room_round_the_words_is_finite_and_never_below_zero() {
    let style = any_style();
    let width: f64 = kani::any();
    let side: f64 = kani::any();
    kani::assume(usable(width) & usable(side));
    let kept = room(style, width, side);
    assert!(usable(kept.left));
    assert!(usable(kept.top));
    assert!(usable(kept.right));
    assert!(usable(kept.foot));
    kani::cover!(matches!(style, Style::Picture(_)) & (side == f64::MAX), "a picture as wide as a number can be");
    kani::cover!((style == Style::Oval) & (width > 1.0e300), "a very wide oval");
    kani::cover!(matches!(style, Style::Heading(4..)), "a Heading numbered past 3");
}

/// A Text item of the style `style`, whose Vertical Offset says `word`, or which has no Vertical Offset.
fn item(style: &str, word: Option<&str>) -> Item {
    Item {
        kind: ItemType::Text,
        field: String::new(),
        style: style.to_owned(),
        details: word.map(|w| vec![(UP.caption.to_owned(), w.to_owned())]).unwrap_or_default(),
        rules: Vec::new(),
        coloring: ColoringMethod::Unique,
        assignments: Vec::new(),
        other_assignments: Vec::new(),
        use_default_position: true,
        position: Position::default(),
        tag: String::new(),
        number: 0,
    }
}
