//! Kani proof harnesses for the byte code of the `.odg` reader and writer: what a picture, a text and a read cost; a text's turn; the box of a shape's glue
//! points; a group's entry; units as read; a font size; a negative length; the forms of a fill; a comment's room; a member's move (`docs/proofs.md`).
//!
//! **Not proved here** (maps and sets, text searches, strings, `format!`, self-holding drops: the traps of `docs/proofs.md`): `Glue::parse`,
//! `plain_field_text`, `pair_refreshed`, `land`, `refreshed_field`, `zero_of`, `refused_property`, `Namer::give`, `places_of`, `markup_links`,
//! `shadow_blur_op`, `GradientKey::valid`, `of_name`, `comments::finish`, `Comments::apply_threads`, `entry_name_ok`, `vsdx_part_name_ok`,
//! `native_part_name_ok`, `is_macro_part`, `media_for_blob`, the carried entries' caps, `is_carrier`, `drop_crossing`, `field_element`, `match_held`,
//! `cover_limit`, `list_limit`, `Builder::chars`, `Spaces::shown`, `Pfx::attr`, `attr_ns`, `walked`, `container_of`, `compound_class`, `resolve`,
//! `held::attribute`, `Walk::object` and `quadratic_controls`. The unit tests hold them.

use diacraft_container::xml::El;

use crate::ext::body::{base64_decoded, picture_bytes};

macro_rules! charged_no_less_than_it_decodes_to {
    ($($name:ident: $n:literal, $unwind:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind($unwind)] // two more than the characters: the decoder's loop holds the loop that skips blanks, and each is unrolled inside the other
            fn $name() {
                let decoded = charged_no_less_than_it_decodes_to::<$n>();
                kani::cover!(decoded.is_some_and(|len| len as u64 == picture_bytes($n)), "a text that decodes to the whole charge");
                kani::cover!(decoded.is_none(), "a text that is no base64");
            }
        )*
    };
}

charged_no_less_than_it_decodes_to! {
    a_blob_of_one_character_is_charged_no_less_than_it_decodes_to: 1, 3,
    a_blob_of_two_characters_is_charged_no_less_than_it_decodes_to: 2, 4,
    a_blob_of_three_characters_is_charged_no_less_than_it_decodes_to: 3, 5,
    a_blob_of_four_characters_is_charged_no_less_than_it_decodes_to: 4, 6,
}

/// One character of each kind `base64_decoded` tells apart: a character of the alphabet, the padding, a blank, and one that is none of them.
const KINDS: &[u8; 4] = b"A= !";

/// `read_pictures` charges a blob to the budget of pictures **before** its text is decoded ("as the bytes it decodes to"): for **every** text of `N` characters, what
/// `base64_decoded` makes of it is never more than the charge for its length (`picture_bytes`). Two-sided: a text of `N` characters of the alphabet decodes to exactly the
/// charge, so a charge that is too high fails too. → how many bytes the text decoded to, for the harness's covers.
///
/// **Every text, by its kinds of character.** How many bytes the decoder makes, and whether it makes any, depends only on the kind of each character: one of the 64 of the
/// alphabet (which of them sets the bytes' values and not their number), the padding `=`, a blank (skipped), or anything else (no bytes at all, a character that is not ASCII
/// included, and it is at least one byte of the text). So a text of one character of each kind ([`KINDS`]) in each place stands for every text of that length. **One harness
/// for each length, one to four** (five takes 124 s alone, 171 s in `cargo xtask kani` at load 28, and times out at 300 s at load about 45; six
/// and seven run out of 20 GB beside the others; the unit test
/// `every_text_of_up_to_eight_characters_is_charged_no_less_than_it_decodes_to` takes every text of up to eight by its kinds): CBMC unrolls the loop that skips blanks inside
/// the decoder's own loop, each to the bound, so the program grows with the square of the bound; a symbolic length, or a bound of ten for one character, took 218 s and more.
fn charged_no_less_than_it_decodes_to<const N: usize>() -> Option<usize> {
    let kinds: [u8; N] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < KINDS.len()));
    let raw: [u8; N] = kinds.map(|k| KINDS[usize::from(k)]);
    let decoded = std::str::from_utf8(&raw).ok().and_then(base64_decoded).map(|bytes| bytes.len());
    if let Some(len) = decoded {
        assert!(len as u64 <= picture_bytes(N));
    }
    let full = std::str::from_utf8(&[b'A'; N]).ok().and_then(base64_decoded);
    assert!(full.map(|bytes| bytes.len() as u64) == Some(picture_bytes(N)));
    decoded
}

