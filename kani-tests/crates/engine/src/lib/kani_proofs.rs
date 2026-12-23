//! Kani proof harnesses of the engine's crate root, in the sections the `// ---` lines head: the `.diacraft` open and save in integers
//! (`nativefile`), snap strengths, the window settings and a snap's zoom, a drawing with no page, a connector's reroute, a save across and a search's
//! work, a followed link, a picture's header, a callout's tip, a glued end and a container, then Shape Data, formatting, a layout's style, a
//! paragraph's alignment and the browser's store of files. The `connection_point_*` harnesses check connection-point counts and admission,
//! generations, halving, row and part numbering, gap closing, midpoints, point types, normals and share rounding.
//!
//! Other laws sit beside the code they prove, in the Kani files of `cmd`, `draw`, `draw/place`, `draw/place/scale`, `draw/connect/odg_glue`,
//! `draw/pen/freeform`, `draw/find/replace`, `draw/data/fields`, `draw/relayout/breaks`, `formatting/look/case`, `formatting/text`,
//! `formatting/effects`, `io/check/compare/tally`, `io/check/meter`, `io/check/cells`, `theme/custom`, `draw/decor/backgrounds` and
//! `graphmlfile/plane`. What is not proved here, and why, is the last section of this file.

use diacraft_doc::stamp::Stamp;

use crate::nativefile::open::{READ_BUDGET, limits_with};
use crate::nativefile::{content_unchanged, stamp_fits};

macro_rules! strength_text_law {
    ($($name:ident: $n:literal, $numbers:tt),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(7)]
            fn $name() {
                let got = strength_text_law::<$n>();
                kani::cover!(got.is_none(), "a text that is no number");
                strength_text_law!(@number $numbers, got);
            }
        )*
    };
    // A length that can be a number covers one too; the empty text and one of four characters cannot.
    (@number true, $got:ident) => {
        kani::cover!($got.is_some(), "a number");
    };
    (@number false, $got:ident) => {};
}

strength_text_law! {
    a_strength_of_no_characters_is_refused: 0, false,
    a_strength_of_one_character_is_a_digit_or_refused: 1, true,
    a_strength_of_two_characters_is_two_digits_or_refused: 2, true,
    a_strength_of_three_characters_is_three_digits_or_refused: 3, true,
    a_strength_of_four_characters_is_refused: 4, false,
}

// --- Snap strengths (`snap/settings.rs`, `snap/adapter.rs`) ---

/// The characters a strength's text is drawn from: digits (the two ends and one between), the characters next to them in ASCII (`/` and `:`), a sign, a blank and a letter.
/// What `strength_pixels` makes of a text depends only on which are digits and their values, so a text of these in each place stands for every text of that length but the
/// texts with a character that is not ASCII, which (more than one byte each, and no digit) are refused as the letter is.
const STRENGTH_KINDS: &[u8; 8] = b"059/:+ a";

/// The bytes a text of a link is drawn from, by kind: a percent sign, hexadecimal digits at the ends of their runs and between (`0`, `2`, `7`, `9`, `A`, `C`, `F`, `a`, `f`), a letter
/// past them (`g`), a blank and a control character (`\x01`). What `percent_decode_bytes` makes of bytes depends only on where the percent signs are and the values of the digits
/// after them, so bytes of these in each place stand for every bytes of ASCII of that length whose sequences decode to these values.
const LINK_KINDS: &[u8; 13] = b"%0279ACFafg \x01";

/// `limits_with`: for every reservation, the memory of the read is what was reserved, capped at [`READ_BUDGET`], so never more than the
/// process's budget (`diacraft_vsdx::MAX_MEMORY`) or the package's own (`diacraft_native::MAX_MEMORY`); every other limit is the package's default; and it
/// does not panic. Two-sided: a reservation under the budget is given exactly, so a `limits_with` that always gave the budget fails.
#[kani::proof]
fn a_read_is_held_to_what_it_reserved_and_never_more_than_either_budget() {
    let reserved: u64 = kani::any();
    let limits = limits_with(reserved);
    let defaults = diacraft_native::Limits::default();
    assert!(limits.max_memory <= diacraft_native::MAX_MEMORY && limits.max_memory <= diacraft_vsdx::MAX_MEMORY);
    assert!(limits.max_memory <= reserved);
    if reserved <= READ_BUDGET {
        assert!(limits.max_memory == reserved);
    } else {
        assert!(limits.max_memory == READ_BUDGET);
    }
    assert!(limits.max_file_bytes == defaults.max_file_bytes);
    assert!(limits.container == defaults.container);
    kani::cover!(reserved < READ_BUDGET, "a reservation under the budget is given whole");
    kani::cover!(reserved == READ_BUDGET, "a reservation of the whole budget");
    kani::cover!(reserved > READ_BUDGET, "a reservation past the budget is held to it");
}

/// `stamp_fits`: a pass that fingerprints the model fits beside what the process holds, or it does not, **by one figure**: there is no hold at which it fits
/// beside more and not beside less, it fits beside nothing, never beside all a `u64` can say (the sum saturates and does not wrap), and it does not panic.
#[kani::proof]
fn a_fingerprint_that_fits_beside_a_hold_fits_beside_any_smaller_one() {
    let (held, less): (u64, u64) = (kani::any(), kani::any());
    kani::assume(less <= held);
    if stamp_fits(held) {
        assert!(stamp_fits(less));
    }
    assert!(stamp_fits(0) && !stamp_fits(u64::MAX));
    kani::cover!(stamp_fits(held) & !stamp_fits(held.saturating_add(1)), "the last hold a pass fits beside");
}

/// `content_unchanged` (the decision a model writer takes): `Some(true)` exactly when the drawing has the stamp it was read with and its content now has the
/// same, `Some(false)` exactly when both are there and differ, and `None` when either is missing. It reads the two stamps and nothing else.
#[kani::proof]
fn the_content_is_unchanged_exactly_when_both_stamps_are_there_and_equal() {
    let (read, now): (u64, u64) = (kani::any(), kani::any());
    let (has_read, has_now): (bool, bool) = (kani::any(), kani::any());
    let stored = has_read.then_some(Stamp(read));
    let current = has_now.then_some(Stamp(now));
    match content_unchanged(stored, current) {
        Some(same) => {
            assert!(has_read && has_now && same == (read == now));
            kani::cover!(!same, "an edited drawing");
        }
        None => {
            assert!(!has_read || !has_now);
            kani::cover!(has_now, "a drawing that never came from a foreign file");
        }
    }
}

/// `strength_pixels` of every text of `N` characters by its kinds: `Some(n)` exactly for one to three decimal digits, `n` their value (so at most 999); every
/// other text, the empty one and one of four characters included, is `None`.
fn strength_text_law<const N: usize>() -> Option<u16> {
    let kinds: [u8; N] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < STRENGTH_KINDS.len()));
    let raw: [u8; N] = kinds.map(|k| STRENGTH_KINDS[usize::from(k)]);
    let text = std::str::from_utf8(&raw).unwrap_or("x");
    let digits = raw.iter().all(u8::is_ascii_digit);
    let value = raw.iter().fold(0u16, |n, b| n.wrapping_mul(10).wrapping_add(u16::from(b.wrapping_sub(b'0'))));
    let got = crate::snap::strength_pixels(text);
    if (1..=3).contains(&N) && digits {
        assert!(got == Some(value) && value <= crate::snap::STRENGTH_MAX);
    } else {
        assert!(got.is_none());
    }
    got
}

/// `Strength::put` and `get`: `put` takes a strength exactly when the index is one of the six and the pixels at most 999; then `get` of that index is the pixels
/// and the other five are as they were; a refusal changes nothing; and `get` of an index past the six is 0.
#[kani::proof]
fn a_strength_is_put_exactly_when_its_index_and_pixels_are_in_range() {
    use crate::snap::{STRENGTH_MAX, Strength};
    let before =
        Strength { ruler: kani::any(), grid: kani::any(), guides: kani::any(), points: kani::any(), geometry: kani::any(), extensions: kani::any() };
    let (index, pixels): (usize, u16) = (kani::any(), kani::any());
    let mut after = before;
    let taken = after.put(index, pixels);
    assert!(taken == (index < 6 && pixels <= STRENGTH_MAX));
    if taken {
        assert!(after.get(index) == pixels);
        let other: usize = kani::any();
        kani::assume(other < 6 && other != index);
        assert!(after.get(other) == before.get(other));
    } else {
        assert!(after == before);
    }
    let past: usize = kani::any();
    kani::assume(past >= 6);
    assert!(before.get(past) == 0);
    kani::cover!(taken & (pixels == STRENGTH_MAX), "the strongest pull");
    kani::cover!(!taken & (index < 6), "too strong a pull");
}

/// The pull of a strength on the screen, as the engine gives it to the snapping library (`Reach::Screen(f64::from(px))`, `craft_snap::Reach`): for every
/// strength, distance and zoom, a target never pulls for a distance or a zoom that is no number, a strength of 0 pulls a target on the line, and the reach in page units at a zoom
/// the engine takes (finite and above 0) is never below 0 and never a NaN, an infinity at a zoom so small that the pixels cover more than the largest number.
///
/// **Not proved: that a target pulls exactly when `d * zoom` is within the pixels, and that a stronger pull reaches whatever a weaker one does.** Either asks the solver to show two
/// products of the same two floats equal (the library's and the harness's, or two of the library's): a harness of each ran past 150 s (the second circuit,
/// `docs/proofs.md`, "Traps"), where this one takes a second. The library's own tests hold the boundary.
#[kani::proof]
fn a_target_pulls_only_at_a_distance_and_zoom_that_are_numbers() {
    let px: u16 = kani::any();
    let (d, zoom): (f64, f64) = (kani::any(), kani::any());
    // An infinity times a zero is a NaN, which the library compares as no pull; Kani's NaN check stops at the product, so the two are left out.
    kani::assume(!(d.is_infinite() && zoom == 0.0) && !(d == 0.0 && zoom.is_infinite()));
    let reach = craft_snap::Reach::Screen(f64::from(px));
    let pulls = reach.within(d, zoom);
    if pulls {
        assert!(!d.is_nan() && !zoom.is_nan());
    }
    if zoom > 0.0 && zoom.is_finite() {
        let page = reach.document(zoom);
        assert!(page >= 0.0);
        kani::cover!(page == f64::INFINITY, "a zoom so small that the pull covers the page");
    }
    kani::cover!(pulls & (px == 0), "a strength of 0 pulls a shape on the target");
    kani::cover!(!pulls & (d > 0.0) & (zoom > 0.0), "a target out of reach");
}

