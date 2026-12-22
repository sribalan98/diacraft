//! Delete file moves a file to the system's bin (vector): the question names the file and its folder,
//! Cancel is the default, the file goes to the bin, a bin that refuses leaves it where it is, and one that cannot take it is asked about again before a permanent delete. **No test reaches the person's bin**: each gives
//! the window a bin of its own, a folder of the test's ([`FolderBin`]).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::system_bin::{Outcome, SystemBin, Taken, platform_system_name};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::key;
use crate::edit::text::text_edit::labelled_window;
use crate::support::{Rest, TempDir, Window, call, controlled_with, fast_window, press};

const BYTES: &[u8] = b"a drawing the person may want back from the bin";

const WHY: &str = "it is on a network path";

/// A bin that is a folder of the test's: a file it takes is moved there under its own name. It can be made to refuse, with the words a system's bin gives.
pub struct FolderBin {
    folder: PathBuf,
    refusal: Option<String>,
    /// Why this bin cannot take a file, for a bin that can only say so: the window then asks about a permanent delete.
    cannot: Option<String>,
    /// The words of a permanent delete, of a file or a copy, that fails.
    delete_refusal: Option<String>,
    /// A folder of copies, for a bin that deletes the file and does not show it: it keeps a copy there.
    copies: Option<PathBuf>,
    /// For a bin with a folder of copies: the words of a move that then fails with the file still in its folder (the shell skipped it), which removes the copy.
    skips: Option<String>,
    /// What the move waits for once it has told where the copy is.
    hold: Mutex<Option<Receiver<()>>>,
    /// What the bin waits for after it has copied the file and before it tells where the copy is (a copy on a slow disk).
    copy_hold: Mutex<Option<Receiver<()>>>,
    /// How many times the bin has told where its copy is.
    copied_count: AtomicUsize,
    calls: AtomicUsize,
    deletes: AtomicUsize,
    taken: Mutex<Vec<PathBuf>>,
}

impl FolderBin {
    pub fn new(folder: PathBuf) -> Arc<FolderBin> {
        FolderBin::of(folder, None, None, None)
    }

    /// A bin that takes a file from its folder and does not show it, with a copy kept in `copies`.
    pub fn losing(folder: PathBuf, copies: PathBuf, delete_refusal: Option<&str>) -> Arc<FolderBin> {
        std::fs::create_dir_all(&copies).unwrap();
        let mut bin = FolderBin::of(folder, None, None, delete_refusal);
        Arc::get_mut(&mut bin).unwrap().copies = Some(copies);
        bin
    }

    /// A bin that keeps a copy in `copies`, then fails with `words` and leaves the file where it is, as a bin whose system skipped the file does; the copy goes.
    pub fn skipping(folder: PathBuf, copies: PathBuf, words: &str) -> Arc<FolderBin> {
        let mut bin = FolderBin::losing(folder, copies, None);
        Arc::get_mut(&mut bin).unwrap().skips = Some(words.to_owned());
        bin
    }

    pub fn refusing(folder: PathBuf, words: &str) -> Arc<FolderBin> {
        FolderBin::of(folder, Some(words), None, None)
    }

    /// A bin that cannot take any file, for the reason `why`; a permanent delete fails with `delete_refusal` when it is given.
    pub fn without_bin(folder: PathBuf, why: &str, delete_refusal: Option<&str>) -> Arc<FolderBin> {
        FolderBin::of(folder, None, Some(why), delete_refusal)
    }

    fn of(folder: PathBuf, refusal: Option<&str>, cannot: Option<&str>, delete_refusal: Option<&str>) -> Arc<FolderBin> {
        std::fs::create_dir_all(&folder).unwrap();
        let owned = |words: Option<&str>| words.map(str::to_owned);
        Arc::new(FolderBin {
            folder,
            refusal: owned(refusal),
            cannot: owned(cannot),
            delete_refusal: owned(delete_refusal),
            copies: None,
            skips: None,
            hold: Mutex::new(None),
            copy_hold: Mutex::new(None),
            copied_count: AtomicUsize::new(0),
            calls: AtomicUsize::new(0),
            deletes: AtomicUsize::new(0),
            taken: Mutex::new(Vec::new()),
        })
    }