// --- A text's turn ---

/// `text_turn_beside_flips` with no vertical flip, for **every** turn the file gives the text (NaN and the infinities included): the model's text turn is the
/// file's number itself, to the last bit, with no flip at all, and minus it beside a horizontal flip. **With a vertical flip it is not proved**: the half turn more is folded
/// into (-180, 180] through `rem_euclid`, and Kani's model of the float remainder is not bounded by the divisor (`docs/proofs.md`, "What Kani models"); the unit tests hold it.
#[kani::proof]
fn a_texts_turn_beside_no_vertical_flip_is_the_files_or_its_mirror() {
    use crate::read::text_turn_beside_flips;
    let (file, flip_x): (f64, bool) = (kani::any(), kani::any());
    let turn = text_turn_beside_flips(file, flip_x, false);
    let expected = if flip_x { (-file).to_bits() } else { file.to_bits() };
    assert!(turn.to_bits() == expected);
}

// --- The box of a shape's glue points ---

/// `glue_box` (the box LibreOffice measures a shape's glue points in) for **every** kind of shape the reader tells apart and every `draw:kind` of up to four
/// characters of `ful` and another letter, or none: a frame's box for a custom shape, a rectangle and a frame (a text box, a picture) whatever the kind says; a whole ellipse's own box
/// for an ellipse and a circle exactly when the kind says none or `full`; the box of its two ends for a line; and the shape's own frame for every other kind and every other ellipse.
#[kani::proof]
#[kani::unwind(6)]
fn a_shapes_glue_points_are_measured_in_the_box_of_its_kind() {
    use crate::read::{Boxed, Kindof, glue_box};
    const KIND_LETTERS: &[u8; 4] = b"fulx";
    let pick: u8 = kani::any();
    let kind = match pick {
        0 => Kindof::Rect,
        1 => Kindof::Ellipse,
        2 => Kindof::Circle,
        3 => Kindof::Line,
        4 => Kindof::Polyline,
        5 => Kindof::Polygon,
        6 => Kindof::Path,
        7 => Kindof::RegularPolygon,
        8 => Kindof::Frame,
        9 => Kindof::Custom,
        10 => Kindof::Connector,
        11 => Kindof::Group,
        12 => Kindof::Object("measure"),
        _ => Kindof::Kept("kept"),
    };
    let kinds: [u8; 4] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < KIND_LETTERS.len()));
    let raw: [u8; 4] = kinds.map(|k| KIND_LETTERS[usize::from(k)]);
    let len: usize = kani::any();
    kani::assume(len <= 4);
    let given: bool = kani::any();
    let word = raw.get(..len).unwrap_or(&[]);
    let ellipse_kind = given.then(|| std::str::from_utf8(word).unwrap_or("x"));
    let got = glue_box(kind, ellipse_kind);
    let whole = !given || word == b"full";
    let measured = match kind {
        Kindof::Custom | Kindof::Rect | Kindof::Frame => matches!(got, Boxed::Frame),
        Kindof::Ellipse | Kindof::Circle => matches!(got, Boxed::Ellipse) == whole && matches!(got, Boxed::Ellipse | Boxed::Own),
        Kindof::Line => matches!(got, Boxed::Line),
        _ => matches!(got, Boxed::Own),
    };
    assert!(measured);
    kani::cover!(matches!(kind, Kindof::Circle) & given & whole, "a circle whose kind says full");
    kani::cover!(matches!(kind, Kindof::Ellipse) & !whole, "an ellipse cut to a section, an arc or a cut");
}

// --- The law of the memory tests, what a read cost, a group's entry, the units of a length and the cost of a text ---