// --- The window settings, the zoom of a snap ---

/// The four `Option<bool>` of a set of window flags, drawn whole.
fn any_flags() -> diacraft_doc::WindowFlags {
    diacraft_doc::WindowFlags {
        rulers: kani::any(),
        grid: kani::any(),
        page_breaks: kani::any(),
        guides: kani::any(),
        connection_points: kani::any(),
    }
}

/// `view::shown_by`, the resolution of `view_settings`, and `view::change_from`, the change `view::set` writes, for **every** four flags held, four wanted and the part
/// held or not: a drawing with no windows part shows a new drawing's settings; one with a part shows each flag it holds and `NO_VALUE`'s where it holds none; the change holds a flag
/// exactly where the wanted one is given and differs from what is shown, so it is empty (and `set` writes nothing) exactly when every flag given is shown already; and the change
/// put over the part's flags shows what was wanted where it was given and what was shown elsewhere, which is what `set` promises of the drawing after it.
#[kani::proof]
fn a_window_shows_what_its_part_holds_and_a_change_writes_only_what_differs() {
    use crate::view::{NEW_DRAWING, NO_VALUE, change_from, shown_by};
    let (held, wanted) = (any_flags(), any_flags());
    let has_part: bool = kani::any();
    let shown = shown_by(has_part.then_some(held));
    if has_part {
        let each = |f: Option<bool>, none: bool| match f {
            Some(v) => v,
            None => none,
        };
        assert!(shown.rulers == each(held.rulers, NO_VALUE.rulers) && shown.grid == each(held.grid, NO_VALUE.grid));
        assert!(
            shown.guides == each(held.guides, NO_VALUE.guides) && shown.connection_points == each(held.connection_points, NO_VALUE.connection_points)
        );
    } else {
        assert!(shown == NEW_DRAWING);
    }
    let change = change_from(&wanted, shown);
    let one = |c: Option<bool>, w: Option<bool>, now: bool| match w {
        Some(v) if v != now => c == Some(v),
        _ => c.is_none(),
    };
    assert!(one(change.rulers, wanted.rulers, shown.rulers) && one(change.grid, wanted.grid, shown.grid));
    assert!(one(change.guides, wanted.guides, shown.guides) && one(change.connection_points, wanted.connection_points, shown.connection_points));
    let agrees = |w: Option<bool>, now: bool| w.is_none() || w == Some(now);
    let all_shown = agrees(wanted.rulers, shown.rulers)
        && agrees(wanted.grid, shown.grid)
        && agrees(wanted.guides, shown.guides)
        && agrees(wanted.connection_points, shown.connection_points);
    assert!(change.is_empty() == all_shown);
    if has_part {
        let after = shown_by(Some(change.over(&held)));
        let want = |w: Option<bool>, now: bool| w.unwrap_or(now);
        assert!(after.rulers == want(wanted.rulers, shown.rulers) && after.grid == want(wanted.grid, shown.grid));
        assert!(
            after.guides == want(wanted.guides, shown.guides) && after.connection_points == want(wanted.connection_points, shown.connection_points)
        );
    }
    kani::cover!(!change.is_empty() & !has_part, "a new drawing given a setting that is not a new drawing's");
    kani::cover!(change.is_empty() & !wanted.is_empty(), "settings wanted that are shown already");
}

/// **The snap at a tiny zoom** (`snap::takes_zoom`, `snap::alignment_reach`): for **every** zoom above 0, a snap takes it exactly when the reach of an
/// alignment at the strongest pulls (999 points for the points, the outlines and the guides) of a subject whose shapes lie in its box is a distance on the page, and a target at
/// `ALIGN_REACH` is then within it. So the commands refuse no zoom at which an alignment works, and take none at which it does not. **Such a zoom is real**: a zoom above 0 at which
/// the reach is an infinity, which `craft_snap::Reach::Document` reads as no reach, so nothing lined up, is reached (the cover), and the commands refuse it. A weaker pull
/// is no farther (a quotient by the same zoom of a smaller number): not asked here, since it is a second divider (`docs/proofs.md`, Traps, the second circuit).
#[kani::proof]
fn a_snap_takes_a_zoom_exactly_when_the_strongest_alignment_reaches_a_distance() {
    use crate::snap::{ALIGN_REACH, STRENGTH_MAX, Strength, alignment_reach, takes_zoom};
    let zoom: f64 = kani::any();
    kani::assume(zoom.is_finite() && zoom > 0.0);
    let strongest = Strength { points: STRENGTH_MAX, geometry: STRENGTH_MAX, guides: STRENGTH_MAX, ..Strength::default() };
    let reach = alignment_reach(&strongest, zoom, 0.0);
    let taken = takes_zoom(zoom);
    assert!(taken == reach.is_finite());
    if taken {
        assert!(craft_snap::Reach::Document(reach).within(ALIGN_REACH, zoom));
    }
    kani::cover!(!taken, "a zoom above 0 at which the reach is no number: the finding");
    kani::cover!(taken & (reach > 1.0e300), "a zoom a snap takes at which the reach is past 1E300 inches");
}

/// `snap::alignment_reach` for **every** zoom above 0, every strength of the points, the outlines and the guides (0 to 999 points each) and every overhang of the moving shapes beyond
/// the subject's box: never a NaN, and never short of `ALIGN_REACH`. **An overhang near the largest number makes the reach an infinity at any zoom** (the cover): a subject whose shapes
/// lie past about 1E308 inches of its box, which only a hostile file has; it is a concern of the report, not a law here.
#[kani::proof]
fn an_alignment_reaches_at_least_its_own_reach_and_is_never_a_nan() {
    use crate::snap::{ALIGN_REACH, STRENGTH_MAX, Strength, alignment_reach, takes_zoom};
    let zoom: f64 = kani::any();
    kani::assume(zoom.is_finite() && zoom > 0.0);
    let (points, geometry, guides): (u16, u16, u16) = (kani::any(), kani::any(), kani::any());
    kani::assume(points <= STRENGTH_MAX && geometry <= STRENGTH_MAX && guides <= STRENGTH_MAX);
    let overhang: f64 = kani::any();
    kani::assume(overhang.is_finite() && overhang >= 0.0);
    let reach = alignment_reach(&Strength { points, geometry, guides, ..Strength::default() }, zoom, overhang);
    assert!(!reach.is_nan() && reach >= ALIGN_REACH);
    kani::cover!((zoom == crate::snap::DEFAULT_ZOOM) & (reach == ALIGN_REACH), "the alignment's own reach at 100%");
    kani::cover!(reach.is_infinite() & (overhang < f64::MAX) & takes_zoom(zoom), "an overhang near the largest number at a zoom a snap takes");
}

// --- The window of a drawing with no page, the reroute of a connector, the classes a save across names and the type of a picture it holds, and a search's work ---

/// `view::every_flag` and the fallback of `view::set` for a drawing with no page (`change.over(&every_flag(shown))`), for **every** four settings shown and four flags
/// wanted: every flag of what is shown is given, the window shows what is shown, and the window made holds every flag, each the wanted one where it was given and differs and what is
/// shown elsewhere, so the drawing shows what was wanted where it was given and what it showed before everywhere else.
#[kani::proof]
fn a_window_made_for_a_drawing_with_no_page_holds_every_flag_as_shown_and_the_wanted_ones_over_them() {
    use crate::view::{ViewSettings, change_from, every_flag, shown_by};
    let shown = ViewSettings { rulers: kani::any(), grid: kani::any(), guides: kani::any(), connection_points: kani::any() };
    let all = every_flag(shown);
    assert!(all.rulers == Some(shown.rulers) && all.grid == Some(shown.grid));
    assert!(all.guides == Some(shown.guides) && all.connection_points == Some(shown.connection_points));
    assert!(shown_by(Some(all)) == shown);
    let wanted = any_flags();
    let made = change_from(&wanted, shown).over(&all);
    let each = |m: Option<bool>, w: Option<bool>, now: bool| m == Some(w.unwrap_or(now));
    assert!(each(made.rulers, wanted.rulers, shown.rulers) && each(made.grid, wanted.grid, shown.grid));
    assert!(each(made.guides, wanted.guides, shown.guides) && each(made.connection_points, wanted.connection_points, shown.connection_points));
    let after = shown_by(Some(made));
    assert!(after.rulers == wanted.rulers.unwrap_or(shown.rulers) && after.grid == wanted.grid.unwrap_or(shown.grid));
    assert!(
        after.guides == wanted.guides.unwrap_or(shown.guides)
            && after.connection_points == wanted.connection_points.unwrap_or(shown.connection_points)
    );
    kani::cover!(after != shown, "a setting that changes what the drawing shows");
}

/// `draw::Reroute::from_code` for **every** `ConFixedCode`, a number or not: 1, 2 and 3 are their settings for a number nearer to them than a half
/// (from just above 0.5 to just below 1.5, and so on), and every other number (0, the 4, 5 and 6 files hold for whole-shape glue, the halves themselves, an infinity, a number that is
/// not one) reads as 0, Freely. Each setting is read back from its own code.
#[kani::proof]
fn a_connectors_reroute_setting_is_its_code_to_the_nearest_whole_number_and_freely_for_any_other() {
    use crate::draw::Reroute;
    let code: f64 = kani::any();
    let got = Reroute::from_code(code);
    let near = |k: f64| code > k - 0.5 && code < k + 0.5;
    let want = if near(1.0) {
        Reroute::AsNeeded
    } else if near(2.0) {
        Reroute::Never
    } else if near(3.0) {
        Reroute::OnCrossover
    } else {
        Reroute::Freely
    };
    assert!(got == want);
    for r in Reroute::ALL {
        assert!(Reroute::from_code(f64::from(r.code())) == r);
    }
    kani::cover!((got == Reroute::Never) & (code != 2.0), "a code near 2");
    kani::cover!((got == Reroute::Freely) & (code == 1.5), "a half reads as freely");
}