    /// How many permanent deletes were asked.
    pub fn deletes(&self) -> usize {
        self.deletes.load(Ordering::SeqCst)
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    /// How many times the bin has told where its copy is.
    pub fn copies_told(&self) -> usize {
        self.copied_count.load(Ordering::SeqCst)
    }

    /// Where the file called `name` is in the bin.
    pub fn holds(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
}

impl SystemBin for FolderBin {
    fn name(&self) -> &str {
        "Test Bin"
    }

    fn take(&self, path: &Path, copied: &dyn Fn(&Path)) -> Result<Taken, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(words) = &self.refusal {
            return Err(words.clone());
        }
        let name = path.file_name().ok_or("no name")?;
        if let Some(copies) = &self.copies {
            let copy = copies.join(name);
            std::fs::copy(path, &copy).map_err(|e| e.to_string())?;
            if let Some(hold) = self.copy_hold.lock().unwrap().take() {
                hold.recv().ok();
            }
            copied(&copy);
            self.copied_count.fetch_add(1, Ordering::SeqCst);
            if let Some(hold) = self.hold.lock().unwrap().take() {
                hold.recv().ok();
            }
            if let Some(words) = &self.skips {
                std::fs::remove_file(&copy).map_err(|e| e.to_string())?;
                return Err(words.clone());
            }
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
            return Ok(Taken::NotShown { copy });
        }
        if let Some(hold) = self.hold.lock().unwrap().take() {
            hold.recv().ok();
        }
        let to = self.folder.join(name);
        std::fs::rename(path, &to).map_err(|e| e.to_string())?;
        self.taken.lock().unwrap().push(to);
        Ok(Taken::InBin)
    }

    fn delete_copy(&self, copy: &Path) -> Result<(), String> {
        self.delete_permanently(copy)
    }

    /// What is in the folder of copies.
    fn kept_copies(&self) -> Option<(usize, PathBuf)> {
        let copies = self.copies.as_ref()?;
        let count = std::fs::read_dir(copies).ok()?.count();
        (count > 0).then(|| (count, copies.clone()))
    }

    fn cannot_take(&self, _path: &Path) -> Option<String> {
        self.cannot.clone()
    }

    /// Deletes a file of the test's own temporary folder, as a host's permanent delete does.
    fn delete_permanently(&self, path: &Path) -> Result<(), String> {
        self.deletes.fetch_add(1, Ordering::SeqCst);
        if let Some(words) = &self.delete_refusal {
            return Err(words.clone());
        }
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}

/// A window with no drawing, and the bin `bin` when there is one.
fn bin_window(bin: Option<Arc<FolderBin>>) -> Window {
    let mut app = DiacraftApp::new(Session::new(), None);
    if let Some(bin) = bin {
        app = app.with_system_bin(bin);
    }
    let mut w = fast_window(app, [1000.0, 700.0]);
    w.rest();
    w
}

fn refused(w: &Window) -> String {
    match w.state().bin_outcome() {
        Some(Outcome::Refused(words)) => words.clone(),
        other => panic!("no refusal: {other:?}"),
    }
}

/// The question names the file and its folder; Enter, with Cancel the default, and Escape leave the file and ask the bin nothing; Move to {bin} moves it, with
/// its bytes, into the bin.
#[test]
fn delete_file_asks_naming_the_file_and_moves_it_to_the_bin_only_when_told() {
    let dir = TempDir::new("bin-ask");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::new(dir.file("bin"));
    let mut w = bin_window(Some(bin.clone()));
    assert!(w.state_mut().ask_to_bin(&file), "the question is asked");
    w.rest();
    assert!(w.state().bin_question_open());
    let heading = w.state().elements().iter().any(|e| e.name == "bin.move") && w.state().elements().iter().any(|e| e.name == "bin.cancel");
    assert!(heading, "the card has its two buttons");
    assert_eq!(w.state().bin_question_file(), Some(file.as_path()));
    // Enter, pressed by habit: Cancel has the keyboard, so nothing moves.
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_question_open(), "Enter is Cancel");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(bin.calls(), 0);
    // Escape too.
    assert!(w.state_mut().ask_to_bin(&file));
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_question_open());
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(bin.calls(), 0);
    // Move: the file is in the bin with its bytes, and gone from its folder.
    assert!(w.state_mut().ask_to_bin(&file));
    w.rest();
    press(&mut w, "bin.move");
    w.rest();
    assert!(!w.state().bin_question_open());
    assert!(!w.state().bin_warning_open(), "a bin that takes the file asks once");
    assert_eq!(bin.calls(), 1);
    assert_eq!(bin.deletes(), 0);
    assert!(!file.exists(), "gone from its folder");
    assert_eq!(std::fs::read(bin.holds("plan.vsdx")).unwrap(), BYTES, "in the bin, unchanged");
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Moved("plan.vsdx was moved to the Test Bin.".to_owned())));
}

