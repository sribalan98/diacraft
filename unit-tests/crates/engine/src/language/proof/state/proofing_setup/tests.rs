use super::*;
use diacraft_prefs::{DictionaryEntry, EnginePrefs, FileName, LocaleSource};

#[test]
fn a_listed_dictionary_is_taken_among_more_files_than_the_setup_keeps() {
    let mut profile = Profile::<EnginePrefs>::in_memory(LocaleSource::Fixed(None));
    for i in 0..64 {
        let file = FileName::new(FileKind::Dictionary, &format!("a{i:02}.dic")).unwrap();
        profile.write_file(&file, b"unlisted\n").unwrap();
    }
    let z = FileName::new(FileKind::Dictionary, "z.dic").unwrap();
    profile.write_file(&z, b"listed\n").unwrap();
    profile.update(|prefs| {
        prefs.proofing.dictionaries =
            vec![DictionaryEntry { name: "Z".to_owned(), file: "z.dic".to_owned(), language: "all".to_owned(), default: true }];
    });
    let setup = ProofingSetup::from_profile(&profile);
    let names: Vec<&str> = setup.files.iter().map(|(name, _)| name.as_str()).collect();
    assert!(setup.files.iter().any(|(name, bytes)| name == "z.dic" && bytes == b"listed\n"), "{names:?}");
}