/// `read::cost::held`, `slot` and `priced` (what the law of the memory tests holds a kind to, and the items that pay for it a quarter above) for **every** size: an allocation
/// is its bytes, an eighth of them and 24; an entry of a list that doubles is twice its size and an eighth of that; and the items of 64 bytes that pay for a need are the least whose
/// bytes are at least the need and a quarter of it. Each exactly, the largest number where the sum passes it (they saturate and never wrap), and each monotone (a second size, beside
/// it). The quotients are by eight, four and sixty-four, which are shifts.
#[kani::proof]
fn the_law_holds_a_kind_to_its_bytes_an_eighth_and_twenty_four_and_the_items_that_pay_for_it_are_a_quarter_above() {
    use crate::read::ITEM_BYTES;
    use crate::read::cost::{held, priced, slot};
    let (n, m): (usize, usize) = (kani::any(), kani::any());
    let most = usize::MAX as u128;
    let wide = n as u128;
    assert!(held(n) as u128 == (wide + wide / 8 + 24).min(most));
    assert!(slot(n) as u128 == (2 * wide + 2 * wide / 8).min(most));
    let need = (wide + wide / 4).min(most);
    let paid = priced(n) as u128 * ITEM_BYTES as u128;
    assert!(ITEM_BYTES == 64 && paid >= need && paid < need + 64);
    if n <= m {
        assert!(held(n) <= held(m) && slot(n) <= slot(m) && priced(n) <= priced(m));
    }
    kani::cover!((paid == need) & (n > 0), "a need a quarter above which is whole items");
    kani::cover!((held(n) == usize::MAX) & (slot(n) == usize::MAX), "a size past what the law can say");
}

/// `index::ReadCost` (what the read that made a model cost, in the units of a save's estimate) for **every** count: the model is its items at [`crate::index::ITEM_BYTES`]
/// (64) and its pictures; what a read holds beside it is its tree at [`crate::index::TREE_NODE_BYTES`] an item and the parts it inflated; and a save's peak is the model twice and
/// the read beside it. Each exactly, the largest number where it passes it: nothing wraps to a small estimate.
#[kani::proof]
fn a_reads_cost_is_its_items_at_sixty_four_bytes_and_its_pictures_and_a_save_holds_it_twice_beside_the_read() {
    use crate::index::{ITEM_BYTES, ReadCost, TREE_NODE_BYTES};
    let cost = ReadCost { items: kani::any(), media_bytes: kani::any(), tree_nodes: kani::any(), inflated_bytes: kani::any(), ..ReadCost::default() };
    let most = u128::from(u64::MAX);
    let model = (u128::from(cost.items) * u128::from(ITEM_BYTES) + u128::from(cost.media_bytes)).min(most);
    let transient = (u128::from(cost.tree_nodes) * u128::from(TREE_NODE_BYTES) + u128::from(cost.inflated_bytes)).min(most);
    assert!(ITEM_BYTES == 64);
    assert!(u128::from(cost.model_bytes()) == model && u128::from(cost.transient_bytes()) == transient);
    assert!(u128::from(cost.save_bytes()) == (2 * model + transient).min(most));
    kani::cover!((model < most) & (2 * model + transient > most), "a save whose peak passes the largest number though its model does not");
}

/// `docfile::is_group_entry` (a group's own entry of the document file, and not the item of its VSDX data made beside it) for **every** name of seven characters of
/// `:groupx`: exactly the names that end in `:group`, whatever the prefix. (A name shorter than six is no group's, by its length.)
#[kani::proof]
#[kani::unwind(9)]
fn a_groups_entry_is_told_by_a_name_that_ends_in_colon_group() {
    use crate::ext::docfile::is_group_entry;
    const LETTERS: &[u8; 7] = b":groupx";
    let kinds: [u8; 7] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < LETTERS.len()));
    let raw: [u8; 7] = kinds.map(|k| LETTERS[usize::from(k)]);
    // `String::from_utf8` of the bytes, and not `from_utf8(&raw).unwrap_or("x").to_owned()`: a text that is one of two copied into a `String` is not the text under Kani 0.68
    // (a probe shows the copy of the seven bytes differing from them where `from_utf8` is proved to succeed).
    let entry = El { name: String::from_utf8(raw.to_vec()).unwrap_or_default(), attrs: Vec::new(), children: Vec::new() };
    let got = is_group_entry(&entry);
    assert!(got == (raw[1..] == *b":group"));
    kani::cover!(got & (raw[0] == b'x'), "a prefix's group");
    kani::cover!(!got & (raw[2..] == *b"group"), "a name that ends in group with no colon before it");
    std::mem::forget(entry);
}