/// The question's words: the file's name and the bin's in the heading, the folder under it.
#[test]
fn the_question_says_the_name_the_bin_and_the_folder() {
    let dir = TempDir::new("bin-words");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let mut w = bin_window(Some(FolderBin::new(dir.file("bin"))));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    let heading = "Move plan.vsdx to the Test Bin?";
    assert!(w.query_by_label(heading).is_some(), "the heading names the file and the bin");
    let folder = format!("It is in {}.", dir.path().display());
    assert!(w.query_by_label(&folder).is_some(), "the folder is under it");
    assert!(w.query_by_label("Move to Test Bin").is_some() && w.query_by_label("Cancel").is_some());
}

/// A bin that refuses leaves the file where it is, and says so with its reason.
#[test]
fn a_bin_that_refuses_leaves_the_file_and_says_why() {
    let dir = TempDir::new("bin-refuses");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::refusing(dir.file("bin"), "the drive has no bin.");
    let mut w = bin_window(Some(bin.clone()));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    w.rest();
    assert_eq!(bin.calls(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "still in its folder");
    assert_eq!(refused(&w), "plan.vsdx was not deleted: the drive has no bin.");
    // An error of the bin's call is a refusal, and never an offer to delete.
    assert!(!w.state().bin_warning_open());
    assert_eq!(bin.deletes(), 0);
}

/// The drawing on view's own file is refused in words, with no question and no file moved.
#[test]
fn the_drawing_open_in_the_window_is_not_moved_to_the_bin() {
    let dir = TempDir::new("bin-own");
    let bin = FolderBin::new(dir.file("bin"));
    let (mut w, own) = labelled_window(&dir, |app| app.with_system_bin(bin.clone()));
    let bytes = std::fs::read(&own).unwrap();
    assert!(!w.state_mut().ask_to_bin(&own), "no question");
    w.rest();
    assert!(!w.state().bin_question_open());
    assert_eq!(refused(&w), "labelled.vsdx was not deleted: it is the drawing open in this window.");
    assert_eq!(std::fs::read(&own).unwrap(), bytes);
    assert_eq!(bin.calls(), 0);
}

/// A window given no bin has none: Delete file refuses, and nothing reaches any bin.
#[test]
fn a_window_with_no_bin_refuses() {
    let dir = TempDir::new("bin-none");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let mut w = bin_window(None);
    assert!(!w.state_mut().ask_to_bin(&file));
    w.rest();
    assert!(!w.state().bin_question_open());
    let said = refused(&w);
    assert!(said.starts_with("plan.vsdx was not deleted: there is no ") && said.ends_with(" to move it to."), "{said}");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
}

/// What was there when the question was asked may not be there when it is answered: the window looks again, and a file gone, or a folder in its place, is refused.
#[test]
fn the_window_looks_again_before_it_moves() {
    let dir = TempDir::new("bin-again");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::new(dir.file("bin"));
    let mut w = bin_window(Some(bin.clone()));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    press(&mut w, "bin.move");
    w.rest();
    assert_eq!(bin.calls(), 0, "a folder is never moved");
    assert!(file.is_dir());
    assert!(refused(&w).starts_with("plan.vsdx was not deleted: a folder has that name now"), "{}", refused(&w));
    std::fs::remove_dir(&file).unwrap();
    assert!(!w.state_mut().ask_to_bin(&file));
    assert_eq!(refused(&w), format!("plan.vsdx was not deleted: it is no longer in {}.", dir.path().display()));
    assert_eq!(bin.calls(), 0);
}

/// Delete file, and Move to {bin} pressed, on a bin that cannot take the file: the second question is on the screen.
fn ask_twice(w: &mut Window, file: &Path) {
    assert!(w.state_mut().ask_to_bin(file), "the first question is asked");
    w.rest();
    assert!(w.state().bin_question_open() && !w.state().bin_warning_open());
    press(w, "bin.move");
    w.rest();
}

/// A bin that cannot take the file: after the first question a second one says that the file will be deleted permanently, with its name
/// and its folder, Cancel the default; Enter, Escape and Cancel delete nothing; Delete permanently deletes it, and not into the bin.
#[test]
fn a_file_the_bin_cannot_take_is_asked_about_again_and_only_the_second_yes_deletes_it() {
    let dir = TempDir::new("bin-warns");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::without_bin(dir.file("bin"), WHY, None);
    let mut w = bin_window(Some(bin.clone()));
    assert!(w.state_mut().ask_to_bin(&file));
    w.rest();
    assert!(w.query_by_label("Move plan.vsdx to the Test Bin?").is_some(), "the first question is as ever");
    press(&mut w, "bin.move");
    w.rest();
    assert!(!w.state().bin_question_open() && w.state().bin_warning_open(), "the second question");
    assert!(w.state().is_modal_open(), "it must be answered");
    assert_eq!(w.state().bin_warning_file(), Some(file.as_path()));
    let folder = format!("It is in {}.", dir.path().display());
    for words in [
        "plan.vsdx cannot be moved to the Test Bin. Delete it permanently?",
        folder.as_str(),
        "It cannot be moved because it is on a network path.",
        "It cannot be got back.",
        "Delete permanently",
        "Cancel",
    ] {
        assert!(w.query_by_label(words).is_some(), "{words}");
    }
    assert_eq!((bin.calls(), bin.deletes()), (0, 0), "nothing was asked of the bin yet");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    // Enter, pressed by habit: Cancel has the keyboard.
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_warning_open(), "Enter is Cancel");
    ask_twice(&mut w, &file);
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_warning_open(), "Escape is Cancel");
    ask_twice(&mut w, &file);
    press(&mut w, "bin.keep");
    w.rest();
    assert!(!w.state().bin_warning_open() && !w.state().bin_question_open());
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "no: nothing happens");
    assert_eq!((bin.calls(), bin.deletes()), (0, 0));
    assert_eq!(w.state().bin_outcome(), None);
    // Yes.
    ask_twice(&mut w, &file);
    press(&mut w, "bin.delete");
    w.rest();
    assert!(!w.state().bin_warning_open());
    assert!(!file.exists(), "deleted");
    assert!(!bin.holds("plan.vsdx").exists(), "and not in the bin");
    assert_eq!((bin.calls(), bin.deletes()), (0, 1));
    let said = format!("plan.vsdx in {} was permanently deleted.", dir.path().display());
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Deleted(said)));
}

