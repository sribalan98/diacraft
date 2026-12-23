//! One paragraph checked: the filters over craft-proof, the offsets in characters, the languages of the runs.

use diacraft_doc::lang::Effective;
use diacraft_proof::dicts::{CustomDictionaries, Dictionary, IgnoreList, read};
use diacraft_proof::{
    FIELD_SEPARATOR, Kind, MAX_PIECE_BYTES, MAX_TEXT_CHARS_CHECKED, MAX_WORD_CHARS, Options, Span, Why, Words, Work, check_paragraph, suggest,
};
use proptest::prelude::*;

use crate::support::{AFF, all, check, dic, english, found, held, language, sources, tag};

#[test]
fn a_misspelled_word_is_found_with_its_characters() {
    let _held = held();
    let s = sources();
    // Two letters of two bytes before the word: the finding counts characters, not bytes.
    let text = "éé the zzqx sat";
    let checked = check(&s, text, &all(text, "en-US"), &Options::default());
    let zz = checked.findings.iter().find(|f| f.word == "zzqx").expect("zzqx is found");
    assert_eq!((zz.start, zz.end, zz.kind), (7, 11, Kind::Spelling));
    assert_eq!(zz.language, Some(tag("en-US")));
    assert!(!zz.locked);
    assert!(checked.unchecked.is_empty());
    assert!(!checked.truncated);
}

#[test]
fn a_run_of_no_language_is_not_checked() {
    let _held = held();
    let s = sources();
    let text = "zzqx wwqx";
    let spans = [Span { range: 0..4, language: Effective::None }, Span { range: 5..9, language: language("en-US") }];
    assert_eq!(found(&check(&s, text, &spans, &Options::default())), ["wwqx"]);
}

#[test]
fn text_no_span_covers_is_not_checked() {
    let _held = held();
    let s = sources();
    let text = "zzqx wwqx vvqx";
    let spans = [Span { range: 5..9, language: language("en-US") }];
    assert_eq!(found(&check(&s, text, &spans, &Options::default())), ["wwqx"]);
}

#[test]
fn a_language_with_no_dictionary_is_named_and_not_checked() {
    let _held = held();
    let s = sources();
    let text = "zzqx wwqx and zzqx";
    let spans = [
        Span { range: 0..4, language: language("qaa") },
        Span { range: 5..9, language: language("en-US") },
        Span { range: 10..18, language: language("qaa") },
    ];
    let checked = check(&s, text, &spans, &Options::default());
    assert_eq!(found(&checked), ["wwqx"]);
    assert_eq!(checked.unchecked.len(), 1, "named once: {:?}", checked.unchecked);
    assert_eq!(checked.unchecked[0].language, tag("qaa"));
    assert!(matches!(checked.unchecked[0].why, Why::Missing(_)), "{:?}", checked.unchecked[0].why);
}

#[test]
fn overlapping_and_reversed_spans_take_the_first_and_never_leave_the_text() {
    let _held = held();
    let s = sources();
    let text = "zzqx wwqx";
    #[expect(clippy::reversed_empty_ranges, reason = "a reversed range is the input under test")]
    let spans = [
        Span { range: 0..100, language: language("en-US") },
        Span { range: 5..9, language: Effective::None },
        Span { range: 8..2, language: Effective::None },
        Span { range: usize::MAX - 1..usize::MAX, language: language("en-US") },
    ];
    assert_eq!(found(&check(&s, text, &spans, &Options::default())), ["zzqx", "wwqx"]);
}

#[test]
fn a_word_across_two_languages_is_checked_in_the_language_of_its_first_letter() {
    let _held = held();
    let s = sources();
    // "cat" is English and "Katze" is German: a word that starts in the other language keeps the first letter's.
    let text = "Katze Katze";
    let english_first = [Span { range: 0..3, language: language("en-US") }, Span { range: 3..11, language: language("de-DE") }];
    assert_eq!(found(&check(&s, text, &english_first, &Options { flag_repeated: false, ..Options::default() })), ["Katze"]);
}