/// `write::lengths::unit_of_suffix` and `unit_of_word` (the unit a held length was written in, and the one a cell's `U` names) for **every** text of one and of two
/// bytes: a suffix names a unit exactly when it is one of the six (`cm`, `mm`, `in`, `pt`, `pc`, `px`), which is then the unit's own suffix; a cell's word exactly when it is one of the
/// five (`CM`, `MM`, `IN`, `PT`, `P`), which is then the unit's own word (`px` has none). And each unit is read back from its own suffix and word.
#[kani::proof]
#[kani::unwind(8)]
fn a_length_unit_is_named_exactly_by_its_own_suffix_and_its_own_cell_word() {
    use crate::read::values::units::LenUnit;
    use crate::write::markup::lengths::{unit_of_suffix, unit_of_word, unit_suffix};
    const ALL: [LenUnit; 6] = [LenUnit::Cm, LenUnit::Mm, LenUnit::In, LenUnit::Pt, LenUnit::Pc, LenUnit::Px];
    for unit in ALL {
        assert!(unit_of_suffix(unit_suffix(unit)) == Some(unit));
        assert!(unit.word().is_none_or(|word| unit_of_word(word) == Some(unit)));
    }
    let (one, two): ([u8; 1], [u8; 2]) = (kani::any(), kani::any());
    if let Ok(text) = std::str::from_utf8(&two) {
        let suffix = unit_of_suffix(text);
        assert!(suffix.is_some() == ["cm", "mm", "in", "pt", "pc", "px"].contains(&text));
        assert!(suffix.is_none_or(|unit| unit_suffix(unit) == text));
        let word = unit_of_word(text);
        assert!(word.is_some() == ["CM", "MM", "IN", "PT"].contains(&text));
        assert!(word.is_none_or(|unit| unit.word() == Some(text)));
        kani::cover!(suffix == Some(LenUnit::Px), "px");
    }
    if let Ok(text) = std::str::from_utf8(&one) {
        assert!(unit_of_suffix(text).is_none());
        assert!((unit_of_word(text) == Some(LenUnit::Pc)) == (text == "P") && (unit_of_word(text).is_some() == (text == "P")));
    }
}

/// `read::cost::text` (what the `.odg` reader charges a text of `n` bytes) for **every** length: **the codec's own charge** (`diacraft_sheetxml::model::cost::text_bytes`),
/// so the two readers of a drawing's text agree, nine eighths of the length rounded up, never under it, and monotone (a second length, beside it).
#[kani::proof]
fn the_reader_charges_a_text_as_the_codec_does_nine_eighths_of_its_length() {
    use crate::read::cost::text;
    let (n, more): (usize, usize) = (kani::any(), kani::any());
    assert!(text(n) as u64 == diacraft_sheetxml::model::cost::text_bytes(n));
    assert!(text(n) >= n);
    if n <= more {
        assert!(text(n) <= text(more));
    }
    kani::cover!((text(n) == usize::MAX) & (n < usize::MAX), "a length whose eighth passes the largest number");
}

// ---- A font size, a negative length, the forms of a fill, and a comment's room ----