/// What was there when the second question was asked may not be there when it is answered.
#[test]
fn the_window_looks_again_before_it_deletes_permanently() {
    let dir = TempDir::new("bin-warn-again");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::without_bin(dir.file("bin"), WHY, None);
    let mut w = bin_window(Some(bin.clone()));
    ask_twice(&mut w, &file);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    press(&mut w, "bin.delete");
    w.rest();
    assert_eq!(bin.deletes(), 0, "a folder is never deleted");
    assert!(file.is_dir());
    assert!(refused(&w).starts_with("plan.vsdx was not deleted: a folder has that name now"), "{}", refused(&w));
}

#[test]
fn a_permanent_delete_that_fails_says_why_and_the_file_stays() {
    let dir = TempDir::new("bin-warn-fails");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::without_bin(dir.file("bin"), WHY, Some("access is denied."));
    let mut w = bin_window(Some(bin.clone()));
    ask_twice(&mut w, &file);
    press(&mut w, "bin.delete");
    w.rest();
    assert_eq!(bin.deletes(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(refused(&w), "plan.vsdx was not deleted: access is denied.");
}

/// A program drives the window through the control channel's input: its press of Delete permanently deletes nothing and says why, and the question stays for the person.
#[test]
fn a_program_cannot_say_yes_to_a_permanent_delete() {
    let dir = TempDir::new("bin-warn-program");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::without_bin(dir.file("bin"), WHY, None);
    let given = bin.clone();
    let (mut w, tx) = controlled_with(move |app| app.with_system_bin(given));
    w.rest();
    ask_twice(&mut w, &file);
    call(&mut w, &tx, "ui.click", json!({"element": "bin.delete"})).unwrap();
    w.rest();
    assert_eq!(bin.deletes(), 0);
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(refused(&w), "plan.vsdx was not deleted: a program cannot say yes to deleting a file permanently.");
    assert!(w.state().bin_warning_open(), "the question is still the person's to answer");
    // The keyboard, handed in by a program, is a program's too.
    for k in ["tab", "enter"] {
        call(&mut w, &tx, "ui.key", json!({"key": k})).unwrap();
        w.rest();
    }
    assert_eq!(bin.deletes(), 0);
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    // The person answers.
    if !w.state().bin_warning_open() {
        ask_twice(&mut w, &file);
    }
    press(&mut w, "bin.delete");
    w.rest();
    assert_eq!(bin.deletes(), 1);
    assert!(!file.exists());
}

/// A program moves the keyboard onto Delete permanently: the person's Enter, pressed by habit, still deletes nothing. A person's click on the button does.
#[test]
fn a_program_cannot_aim_the_persons_enter_at_the_permanent_delete() {
    for keys in [&["tab"][..], &["tab", "tab"], &["tab", "tab", "tab"], &["right"], &["left"]] {
        let dir = TempDir::new("bin-warn-aim");
        let file = dir.file("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let bin = FolderBin::without_bin(dir.file("bin"), WHY, None);
        let given = bin.clone();
        let (mut w, tx) = controlled_with(move |app| app.with_system_bin(given));
        w.rest();
        ask_twice(&mut w, &file);
        for k in keys {
            call(&mut w, &tx, "ui.key", json!({"key": k})).unwrap();
            w.rest();
        }
        key(&mut w, Key::Enter, Modifiers::NONE);
        w.rest();
        assert_eq!(bin.deletes(), 0, "{keys:?}");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES, "{keys:?}");
        if !w.state().bin_warning_open() {
            ask_twice(&mut w, &file);
        }
        press(&mut w, "bin.delete");
        w.rest();
        assert_eq!(bin.deletes(), 1, "{keys:?}");
    }
}

/// A person's keys alone still reach Delete permanently: Tab to it and Enter.
#[test]
fn the_persons_own_keys_can_say_yes() {
    let dir = TempDir::new("bin-warn-keys");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::without_bin(dir.file("bin"), WHY, None);
    let mut w = bin_window(Some(bin.clone()));
    ask_twice(&mut w, &file);
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    w.rest();
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert_eq!(bin.deletes(), 1);
    assert!(!file.exists());
}

/// A window with a bin that does not show what it takes, and Delete file answered Move on `plan.vsdx`: the question about the copy is on the screen.
fn lost(dir: &TempDir, delete_refusal: Option<&str>) -> (Window, Arc<FolderBin>, PathBuf, PathBuf) {
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), delete_refusal);
    let mut w = bin_window(Some(bin.clone()));
    lose(&mut w, &file);
    (w, bin, file, dir.file("copies").join("plan.vsdx"))
}

