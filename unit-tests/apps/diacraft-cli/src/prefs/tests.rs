//! What a session of the command line changes of the proofing settings is saved as it is made.

use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::prefs::{EnginePrefs, Location, Profile};
use serde_json::json;

use super::person_with;
use crate::give_proofing;

#[test]
fn a_word_a_command_adds_is_saved_as_it_is_made() {
    let dir = std::env::temp_dir().join(format!("diacraft-cli-proofing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    let (profile, _) = Profile::<EnginePrefs>::open(Location::Dir(dir.clone()));
    let shared = Arc::new(Mutex::new(profile));
    let person = person_with(Some(&shared), None, false);
    let mut session = Session::new();
    give_proofing(&mut session, &person);
    session.execute("dictionary.add_word", &json!({"word": "zork"})).expect("the word is added");
    assert_eq!(std::fs::read_to_string(dir.join("proofing/dictionaries/Custom.dic")).expect("the file"), "zork\n");
    assert!(std::fs::read_to_string(dir.join("config.toml")).expect("the settings").contains("Custom.dic"));
    std::fs::remove_dir_all(&dir).expect("the folder is removed");
}