/// `across::classes::Classes` (the classes of what a save across leaves or carries, a bit for each word of the vocabulary) for **every** two classes put into an empty
/// set and every class asked: a class is in exactly when it was put in and is a bit of the set (below 32); a class put in takes no other with it, and nothing past the bits is ever
/// put in or found; and the set is empty exactly when neither was such a class. **A class past the bits is in no set**: a class past `u32::MAX` is not taken for the bit 31.
/// (Its `words` are not asked: 21 pushes of a `String`, each beside a symbolic bit, ran past 300 s; the
/// unit test holds them.)
#[kani::proof]
fn a_class_is_in_a_set_exactly_when_it_was_put_in_and_is_a_bit_of_it() {
    use crate::across::classes::Classes;
    let (i, j, k): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let mut set = Classes::default();
    set.add(i);
    set.add(j);
    assert!(set.has(k) == ((k == i || k == j) && k < 32));
    assert!(set.is_empty() == (i >= 32 && j >= 32));
    kani::cover!((i == j) & (i < 21), "one class put in twice");
    kani::cover!((i >= 32) & (j < 32) & set.has(j), "a class past the bits beside one in them");
}

/// `across::hold::picture_type` (the `ForeignType` of a picture a save across holds) for **every** bytes of up to 44: `EnhMetaFile` exactly when bytes 40 to 43 are
/// ` EMF` (an EMF's first record), else `Bitmap` exactly for the first bytes of PNG, JPEG, GIF, BMP and either TIFF, and nothing for any other bytes, the empty ones included.
#[kani::proof]
#[kani::unwind(13)] // the words of the type compared, `EnhMetaFile` of 11 bytes
fn the_type_of_a_picture_is_an_emf_by_its_first_record_and_a_bitmap_by_its_signature() {
    use crate::across::hold::picture_type;
    let buf: [u8; 44] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 44);
    let bytes = buf.get(..len).unwrap_or(&[]);
    let starts = |sig: &[u8]| len >= sig.len() && buf[..sig.len()] == *sig;
    let want = if len == 44 && buf[40..44] == *b" EMF" {
        Some("EnhMetaFile")
    } else if starts(b"\x89PNG\r\n\x1a\n") || starts(b"\xFF\xD8\xFF") || starts(b"GIF8") || starts(b"BM") || starts(b"II*\0") || starts(b"MM\0*") {
        Some("Bitmap")
    } else {
        None
    };
    let got = picture_type(bytes);
    assert!(got == want);
    kani::cover!(got == Some("EnhMetaFile"), "an EMF");
    kani::cover!((got == Some("Bitmap")) & (len == 2), "a BMP's two bytes");
}

/// `find::Work::charge` (the budget of steps of one search, charged before the work) for **every** limit and three charges in a row: each is refused exactly when the steps
/// charged so far, as far as the largest number goes, pass the limit, so **a search refused stays refused**, and what it has used never goes down.
#[kani::proof]
fn a_search_is_refused_exactly_when_what_it_charged_passes_its_limit_and_stays_refused() {
    use crate::draw::find::Work;
    let limit: u64 = kani::any();
    let charges: [u64; 3] = kani::any();
    let mut work = Work::new(limit);
    let mut sum: u128 = 0;
    let mut refused = false;
    for c in charges {
        let before = work.used();
        sum = (sum + u128::from(c)).min(u128::from(u64::MAX));
        let got = work.charge(c);
        assert!(got.is_err() == (sum > u128::from(limit)));
        assert!(u128::from(work.used()) == sum && work.used() >= before);
        assert!(!refused || got.is_err());
        refused = got.is_err();
    }
    kani::cover!(refused & (limit == u64::MAX - 1), "a search refused at the largest limit");
}

// ---- A followed link, a picture's header, a callout's tip, a glued end and a container ------------------------------------

/// The value of a hexadecimal digit, by its ASCII place (the law's own, not the code's `to_digit`).
fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// `draw::links::percent_byte` (a followed link decoded strictly) for **every** three bytes after a percent sign: the first two are the byte they stand for exactly when
/// both are hexadecimal digits, in either case, whatever follows; fewer than two bytes stand for none; and **every byte** is given back by its two upper-case digits.
#[kani::proof]
fn two_hexadecimal_digits_after_a_percent_sign_are_the_byte_they_stand_for() {
    use crate::draw::links::percent_byte;
    let (hi, lo, after): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let got = percent_byte(&[hi, lo, after]);
    match (hex_value(hi), hex_value(lo)) {
        (Some(h), Some(l)) => {
            assert!(got == Some(h * 16 + l));
        }
        _ => {
            assert!(got.is_none());
        }
    }
    assert!(percent_byte(&[hi, lo]) == got);
    assert!(percent_byte(&[hi]).is_none() && percent_byte(&[]).is_none());
    let b: u8 = kani::any();
    let digit = |n: u8| if n < 10 { b'0' + n } else { b'A' + n - 10 };
    assert!(percent_byte(&[digit(b >> 4), digit(b & 15)]) == Some(b));
    kani::cover!(got == Some(0xFF), "the largest byte");
    kani::cover!(got.is_none() & hex_value(hi).is_some(), "a first digit and no second");
}

/// `draw::links::percent_decode_bytes`, the work of `percent_decode` (a followed link is read **strictly**, and 2), of every four bytes by kinds: they decode
/// only when every percent sign starts two hexadecimal digits (the digits are never a percent sign, so the sequences do not overlap), and then each sequence is one byte, two bytes
/// fewer; and bytes with no percent sign are themselves. It never panics nor reads past them.
#[kani::proof]
#[kani::unwind(6)]
fn bytes_of_a_link_decode_only_when_every_percent_sign_starts_two_hexadecimal_digits() {
    use crate::draw::links::percent_decode_bytes;
    let kinds: [u8; 4] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < LINK_KINDS.len()));
    let raw = kinds.map(|k| LINK_KINDS[usize::from(k)]);
    let (mut whole, mut signs) = (true, 0usize);
    for (i, b) in raw.iter().enumerate() {
        if *b == b'%' {
            signs += 1;
            whole &= raw.get(i + 1).copied().and_then(hex_value).is_some() && raw.get(i + 2).copied().and_then(hex_value).is_some();
        }
    }
    let got = percent_decode_bytes(&raw);
    if let Some(decoded) = &got {
        assert!(whole && decoded.len() + 2 * signs == raw.len());
    }
    if !whole {
        assert!(got.is_none());
    }
    if signs == 0 {
        assert!(got.as_deref().map(str::as_bytes) == Some(raw.as_slice()));
    }
    kani::cover!(got.is_some() & (signs == 1), "a sequence decoded");
    kani::cover!(got.is_none() & whole, "sequences of bytes that are no text");
    kani::cover!(!whole & (signs == 1), "a lone percent sign");
}

/// `percent_decode_bytes` of **every** percent sign and two bytes: they decode exactly when the two are hexadecimal digits, in either case, whose byte is text on its own (below 0x80),
/// to that byte; a lone percent sign and a byte that is no text are refused.
#[kani::proof]
#[kani::unwind(6)]
fn a_percent_sequence_decodes_strictly_to_its_byte() {
    use crate::draw::links::percent_decode_bytes;
    let (x, y): (u8, u8) = (kani::any(), kani::any());
    let got = percent_decode_bytes(&[b'%', x, y]);
    match hex_value(x).zip(hex_value(y)).map(|(h, l)| h * 16 + l) {
        Some(v) if v < 0x80 => {
            assert!(got.as_deref().map(str::as_bytes) == Some([v].as_slice()));
        }
        _ => {
            assert!(got.is_none());
        }
    }
    kani::cover!(got.as_deref() == Some("\u{7f}"), "the last control of ASCII");
}

/// `percent_decode_bytes` of **every** two percent sequences of upper-case digits: they decode exactly when their two bytes are text, two characters of ASCII or one of two bytes
/// (0xC2 to 0xDF, then 0x80 to 0xBF), to those bytes.
#[kani::proof]
#[kani::unwind(8)]
fn two_percent_sequences_decode_strictly_to_their_bytes_when_they_are_text() {
    use crate::draw::links::percent_decode_bytes;
    let digits: [u8; 4] = kani::any();
    let [a, b, c, d] = digits.map(|n| b"0123456789ABCDEF"[usize::from(n & 15)]);
    let (v, w) = ((digits[0] & 15) * 16 + (digits[1] & 15), (digits[2] & 15) * 16 + (digits[3] & 15));
    let ascii = v < 0x80 && w < 0x80;
    let pair = (0xC2..=0xDF).contains(&v) && (0x80..=0xBF).contains(&w);
    let got = percent_decode_bytes(&[b'%', a, b, b'%', c, d]);
    if ascii | pair {
        assert!(got.as_deref().map(str::as_bytes) == Some([v, w].as_slice()));
    } else {
        assert!(got.is_none());
    }
    kani::cover!(pair & (v == 0xC2) & (w == 0x85), "a control of two bytes, U+0085");
    kani::cover!(!ascii & !pair, "bytes that are no text");
}

/// Whether the text of `raw` holds a control character (U+0000 to U+001F, U+007F to U+009F) or an invisible or direction mark (U+200B to U+200F, U+202A to U+202E, U+2066 to
/// U+2069, U+FEFF), read from its bytes (the law's own reading of three bytes of UTF-8).
fn holds_hidden(raw: &[u8; 3]) -> bool {
    let c1 = |lead: u8, next: u8| lead == 0xC2 && (0x80..=0x9F).contains(&next);
    let marks = (raw[0] == 0xE2 && raw[1] == 0x80 && matches!(raw[2], 0x8B..=0x8F | 0xAA..=0xAE))
        || (raw[0] == 0xE2 && raw[1] == 0x81 && matches!(raw[2], 0xA6..=0xA9))
        || *raw == [0xEF, 0xBB, 0xBF];
    raw.iter().any(|b| *b < 0x20 || *b == 0x7F) || c1(raw[0], raw[1]) || c1(raw[1], raw[2]) || marks
}

/// `draw::links::hides`, what `hides_something` says of a link and what it decodes to, for **every** text of three bytes, as the text and as what it
/// decodes to: something hides exactly when it holds a control character or an invisible or direction mark, of one, two or three bytes.
#[kani::proof]
#[kani::unwind(5)]
fn a_link_hides_something_exactly_when_it_holds_a_control_character_or_an_invisible_mark() {
    use crate::draw::links::hides;
    let raw: [u8; 3] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return };
    let hidden = holds_hidden(&raw);
    assert!(hides(text, "") == hidden && hides("", text) == hidden);
    kani::cover!(hidden & (raw[0] == 0xE2), "an invisible mark");
    kani::cover!(hidden & (raw[0] == 0xC2), "a control of two bytes");
    kani::cover!(!hidden & (raw[0] >= 0x80), "a character of more than a byte that hides nothing");
}