/// `write::runs::written_size` (the font size the writer writes for a `Size` of inches) for **every** number: positive, never a NaN, and the size itself
/// exactly when it is positive (0, a size below 0 and no number are written as the least size, a tenth of a point).
#[kani::proof]
fn a_font_size_is_written_positive_and_as_itself_exactly_when_it_is_positive() {
    use crate::write::paragraphs::runs::{LEAST_FONT_SIZE, written_size};
    let inches: f64 = kani::any();
    let w = written_size(inches);
    assert!(w > 0.0);
    assert!((w == inches) == (inches > 0.0));
    assert!(inches > 0.0 || w == LEAST_FONT_SIZE);
    kani::cover!(inches == 0.0, "a size of 0");
    kani::cover!(inches.is_nan(), "no number");
}

/// A byte of a length by its kind: a space, a tab, a minus, a digit, a point or a letter.
fn length_byte(kind: u8, digit: u8) -> u8 {
    match kind % 6 {
        0 => b' ',
        1 => b'\t',
        2 => b'-',
        3 => b'0' + digit % 10,
        4 => b'.',
        _ => b'c',
    }
}

/// The law of `ext::odf14::negative` for every text of `N` bytes by their kinds: a length is negative exactly when, blanks aside at both ends, it starts with a minus and then
/// a digit or a point. → what it said, whether a blank came first, and whether the text, blanks aside, starts with a minus.
fn negative_law<const N: usize>() -> (bool, bool, bool) {
    let (kinds, digits): ([u8; N], [u8; N]) = (kani::any(), kani::any());
    let mut bytes = [0u8; N];
    for i in 0..N {
        bytes[i] = length_byte(kinds[i], digits[i]);
    }
    let text = std::str::from_utf8(&bytes).unwrap_or("");
    let blank = |b: &u8| *b == b' ' || *b == b'\t';
    let start = bytes.iter().position(|b| !blank(b)).unwrap_or(N);
    let end = bytes.iter().rposition(|b| !blank(b)).map_or(start, |e| e + 1);
    let s = &bytes[start..end];
    let want = s.len() >= 2 && s[0] == b'-' && (s[1].is_ascii_digit() || s[1] == b'.');
    let got = crate::ext::odf14::negative(text);
    assert!(got == want);
    (got, start > 0, s.first() == Some(&b'-'))
}

/// `ext::odf14::negative` (a label width below 0, which ODF 1.4 refuses and the writer brings to 0) for every text of two bytes by their kinds.
#[kani::proof]
#[kani::unwind(4)]
fn a_length_of_two_bytes_is_negative_exactly_when_it_is_a_minus_and_a_digit_or_a_point() {
    let (got, _, minus) = negative_law::<2>();
    kani::cover!(got, "a negative length");
    kani::cover!(!got & minus, "a minus with no digit after it");
}

/// The same for every text of three bytes by their kinds.
#[kani::proof]
#[kani::unwind(5)]
fn a_length_of_three_bytes_is_negative_exactly_when_it_starts_with_a_minus_and_a_digit_or_a_point_blanks_aside() {
    let (got, blank_first, minus) = negative_law::<3>();
    kani::cover!(got & blank_first, "a negative length after a blank");
    kani::cover!(!got & minus, "a minus with no digit after it");
}

/// The same for every text of four bytes by their kinds.
#[kani::proof]
#[kani::unwind(6)]
fn a_length_of_four_bytes_is_negative_exactly_when_it_starts_with_a_minus_and_a_digit_or_a_point_blanks_aside() {
    let (got, blank_first, minus) = negative_law::<4>();
    kani::cover!(got & blank_first, "a negative length after a blank");
    kani::cover!(!got & minus, "a minus with no digit after it");
}

/// `write::fx::hatch_form` and `stipple_share` (a fill pattern written as a hatch's lines, or as the share of the marks in a stipple's one colour) for **every** byte: at
/// most one of them says the pattern, one exactly for each of 2 to 24 and neither for 0, 1 and past 24; a hatch's lines are single or double and run at 0, 45, 90 or 135 degrees,
/// and a stipple's share is more than none and less than all.
#[kani::proof]
#[kani::unwind(8)]
fn a_fill_pattern_is_a_hatch_or_a_stipple_never_both_and_one_of_them_from_two_to_twenty_four() {
    use crate::write::styling::fx::{hatch_form, stipple_share};
    let p: u8 = kani::any();
    let (hatch, stipple) = (hatch_form(p), stipple_share(p));
    assert!(!(hatch.is_some() && stipple.is_some()));
    assert!((hatch.is_some() || stipple.is_some()) == (2..=24).contains(&p));
    if let Some((style, rotation, _)) = hatch {
        assert!(matches!(rotation, 0 | 45 | 90 | 135));
        assert!(style == "single" || style == "double");
    }
    if let Some(share) = stipple {
        assert!(share > 0.0 && share < 1.0);
    }
    kani::cover!(hatch.is_some() & (p == 23), "the last hatch");
    kani::cover!(stipple.is_some() & (p == 24), "the last stipple");
}