fn lose(w: &mut Window, file: &Path) {
    std::fs::write(file, BYTES).unwrap();
    assert!(w.state_mut().ask_to_bin(file));
    w.rest();
    press(w, "bin.move");
    w.rest();
}

/// The person is told that the bin did not take the file and where its copy is, and is asked whether to delete the copy; Keep copy, Enter and Escape keep it.
#[test]
fn a_file_the_bin_does_not_show_is_told_and_its_copy_is_asked_about() {
    let dir = TempDir::new("bin-lost");
    let (mut w, bin, file, copy) = lost(&dir, None);
    assert!(!file.exists());
    assert!(w.state().bin_copy_question_open() && w.state().is_modal_open());
    let place = format!("A copy is kept in {}.", copy.display());
    for words in ["The Test Bin did not take plan.vsdx.", place.as_str(), "Delete the copy permanently?", "Delete copy", "Keep copy"] {
        assert!(w.query_by_label(words).is_some(), "{words}");
    }
    let said = format!("The Test Bin did not take plan.vsdx. A copy is kept in {}.", copy.display());
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Kept(said.clone())));
    assert_eq!(w.state().notice(), Some(said.as_str()));
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_copy_question_open(), "Enter is Keep copy");
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES, "Enter keeps the copy");
    lose(&mut w, &file);
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().bin_copy_question_open(), "Escape is Keep copy");
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES, "Escape keeps the copy");
    lose(&mut w, &file);
    press(&mut w, "bin.copy.keep");
    w.rest();
    assert!(!w.state().bin_copy_question_open());
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES, "no keeps it");
    assert_eq!(bin.deletes(), 0);
    lose(&mut w, &file);
    press(&mut w, "bin.copy.delete");
    w.rest();
    assert!(!w.state().bin_copy_question_open());
    assert!(!copy.exists());
    assert_eq!(bin.deletes(), 1);
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Deleted("The copy of plan.vsdx was permanently deleted.".to_owned())));
}