/// `draw::pictures::jpeg_size` of the shortest baseline JPEG (a frame header 0xC0), for **every** width and height: the width and height the header
/// says, the bytes read in their order.
#[kani::proof]
#[kani::unwind(12)]
fn a_baseline_jpegs_frame_header_gives_its_width_and_height() {
    use crate::draw::pictures::jpeg_size;
    let (w, h): (u16, u16) = (kani::any(), kani::any());
    let [w0, w1] = w.to_be_bytes();
    let [h0, h1] = h.to_be_bytes();
    let got = jpeg_size(&[0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, h0, h1, w0, w1]);
    assert!(got == Some((u32::from(w), u32::from(h))));
    kani::cover!((w > 0xFF) & (h > 0xFF), "a size of two bytes each way");
}

/// The number of `k` bytes at `at` of `b`, big-endian when `big`: `None` when they are not all within it (the law's own reading).
fn number_at(b: &[u8], at: usize, k: usize, big: bool) -> Option<u32> {
    let end = at.checked_add(k)?;
    if end > b.len() {
        return None;
    }
    let mut n = 0u32;
    for i in 0..k {
        let byte = u32::from(b[if big { at + i } else { end - 1 - i }]);
        n = (n << 8) | byte;
    }
    Some(n)
}

/// The readers of a picture's header (`draw::pictures`: `be16`, `be32`, `le16`, `le32`, `le_i32`) for **every** six bytes, every length of them and every place,
/// the largest included: the number of two or four bytes at the place, in its order, exactly when they are all within the bytes, and none otherwise. None reads past the end.
#[kani::proof]
#[kani::unwind(7)]
fn a_number_of_a_pictures_header_is_its_bytes_in_order_and_none_past_the_end() {
    use crate::draw::pictures::{be16, be32, le_i32, le16, le32};
    let raw: [u8; 6] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 6);
    let b = &raw[..len];
    let at: usize = kani::any();
    assert!(be16(b, at) == number_at(b, at, 2, true));
    assert!(le16(b, at) == number_at(b, at, 2, false));
    assert!(be32(b, at) == number_at(b, at, 4, true));
    assert!(le32(b, at) == number_at(b, at, 4, false));
    assert!(le_i32(b, at).map(i32::cast_unsigned) == number_at(b, at, 4, false));
    kani::cover!(le32(b, at).is_some() & (at == 2), "four bytes that end at the end");
    kani::cover!(be16(b, at).is_none() & (at == usize::MAX), "the largest place");
}

/// The bytes of a TIFF of two entries, the width and the height, each a short (3) or a long (4) as `long_w` and `long_h` say, in the byte order `little` says, with the first
/// directory at 8.
fn tiff_of(little: bool, (w, long_w): (u32, bool), (h, long_h): (u32, bool)) -> [u8; 34] {
    let mut b = [0u8; 34];
    let put16 = |b: &mut [u8; 34], at: usize, v: u16| b[at..at + 2].copy_from_slice(&if little { v.to_le_bytes() } else { v.to_be_bytes() });
    let put32 = |b: &mut [u8; 34], at: usize, v: u32| b[at..at + 4].copy_from_slice(&if little { v.to_le_bytes() } else { v.to_be_bytes() });
    b[..4].copy_from_slice(if little { &[0x49, 0x49, 0x2A, 0x00] } else { &[0x4D, 0x4D, 0x00, 0x2A] });
    put32(&mut b, 4, 8);
    put16(&mut b, 8, 2);
    for (n, (tag, v, long)) in [(256u16, w, long_w), (257u16, h, long_h)].into_iter().enumerate() {
        let entry = 10 + 12 * n;
        put16(&mut b, entry, tag);
        put16(&mut b, entry + 2, if long { 4 } else { 3 });
        put32(&mut b, entry + 4, 1);
        if long {
            put32(&mut b, entry + 8, v);
        } else {
            put16(&mut b, entry + 8, v as u16);
        }
    }
    b
}

/// `draw::pictures::tiff_size` of a TIFF of two entries, in either byte order, each a short or a long, for **every** width and height: the size the entries say.
#[kani::proof]
#[kani::unwind(5)]
fn a_tiffs_size_is_what_its_width_and_height_entries_say_in_either_byte_order() {
    use crate::draw::pictures::tiff_size;
    let (little, long_w, long_h): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let (w, h): (u32, u32) = (kani::any(), kani::any());
    let short = |v: u32, long: bool| if long { v } else { u32::from(v as u16) };
    let got = tiff_size(&tiff_of(little, (w, long_w), (h, long_h)));
    assert!(got == Some((short(w, long_w), short(h, long_h))));
    kani::cover!(little & !long_w & long_h & (h > 0xFFFF), "a long height in little-endian order");
}

/// `tiff_size` of **every** 34 bytes: it never panics nor reads past them, and a first directory that says more entries than `MAX_TIFF_ENTRIES` gives no size.
#[kani::proof]
#[kani::unwind(5)]
fn a_tiffs_size_from_any_bytes_never_reads_past_them_nor_takes_more_entries_than_the_most() {
    use crate::draw::pictures::{MAX_TIFF_ENTRIES, tiff_size};
    let b: [u8; 34] = kani::any();
    let got = tiff_size(&b);
    let little = b[0] == 0x49 && b[1] == 0x49;
    let ifd = number_at(&b, 4, 4, !little).and_then(|n| usize::try_from(n).ok());
    let count = ifd.and_then(|at| number_at(&b, at, 2, !little));
    if count.is_some_and(|n| n as usize > MAX_TIFF_ENTRIES) {
        assert!(got.is_none());
    }
    kani::cover!(got.is_some(), "a size");
    kani::cover!(count.is_some_and(|n| n as usize > MAX_TIFF_ENTRIES), "a directory of more entries than the most");
}

/// `draw::pictures::Format::drawn`: every format is drawn but a GIF and a TIFF, which are held and drawn as a placeholder; and a metafile is typed as one.
#[kani::proof]
fn every_picture_format_is_drawn_but_a_gif_and_a_tiff() {
    use crate::draw::pictures::Format;
    let formats = [Format::Png, Format::Jpeg, Format::Gif, Format::Bmp, Format::Tiff, Format::Emf, Format::Wmf, Format::Svg];
    let at: usize = kani::any();
    kani::assume(at < formats.len());
    // No arm for the rest: a new format is placed here, and in the list above.
    let drawn = match formats[at] {
        Format::Gif | Format::Tiff => false,
        Format::Png | Format::Jpeg | Format::Bmp | Format::Emf | Format::Wmf | Format::Svg => true,
    };
    assert!(formats[at].drawn() == drawn);
    kani::cover!(!drawn, "a format held and not drawn");
}

/// `stencil::CalloutStyle::default_tip` (where a free callout's leader ends) for **every** one of the fourteen styles in US and metric drawings, every width of the callout
/// from 0 to half the largest number and every count of drawing units to an inch up to it: a point below the box (never above its bottom), off its right side for the right bracket and
/// no further right than the box's first quarter for every other, never no number. One style only has its leader leave by the right (the right bracket).
#[kani::proof]
#[kani::unwind(15)]
fn a_free_callouts_leader_ends_below_its_box_off_the_side_it_leaves_by() {
    use crate::stencil::{CALLOUT_STYLES, Units};
    let units = if kani::any() { Units::Us } else { Units::Metric };
    let (width, k): (f64, f64) = (kani::any(), kani::any());
    kani::assume((0.0..=f64::MAX / 2.0).contains(&width) && (0.0..=f64::MAX / 2.0).contains(&k));
    let i: usize = kani::any();
    kani::assume(i < CALLOUT_STYLES.len());
    let style = &CALLOUT_STYLES[i];
    let (x, y) = style.default_tip(width, k, units);
    assert!(x.is_finite() && y.is_finite() && y <= 0.0);
    if style.faces_right() {
        assert!(x >= width);
    } else {
        // Off the box to the left, or under its first quarter (the plain, filled and oval styles).
        assert!(x <= 0.25 * width);
    }
    assert!(CALLOUT_STYLES.iter().filter(|s| s.faces_right()).count() == 1);
    kani::cover!(style.faces_right() & (x > width), "a tip off the right side");
    kani::cover!(!style.faces_right() & (y < 0.0) & (x < 0.0), "a tip below and to the left");
    kani::cover!(!style.faces_right() & (x > 0.0), "a tip under the box");
}

/// `snap::Glue::shape` (the shape a glued end landed on, which a layer that allows no glue bars) for **every** kind of glue and every shape and point: the shape it
/// landed on, whatever the kind.
#[kani::proof]
fn a_glued_end_names_the_shape_it_landed_on_whatever_it_landed_on() {
    use crate::snap::Glue;
    let (shape, point, kind): (u32, u32, u8) = (kani::any(), kani::any(), kani::any());
    let glue = match kind % 4 {
        0 => Glue::ConnectionPoint { shape, point },
        1 => Glue::Vertex { shape },
        2 => Glue::Handle { shape },
        _ => Glue::Outline { shape },
    };
    assert!(glue.shape() == shape);
    kani::cover!(matches!(glue, Glue::Outline { .. }), "an end on an outline");
}

/// A box of finite sides in order (a box a shape's corners make), drawn whole.
fn any_box() -> crate::draw::container::Rect {
    let r = crate::draw::container::Rect { x0: kani::any(), y0: kani::any(), x1: kani::any(), y1: kani::any() };
    kani::assume(r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite() && r.x0 <= r.x1 && r.y0 <= r.y1);
    r
}

/// `draw::container::Rect::centre` (the middle of a shape's box, which says the container it is in, and the place a member on an edge keeps) for **every** box of
/// finite sides in order: the middle is in the box, and is no infinity; its width and height are not negative. **It holds for the largest sides too**: the middle is no half of the
/// sides' sum, which is an infinity for sides past half the largest number.
#[kani::proof]
fn a_boxs_middle_is_in_it_whatever_its_sides() {
    let a = any_box();
    let (cx, cy) = a.centre();
    assert!(cx.is_finite() && cy.is_finite() && a.contains((cx, cy)));
    assert!(a.width() >= 0.0 && a.height() >= 0.0);
    kani::cover!((a.x0 > f64::MAX / 2.0) & (a.x0 < a.x1), "a box past half the largest number");
}