#[test]
fn a_field_splits_the_word_it_stands_in() {
    let _held = held();
    let s = sources();
    let text = format!("ca{FIELD_SEPARATOR}t cat{FIELD_SEPARATOR}cat");
    // "ca" and "t" are two words ("t" is one letter and is not checked); the repeated word has the field between.
    assert_eq!(english(&s, &text), ["ca"]);
}

#[test]
fn words_in_capitals_of_any_length_numbers_and_addresses_are_skipped_unless_asked() {
    let _held = held();
    let s = sources();
    let text = r"ORGANISATIONS b2bx \\server\teh C:\teh\x www.zzqx.org user@zzqx.org /usr/zzqx/lib zzqx";
    assert_eq!(english(&s, text), ["zzqx"], "the default options skip them all");
    let on = Options { ignore_uppercase: false, ignore_numbers: false, ignore_internet: false, ..Options::default() };
    let words = check(&s, text, &all(text, "en-US"), &on);
    for word in ["ORGANISATIONS", "b2bx", "server", "www", "usr"] {
        assert!(words.findings.iter().any(|f| f.word.contains(word)), "{word} is flagged: {:?}", found(&words));
    }
}

#[test]
fn a_repeated_word_is_found_on_the_second_when_asked() {
    let _held = held();
    let s = sources();
    let text = "the cat cat sat sat,  cat";
    let checked = check(&s, text, &all(text, "en-US"), &Options::default());
    let repeated: Vec<_> = checked.findings.iter().filter(|f| f.kind == Kind::Repeated).map(|f| (f.word.as_str(), f.start)).collect();
    assert_eq!(repeated, [("cat", 8), ("sat", 16)]);
    let off = Options { flag_repeated: false, ..Options::default() };
    assert_eq!(found(&check(&s, text, &all(text, "en-US"), &off)), Vec::<&str>::new());
}

#[test]
fn a_repeated_word_that_is_misspelled_is_one_finding() {
    let _held = held();
    let s = sources();
    let text = "zzqx zzqx";
    let checked = check(&s, text, &all(text, "en-US"), &Options::default());
    let kinds: Vec<_> = checked.findings.iter().map(|f| (f.start, f.kind)).collect();
    assert_eq!(kinds, [(0, Kind::Spelling), (5, Kind::Repeated)]);
}

#[test]
fn east_asian_letters_are_never_checked() {
    let _held = held();
    let s = sources();
    assert_eq!(english(&s, "zzqx漢字 漢字 かな 한글 cat"), ["zzqx"], "the Latin letters before the East Asian ones are a word of their own");
    assert_eq!(english(&s, "cat 漢 cat"), Vec::<String>::new(), "a repeated word with an East Asian letter between is not one");
}

#[test]
fn hangul_in_a_korean_run_is_checked_when_its_dictionary_is_ready() {
    let _held = held();
    let s = sources();
    // A previous test in this binary may have left the Korean pair registered.
    let _ = s.unregister(&tag("ko-KR"));
    let aff = "SET UTF-8\nTRY 가나다라마바사아자차카타파하\n";
    s.register(&tag("ko-KR"), aff.as_bytes(), dic(&["한국"]).as_bytes()).expect("Korean registers");
    let text = "한국 가나";
    let checked = check(&s, text, &all(text, "ko-KR"), &Options::default());
    assert_eq!(found(&checked), ["가나"]);
    let finding = checked.findings.first().expect("a finding");
    assert_eq!((finding.start, finding.end), (3, 5));
    assert_eq!(finding.language, Some(tag("ko-KR")));
    assert!(s.unregister(&tag("ko-KR")));
    let missing = sources();
    let checked = check(&missing, text, &all(text, "ko-KR"), &Options::default());
    assert!(checked.findings.is_empty(), "{:?}", found(&checked));
    assert_eq!(checked.unchecked.len(), 1);
    assert_eq!(checked.unchecked[0].language, tag("ko-KR"));
}

#[test]
fn hangul_in_another_language_is_passed_over() {
    let _held = held();
    let s = sources();
    let text = "한국 가나";
    let checked = check(&s, text, &all(text, "en-US"), &Options::default());
    assert!(checked.findings.is_empty(), "{:?}", found(&checked));
    assert!(checked.unchecked.is_empty());
}

