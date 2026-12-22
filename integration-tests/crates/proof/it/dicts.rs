//! Custom dictionaries and Ignore All: which run a dictionary serves, the form a word is matched by, and the caps.

use diacraft_proof::dicts::{
    CustomDictionaries, DictError, Dictionary, IgnoreList, MAX_DICT_FILE, MAX_DICT_WORDS, MAX_DICTIONARIES, read, serves, word_key, write,
};

use crate::support::tag;

#[test]
fn a_dictionary_serves_its_tag_and_the_tags_that_extend_it() {
    let cases = [
        ("all", "en-US", true),
        ("ALL", "de-DE", true),
        ("en", "en-US", true),
        ("en", "en", true),
        ("EN", "en-GB", true),
        ("en-US", "en-US", true),
        ("en-US", "en-GB", false),
        ("en-US", "en", false),
        ("en", "eng-US", false),
        ("sr", "sr-Latn-RS", true),
        ("sr-Latn", "sr-Latn-RS", true),
        ("sr-Latn", "sr-Cyrl-RS", false),
    ];
    for (dictionary, run, expected) in cases {
        assert_eq!(serves(dictionary, &tag(run)), expected, "{dictionary} serves {run}");
    }
}

#[test]
fn words_are_matched_lower_case_and_composed() {
    let composed = "Caf\u{e9}";
    let decomposed = "cafe\u{301}";
    assert_eq!(word_key(composed), word_key(decomposed));
    assert_ne!(word_key("cafe"), word_key(composed));
}

#[test]
fn a_list_reads_utf_16_and_writes_utf_8() {
    let mut utf16: Vec<u8> = vec![0xFF, 0xFE];
    utf16.extend("Zzqx\r\n# note\r\ntwo words\r\n".encode_utf16().flat_map(u16::to_le_bytes));
    let list = read(&utf16).expect("UTF-16 with a byte order mark");
    assert_eq!(list.words().collect::<Vec<_>>(), ["Zzqx"]);
    assert_eq!(list.skipped(), 1);
    assert_eq!(write(&list), b"Zzqx\n# note\ntwo words\n");
    assert_eq!(read(&vec![b'a'; MAX_DICT_FILE + 1]).map(|_| ()), Err(DictError::TooBig(MAX_DICT_FILE)));
}

#[test]
fn a_person_has_at_most_32_dictionaries() {
    let list = read(b"zzqx\n").expect("a list");
    let mut dictionaries = CustomDictionaries::default();
    assert!(dictionaries.is_empty());
    for i in 0..MAX_DICTIONARIES {
        let entry = Dictionary { name: format!("d{i}"), file: format!("d{i}.dic"), language: "all".to_owned(), default: i == 0 };
        assert!(dictionaries.add(entry, &list), "{i}");
    }
    assert!(!dictionaries.add(Dictionary::default(), &list));
    assert_eq!(dictionaries.len(), MAX_DICTIONARIES);
    assert_eq!(dictionaries.entries().next().map(|e| e.name.as_str()), Some("d0"));
    assert!(dictionaries.contains("ZZQX", &tag("fr-FR")));
    assert!(!dictionaries.contains("wwqx", &tag("fr-FR")));
}

#[test]
fn the_ignore_list_is_capped() {
    let mut ignored = IgnoreList::default();
    for i in 0..MAX_DICT_WORDS {
        assert_eq!(ignored.add(&format!("w{i}")), Ok(true));
    }
    assert_eq!(ignored.add("one-more"), Err(DictError::TooMany));
    assert_eq!(ignored.add("w1"), Ok(false), "a word already there is no more");
    assert_eq!(ignored.len(), MAX_DICT_WORDS);
    assert!(ignored.contains("W7"));
}
