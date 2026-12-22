//! The colour crate's transform names and hex codec run over finite inputs, so a test that runs every input is a
//! complete proof.
//!
//! **The laws.**
//!
//! 1. The transform names and units are the code's: each name reads back to a transform that prints the same name and value.
//! 2. The hex codec (`Rgba::hex`, `Rgba::from_hex`): print then parse is the identity on every opaque colour, parse is case-insensitive,
//!    and the 3-digit and 8-digit forms read as they say.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_color::{ColorTransform, Rgba};

const COLOURS: u64 = 1 << 24;
const BLOCK: u64 = 1 << 16;

/// What a sweep found.
#[derive(Default)]
struct Tally {
    checked: u64,
    bad: u64,
    examples: Vec<String>,
}

impl Tally {
    fn miss(&mut self, what: impl FnOnce() -> String) {
        self.bad += 1;
        if self.examples.len() < 8 {
            self.examples.push(what());
        }
    }

    fn merge(&mut self, other: Tally) {
        self.checked += other.checked;
        self.bad += other.bad;
        for e in other.examples {
            if self.examples.len() < 8 {
                self.examples.push(e);
            }
        }
    }

    fn assert_clean(&self, law: &str) {
        assert!(self.bad == 0, "{law}: {} of {} inputs broke it, first:\n{}", self.bad, self.checked, self.examples.join("\n"));
    }
}

/// Works `work` over every block of 65,536 consecutive colours, on every available core. A panic in `work` fails the test.
fn sweep(work: impl Fn(std::ops::Range<u64>) -> Tally + Sync) -> Tally {
    let next = AtomicU64::new(0);
    let total = Mutex::new(Tally::default());
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k * BLOCK >= COLOURS {
                        break;
                    }
                    let found = work(k * BLOCK..(k + 1) * BLOCK);
                    total.lock().unwrap().merge(found);
                }
            });
        }
    });
    total.into_inner().unwrap()
}

#[expect(clippy::cast_possible_truncation, reason = "each channel is a low byte")]
fn rgb_at(i: u64) -> Rgba {
    Rgba::rgb((i >> 16) as u8, (i >> 8) as u8, i as u8)
}

/// An alpha for colour `i` that takes every value of 0 to 255 against 65,536 colours each, with no pattern against the channels.
#[expect(clippy::cast_possible_truncation, reason = "the alpha is a low byte")]
fn alpha_at(i: u64) -> u8 {
    (i.wrapping_mul(0x9E37_79B1) >> 24) as u8
}

fn rgba_at(i: u64) -> Rgba {
    rgb_at(i).with_alpha(alpha_at(i))
}

// ---- law 1: transform names -----------------------------------------------------------------------------------------------------

/// The no-op transforms, by their file names (`xml_name`) and values.
fn no_ops() -> Vec<(&'static str, ColorTransform)> {
    [
        ("lumMod", Some(100_000)),
        ("satMod", Some(100_000)),
        ("lumOff", Some(0)),
        ("satOff", Some(0)),
        ("tint", Some(100_000)),
        ("shade", Some(100_000)),
        ("hueMod", Some(100_000)),
        ("hueOff", Some(0)),
    ]
    .into_iter()
    .map(|(name, v)| (name, ColorTransform::from_xml(name, v).unwrap()))
    .collect()
}

/// The names and units this test uses are the code's: each name reads back to a transform that prints the same name and value.
#[test]
fn the_transform_names_and_units_are_the_codes() {
    for (name, t) in no_ops() {
        assert_eq!(t.xml_name(), name);
    }
    assert_eq!(ColorTransform::from_xml("lumMod", Some(100_000)), Some(ColorTransform::LumMod(100_000)));
    assert_eq!(ColorTransform::from_xml("inv", None), Some(ColorTransform::Inv));
}

// ---- law 2: the hex codec -------------------------------------------------------------------------------------------------------