/// `Rect::union` and `holds` (the box round a container's members, and whether a box holds another) for **every** two boxes of finite sides in order: a box holds
/// itself, and the box round two holds each of them whichever is first.
#[kani::proof]
fn the_box_round_two_boxes_holds_each() {
    let (a, b) = (any_box(), any_box());
    assert!(a.holds(&a));
    let ab = a.union(b);
    assert!(ab.holds(&a) && ab.holds(&b) && ab == b.union(a));
    kani::cover!(ab != a && ab != b, "a box round two that is neither");
}

/// `draw::container::Resize` and `Heading` (how a container resizes and where its heading sits, held as numbers in `User` rows): each is read
/// back from its own number, and from its own word; **every** number reads as one, the nearest within a half, a heading of no number at the top and a resize of none as needed; and
/// four steps of Rotate Heading come back to the side they began from, a turn through each side once.
#[kani::proof]
#[kani::unwind(8)]
fn a_containers_settings_read_back_from_their_numbers_and_words_and_four_turns_of_its_heading_come_round() {
    use crate::draw::container::{Heading, Resize};
    let n: f64 = kani::any();
    let resize = Resize::from_number(n);
    let near = |k: f64| (n - k).abs() < 0.5;
    assert!(
        resize
            == if near(0.0) {
                Resize::None
            } else if near(2.0) {
                Resize::Fit
            } else {
                Resize::Expand
            }
    );
    let side = Heading::from_number(n);
    let want = if near(1.0) {
        Heading::Right
    } else if near(2.0) {
        Heading::Bottom
    } else if near(3.0) {
        Heading::Left
    } else {
        Heading::Top
    };
    assert!(side == want);
    let pick: u8 = kani::any();
    let r = [Resize::None, Resize::Expand, Resize::Fit][usize::from(pick % 3)];
    assert!(Resize::from_number(f64::from(r.number())) == r && Resize::from_word(r.word()) == Some(r));
    let s = Heading::AROUND[usize::from(pick % 4)];
    assert!(Heading::from_number(f64::from(s.number())) == s && Heading::from_word(s.word()) == Some(s));
    assert!(s.next() != s && s.next().next().next().next() == s && s.next().is_vertical() != s.is_vertical());
    kani::cover!(n.is_nan() & (resize == Resize::Expand) & (side == Heading::Top), "no number");
    kani::cover!((side == Heading::Left) & (n > 3.0), "a number just above the left's");
}

/// `draw::ties::whole_code` (the code a `DEPENDSON` call opens with) for **every** number: a code exactly for a whole number from 0 to 999,999, the number itself
/// with nothing cut; none for a fraction, a number past the range, an infinity or no number.
#[kani::proof]
fn a_calls_code_is_a_whole_number_below_a_million_and_nothing_is_cut_from_it() {
    let code: f64 = kani::any();
    let got = crate::draw::ties::whole_code(code);
    match got {
        Some(n) => {
            assert!(n < 1_000_000 && f64::from(n) == code);
        }
        None => {
            assert!(!(code >= 0.0 && code < 1.0e6) || code != f64::from(code as u32));
        }
    }
    kani::cover!(got == Some(999_999), "the last code");
    kani::cover!(got.is_none() & (code > 0.0) & (code < 1.0), "a fraction");
}

// ---- Shape data, formatting, a layout's style, a paragraph's alignment and the browser's files ----

/// `shapedata::Kind::from_code` and `code` (the `Type` cell's number) for **every** `i64`: a kind exactly from 0 to 7, whose number is the one given;
/// and every kind of the eight, in the order of `Kind::ALL`, is its own place there and reads back from its number.
#[kani::proof]
#[kani::unwind(10)]
fn a_type_cells_number_is_a_kind_exactly_from_zero_to_seven_and_each_kind_reads_back() {
    use crate::draw::shapedata::Kind;
    let n: i64 = kani::any();
    let kind = Kind::from_code(n);
    match kind {
        Some(k) => {
            assert!(i64::from(k.code()) == n);
        }
        None => {
            assert!(!(0..=7).contains(&n));
        }
    }
    assert!(kind.is_some() == (0..=7).contains(&n));
    let i: usize = kani::any();
    kani::assume(i < Kind::ALL.len());
    let k = Kind::ALL[i];
    assert!(usize::from(k.code()) == i);
    assert!(Kind::from_code(i64::from(k.code())) == Some(k));
    kani::cover!(kind == Some(Kind::Currency), "the last kind");
    kani::cover!(kind.is_none() & (n == 8), "one past the last");
    kani::cover!(kind.is_none() & (n < 0), "below the first");
}

/// `shapedata::whole` (a `LangID` or a `Calendar` cell's number as the field's whole number) for **every** number: a whole number exactly when the number is one
/// from 0 to `u32::MAX`, and then the number itself, nothing cut; none for a fraction, a number below 0 or past the range, an infinity or no number.
#[kani::proof]
fn a_fields_whole_number_is_the_cells_number_exactly_when_it_is_a_whole_number_of_a_u32() {
    let n: f64 = kani::any();
    let got = crate::draw::shapedata::whole(n);
    let whole_in_range = n >= 0.0 && n <= f64::from(u32::MAX) && f64::from(n as u32) == n;
    match got {
        Some(v) => {
            assert!(f64::from(v) == n);
        }
        None => {
            assert!(!whole_in_range);
        }
    }
    assert!(got.is_some() == whole_in_range);
    kani::cover!(got == Some(u32::MAX), "the largest");
    kani::cover!(got.is_none() & (n > 0.0) & (n < 1.0), "a fraction");
    kani::cover!(got.is_none() & (n == 4_294_967_296.0), "one past the largest");
}

/// A sort key of up to two bytes, of any ASCII values: the keys the order is asked of are lowered texts, and the order of texts is the order of their bytes.
fn any_key(bytes: &[u8; 2]) -> &str {
    let len: usize = kani::any();
    kani::assume(len <= 2);
    kani::assume(bytes.iter().all(|b| *b < 0x80));
    std::str::from_utf8(&bytes[..len]).unwrap_or("")
}

/// `shapedata::listed_order` (the order of the fields by their sort keys, the unkeyed last), the comparator of the list's stable sort, for **every**
/// three keys of up to two bytes: it is an order (the two ways round are each other's reverse, it is the same only for the same key, and it is transitive), and a field with a key
/// comes before every field with none.
#[kani::proof]
#[kani::unwind(4)]
fn the_fields_are_listed_by_their_keys_in_one_order_and_the_unkeyed_last() {
    use crate::draw::shapedata::listed_order;
    use std::cmp::Ordering;
    let (ra, rb, rc): ([u8; 2], [u8; 2], [u8; 2]) = (kani::any(), kani::any(), kani::any());
    let (a, b, c) = (any_key(&ra), any_key(&rb), any_key(&rc));
    let ab = listed_order(a, b);
    assert!(ab == listed_order(b, a).reverse());
    assert!((ab == Ordering::Equal) == (a.as_bytes() == b.as_bytes()));
    if listed_order(a, b) != Ordering::Greater && listed_order(b, c) != Ordering::Greater {
        assert!(listed_order(a, c) != Ordering::Greater);
    }
    if a.is_empty() && !b.is_empty() {
        assert!(ab == Ordering::Greater);
    }
    kani::cover!((ab == Ordering::Less) & !b.is_empty(), "two keys in order");
    kani::cover!((ab == Ordering::Greater) & a.is_empty(), "the unkeyed after a keyed one");
    kani::cover!((ab == Ordering::Less) & (a.len() == 2) & (b.len() == 2), "keys of two bytes");
}

/// `formatting::share` (a transparency's percent as the share the cell holds, on the half-percent steps) for **every** number: from 0 to 1 and never a
/// NaN; 0 exactly for an infinity, no number and a percent below a quarter; 1 exactly from 99.75 up; and between, at least the first step (0.005) and at most the last (0.995).
#[kani::proof]
fn a_transparency_is_a_share_from_nothing_to_all_on_half_percent_steps() {
    use crate::formatting::share;
    let p: f64 = kani::any();
    let s = share(p);
    assert!((0.0..=1.0).contains(&s));
    assert!((s == 0.0) == (!p.is_finite() || p < 0.25));
    assert!((s == 1.0) == (p.is_finite() && p >= 99.75));
    assert!(s == 0.0 || s >= 0.005);
    assert!(s == 1.0 || s <= 0.995);
    kani::cover!(s == 0.005, "the first step");
    kani::cover!((s > 0.0) & (s < 1.0) & (p > 50.0), "a share between");
}

/// `formatting::GradientKind::of_dir` and `origin_of` (the table) for **every** `FillGradientDir` byte: one kind each, the linear exactly for 0 and the path
/// from 13 up; an origin exactly for the radial and the rectangular ones, and a rectangular one is never at the middle of an edge; and for every direction from 0 to 13 (each one
/// in turn), `dir_at` of its kind and its origin gives it back, and a direction past 13 is the path's own, 13.
#[kani::proof]
#[kani::unwind(16)]
fn a_gradients_direction_is_of_one_kind_and_its_kind_and_origin_give_it_back() {
    use crate::formatting::GradientKind;
    let d: u8 = kani::any();
    let kind = GradientKind::of_dir(d);
    let origin = GradientKind::origin_of(d);
    assert!((kind == GradientKind::Linear) == (d == 0));
    assert!((kind == GradientKind::Path) == (d >= 13));
    assert!((kind == GradientKind::Radial) == (1..=7).contains(&d));
    assert!(origin.is_empty() == (kind == GradientKind::Linear || kind == GradientKind::Path));
    if kind == GradientKind::Rectangular {
        assert!(origin != "top" && origin != "bottom");
    }
    for each in 0u8..=13 {
        let k = GradientKind::of_dir(each);
        assert!(k.dir_at(GradientKind::origin_of(each)) == Some(each));
    }
    assert!(GradientKind::of_dir(200).dir_at(GradientKind::origin_of(200)) == Some(13));
    kani::cover!(kind == GradientKind::Rectangular, "a rectangular one");
    kani::cover!((kind == GradientKind::Path) & (d > 13), "a number past the table");
}

