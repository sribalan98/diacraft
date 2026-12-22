use super::*;

/// Texts that are a version, each with its three numbers.
const VERSIONS: &[(&str, (u32, u32, u32))] = &[
    ("0.0.0", (0, 0, 0)),
    // Zeros in front change no number, however many there are.
    ("00.002.0007", (0, 2, 7)),
    ("000000000000000000000000001.2.3", (1, 2, 3)),
    // The largest number in each place.
    ("4294967295.0.0", (u32::MAX, 0, 0)),
    ("0.4294967295.0", (0, u32::MAX, 0)),
    ("0.0.4294967295", (0, 0, u32::MAX)),
    ("0.0.004294967295-rc", (0, 0, u32::MAX)),
    // A tail is letters, digits, dots and the two marks, or the mark alone.
    ("1.2.3-", (1, 2, 3)),
    ("1.2.3+", (1, 2, 3)),
    ("1.2.3-+", (1, 2, 3)),
    ("1.2.3+-", (1, 2, 3)),
    ("1.2.3--rc", (1, 2, 3)),
    ("1.2.3-rc.1+build.5", (1, 2, 3)),
    ("1.2.3+Build-5", (1, 2, 3)),
    ("1.2.3-.", (1, 2, 3)),
    ("1.2.3-4.5.6.7", (1, 2, 3)),
    ("1.2.3-99999999999", (1, 2, 3)),
];

/// Texts that are no version, by what is wrong with them.
const NO_VERSIONS: &[&str] = &[
    // A `v` in front.
    "v0.2.7",
    "V0.2.7",
    "v.0.2.7", //
    // A sign.
    "-",
    "+",
    "-1.2.3",
    "+1.2.3",
    "1.+2.3",
    "1.-2.3",
    "1.2.+3",
    "1.2.-3", //
    // A blank, or a character of control.
    " 1.2.3",
    "1.2.3 ",
    "1. 2.3",
    "1.2.3- rc",
    "1.2.3\n",
    "1.2.3\0", //
    // An empty run.
    ".",
    "..",
    "...",
    ".2.3",
    "1..3",
    "1.2.",
    "1.2.-rc",
    ".1.2.3", //
    // Too few runs, the tail's not counted.
    "1-2.3.4",
    "1.2-3",
    "1.2+3.4", //
    // A fourth run, empty or not.
    "1.2.3.",
    "1.2.3.4",
    "1.2.3.-rc",
    "1.2.3.4+5", //
    // A run past the largest number, in each place.
    "4294967296.0.0",
    "0.4294967296.0",
    "0.0.4294967296",
    "0.0.4294967296-rc",
    "0.0.42949672950", //
    // A letter or another mark in a run, or a mark no tail holds.
    "1.2.3rc",
    "0x1.2.3",
    "1.2.3_4",
    "1.2.3-rc_4", //
    // Text that is not ASCII, digits of other scripts included.
    "1.2.3\u{e9}",
    "1.2.3-\u{e9}",
    "\u{ff11}.2.3",
    "\u{661}.\u{662}.\u{663}",
];

#[test]
fn a_version_is_three_numbers() {
    assert_eq!(version_of("0.2.7"), Some((0, 2, 7)));
    assert_eq!(version_of("10.0.1-rc.2"), Some((10, 0, 1)));
    assert_eq!(version_of("1.2.3+build5"), Some((1, 2, 3)));
    for text in ["", "1", "1.2", "1.2.3.4", "a.b.c", "1.2.x", "-1.0.0", "+1.0.0", "1..3", " 1.2.3", "1.2.3 ", "99999999999.0.0"] {
        assert_eq!(version_of(text), None, "{text:?}");
    }
    assert_eq!(version_of(&"1".repeat(1_000)), None);
    assert!(version_of(env!("CARGO_PKG_VERSION")).is_some(), "the build's own version reads");
    assert!(version_of("0.2.10") > version_of("0.2.9"), "numbers compare as numbers");
}

#[test]
fn a_version_is_read_by_its_runs_dots_and_tail() {
    for (text, numbers) in VERSIONS {
        assert_eq!(version_of(text), Some(*numbers), "{text:?}");
    }
    for text in NO_VERSIONS {
        assert_eq!(version_of(text), None, "{text:?}");
    }
}