#[test]
fn hanja_in_a_korean_run_is_passed_over() {
    let _held = held();
    let s = sources();
    let _ = s.unregister(&tag("ko-KR"));
    let aff = "SET UTF-8\nTRY 가나다라마바사아자차카타파하\n";
    s.register(&tag("ko-KR"), aff.as_bytes(), dic(&["한국"]).as_bytes()).expect("Korean registers");
    let text = "漢字 한국";
    let checked = check(&s, text, &all(text, "ko-KR"), &Options::default());
    assert!(checked.findings.is_empty(), "{:?}", found(&checked));
    assert!(s.unregister(&tag("ko-KR")));
}

#[test]
fn a_word_over_64_characters_is_left_alone() {
    let _held = held();
    let s = sources();
    let long = "z".repeat(MAX_WORD_CHARS + 1);
    let at_cap = "q".repeat(MAX_WORD_CHARS);
    let text = format!("{long} {at_cap} {long} {long}");
    assert_eq!(english(&s, &text), [at_cap]);
}

#[test]
fn custom_words_are_right_in_the_languages_of_their_dictionary() {
    let _held = held();
    let s = sources();
    s.register(&tag("en-GB"), AFF.as_bytes(), dic(&["the"]).as_bytes()).expect("British registers");
    let list = |words: &str| read(words.as_bytes()).expect("a list");
    let entry =
        |language: &str| Dictionary { name: language.to_owned(), file: format!("{language}.dic"), language: language.to_owned(), default: false };
    let mut custom = CustomDictionaries::default();
    assert!(custom.add(entry("all"), &list("Zzqx\n")));
    assert!(custom.add(entry("en"), &list("wwqx\n")));
    assert!(custom.add(entry("en-US"), &list("vvqx\n")));
    let ignored = IgnoreList::default();
    let words = Words { custom: &custom, ignored: &ignored };
    let run = |language_tag: &str, options: &Options| {
        let text = "zzqx wwqx vvqx";
        let checked = check_paragraph(text, &all(text, language_tag), options, &words, &s, &mut Work::default());
        checked.findings.into_iter().map(|f| f.word).collect::<Vec<_>>()
    };
    assert_eq!(run("en-US", &Options::default()), Vec::<String>::new(), "all, en and en-US");
    assert_eq!(run("en-GB", &Options::default()), ["vvqx"], "en serves en-GB, en-US does not");
    assert_eq!(run("de-DE", &Options::default()), ["wwqx", "vvqx"], "the dictionary for every language serves German too");
    let main_only = Options { main_dictionary_only: true, ..Options::default() };
    assert_eq!(run("en-US", &main_only), ["zzqx", "wwqx", "vvqx"]);
}

#[test]
fn the_ignore_all_list_drops_a_word_in_any_case_and_every_language() {
    let _held = held();
    let s = sources();
    let custom = CustomDictionaries::default();
    let mut ignored = IgnoreList::default();
    assert!(ignored.add("ZZQX").expect("one word"));
    assert!(!ignored.add("zzqx").expect("there already"));
    assert!(ignored.add("two words").is_err());
    let main_only = Options { main_dictionary_only: true, ..Options::default() };
    let words = Words { custom: &custom, ignored: &ignored };
    let text = "zzqx and Zzqx wwqx";
    let checked = check_paragraph(text, &all(text, "en-US"), &main_only, &words, &s, &mut Work::default());
    assert_eq!(checked.findings.iter().map(|f| f.word.as_str()).collect::<Vec<_>>(), ["wwqx"], "Ignore All serves the main dictionaries too");
    ignored.clear();
    assert!(ignored.is_empty());
}

#[test]
fn a_long_paragraph_is_cut_at_white_space_and_no_word_is_lost() {
    let _held = held();
    let s = sources();
    // Words of five characters fill the first piece, so the marker word straddles the 64 KiB cut unless the cut moves back to the space before it.
    let filler = "cat. ".repeat(MAX_PIECE_BYTES / 5);
    let text = format!("{filler}zzqxzzqxzz cat zzqx");
    let checked = check(&s, &text, &all(&text, "en-US"), &Options::default());
    let chars = filler.chars().count();
    assert_eq!(checked.findings.iter().map(|f| (f.start, f.word.as_str())).collect::<Vec<_>>(), [(chars, "zzqxzzqxzz"), (chars + 15, "zzqx")]);
}

