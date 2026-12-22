//! A dictionary added from a file: the pairs an archive holds, their names and languages, and what is refused.

use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_proof::sources::{ImportError, MAX_ARCHIVE_BYTES, MAX_ARCHIVE_ENTRIES, MAX_IMPORT_PAIRS, import_archive, language_of_stem, pair};

use crate::support::{AFF, GERMAN, dic};

fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ArchiveWriter::new();
    for (name, data) in entries {
        writer.add(name, data, Method::Stored).expect("an entry");
    }
    writer.finish().expect("an archive")
}

#[test]
fn a_file_name_says_its_language() {
    let cases = [
        ("de_DE_frami", Some("de-DE")),
        ("de_DE", Some("de-DE")),
        ("en-US", Some("en-US")),
        ("sr_Latn_RS", Some("sr-Latn-RS")),
        ("es_419", Some("es-419")),
        ("ca_ES-valencia", Some("ca-ES")),
        ("fr", Some("fr")),
        ("hyph_de_DE", None),
        ("words", None),
        ("", None),
    ];
    for (stem, expected) in cases {
        assert_eq!(language_of_stem(stem).map(|t| t.to_string()).as_deref(), expected, "{stem}");
    }
}

#[test]
fn an_archive_gives_its_pairs_with_their_licences() {
    let words = dic(GERMAN);
    let bytes = zip(&[
        ("README_extension.txt", b"about"),
        ("de/de_DE.aff", AFF.as_bytes()),
        ("de/de_DE.dic", words.as_bytes()),
        ("de/COPYING_GPL", b"licence"),
        ("de/LICENSE.txt", b"licence too"),
        ("de/hyph_de_DE.dic", b"no aff beside it"),
        ("nl/nl_NL.aff", AFF.as_bytes()),
        ("nl/nl_NL.dic", words.as_bytes()),
    ]);
    let pairs = import_archive(&bytes).expect("two pairs");
    assert_eq!(pairs.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["de_DE", "nl_NL"]);
    assert_eq!(pairs[0].language.as_ref().map(ToString::to_string).as_deref(), Some("de-DE"));
    assert_eq!(pairs[0].aff, AFF.as_bytes());
    assert_eq!(pairs[0].licences.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["COPYING_GPL", "LICENSE.txt"]);
    assert!(pairs[1].licences.is_empty(), "a licence serves the pair beside it");
}

#[test]
fn a_file_without_a_pair_and_a_damaged_archive_are_refused() {
    assert_eq!(import_archive(&zip(&[("de_DE.dic", b"1\nx\n")])), Err(ImportError::NoPair));
    assert!(matches!(import_archive(b"not a zip"), Err(ImportError::Archive(_))));
}

#[test]
fn a_name_that_would_leave_the_folder_is_refused() {
    let words = dic(GERMAN);
    let mut bytes = zip(&[("xx/de_DE.aff", AFF.as_bytes()), ("xx/de_DE.dic", words.as_bytes())]);
    // The writer refuses `..` itself: the names are patched in the bytes, the same length.
    let patched: Vec<usize> = bytes.windows(3).enumerate().filter(|(_, w)| *w == b"xx/").map(|(at, _)| at).collect();
    for at in patched {
        bytes[at..at + 3].copy_from_slice(b"../");
    }
    let refused = import_archive(&bytes).expect_err("a traversal");
    assert!(refused.to_string().contains("leave"), "{refused}");
}

#[test]
fn a_pair_is_refused_for_its_name_its_words_and_its_size() {
    let words = dic(GERMAN);
    for name in ["a b", ".hidden", "a/b", "", "é"] {
        assert!(matches!(pair(name, AFF.into(), words.clone().into_bytes()), Err(ImportError::Name(_))), "{name}");
    }
    assert!(matches!(pair("de_DE", AFF.into(), b"0\n".to_vec()), Err(ImportError::Unreadable { .. })));
    assert!(matches!(pair("de_DE", AFF.into(), Vec::new()), Err(ImportError::Unreadable { .. })));
    assert!(matches!(pair("de_DE", b"SET NONSENSE-8859-99\n".to_vec(), words.clone().into_bytes()), Err(ImportError::Unreadable { .. })));
    let good = pair("de_DE", AFF.into(), words.into_bytes()).expect("a pair");
    assert_eq!(good.language.map(|t| t.to_string()).as_deref(), Some("de-DE"));
}

#[test]
fn an_archive_past_its_caps_is_refused() {
    assert_eq!(import_archive(&vec![0; MAX_ARCHIVE_BYTES + 1]), Err(ImportError::TooBig));
    let names: Vec<String> = (0..=MAX_ARCHIVE_ENTRIES).map(|i| format!("f{i}")).collect();
    let entries: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
    let refused = import_archive(&zip(&entries)).expect_err("too many entries");
    assert!(matches!(refused, ImportError::Archive(_)), "{refused}");
    let words = dic(GERMAN);
    let many: Vec<String> = (0..=MAX_IMPORT_PAIRS).flat_map(|i| [format!("p{i:03}.aff"), format!("p{i:03}.dic")]).collect();
    let entries: Vec<(&str, &[u8])> =
        many.iter().map(|n| (n.as_str(), if n.ends_with(".aff") { AFF.as_bytes() } else { words.as_bytes() })).collect();
    assert_eq!(import_archive(&zip(&entries)), Err(ImportError::TooManyPairs));
}

/// Each pair of a folder takes a copy of the folder's licence files, so the copies count toward what the files of one archive may take once opened: 256 MiB, the
/// `MAX_OPENED_BYTES` of `sources/import.rs`. Seventeen pairs beside sixteen licences of 1 MiB would hand out 272 MiB of copies.
#[test]
fn the_copies_of_a_folders_licences_count_toward_what_an_archive_may_open_to() {
    const OPENED: usize = 256 << 20;
    let words = dic(GERMAN);
    let licence = vec![b'x'; 1 << 20];
    let mut entries: Vec<(String, &[u8])> = (0..16).map(|i| (format!("de/LICENSE{i:02}"), licence.as_slice())).collect();
    for i in 0..17 {
        entries.push((format!("de/de_DE_{i:02}.aff"), AFF.as_bytes()));
        entries.push((format!("de/de_DE_{i:02}.dic"), words.as_bytes()));
    }
    let entries: Vec<(&str, &[u8])> = entries.iter().map(|(name, data)| (name.as_str(), *data)).collect();
    let bytes = zip(&entries);
    match import_archive(&bytes) {
        Err(refused) => assert!(matches!(refused, ImportError::Archive(_)), "{refused}"),
        Ok(pairs) => {
            let opened: usize =
                pairs.iter().map(|p| p.aff.len() + p.dic.len() + p.licences.iter().map(|(_, licence)| licence.len()).sum::<usize>()).sum();
            assert!(opened <= OPENED, "{} pairs hand out {opened} bytes from an archive of {} bytes", pairs.len(), bytes.len());
        }
    }
}