/// `formatting::QuickStyle::at` and `variant` (the Quick Style gallery) for **every** two places of each: a Theme Style exactly for rows 1 to 6 and columns 1 to 7,
/// an entry of 1 to 6 and a colour of 100 to 106, two places one style exactly when they are one place; a Variant Style exactly for 0 to 3, an entry of 100 to 103 in the first
/// colour, one style each; and no Variant Style is a Theme Style.
#[kani::proof]
fn a_quick_style_is_one_place_of_the_gallery_or_one_variant_and_no_two_places_share_one() {
    use crate::formatting::QuickStyle;
    let (row, column, row2, column2): (u32, u32, u32, u32) = (kani::any(), kani::any(), kani::any(), kani::any());
    let (place, place2): (u32, u32) = (kani::any(), kani::any());
    let s = QuickStyle::at(row, column);
    assert!(s.is_some() == ((1..=6).contains(&row) && (1..=7).contains(&column)));
    if let Some(q) = s {
        assert!((1..=6).contains(&q.matrix) && (100..=106).contains(&q.colour));
    }
    if let (Some(a), Some(b)) = (s, QuickStyle::at(row2, column2)) {
        assert!((a == b) == (row == row2 && column == column2));
    }
    let v = QuickStyle::variant(place);
    assert!(v.is_some() == (place <= 3));
    if let Some(q) = v {
        assert!((100..=103).contains(&q.matrix) && q.colour == 100);
        assert!(s != Some(q));
    }
    if let (Some(a), Some(b)) = (v, QuickStyle::variant(place2)) {
        assert!((a == b) == (place == place2));
    }
    kani::cover!(s == Some(QuickStyle { matrix: 6, colour: 106 }), "the last of the gallery");
    kani::cover!(v == Some(QuickStyle { matrix: 103, colour: 100 }), "the fourth variant");
}

/// A side of the page by a number.
fn side_of(n: u8) -> diacraft_layout::Side {
    use diacraft_layout::Side;
    match n % 4 {
        0 => Side::Up,
        1 => Side::Down,
        2 => Side::Left,
        _ => Side::Right,
    }
}

/// Any style a layout is given, by numbers: a flowchart or a hierarchy of any direction (and alignment), the radial and circular ones, and a compact tree of any two sides.
fn any_style() -> diacraft_layout::Style {
    use diacraft_layout::{Align, Direction, Style};
    let (kind, a, b): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let dir = match a % 4 {
        0 => Direction::TopToBottom,
        1 => Direction::BottomToTop,
        2 => Direction::LeftToRight,
        _ => Direction::RightToLeft,
    };
    match kind % 5 {
        0 => Style::Flowchart(dir),
        1 => Style::Hierarchy(
            dir,
            match b % 3 {
                0 => Align::Start,
                1 => Align::Center,
                _ => Align::End,
            },
        ),
        2 => Style::CompactTree { run: side_of(a), level: side_of(b) },
        3 => Style::Radial,
        _ => Style::Circular,
    }
}

/// Whether a style is a compact tree that runs along one axis and sets its levels off along the same: what the layout refuses (`Settings::check`), and no call makes.
fn compact_on_one_axis(style: diacraft_layout::Style) -> bool {
    match style {
        diacraft_layout::Style::CompactTree { run, level } => run.is_vertical() == level.is_vertical(),
        _ => false,
    }
}

/// `relayout::place_code` and `style_of_code` (the table of `PlaceStyle`) for **every** style a layout takes (a compact tree that runs along one axis and sets
/// its levels off along the other: the layout refuses the rest) and **every** byte: a style's code is one of 1 to 14 and 16 to 27 and reads back as the style; two such styles have
/// one code only when they are one style; a code of the table is the code of the style it reads as, and any other (0, 15, past 27) reads as a flowchart down the page; and a compact
/// tree along one axis, which no call makes, is given the first compact tree's code.
#[kani::proof]
#[kani::unwind(10)]
fn a_layouts_place_style_code_reads_back_as_its_style_and_every_code_is_one_style() {
    use crate::draw::relayout::{place_code, style_of_code};
    use diacraft_layout::{Direction, Style};
    let style = any_style();
    let code = place_code(style);
    let one_axis = compact_on_one_axis(style);
    if one_axis {
        assert!(code == 7);
    } else {
        assert!((1..=14).contains(&code) || (16..=27).contains(&code));
        assert!(style_of_code(code) == style);
        let other = any_style();
        if !compact_on_one_axis(other) {
            assert!((place_code(other) == code) == (other == style));
        }
    }
    let c: u8 = kani::any();
    let read = style_of_code(c);
    if (1..=14).contains(&c) || (16..=27).contains(&c) {
        assert!(place_code(read) == c);
    } else {
        assert!(read == Style::Flowchart(Direction::TopToBottom));
    }
    let compact = matches!(style, Style::CompactTree { .. });
    kani::cover!(compact & !one_axis & (code == 14), "the last compact tree");
    kani::cover!(code == 27, "the last hierarchy");
    kani::cover!(one_axis, "a compact tree along one axis");
}

/// `shapedata::type_number` (the whole number a `Type` cell's number is) for **every** number: a whole number exactly when the number is finite, has no
/// fraction and is at most 2^53 in size, and then the number itself, nothing cut; and the kind it names (`Kind::from_code`) exactly for 0 to 7, whose code is the number, so never
/// for 2.5, -0.5 or 7.5.
#[kani::proof]
#[kani::unwind(10)]
fn a_type_cells_number_is_a_whole_number_exactly_when_a_double_holds_it_and_a_kind_exactly_from_zero_to_seven() {
    use crate::draw::shapedata::{Kind, type_number};
    let n: f64 = kani::any();
    let got = type_number(n);
    let exact = n.is_finite() && n.abs() <= 9_007_199_254_740_992.0 && (n as i64) as f64 == n;
    assert!(got.is_some() == exact);
    if let Some(k) = got {
        assert!(k as f64 == n);
    }
    let kind = got.and_then(Kind::from_code);
    assert!(kind.is_some() == (n >= 0.0 && n <= 7.0 && n.floor() == n));
    if let Some(k) = kind {
        assert!(f64::from(k.code()) == n);
    }
    kani::cover!(got == Some(9_007_199_254_740_992), "the largest");
    kani::cover!(got.is_none() & (n > 2.0) & (n < 3.0), "a fraction");
    kani::cover!(kind == Some(Kind::Date), "a date");
}

/// `shapedata::calendar_name` (the name of a `Calendar` cell's number) for **every** `u32`: a name exactly for the fourteen numbers of the table,
/// 0 to 13, and none past them.
#[kani::proof]
fn a_calendar_has_a_name_exactly_for_the_numbers_of_the_table() {
    use crate::draw::shapedata::{CALENDARS, calendar_name};
    let code: u32 = kani::any();
    let got = calendar_name(code);
    assert!(got.is_some() == (code <= 13));
    assert!(CALENDARS.len() == 14);
    kani::cover!(got.is_some() & (code == 13), "the last calendar");
    kani::cover!(got.is_none() & (code == 14), "one past it");
}

/// `formatting::Align::from_cell` and `cell` (a paragraph's `HorzAlign`) for **every** number: each of the five alignments reads back from its own number, and
/// every number reads as the alignment whose number it rounds to (a half away from 0), a number past the list, below it, no number and an infinity as left.
#[kani::proof]
#[kani::unwind(7)]
fn a_paragraphs_alignment_reads_back_from_its_number_and_every_number_reads_as_the_one_it_rounds_to() {
    use crate::formatting::Align;
    let n: f64 = kani::any();
    let got = Align::from_cell(n);
    let within = |k: f64| n >= k - 0.5 && n < k + 0.5;
    let want = if within(1.0) {
        Align::Center
    } else if within(2.0) {
        Align::Right
    } else if within(3.0) {
        Align::Justify
    } else if within(4.0) {
        Align::Distributed
    } else {
        Align::Left
    };
    assert!(got == want);
    let pick: u8 = kani::any();
    let a = [Align::Left, Align::Center, Align::Right, Align::Justify, Align::Distributed][usize::from(pick % 5)];
    assert!(Align::from_cell(f64::from(a.cell())) == a);
    kani::cover!((got == Align::Distributed) & (n > 4.0), "a number just above the last's");
    kani::cover!(n.is_nan() & (got == Align::Left), "no number");
}

/// `memfs::admitted` (`admit`'s rule, whether the browser may take a file of a size at all, asked before a byte of it is read) for **every** size, cap of a package file,
/// room of a read and bytes the store holds: taken exactly when the file is within the cap, smaller than the room and fits beside what the store holds within `MAX_BYTES`; refused
/// as too large exactly past the cap, as too big where the room does not hold it and it is `MAX_MEMORY` or more, and as short of memory otherwise.
#[kani::proof]
fn a_file_the_browser_is_asked_to_take_is_taken_exactly_when_the_read_and_the_store_have_room_for_it() {
    use crate::OpenProblem;
    use crate::memfs::{MAX_BYTES, admitted};
    let (size, cap, room, held): (u64, u64, u64, u64) = (kani::any(), kani::any(), kani::any(), kani::any());
    let got = admitted(size, cap, || room, || held);
    let fits_store = u128::from(size) + u128::from(held) <= u128::from(MAX_BYTES);
    assert!(got.is_ok() == (size <= cap && size < room && fits_store));
    match got {
        Ok(()) => {}
        Err(OpenProblem::FileTooLarge) => {
            assert!(size > cap);
        }
        Err(OpenProblem::TooBig) => {
            assert!(size <= cap && size >= room && size >= diacraft_vsdx::MAX_MEMORY);
        }
        Err(OpenProblem::OutOfMemory) => {
            assert!(size <= cap && ((size >= room && size < diacraft_vsdx::MAX_MEMORY) || (size < room && !fits_store)));
        }
        Err(_) => {
            assert!(false, "no other refusal");
        }
    }
    kani::cover!(got.is_ok() & (size > 0), "a file taken");
    kani::cover!((got == Err(OpenProblem::OutOfMemory)) & (size < room), "a store with no room for it");
}

