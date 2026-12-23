use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::{Edit, FileHost, FileKind, FileName, LocaleSource, MemoryHost, PrefsError, PrefsHost, Profile};
use diacraft_engine::proof::ProofingSetup;
use serde_json::json;

use super::*;
use crate::app::DiacraftApp;

struct ReadOnlyDictionaryFiles {
    inner: MemoryHost,
    refuse_config: bool,
}

impl ReadOnlyDictionaryFiles {
    fn dictionary_refusal() -> PrefsError {
        PrefsError::Io("the dictionary file could not be written".to_owned())
    }
}

impl FileHost for ReadOnlyDictionaryFiles {
    fn read(&self, file: &FileName, limit: usize) -> Result<Option<Vec<u8>>, PrefsError> {
        self.inner.read(file, limit)
    }

    fn write(&self, file: &FileName, bytes: &[u8]) -> Result<(), PrefsError> {
        if file.kind() == FileKind::Dictionary {
            return Err(Self::dictionary_refusal());
        }
        self.inner.write(file, bytes)
    }

    fn remove(&self, file: &FileName) -> Result<bool, PrefsError> {
        if file.kind() == FileKind::Dictionary {
            return Err(Self::dictionary_refusal());
        }
        self.inner.remove(file)
    }

    fn list(&self, kind: FileKind) -> Result<Vec<FileName>, PrefsError> {
        self.inner.list(kind)
    }

    fn update(&self, file: &FileName, change: &mut dyn FnMut(Option<Vec<u8>>) -> Result<Edit, PrefsError>) -> Result<(), PrefsError> {
        if file.kind() == FileKind::Dictionary {
            return Err(Self::dictionary_refusal());
        }
        self.inner.update(file, change)
    }
}

impl PrefsHost for ReadOnlyDictionaryFiles {
    fn read_config(&self) -> Result<Option<String>, PrefsError> {
        self.inner.read_config()
    }

    fn write_config(&self, text: &str) -> Result<(), PrefsError> {
        if self.refuse_config {
            return Err(PrefsError::Io("the settings could not be written".to_owned()));
        }
        self.inner.write_config(text)
    }

    fn keep_broken(&self, text: &str) -> Result<String, PrefsError> {
        self.inner.keep_broken(text)
    }
}

#[test]
fn a_word_added_by_a_command_is_saved_with_the_settings_and_read_by_the_next_window() {
    let host = Arc::new(MemoryHost::default());
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    app.session.execute("dictionary.add_word", &json!({"word": "zork"})).unwrap();
    app.flush_prefs();
    let setup = ProofingSetup::from_profile(&open());
    assert_eq!(setup.options.dictionaries.len(), 1);
    assert_eq!(setup.files, [("Custom.dic".to_owned(), b"zork\n".to_vec())]);
    let mut next = DiacraftApp::new(Session::new(), None).with_prefs(open());
    let words = next.session.execute("dictionary.words", &json!({})).unwrap();
    assert_eq!(words["words"], json!(["zork"]));
}

#[test]
fn a_dictionary_change_that_cannot_be_written_is_told_in_the_notice() {
    let host = Arc::new(ReadOnlyDictionaryFiles { inner: MemoryHost::default(), refuse_config: false });
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    app.session.execute("dictionary.add_word", &json!({"word": "zork"})).unwrap();
    app.advance_prefs(&egui::Context::default());
    let notice = app.notice().unwrap_or_default();
    assert!(notice.contains("could not save its settings") && notice.contains("the dictionary file could not be written"), "{notice:?}");
    app.flush_prefs();
}

#[test]
fn a_dictionary_change_and_a_failed_settings_save_are_both_told() {
    let host = Arc::new(ReadOnlyDictionaryFiles { inner: MemoryHost::default(), refuse_config: true });
    let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
    app.session.execute("dictionary.add_word", &json!({"word": "zork"})).unwrap();
    app.advance_prefs(&egui::Context::default());
    let notice = app.notice().unwrap_or_default();
    assert!(notice.contains("the dictionary file could not be written"), "{notice:?}");
    assert!(notice.contains("the settings could not be written"), "{notice:?}");
}
