//! The Custom Dictionaries window: the person's word lists, the default first, and Edit Word List.
//!
//! Every button is one `dictionary.*` command of the engine: the lists are the person's settings, so nothing here is an undo step and nothing is written into a
//! drawing.

mod card;

use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;

/// The most dictionaries, languages and words the window keeps.
const MOST_LISTS: usize = 64;
const MOST_LANGUAGES: usize = 2_000;
const MOST_WORDS: usize = 100_000;

/// One dictionary of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Entry {
    name: String,
    file: String,
    /// `all`, or a tag.
    language: String,
    default: bool,
    words: u64,
}

/// The words of one dictionary, while Edit Word List is open.
#[derive(Default)]
struct WordList {
    file: String,
    name: String,
    words: Vec<String>,
    selected: Option<usize>,
    add: String,
    /// Delete All was pressed once and waits for the second press.
    confirm: bool,
}

/// The window while it is open.
#[derive(Default)]
pub(crate) struct DictionariesDialog {
    list: Vec<Entry>,
    selected: usize,
    /// The name being typed for a new dictionary.
    new_name: Option<String>,
    editing: Option<WordList>,
    /// The languages a dictionary can be for, as `(tag, name)`.
    languages: Vec<(String, String)>,
    error: Option<String>,
    /// A box that has just been shown takes the keyboard.
    focus: bool,
}

/// What a press chose.
enum Action {
    New,
    Create,
    CancelNew,
    Attach,
    EditWords,
    MakeDefault,
    Remove,
    SetLanguage(String),
    AddWord,
    DeleteWord,
    ClearWords,
    Back,
    Close,
}

impl DiacraftApp {
    /// Opens the window for `window.customDictionaries`, refused while Suggest from main dictionary only is on: the custom dictionaries are not used then.
    pub(crate) fn custom_dictionaries_command(&mut self) -> Result<(), String> {
        let options = self.session.execute("proofing.options", &json!({})).map_err(|e| e.to_string())?;
        if options["main_dictionary_only"] == json!(true) {
            return Err("Suggest from main dictionary only is on, so custom dictionaries are not used".to_owned());
        }
        self.open_custom_dictionaries();
        Ok(())
    }

    pub(crate) fn open_custom_dictionaries(&mut self) {
        if self.ui.proof.dictionaries.is_some() {
            return;
        }
        let languages: Vec<(String, String)> = self.session.execute("language.list", &json!({})).map_or_else(
            |_| Vec::new(),
            |answer| answer["languages"].as_array().into_iter().flatten().take(MOST_LANGUAGES).map(|l| (text(l, "tag"), text(l, "name"))).collect(),
        );
        let mut dialog = DictionariesDialog { languages, ..DictionariesDialog::default() };
        self.read_dictionaries(&mut dialog);
        self.ui.proof.dictionaries = Some(dialog);
    }

    pub(crate) fn close_custom_dictionaries(&mut self) {
        self.ui.proof.dictionaries = None;
    }

    fn read_dictionaries(&mut self, dialog: &mut DictionariesDialog) {
        let selected_file = dialog.list.get(dialog.selected).map(|entry| entry.file.clone());
        match self.session.execute("dictionary.list", &json!({})) {
            Ok(answer) => dialog.list = entries(&answer),
            Err(e) => dialog.error = Some(e.to_string()),
        }
        dialog.selected = match selected_file.and_then(|file| dialog.list.iter().position(|d| d.file == file)) {
            Some(place) => place,
            None => dialog.selected.min(dialog.list.len().saturating_sub(1)),
        };
    }

    fn read_words(&mut self, list: &mut WordList) -> Result<(), String> {
        let answer = self.session.execute("dictionary.words", &json!({"dictionary": list.file})).map_err(|e| e.to_string())?;
        list.words = answer["words"].as_array().into_iter().flatten().filter_map(Value::as_str).take(MOST_WORDS).map(str::to_owned).collect();
        list.selected = None;
        Ok(())
    }

    /// Runs `id` and says what it could not save. → its answer.
    fn run_on_dictionaries(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        let answer = self.execute(id, params).map_err(|e| e.to_string())?;
        if let Some(why) = answer["save_error"].as_str() {
            return Err(format!("the change was made for now and could not be saved: {why}"));
        }
        Ok(answer)
    }