#[test]
fn a_version_is_at_most_thirty_two_bytes() {
    assert_eq!(version_of(&format!("1.2.3-{}", "a".repeat(26))), Some((1, 2, 3)));
    assert_eq!(version_of(&format!("1.2.3-{}", "a".repeat(27))), None);
    assert_eq!(version_of(&format!("{}1.2.3", "0".repeat(27))), Some((1, 2, 3)));
    assert_eq!(version_of(&format!("{}1.2.3", "0".repeat(28))), None);
}

/// The reading of a version by splitting its text, which [`version_of_bytes`] does in one pass over the bytes.
fn split_rule(text: &str) -> Option<(u32, u32, u32)> {
    if text.len() > MAX_VERSION_BYTES || !text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+')) {
        return None;
    }
    let core = text.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let mut number = || {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) { None } else { part.parse::<u32>().ok() }
    };
    let version = (number()?, number()?, number()?);
    parts.next().is_none().then_some(version)
}

#[test]
fn the_pass_over_the_bytes_reads_every_short_text_as_the_split_does() {
    const KINDS: [char; 7] = ['0', '9', '.', '-', '+', 'a', ' '];
    let (mut texts, mut versions) = (0_u32, 0_u32);
    for length in 0..=7_u32 {
        for mut pick in 0..KINDS.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push(KINDS[pick % KINDS.len()]);
                pick /= KINDS.len();
            }
            let read = version_of(&text);
            assert_eq!(read, split_rule(&text), "{text:?}");
            texts += 1;
            versions += u32::from(read.is_some());
        }
    }
    // The versions: 8 of five characters; 64 of six (a digit more, or a mark); 384 of seven (two digits more, a digit and a mark, or a mark and a tail of one).
    assert_eq!((texts, versions), (960_800, 456));
}

#[test]
fn the_pass_over_the_bytes_reads_long_runs_as_the_split_does() {
    const RUNS: [&str; 10] = ["", "0", "7", "007", "4294967295", "4294967296", "0004294967295", "42949672950", "v1", "\u{661}"];
    const ENDS: [&str; 11] = ["", "-", "+", "-rc.1", "+build-5", ".", ".4", ".-rc", " ", "-\u{e9}", "-a.long.tail.of.many.letters"];
    let mut versions = 0;
    for (major, minor, patch, end) in RUNS
        .iter()
        .flat_map(|a| RUNS.iter().map(move |b| (a, b)))
        .flat_map(|(a, b)| RUNS.iter().map(move |c| (a, b, c)))
        .flat_map(|(a, b, c)| ENDS.iter().map(move |end| (a, b, c, end)))
    {
        let text = format!("{major}.{minor}.{patch}{end}");
        let read = version_of(&text);
        assert_eq!(read, split_rule(&text), "{text:?}");
        versions += usize::from(read.is_some());
    }
    assert!(versions > 100, "{versions} of the texts are versions");
}

/// The rule as `with_update_notice` held it inline before [`start_step`] was taken out of it: whether a start says an update, and whether it records
/// nothing (`None`), keeps its version unsaved (`Some(false)`) or writes it (`Some(true)`).
fn inline_rule(recorded: Option<(u32, u32, u32)>, running: Option<(u32, u32, u32)>, stored: bool) -> (bool, Option<bool>) {
    let update = match (recorded, running) {
        (Some(recorded), Some(running)) => running > recorded,
        (Some(_), None) => false,
        (None, _) => stored,
    };
    if recorded.is_some() && !update {
        return (false, None);
    }
    (update, Some(update))
}

#[test]
fn the_step_of_a_start_is_the_rule_it_was_taken_out_of() {
    let versions = [None, Some((0, 2, 6)), Some((0, 2, 7)), Some((0, 2, 8)), Some((0, 3, 0)), Some((1, 0, 0))];
    for recorded in versions {
        for running in versions {
            for stored in [false, true] {
                let (says, record) = start_step(recorded, running, stored);
                let written = match record {
                    Record::Nothing => None,
                    Record::Unsaved => Some(false),
                    Record::Saved => Some(true),
                };
                assert_eq!((says, written), inline_rule(recorded, running, stored), "{recorded:?} {running:?} {stored}");
            }
        }
    }
}