/// `memfs::bytes_after_put` (`put`'s count of the bytes the store holds) for **every** three counts: a count exactly when it is within `MAX_BYTES`, so a store never holds
/// more; from a count within it and an entry it holds, the exact count after the entry gives way to the new bytes.
#[kani::proof]
fn the_bytes_of_the_files_in_memory_are_counted_exactly_and_never_pass_their_cap() {
    use crate::memfs::{MAX_BYTES, bytes_after_put};
    let (held, replaced, new): (u64, u64, u64) = (kani::any(), kani::any(), kani::any());
    let got = bytes_after_put(held, replaced, new);
    if let Some(t) = got {
        assert!(t <= MAX_BYTES);
    }
    if held <= MAX_BYTES && replaced <= held {
        let exact = u128::from(held - replaced) + u128::from(new);
        assert!(got.is_some() == (exact <= u128::from(MAX_BYTES)));
        assert!(got.is_none_or(|t| u128::from(t) == exact));
    }
    kani::cover!(got == Some(MAX_BYTES), "the store full to the byte");
    kani::cover!(got.is_none() & (held <= MAX_BYTES), "a file with no room");
}

/// The edge count and the shape-wide cap are separate. Compute the exact counts in u64
/// so that even the open edge with u32::MAX points has a mathematical oracle.
#[kani::proof]
fn connection_point_count_after_doubling() {
    use crate::draw::conn_points::layout::{doubling_adds, fits};
    let n: u32 = kani::any();
    let closed: bool = kani::any();
    let count = u64::from(n);
    let total = match (closed, n) {
        (true, 0) => 2,
        (true, _) => 2 * count,
        (false, _) => 2 * count + 1,
    };
    let adds = doubling_adds(closed, n);
    assert_eq!(u64::from(adds), (total - count).min(u64::from(u32::MAX)));
    let admitted = fits(n, adds);
    assert_eq!(admitted, total <= 256);
    assert!(!admitted | (n.checked_add(adds).map(u64::from) == Some(total)));
    kani::cover!(closed & (n == 0) & admitted & (adds == 2), "empty closed edge gains two");
    kani::cover!(!closed & (n == 0) & admitted & (adds == 1), "empty open edge gains one");
    kani::cover!(closed & (n == 128) & admitted, "256 after a closed doubling");
    kani::cover!(closed & (n == 129) & !admitted, "258 refused");
    kani::cover!(!closed & (n == 127) & admitted, "255 after an open doubling");
    kani::cover!(!closed & (n == 128) & !admitted, "257 refused");
    kani::cover!(!closed & (n == u32::MAX) & (adds == n) & !admitted, "saturated addition refused");
}

#[kani::proof]
fn connection_point_count_admission_cap() {
    use crate::draw::conn_points::layout::fits;
    let points: u32 = kani::any();
    let adds: u32 = kani::any();
    let total = u64::from(points) + u64::from(adds);
    let admitted = fits(points, adds);
    assert_eq!(admitted, total <= 256);
    kani::cover!((points > 0) & (adds > 0) & (total == 256) & admitted, "fills the shape");
    kani::cover!((total == 257) & !admitted, "one over the cap");
    kani::cover!((points == u32::MAX) & (adds == u32::MAX) & !admitted, "largest mathematical sum");
}

#[kani::proof]
fn connection_point_generation_successor_and_marker_range() {
    use crate::draw::{conn_marker::term_generation, conn_points::layout::next_generation};
    let newest: u8 = kani::any();
    let next = next_generation(newest);
    assert_eq!(next.is_none(), newest == 255);
    if let Some(n) = next {
        assert_eq!(u16::from(n), u16::from(newest) + 1);
        assert!(n != 0);
    }
    let written: u32 = kani::any();
    let accepted = term_generation(written);
    assert_eq!(accepted.is_some(), (1..=255).contains(&written));
    assert!(accepted.is_none_or(|g| u32::from(g) == written));
    kani::cover!(next == Some(1), "first generation");
    kani::cover!(next == Some(255), "last generation");
    kani::cover!(next.is_none(), "generation exhausted");
    kani::cover!(accepted == Some(255), "last marker generation accepted");
    kani::cover!((written == 0) & accepted.is_none(), "original refused");
    kani::cover!((written == 256) & accepted.is_none(), "first excessive marker generation refused");
    kani::cover!((written == u32::MAX) & accepted.is_none(), "largest input refused");
}

/// A history of consecutive doublings on a single edge starting with originals. Other
/// rows on the shape can only reduce the available room. Imported generations may be older.
#[kani::proof]
#[kani::unwind(10)]
fn connection_point_consecutive_doublings_stop_by_generation_eight() {
    use crate::draw::conn_points::layout::{doubling_adds, fits, next_generation};
    let closed: bool = kani::any();
    let mut n: u32 = kani::any();
    let mut g = 0u8;
    for _ in 0..9 {
        let adds = doubling_adds(closed, n);
        if !fits(n, adds) {
            break;
        }
        n += adds;
        g = next_generation(g).unwrap();
        assert!(g <= 8);
    }
    assert!(!fits(n, doubling_adds(closed, n)));
    kani::cover!(g == 0, "even the first doubling is refused");
    kani::cover!(!closed & (g == 8) & (n == 255), "eight open doublings");
    kani::cover!(closed & (g == 8) & (n == 256), "eight closed doublings");
}

/// Every list of zero to four generations, including ties. Maximality and membership
/// specify the newest independently of the filter/max used by the production code.
#[kani::proof]
#[kani::unwind(6)]
fn connection_point_halving_selects_every_newest_row_and_no_original() {
    use crate::draw::conn_points::layout::{halving_picks, newest_generation};
    let values: [u8; 4] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= values.len());
    let gens = &values[..len];
    let newest = newest_generation(gens);
    let mask = halving_picks(gens);
    assert_eq!(mask.len(), len);
    match newest {
        None => {
            assert!(gens.iter().all(|g| *g == 0));
        }
        Some(g) => {
            assert!(g > 0 && gens.contains(&g) && gens.iter().all(|other| *other <= g));
        }
    }
    for (g, picked) in gens.iter().zip(&mask) {
        assert_eq!(*picked, *g > 0 && Some(*g) == newest);
    }
    kani::cover!((len == 0) & newest.is_none(), "empty edge");
    kani::cover!((len == 4) & newest.is_none(), "originals alone");
    kani::cover!((len == 4) & (values == [255, 0, 254, 255]), "two newest rows separated by survivors");
}

#[kani::proof]
fn connection_point_rows_and_parts_convert_without_wrap() {
    use crate::draw::conn_refs::{index_of, part_of, row_number};
    let ix: u32 = kani::any();
    let row = row_number(ix);
    let part = part_of(ix);
    assert_eq!(row.map(u64::from), (ix < u32::MAX).then(|| u64::from(ix) + 1));
    assert_eq!(part.map(u64::from), (ix <= u32::MAX - 100).then(|| u64::from(ix) + 100));
    assert!(part.is_none_or(|p| index_of(p) == Some(ix)));
    let p: u32 = kani::any();
    let back = index_of(p);
    assert_eq!(back.is_some(), p >= 100);
    assert!(back.is_none_or(|i| part_of(i) == Some(p)));
    kani::cover!((part == Some(100)) & (row == Some(1)), "first row");
    kani::cover!(part == Some(u32::MAX), "last encodable part");
    kani::cover!((ix == u32::MAX - 99) & part.is_none(), "first unencodable part");
    kani::cover!(row == Some(u32::MAX), "last encodable row number");
    kani::cover!((ix == u32::MAX) & row.is_none(), "unencodable row number");
    kani::cover!((p == 99) & back.is_none(), "last non-row part");
}

/// The rank of any u32 row after up to four strictly increasing removals.
#[kani::proof]
#[kani::unwind(6)]
fn connection_point_gap_closing_subtracts_exactly_the_earlier_removals() {
    use crate::draw::conn_points::layout::close_gaps;
    let values: [u32; 4] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= values.len());
    let removed = &values[..len];
    kani::assume(removed.windows(2).all(|p| p[0] < p[1]));
    let ix: u32 = kani::any();
    let after = close_gaps(removed, ix);
    assert_eq!(after.is_none(), removed.contains(&ix));
    if let Some(rank) = after {
        let before = removed.iter().filter(|r| **r < ix).count();
        assert_eq!(u64::from(rank) + before as u64, u64::from(ix));
    }
    kani::cover!((len == 0) & (after == Some(u32::MAX)), "unmodified last index");
    kani::cover!((ix == u32::MAX) & after.is_none(), "last index removed");
    kani::cover!((len == 4) & (ix == u32::MAX) & (after == Some(u32::MAX - 4)), "four earlier gaps");
}

/// From a four-row section, every subset leaves the survivors contiguous and in order:
/// a surviving row's new index is the population of the surviving bits below it.
#[kani::proof]
#[kani::unwind(6)]
fn connection_point_gap_closing_keeps_dense_sections_dense() {
    use crate::draw::conn_points::layout::close_gaps;
    let mask: u8 = kani::any();
    kani::assume(mask < 16);
    let mut removed = [0u32; 4];
    let mut len = 0;
    for ix in 0..4 {
        if mask & (1 << ix) != 0 {
            removed[len] = ix;
            len += 1;
        }
    }
    let ix: u32 = kani::any();
    kani::assume(ix < 4);
    let bit = 1u8 << ix;
    let got = close_gaps(&removed[..len], ix);
    let rank = (!mask & (bit - 1)).count_ones();
    assert_eq!(got, (mask & bit == 0).then_some(rank));
    kani::cover!((mask == 15) & got.is_none(), "all rows removed");
    kani::cover!((mask == 0) & (got == Some(3)), "all rows retained");
    kani::cover!((mask == 0b0101) & (ix == 3) & (got == Some(1)), "alternating holes");
}

/// Arbitrary ordered, finite nonnegative distances along an open edge.
#[kani::proof]
fn connection_point_open_middle_is_between_its_ends() {
    use crate::draw::conn_points::layout::portion_middle;
    let (a, b): (f64, f64) = kani::any();
    kani::assume(0.0 <= a && a <= b && b.is_finite());
    let middle = portion_middle(a, b);
    assert!(a <= middle && middle <= b);
    kani::cover!((a < middle) & (middle < b), "strictly interior");
    kani::cover!((a == 0.0) & (b.to_bits() == 1) & (middle == 0.0), "half a subnormal rounds to the endpoint");
}