/// `write::fx::mixture` (the one colour a stipple is written in, the marks' share of each channel blended straight) for **every** two colours and every share from none to
/// all: each channel between the ground's and the marks', and never past the 24 bits of a colour for any finite share (a stipple's is a constant of the table; an infinite one
/// would make `0 * inf` of a channel the two colours share, which Kani's NaN check stops at).
#[kani::proof]
#[kani::unwind(5)]
fn a_stipples_colour_has_each_channel_between_the_grounds_and_the_marks() {
    use crate::write::styling::fx::mixture;
    let (ground, marks): (u32, u32) = (kani::any(), kani::any());
    let share: f64 = kani::any();
    kani::assume(share.is_finite());
    let got = mixture(ground, marks, share);
    assert!(got <= 0x00ff_ffff);
    if (0.0..=1.0).contains(&share) {
        for shift in [16u32, 8, 0] {
            let (a, b, c) = ((ground >> shift) & 255, (marks >> shift) & 255, (got >> shift) & 255);
            assert!(a.min(b) <= c && c <= a.max(b));
        }
    }
    kani::cover!(((got >> 8) & 255) != ((ground >> 8) & 255), "a channel moved toward the marks");
}

/// The same `mixture` at the two ends: a share of none is the ground and a share of all the marks, for **every** two colours.
#[kani::proof]
fn a_stipple_of_no_marks_is_its_ground_and_of_all_marks_its_marks() {
    use crate::write::styling::fx::mixture;
    let (ground, marks): (u32, u32) = (kani::any(), kani::any());
    assert!(mixture(ground, marks, 0.0) == ground & 0x00ff_ffff);
    assert!(mixture(ground, marks, 1.0) == marks & 0x00ff_ffff);
}

/// `write::fx::odf_angle_tenths` (a `FillGradientAngle` in radians as `draw:angle` says it, tenths of a degree) for **every** number: below a whole turn, 3600 tenths, and 0
/// for no number and an infinity. (Through `rem_euclid`, the float remainder Kani over-approximates, so no exact angle is asked of it here; its unit tests hold the angles.)
#[kani::proof]
fn a_gradients_angle_in_the_file_is_below_a_turn_and_none_for_no_number() {
    use crate::write::styling::fx::odf_angle_tenths;
    let r: f64 = kani::any();
    let t = odf_angle_tenths(r);
    assert!(t < 3600);
    if !r.is_finite() {
        assert!(t == 0);
    }
    kani::cover!(t > 1800, "an angle past half a turn");
}

/// `GradientKey::lo_scale` against `GradientKey::layout` (how much sooner the file's gradient reaches its last colour) for **every** `FillGradientDir` byte: twice
/// for a layout whose centre is a corner, the root of 5/4 over the root of 1/2 for one whose centre is the middle of an edge, and once for one from the centre, a linear one and
/// a number ODF has no layout for.
#[kani::proof]
fn a_gradients_stops_are_spread_by_where_its_centre_is() {
    use crate::write::styling::fx::{GradientKey, MOST_STOPS, Stop};
    let dir: u8 = kani::any();
    let key = GradientKey { dir, angle: 0, n: 2, stops: [Stop::default(); MOST_STOPS] };
    let scale = key.lo_scale();
    match key.layout() {
        None => {
            assert!(dir > 13 && scale == 1.0);
        }
        Some((_, None)) => {
            assert!(dir == 0 && scale == 1.0);
        }
        Some((_, Some((cx, cy)))) => {
            let corner = (cx == 0 || cx == 100) && (cy == 0 || cy == 100);
            let edge = cx == 50 && (cy == 0 || cy == 100);
            if corner {
                assert!(scale == 2.0);
            } else if edge {
                assert!(scale == 1.581_138_83);
            } else {
                assert!(cx == 50 && cy == 50 && scale == 1.0);
            }
        }
    }
    kani::cover!(scale == 1.581_138_83, "the middle of an edge");
}