#[test]
fn a_copy_that_cannot_be_deleted_is_said_and_stays() {
    let dir = TempDir::new("bin-lost-fails");
    let (mut w, _, _, copy) = lost(&dir, Some("access is denied"));
    press(&mut w, "bin.copy.delete");
    w.rest();
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES);
    assert_eq!(refused(&w), format!("The copy of plan.vsdx was not deleted: access is denied. It is in {}.", copy.display()));
}

/// A program's press of Delete copy: nothing is deleted and the question stays.
#[test]
fn a_program_cannot_say_yes_to_deleting_a_copy() {
    let dir = TempDir::new("bin-lost-program");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
    let given = bin.clone();
    let (mut w, tx) = controlled_with(move |app| app.with_system_bin(given));
    w.rest();
    lose(&mut w, &file);
    call(&mut w, &tx, "ui.click", json!({"element": "bin.copy.delete"})).unwrap();
    w.rest();
    let copy = dir.file("copies").join("plan.vsdx");
    assert_eq!(bin.deletes(), 0);
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES);
    assert_eq!(
        refused(&w),
        format!("The copy of plan.vsdx was not deleted: a program cannot say yes to deleting a file permanently. It is in {}.", copy.display())
    );
    assert!(w.state().bin_copy_question_open());
}

/// The status bar says where the safety copy is as soon as it is made, before the move has ended.
#[test]
fn the_status_bar_says_where_the_safety_copy_is_before_the_move_ends() {
    let dir = TempDir::new("bin-copy-line");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
    let (release, hold) = channel();
    *bin.hold.lock().unwrap() = Some(hold);
    let mut w = bin_window(Some(bin));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    let said = format!("A safety copy of plan.vsdx is in {}.", dir.file("copies").join("plan.vsdx").display());
    let started = Instant::now();
    while w.state().notice() != Some(said.as_str()) && started.elapsed() < Duration::from_secs(20) {
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(w.state().notice(), Some(said.as_str()));
    assert!(w.state().binning_now(), "the move has not ended");
    assert!(file.exists());
    release.send(()).unwrap();
    let released = Instant::now();
    while w.state().binning_now() && released.elapsed() < Duration::from_secs(20) {
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!w.state().binning_now(), "the move ended");
    assert!(matches!(w.state().bin_outcome(), Some(Outcome::Kept(_))), "{:?}", w.state().bin_outcome());
    assert!(!file.exists());
}

/// Copies left when the window starts are told in one status line, after what the start already said, and nothing removes them.
#[test]
fn copies_left_are_told_when_the_window_starts() {
    let dir = TempDir::new("bin-start");
    let copies = dir.file("copies");
    let bin = FolderBin::losing(dir.file("bin"), copies.clone(), None);
    let started = |bin: &Arc<FolderBin>| DiacraftApp::new(Session::new(), None).with_system_bin(bin.clone());
    assert_eq!(started(&bin).notice(), None, "no copy, no line");
    std::fs::write(copies.join("one.vsdx"), BYTES).unwrap();
    assert_eq!(started(&bin).notice(), Some(format!("1 safety copy of a deleted drawing is in {}.", copies.display()).as_str()));
    std::fs::write(copies.join("two.vsdx"), BYTES).unwrap();
    let said = format!("2 safety copies of deleted drawings are in {}.", copies.display());
    assert_eq!(started(&bin).notice(), Some(said.as_str()));
    let after = DiacraftApp::new(Session::new(), None).with_notice("The settings could not be read.").with_system_bin(bin.clone());
    assert_eq!(after.notice(), Some(format!("The settings could not be read.; {said}").as_str()));
    drop(after);
    assert_eq!(std::fs::read_dir(&copies).unwrap().count(), 2);
}

/// Frames with no input, two milliseconds apart, until `done` holds or twenty seconds of the machine's time have passed.
fn frames_until(w: &mut Window, done: impl Fn(&Window) -> bool) {
    let started = Instant::now();
    while !done(w) && started.elapsed() < Duration::from_secs(20) {
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A bin that keeps a copy and then refuses, with the file still in its folder (the shell skipped it), ends in words on the window's frames alone: no input
/// reaches the window once the move was asked for. The refusal takes the place of the copy's line, and no question follows.
#[test]
fn a_move_refused_after_its_copy_is_said_with_no_input() {
    let dir = TempDir::new("bin-skipped");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let why = "the Recycle Bin could not take it (windows error: the item is too large for the Recycle Bin (0x80270037))";
    let bin = FolderBin::skipping(dir.file("bin"), dir.file("copies"), why);
    let mut w = bin_window(Some(bin.clone()));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    frames_until(&mut w, |w| !w.state().binning_now() && w.state().bin_outcome().is_some());
    let said = format!("plan.vsdx was not deleted: {why}.");
    assert_eq!(refused(&w), said);
    assert_eq!(w.state().notice(), Some(said.as_str()));
    assert_eq!(bin.calls(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "still in its folder");
    assert_eq!(std::fs::read_dir(dir.file("copies")).unwrap().count(), 0, "the copy went");
    assert!(!w.state().bin_copy_question_open() && !w.state().bin_warning_open());
}

/// The tester's over-limit case: the bin has kept a copy and its move does not answer (Windows waits on a question of its own). The page, which covers the
/// status bar while the File view is open, says where the copy is at once, as the status bar does; once a second of the window's time has passed with no answer, both say
/// that the bin has not answered, with no input from the person. The answer that comes later ends the move as ever.
#[test]
fn a_bin_that_does_not_answer_is_told_within_a_second() {
    let dir = TempDir::new("bin-silent");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
    let (release, hold) = channel();
    *bin.hold.lock().unwrap() = Some(hold);
    let mut w = bin_window(Some(bin));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    let copy = dir.file("copies").join("plan.vsdx");
    let copied = format!("A safety copy of plan.vsdx is in {}.", copy.display());
    frames_until(&mut w, |w| w.state().notice() == Some(copied.as_str()));
    assert_eq!(w.state().notice(), Some(copied.as_str()));
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Working(copied.clone())), "the page says it too");
    w.advance(Duration::from_millis(900));
    w.step();
    w.step();
    assert_eq!(w.state().notice(), Some(copied.as_str()), "not yet a second");
    w.advance(Duration::from_millis(100));
    w.step();
    w.step();
    let waiting = format!(
        "The Test Bin has not answered about plan.vsdx yet. {} may be asking whether to delete it permanently, in a question that may be behind this window. A safety copy \
         is kept in {}, whatever the answer.",
        platform_system_name(),
        copy.display()
    );
    assert_eq!(w.state().notice(), Some(waiting.as_str()));
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Working(waiting.clone())));
    assert!(w.state().binning_now() && file.exists(), "the move goes on");
    assert!(!w.state().bin_copy_question_open() && !w.state().bin_warning_open());
    release.send(()).unwrap();
    frames_until(&mut w, |w| !w.state().binning_now());
    assert!(matches!(w.state().bin_outcome(), Some(Outcome::Kept(_))), "{:?}", w.state().bin_outcome());
    assert!(w.state().bin_copy_question_open());
}

