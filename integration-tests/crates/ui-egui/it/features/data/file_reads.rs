//! The data files the window reads beside its thread: what the dialogs, a refresh and the clock show and do while a file is read, when it has been read, and when nobody wants it any more. The
//! tests give the window a reader they hold back ([`Held`]), so that a read lasts until the test lets it go. No test looks at the time a read takes. All values are invented.

mod by_the_clock;
mod org_chart;
mod quick_import;
mod refresh;
mod selector;

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use diacraft_engine::{FileWork, FilesRead, Session};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::{Value, json};

use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// `ID,Name,Cost` with rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";
/// The same with a fourth row.
const MORE: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n4,Di,5\n";

/// A reader of data files that a test holds back.
#[derive(Clone, Default)]
pub(crate) struct Held(Arc<(Mutex<Gate>, Condvar)>);

#[derive(Default)]
pub(crate) struct Gate {
    /// The command and the parameters of each read, in the order they began.
    begun: Vec<(String, Value)>,
    /// How many of them may end.
    allowed: usize,
    running: usize,
    most_at_once: usize,
    /// The reads panic in place of ending.
    breaks: bool,
}

impl Held {
    /// A reader that holds nothing back and counts the reads.
    pub(crate) fn free() -> Held {
        let held = Held::default();
        held.allow_all();
        held
    }

    pub(crate) fn read(&self, work: FileWork) -> FilesRead {
        let (gate, turn) = &*self.0;
        let mut now = gate.lock().unwrap();
        now.begun.push((work.command().to_owned(), work.params().clone()));
        let mine = now.begun.len();
        now.running += 1;
        now.most_at_once = now.most_at_once.max(now.running);
        while now.allowed < mine {
            let (next, late) = turn.wait_timeout(now, Duration::from_secs(30)).unwrap();
            now = next;
            // A test that failed lets nothing go: its threads end all the same.
            if late.timed_out() {
                break;
            }
        }
        now.running -= 1;
        let breaks = now.breaks;
        drop(now);
        assert!(!breaks, "the reader broke");
        FileWork::run(work)
    }

    fn with<T>(&self, change: impl FnOnce(&mut Gate) -> T) -> T {
        let answer = change(&mut self.0.0.lock().unwrap());
        self.0.1.notify_all();
        answer
    }

    /// Lets the first `reads` reads end.
    pub(crate) fn allow(&self, reads: usize) {
        self.with(|gate| gate.allowed = reads);
    }

    pub(crate) fn allow_all(&self) {
        self.allow(usize::MAX);
    }

    /// Holds back every read that begins from now on. → how many have begun.
    fn hold(&self) -> usize {
        self.with(|gate| {
            gate.allowed = gate.begun.len();
            gate.allowed
        })
    }

    /// The reads that began: the command each is for.
    pub(crate) fn begun(&self) -> Vec<String> {
        self.with(|gate| gate.begun.iter().map(|(command, _)| command.clone()).collect())
    }

    /// What the read `n`, counted from 1, was asked.
    fn params(&self, n: usize) -> Value {
        self.with(|gate| gate.begun[n - 1].1.clone())
    }

    fn most_at_once(&self) -> usize {
        self.with(|gate| gate.most_at_once)
    }

    /// Draws until `reads` reads have begun, and a few frames more, in which another would.
    #[track_caller]
    pub(crate) fn until_begun(&self, w: &mut Window, reads: usize) {
        until(w, "a read begins", |_| self.begun().len() >= reads);
        frames(w);
        assert_eq!(self.begun().len(), reads, "{:?}", self.begun());
    }
}

/// Draws frames until `done`: a thread of the window answers in its own time.
#[track_caller]
pub(crate) fn until(w: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    for _ in 0..6_000 {
        w.step();
        if done(w) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("this did not come: {what}");
}

fn frames(w: &mut Window) {
    for _ in 0..6 {
        w.step();
    }
}

/// Draws until no data file is read any more, and then to rest.
#[track_caller]
fn until_read(w: &mut Window) {
    until(w, "the reads end", |w| !w.state().importing_data_now());
    w.rest();
}

/// A window on `session` whose data files `held` reads.
fn window_on(session: Session, held: &Held) -> Window {
    let reader = held.clone();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_data_reader(move |work| reader.read(work));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

fn window(held: &Held) -> Window {
    window_on(diacraft_testkit::fixtures::landscape_session(), held)
}

/// A file `name` in `dir` of `text`, as the path a person would type.
fn file(dir: &TempDir, name: &str, text: &str) -> String {
    let path = dir.file(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// A session whose data set was imported from the file `name` in `dir`, and the id of the set.
fn import(s: &mut Session, dir: &TempDir, name: &str) -> u32 {
    let path = file(dir, name, COSTS);
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": path, "key": ["ID"]})).unwrap();
    u32::try_from(answer["set"].as_u64().unwrap()).unwrap()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn state(w: &Window, dialog: &str) -> Value {
    w.state().window_state()[dialog].clone()
}

/// How many rows each data set of the drawing has.
fn rows(w: &Window) -> Vec<usize> {
    w.state().session().document().unwrap().data_sets.iter().map(|set| set.rows().len()).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Puts a new drawing in the place of the window's, as a program does, and draws it.
fn replace(w: &mut Window) {
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.step();
}

fn told_that_the_drawing_changed(w: &Window) -> bool {
    w.state().notice().is_some_and(|n| n.contains("The drawing changed, so nothing was saved, exported or put in."))
}