/// Independent exact oracle on a one-inch circumference in sixteenths of an inch.
/// Twice the midpoint measures the whole forward arc even for an odd number of ticks.
#[kani::proof]
fn connection_point_closed_middle_bisects_the_forward_arc() {
    use crate::draw::conn_points::layout::closed_middle;
    let (start, end): (u8, u8) = kani::any();
    kani::assume(start < 16 && end < 16);
    let (a, b, l) = (u32::from(start), u32::from(end), 16);
    let twice = if a < b { a + b } else { a + b + l };
    let expected = if twice >= 2 * l { twice - 2 * l } else { twice };
    let middle = closed_middle(f64::from(start) / 16.0, f64::from(end) / 16.0, 1.0);
    assert_eq!(middle * 32.0, f64::from(expected));
    assert!((0.0..1.0).contains(&middle));
    kani::cover!((a < b) & (expected % 2 == 1), "half a tick on a forward arc");
    kani::cover!((a > b) & (middle == 0.0), "wrap exactly to the start");
    kani::cover!((a > b) & (twice > 2 * l), "wrap past the start");
    kani::cover!((a == b) & (middle > 0.0), "halfway round a whole turn");
}

/// All binary64 endpoints on a unit circumference, including places next to the seam
/// and subnormals. On the wrapping arc either side of zero can contain the midpoint.
#[kani::proof]
fn connection_point_closed_middle_stays_on_the_unit_arc() {
    use crate::draw::conn_points::layout::closed_middle;
    let (a, b): (f64, f64) = kani::any();
    kani::assume((0.0..1.0).contains(&a) && (0.0..1.0).contains(&b));
    let middle = closed_middle(a, b, 1.0);
    assert!((0.0..1.0).contains(&middle));
    if a < b {
        assert!(a <= middle && middle <= b);
    } else if b < a {
        assert!(a <= middle || middle <= b);
    }
    kani::cover!((b < a) & (middle > a), "before the seam");
    kani::cover!((b < a) & (middle < b), "past the seam");
    kani::cover!((b.to_bits() == 1) & (a == 0.0) & (middle == 0.0), "subnormal arc");
}

/// The only point types eligible to double are 0 and 2.
#[kani::proof]
#[kani::unwind(5)]
fn connection_point_kind_is_shared_by_all_eligible_points() {
    use crate::draw::conn_points::layout::common_kind;
    let two: [bool; 3] = kani::any();
    let kinds = two.map(|is_two| if is_two { 2.0 } else { 0.0 });
    let len: usize = kani::any();
    kani::assume(len <= kinds.len());
    let common = common_kind(&kinds[..len]);
    assert_eq!(common, if len > 0 && two[..len].iter().all(|t| *t) { 2.0 } else { 0.0 });
    kani::cover!((len == 0) & (common == 0.0), "empty edge");
    kani::cover!((len == 3) & two[0] & !two[2] & (common == 0.0), "mixed types");
    kani::cover!((len == 3) & (common == 2.0), "shared bidirectional type");
}

#[kani::proof]
fn connection_point_outward_rotates_the_tangent_by_the_winding() {
    use crate::draw::conn_points::layout::outward;
    let (x, y, area): (f64, f64, f64) = kani::any();
    kani::assume(x.is_finite() && y.is_finite() && area.is_finite());
    let (nx, ny) = outward((x, y), area);
    let sign = 1u64 << 63;
    assert_eq!(nx.to_bits(), y.to_bits() ^ if area < 0.0 { sign } else { 0 });
    assert_eq!(ny.to_bits(), x.to_bits() ^ if area < 0.0 { 0 } else { sign });
    kani::cover!((area > 0.0) & (nx > 0.0), "counterclockwise");
    kani::cover!((area < 0.0) & (ny > 0.0), "clockwise");
    kani::cover!((area == 0.0) & (ny.to_bits() == sign), "zero area takes the nonnegative branch");
}

#[kani::proof]
#[kani::unwind(8)]
fn connection_point_share_text_of_zero_or_one_uses_the_axis_or_constant() {
    use crate::draw::conn_points::layout::share_text;
    let axis = if kani::any() { "Width" } else { "Height" };
    assert!(share_text(axis, 0.0).is_none());
    let one = share_text(axis, 1.0);
    assert_eq!(one.as_deref(), Some(axis));
    kani::cover!(one.as_deref() == Some("Width"), "whole width");
    kani::cover!(one.as_deref() == Some("Height"), "whole height");
}

/// The numeric factor used by share_text, including exact decimal ties. These inputs
/// are dyadic so the true nearest billionth is determined entirely by integer arithmetic.
#[kani::proof]
fn connection_point_fractional_share_text_rounds_to_the_nearest_billionth() {
    use crate::draw::conn_points::layout::rounded;
    let n: u8 = kani::any();
    let k = f64::from(n) / 1024.0;
    let billionths = (u64::from(n) * 1_000_000_000 + 512) / 1024;
    let expected = billionths as f64 / 1.0e9;
    let got = rounded(k);
    assert_eq!(got, expected);
    kani::cover!(got == k, "exact at nine decimal places");
    kani::cover!((n == 3) & (got > k), "exact half-billionth tie rounds up");
}

// --- Not proved here ---

// The private marker-number and edge helpers have harnesses beside them. The whole marker printer and parser together, the path formula's section
// scan and fractional share text through the float formatter run past 120 to 180 s.
//
// **Not proved here:** `container::cycles::closing` (its walk over marks kept in an array: the ties among three shapes ran past 300 s with CaDiCaL
// and with Kissat, and CBMC out of 20 GB walked from every place: a loop of the stack inside a loop of the roots, the trap of `put_in_order`);
// `relayout::spacing::spread` (two intervals ran past 300 s: the sort of the intervals beside four floats); `effects::rounded` (through `powi`, which
// Kani over-approximates, and the NaN check would fail at `0 * inf` of a power it makes up); `shapedata::is_language_tag` (`split` at a hyphen, the
// memchr trap) and `is_unset_date` (a decimal read from a text); `container::fit::Fitted::passed` (a hash set) and `connectors::Held` (hash maps),
// the futex trap; `fields::reads_the_page` (a resolver and a formula's text).
//
// **Not proved here:** `percent_decode` and `hides_something` of a text (a text made by `str::from_utf8` has a length the solver does not know, and
// the decoder's `Vec::with_capacity` of it ran CBMC out of 8 GB for three bytes: the decoder is proved on bytes and the test of hidden characters on
// a text, apart); `percent_encode` (its `format!` of a byte in hexadecimal ran past 300 s for one byte); `jpeg_size` of any bytes, and of a segment
// of any code (every 11 bytes, and a symbolic code with the rest fixed, ran past 300 s: the walk of the segments; a baseline frame header of any size
// is proved); `fields::with_part` (a `TextPart` holds a `RawNode`: the drop trap); the `fields::Tally`'s walk of a shape's text (it takes a `Shape`);
// `callouts::outermost_paths` and `outermost_of` (the sort of a list of paths: two paths of one or two places ran CBMC out of 8 GB); `ties::Ties`
// (`retain_sheets`, `add`, `remove` and `drop_emptied`: it holds an index and a set of hash sets, and `HashMap::new()` alone reaches the futex
// `syscall`); `Ties::from_expr`'s cap (a formula's tree: the drop trap); `wf`, `hf` (`format!`); Change Shape's depth rule, its test of a frame cell
// that differs and the shift of `recentre` (each one expression inline in code that reads a document; `number_of` gives them finite numbers),
// `put_cell` and `merged_sheet` (maps of cells); `layers::glue_barred` and `standing_of` (a hash map of layers and a document);
// `check::cells::canonical`, `is_default` and `number_of` (strings through `trim`, `to_uppercase` and Unicode's blanks), and `close`'s symmetry
// (`close(a, b) == close(b, a)`: the two subtractions are a second circuit, past 300 s; it holds by IEEE's subtraction, `a - b == -(b - a)`).
//
// **Not proved here:** `literal_of(quoted(t))` (a text of one character ran CBMC out of 20 GB alone, and of three past 300 s, through `trim` and the
// pushes of a `String`); `Classes::words` (21 pushes of a `String` beside symbolic bits, past 300 s); `classes::plain`, `Reroute::from_word` and the
// other words of the commands (strings); `Target::of` (through `kind_of_extension`, below) and `OpenFile::extension` (an open file is made from a
// path and bytes); the copy room of `odgfile::save::save_model`, the split of `settle::route_after_within`'s tries, the budgets of `Crossings`,
// `GluedPoints::of`, `jumps::route_read` and the other counters of a route's cost (each a comparison and a subtraction inline in code that reads a
// document or keeps a map; the cost tests count them); `hold::resolve`, `hold::is_object_part`, `signatures_of` (paths, a `Part`, a document);
// `charge_bytes` and `select::charge` (their refusals are made with `format!`; the rule is `Work::charge`'s); `bound_of` and `Walker::to` (a place's
// text, and `char_indices` of a symbolic text); `label::upright` (`rem_euclid`, Kani's float remainder); `pieces_needed`, `step_end`, `square_corner`
// and `pencil::bow_of` (six to eight floats through `hypot`, a division and `sqrt`); `memberships` (it reads a document).
//
// **Not proved here:** the charge `changed_by_edit` makes and the dispatch of `commit_changed_with` (calc: an `EvalCtx` is made with hash maps and a
// `Clock`, and what the standard library does then reaches the foreign function `syscall`, which Kani 0.68 does not model; the dispatch needs a
// `Document`); `cmd::window::label` (words) and `VsdxHeld::holds_windows_alone` (a holder of lists).
//
// **Not proved here: the kind a file's extension names** (`nativefile::kind_of_extension`). A text of symbolic characters made through
// `str::from_utf8` did not finish in 240 s, and one pushed a character at a time into a `String` ran out of 20 GB for an extension of eight; the unit
// tests of `nativefile` hold it. **Nor the page laws** (`draw::pages::next_id`, `background_place`, `set_page_type`): they read a `Document`, and one
// `diacraft_doc::Page::new` and its drop, alone, ran past 180 s (three pages and a change of type past 300 s): the drop of a page's shape list, whose
// shapes hold shape lists, is unrolled at every level. Their unit tests and those of `cmd/page` hold them.