/// A bin that tells where its safety copy is only after it has gone unanswered keeps the warning, which now says where the copy is: the copy's line does
/// not take the place of the words that say the system may be asking a question behind this window.
#[test]
fn a_safety_copy_told_after_the_warning_keeps_the_warning() {
    let dir = TempDir::new("bin-late-copy");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
    let (release_copy, copy_hold) = channel();
    *bin.copy_hold.lock().unwrap() = Some(copy_hold);
    let (release_move, move_hold) = channel();
    *bin.hold.lock().unwrap() = Some(move_hold);
    let mut w = bin_window(Some(bin.clone()));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    frames_until(&mut w, |_| bin.calls() == 1);
    w.advance(Duration::from_secs(1));
    w.step();
    w.step();
    let waiting = format!(
        "The Test Bin has not answered about plan.vsdx yet. {} may be asking whether to delete it permanently, in a question that may be behind this window.",
        platform_system_name()
    );
    assert_eq!(w.state().notice(), Some(waiting.as_str()), "the warning is shown before the copy is told");
    // The slow copy is told at last: the warning stays, now saying where the copy is, for the system may still be asking its question.
    release_copy.send(()).unwrap();
    frames_until(&mut w, |_| bin.copies_told() == 1);
    w.step();
    w.step();
    let copy = dir.file("copies").join("plan.vsdx");
    let waiting_with_copy = format!("{waiting} A safety copy is kept in {}, whatever the answer.", copy.display());
    assert_eq!(w.state().notice(), Some(waiting_with_copy.as_str()), "the warning stays and now says where the copy is");
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Working(waiting_with_copy.clone())));
    assert!(w.state().binning_now(), "the move goes on");
    release_move.send(()).unwrap();
    frames_until(&mut w, |w| !w.state().binning_now());
    assert!(matches!(w.state().bin_outcome(), Some(Outcome::Kept(_))), "{:?}", w.state().bin_outcome());
    assert!(w.state().bin_copy_question_open());
}