    /// Does what a press chose, and reads the lists again.
    fn perform_on_dictionaries(&mut self, dialog: &mut DictionariesDialog, action: Action) -> Result<(), String> {
        let chosen = dialog.list.get(dialog.selected).cloned();
        match action {
            Action::Close => {}
            Action::New => {
                dialog.new_name = Some(String::new());
                dialog.focus = true;
            }
            Action::CancelNew => dialog.new_name = None,
            Action::Create => {
                let name = dialog.new_name.take().unwrap_or_default();
                let done = self.run_on_dictionaries("dictionary.new", &json!({"name": name.trim()}));
                if let Err(why) = done {
                    dialog.new_name = Some(name);
                    return Err(why);
                }
            }
            Action::Attach => self.ask_for_word_list(),
            Action::EditWords => {
                if let Some(entry) = chosen {
                    let mut list = WordList { file: entry.file, name: entry.name, ..WordList::default() };
                    self.read_words(&mut list)?;
                    dialog.editing = Some(list);
                    dialog.focus = true;
                }
            }
            Action::MakeDefault | Action::Remove => {
                if let Some(entry) = chosen {
                    let id = if matches!(action, Action::Remove) { "dictionary.detach" } else { "dictionary.set_default" };
                    self.run_on_dictionaries(id, &json!({"dictionary": entry.file}))?;
                }
            }
            Action::SetLanguage(language) => {
                if let Some(entry) = chosen {
                    self.run_on_dictionaries("dictionary.set_language", &json!({"dictionary": entry.file, "language": language}))?;
                }
            }
            Action::AddWord | Action::DeleteWord | Action::ClearWords => {
                self.change_words(dialog, &action)?;
                // The box for the next word keeps the keyboard.
                dialog.focus = true;
            }
            Action::Back => dialog.editing = None,
        }
        self.read_dictionaries(dialog);
        Ok(())
    }

    fn change_words(&mut self, dialog: &mut DictionariesDialog, action: &Action) -> Result<(), String> {
        let Some(mut list) = dialog.editing.take() else { return Ok(()) };
        let file = list.file.clone();
        let mut params = Map::from_iter([("dictionary".to_owned(), json!(file))]);
        let done = match action {
            Action::AddWord => {
                let word = list.add.trim().to_owned();
                params.insert("word".to_owned(), json!(word));
                self.run_on_dictionaries("dictionary.add_word", &Value::Object(params)).map(|_| list.add.clear())
            }
            Action::DeleteWord => match list.selected.and_then(|n| list.words.get(n)) {
                Some(word) => {
                    params.insert("word".to_owned(), json!(word));
                    self.run_on_dictionaries("dictionary.remove_word", &Value::Object(params)).map(|_| ())
                }
                None => Ok(()),
            },
            Action::ClearWords => self.run_on_dictionaries("dictionary.clear", &Value::Object(params)).map(|_| ()),
            _ => Ok(()),
        };
        list.confirm = false;
        let read = self.read_words(&mut list);
        dialog.editing = Some(list);
        done.and(read)
    }

    /// One frame of the window: the card and what a press on it chose.
    pub(crate) fn custom_dictionaries_dialog(&mut self, ctx: &egui::Context, t: crate::window::theme::Tokens) {
        let Some(mut dialog) = self.ui.proof.dictionaries.take() else { return };
        // A word list file that was chosen is added by now: the lists are read again when the files change.
        if self.take_word_list_added() {
            self.read_dictionaries(&mut dialog);
        }
        let action = card::show(self, ctx, t, &mut dialog);
        dialog.focus = false;
        let close = matches!(action, Some(Action::Close));
        self.ui.proof.dictionaries = Some(dialog);
        if close {
            self.close_custom_dictionaries();
        } else if let Some(action) = action
            && let Some(mut dialog) = self.ui.proof.dictionaries.take()
        {
            dialog.error = self.perform_on_dictionaries(&mut dialog, action).err();
            self.ui.proof.dictionaries = Some(dialog);
            ctx.request_repaint();
        }
    }
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn entries(answer: &Value) -> Vec<Entry> {
    let mut list: Vec<Entry> = answer
        .as_array()
        .into_iter()
        .flatten()
        .take(MOST_LISTS)
        .map(|d| Entry {
            name: text(d, "name"),
            file: text(d, "file"),
            language: text(d, "language"),
            default: d.get("default").and_then(Value::as_bool) == Some(true),
            words: d.get("words").and_then(Value::as_u64).unwrap_or(0),
        })
        .collect();
    list.sort_by_key(|d| !d.default);
    list
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/dictionaries_dialog/tests.rs"]
mod tests;