#[test]
fn text_past_a_million_characters_is_not_read_and_the_answer_says_so() {
    let _held = held();
    let s = sources();
    // No word repeats the one before it: a full stop stands between them.
    let mut text = "cat. ".repeat(MAX_TEXT_CHARS_CHECKED / 5);
    text.push_str("zzqx");
    let checked = check(&s, &text, &all(&text, "en-US"), &Options::default());
    assert!(checked.truncated);
    assert!(checked.findings.is_empty());
    let short = "zzqx";
    assert!(!check(&s, short, &all(short, "en-US"), &Options::default()).truncated);
}

#[test]
fn work_counts_the_bytes_and_the_words_read() {
    let _held = held();
    let s = sources();
    let (custom, ignored) = (CustomDictionaries::default(), IgnoreList::default());
    let words = Words { custom: &custom, ignored: &ignored };
    let text = "the cat sat";
    let mut work = Work::default();
    check_paragraph(text, &all(text, "en-US"), &Options::default(), &words, &s, &mut work);
    check_paragraph(text, &all(text, "en-US"), &Options::default(), &words, &s, &mut work);
    assert_eq!(work, Work { bytes: 22, words: 6 });
}

#[test]
fn the_grammar_option_makes_no_finding_yet() {
    let _held = held();
    let s = sources();
    let on = Options { grammar: true, ..Options::default() };
    let text = "a apple  the cat .";
    let checked = check(&s, text, &all(text, "en-US"), &on);
    assert!(checked.findings.iter().all(|f| f.kind != Kind::Grammar), "{:?}", checked.findings);
}

#[test]
fn suggestions_come_from_the_main_dictionary_and_are_capped() {
    let _held = held();
    let s = sources();
    let found = suggest("catt", &tag("en-US"), 5, &s);
    assert!(found.iter().any(|w| w == "cat"), "{found:?}");
    assert!(found.len() <= 5);
    assert!(suggest("catt", &tag("en-US"), usize::MAX, &s).len() <= diacraft_proof::MAX_SUGGESTIONS);
    assert!(suggest("catt", &tag("en-US"), 0, &s).is_empty());
    assert!(suggest(&"z".repeat(MAX_WORD_CHARS + 1), &tag("en-US"), 5, &s).is_empty());
    assert!(suggest("catt", &tag("qaa"), 5, &s).is_empty(), "no dictionary, no suggestion");
}

fn a_piece() -> impl Strategy<Value = String> {
    prop_oneof![
        prop::sample::select(vec![
            "the",
            "cat",
            "zzqx",
            "a",
            "Katze",
            "漢字",
            "é",
            "can't",
            "b2bx",
            "\\\\srv\\x",
            "www.a.b",
            " ",
            "  ",
            ".",
            "-",
            "'"
        ])
        .prop_map(str::to_owned),
        "[ -~é漢\u{fffc}\u{301}]{0,6}",
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    #[test]
    fn findings_are_in_the_text_in_order_and_do_not_overlap(
        parts in prop::collection::vec(a_piece(), 0..24),
        spans in prop::collection::vec((0_usize..80, 0_usize..40, 0_usize..4), 0..8),
    ) {
        let _held = held();
        let s = sources();
        let text = parts.concat();
        let spans: Vec<Span> = spans
            .iter()
            .map(|&(from, len, which)| {
                let language = match which {
                    0 => language("en-US"),
                    1 => language("de-DE"),
                    2 => language("qaa"),
                    _ => Effective::None,
                };
                Span { range: from..from + len, language }
            })
            .collect();
        let chars: Vec<char> = text.chars().collect();
        let checked = check(&s, &text, &spans, &Options::default());
        let mut end = 0;
        for f in &checked.findings {
            prop_assert!(f.start >= end && f.start < f.end && f.end <= chars.len(), "{f:?} after {end}");
            prop_assert_eq!(chars[f.start..f.end].iter().collect::<String>(), f.word.clone());
            end = f.end;
        }
    }
}