/// `read::comments::Sink` (the text of a comment measured against the room it may take, `measuring`'s) for **three** steps in a row, each a character of any size or
/// any number of spaces, in any room: `room` is exactly whether the bytes so far and the step's fit, with no overflow; a step is taken exactly then and adds its bytes; a refused one
/// makes nothing; so the length never passes the room.
#[kani::proof]
fn a_comments_text_is_measured_within_its_room_and_a_step_past_it_makes_nothing() {
    use crate::read::document::comments::Sink;
    let left: usize = kani::any();
    let mut sink = Sink::measuring(left);
    let mut taken = 0u32;
    for _ in 0..3 {
        let before = sink.len;
        let (spaces, n, c): (bool, usize, char) = (kani::any(), kani::any(), kani::any());
        let size = if spaces { n } else { c.len_utf8() };
        let fits = before as u128 + size as u128 <= left as u128;
        assert!(sink.room(size) == fits);
        let got = if spaces { sink.spaces(n) } else { sink.char(c) };
        assert!(got.is_some() == fits);
        assert!(sink.len == if fits { before + size } else { before });
        assert!(sink.len <= left);
        taken += u32::from(fits);
    }
    kani::cover!(taken == 3, "three steps taken");
    kani::cover!((taken == 2) & (sink.len == left), "a step that fills the room, and one refused");
}

/// A member compares one measured frame axis in inches, using a strict tolerance.
/// Compare the two signed directions and keep the nonfinite-input policy explicit.
#[kani::proof]
fn member_axis_witness_is_symmetric_and_rejects_nonfinite_inputs() {
    use crate::ext::{member_positions::moved, tier3::FRAME_TOLERANCE};
    let (a, b): (f64, f64) = kani::any();
    assert!(!moved(a, a));
    let changed = moved(a, b);
    assert_eq!(changed, moved(b, a));
    if a.is_finite() && b.is_finite() {
        let delta = b - a;
        assert_eq!(changed, delta < -FRAME_TOLERANCE || delta > FRAME_TOLERANCE);
        if delta.is_infinite() {
            assert!(changed);
        }
    } else {
        assert!(!changed);
    }
    kani::cover!((a.is_nan()) & (!changed), "NaN gives no movement evidence");
    kani::cover!((b.is_infinite()) & (!changed), "an infinite operand gives no movement evidence");
    kani::cover!((a < 0.0) & (b > 0.0) & changed, "finite axes on opposite sides of zero");
    kani::cover!((a == 0.0) & (b.to_bits() == 1) & (!changed), "smallest positive difference");
}

#[kani::proof]
fn member_axis_witness_uses_a_strict_tolerance_and_accepts_overflowed_distance() {
    use crate::ext::{member_positions::moved, tier3::FRAME_TOLERANCE};
    let d: f64 = kani::any();
    kani::assume(d.is_finite());
    assert_eq!(moved(0.0, d), d.abs() > FRAME_TOLERANCE);
    assert_eq!(moved(d, 0.0), d.abs() > FRAME_TOLERANCE);
    let over = f64::from_bits(FRAME_TOLERANCE.to_bits() + 1);
    assert!(!moved(0.0, FRAME_TOLERANCE) && !moved(0.0, -FRAME_TOLERANCE));
    assert!(moved(0.0, over) && moved(0.0, -over));
    assert!(moved(-f64::MAX, f64::MAX) && moved(f64::MAX, -f64::MAX));
    kani::cover!(d == FRAME_TOLERANCE, "exact tolerance");
    kani::cover!(d == -over, "one representable step beyond the negative threshold");
}