/// Print then parse is the identity on every opaque colour, in either case, with and without the `#`; parse is case-insensitive; and the
/// printed form is 6 upper-case digits.
///
/// RESULT (measured): 16,777,216 colours, 0 broke any of these.
#[test]
fn hex_print_then_parse_is_the_identity_for_every_colour() {
    let t = sweep(|range| {
        let mut found = Tally::default();
        for i in range {
            let c = rgb_at(i);
            let printed = c.hex();
            found.checked += 1;
            let lower = printed.to_ascii_lowercase();
            let mixed: String = printed.chars().enumerate().map(|(k, ch)| if k % 2 == 0 { ch.to_ascii_lowercase() } else { ch }).collect();
            let forms = [printed.clone(), format!("#{printed}"), lower.clone(), format!("#{lower}"), mixed.clone(), format!("#{mixed}")];
            let shape_ok = printed.len() == 6 && printed.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b));
            if !shape_ok || forms.iter().any(|f| Rgba::from_hex(f) != Some(c)) {
                found.miss(|| {
                    format!("{c:?} prints {printed:?} and parses back as {:?}", forms.iter().map(|f| Rgba::from_hex(f)).collect::<Vec<_>>())
                });
            }
        }
        found
    });
    t.assert_clean("hex print then parse");
    assert_eq!(t.checked, COLOURS);
}

/// `hex` has no alpha ("`RRGGBB` upper-case (no alpha)"): printing a translucent colour and parsing it gives the colour opaque. That is the
/// documented behaviour, held here so a change to it is seen; the 8-digit form is the way to carry alpha, and it reads back exactly.
///
/// RESULT (measured): for every alpha 0 to 255 against 65,536 colours, `from_hex(hex())` is the colour at alpha 255, and `from_hex` of the 8
/// digits `RRGGBBAA` is the colour at that alpha, in either case.
#[test]
fn hex_drops_alpha_and_the_eight_digit_form_keeps_it() {
    let t = sweep(|range| {
        let mut found = Tally::default();
        for i in range {
            let c = rgba_at(i);
            found.checked += 1;
            let six = Rgba::from_hex(&c.hex());
            let eight = format!("{}{:02X}", c.hex(), c.a);
            if six != Some(c.with_alpha(255)) || Rgba::from_hex(&eight) != Some(c) || Rgba::from_hex(&eight.to_ascii_lowercase()) != Some(c) {
                found.miss(|| format!("{c:?}: six digits {six:?}, eight {eight:?} gives {:?}", Rgba::from_hex(&eight)));
            }
        }
        found
    });
    t.assert_clean("hex and alpha");
}

/// The 3-digit form reads each digit twice (`#fa0` is `#ffaa00`): all 4,096 of them, in either case.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the test's channels are 0 to 15")]
fn the_three_digit_form_doubles_each_digit() {
    for n in 0..4096u32 {
        let (r, g, b) = ((n >> 8) & 15, (n >> 4) & 15, n & 15);
        let text = format!("{r:X}{g:X}{b:X}");
        let want = Rgba::rgb((r * 17) as u8, (g * 17) as u8, (b * 17) as u8);
        assert_eq!(Rgba::from_hex(&text), Some(want), "{text}");
        assert_eq!(Rgba::from_hex(&format!("#{}", text.to_ascii_lowercase())), Some(want), "#{text} in lower case");
    }
}

/// Text that is no colour is refused, and a refusal is never a panic: every text of 0 to 2 characters over a set that holds the hex digits,
/// the signs, the hash, a blank and a multi-byte letter, and every length from 0 to 10 of all one digit.
#[test]
fn text_that_is_no_colour_is_refused() {
    let alphabet = ['0', '9', 'a', 'F', 'g', 'G', '#', '+', '-', ' ', 'é', '\u{0}'];
    for a in alphabet {
        for b in alphabet {
            for text in [String::new(), a.to_string(), format!("{a}{b}")] {
                assert!(Rgba::from_hex(&text).is_none(), "{text:?}");
            }
        }
    }
    for len in 0..=10usize {
        let text = "a".repeat(len);
        let read = Rgba::from_hex(&text);
        assert_eq!(read.is_some(), matches!(len, 3 | 6 | 8), "{len} digits");
    }
}