/// A move with no safety copy that does not answer is told too, without a copy's place.
#[test]
fn a_bin_with_no_copy_that_does_not_answer_is_told_within_a_second() {
    let dir = TempDir::new("bin-silent-plain");
    let file = dir.file("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = FolderBin::new(dir.file("bin"));
    let (release, hold) = channel();
    *bin.hold.lock().unwrap() = Some(hold);
    let mut w = bin_window(Some(bin.clone()));
    w.state_mut().ask_to_bin(&file);
    w.rest();
    press(&mut w, "bin.move");
    frames_until(&mut w, |_| bin.calls() == 1);
    w.advance(Duration::from_secs(1));
    w.step();
    w.step();
    let waiting = format!(
        "The Test Bin has not answered about plan.vsdx yet. {} may be asking whether to delete it permanently, in a question that may be behind this window.",
        platform_system_name()
    );
    assert_eq!(w.state().notice(), Some(waiting.as_str()));
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Working(waiting)));
    release.send(()).unwrap();
    frames_until(&mut w, |w| !w.state().binning_now());
    assert_eq!(w.state().bin_outcome(), Some(&Outcome::Moved("plan.vsdx was moved to the Test Bin.".to_owned())));
}

/// Pictures of Delete file's new words, for a person to look at: the File view's message with the safety copy's line and with the words of a bin that
/// has not answered, and the second question for a file larger than the bin may hold, in light and dark, wide and narrow. Run with `BIN_LOOK_DUMP` naming a folder.
#[test]
#[ignore = "writes pictures for a person to look at; run with BIN_LOOK_DUMP"]
fn a_look_at_the_bins_new_words() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let out = PathBuf::from(std::env::var_os("BIN_LOOK_DUMP").expect("BIN_LOOK_DUMP names the folder to write to"));
    std::fs::create_dir_all(&out).unwrap();
    for (size, wide) in [([1000.0_f32, 700.0_f32], "wide"), ([640.0, 520.0], "narrow")] {
        for theme in ["light", "dark"] {
            let dir = TempDir::new(&format!("bin-look-{wide}-{theme}"));
            let file = dir.file("Office floor plan.vsdx");
            std::fs::write(&file, BYTES).unwrap();
            let shot = |name: &str, w: &Window, textures: &Textures| save_png(&out.join(format!("{wide}-{theme}-{name}.png")), paint(w, textures));
            // A move that does not answer, on the File view.
            let bin = FolderBin::losing(dir.file("bin"), dir.file("copies"), None);
            let (release, hold) = channel();
            *bin.hold.lock().unwrap() = Some(hold);
            let textures = Textures::default();
            let app = DiacraftApp::new(Session::new(), None).with_system_bin(bin);
            let mut w = egui_kittest::Harness::builder()
                .with_size(size)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            w.state_mut().execute("window.theme", &json!({ "theme": theme })).unwrap();
            w.state_mut().execute("window.backstage", &json!({"page": "Home"})).unwrap();
            w.rest();
            w.state_mut().ask_to_bin(&file);
            w.rest();
            press(&mut w, "bin.move");
            frames_until(&mut w, |w| matches!(w.state().bin_outcome(), Some(Outcome::Working(_))));
            w.step();
            shot("1-copy-line", &w, &textures);
            w.advance(Duration::from_secs(1));
            w.step();
            w.step();
            shot("2-not-answered", &w, &textures);
            release.send(()).unwrap();
            frames_until(&mut w, |w| !w.state().binning_now());
            w.step();
            shot("3-answered-later", &w, &textures);
            drop(w);
            // The second question for a file larger than the bin may hold.
            std::fs::write(&file, BYTES).unwrap();
            let bin = FolderBin::without_bin(dir.file("bin2"), "it is larger than the 16 MB the Recycle Bin of drive C: may hold", None);
            let textures = Textures::default();
            let app = DiacraftApp::new(Session::new(), None).with_system_bin(bin);
            let mut w = egui_kittest::Harness::builder()
                .with_size(size)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            w.state_mut().execute("window.theme", &json!({ "theme": theme })).unwrap();
            w.rest();
            ask_twice(&mut w, &file);
            w.step();
            shot("4-too-large", &w, &textures);
        }
    }
}
