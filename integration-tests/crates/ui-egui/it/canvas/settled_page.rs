//! What stands on the screen once the window is at rest, however slow the pictures were on the way there: the picture a renderer with no time limit draws,
//! or the window says what is left out. The pictures are the real renderer's, on a thread as in the shipped window. Each is held at a gate for a number of
//! frames, and its limits are spent on a clock that steps at each reading, so a run is the same on every machine.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_render::{Clock, Rendered, Renderer};
use diacraft_ui_egui::edit::plain_text;
use diacraft_ui_egui::render_worker::{Drawer, Job, MakeDrawer, bundled_drawer};
use diacraft_ui_egui::{ControlRequest, DiacraftApp};
use egui::{Event, Key, Modifiers, ViewportId};
use serde_json::{Value, json};

use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, TempDir, Window, call, fast_window_with, send};

/// How long a test waits for the other thread before it says that nothing comes.
const PATIENCE: Duration = Duration::from_secs(30);

/// How slow the pictures of an opened drawing are: what each reading of the renderer's clock adds, for the first `pictures` of them. The rest take no time.
#[derive(Clone, Copy, Debug)]
struct Slow {
    step_ms: u64,
    pictures: usize,
}

/// Holds each picture until the test lets it be drawn.
#[derive(Default)]
struct Gate {
    counts: Mutex<Counts>,
    changed: Condvar,
}

#[derive(Default)]
struct Counts {
    begun: usize,
    allowed: usize,
    ended: usize,
    /// The pictures that were begun when the drawing whose pictures are slow was opened.
    before_slow: Option<usize>,
    /// What each picture was given and what it left out, for the words of a test that fails.
    drawn: Vec<String>,
}

struct Held {
    renderer: Renderer,
    gate: Arc<Gate>,
    slow: Slow,
}

/// The window of a run, given a frame only when something asked for one, as the desktop's loop gives them.
struct Stage {
    window: Window,
    tx: Sender<ControlRequest>,
    textures: Textures,
    gate: Option<Arc<Gate>>,
    /// The frames that are drawn between the beginning of a picture and its end.
    hold: usize,
    held: usize,
    /// Since when a picture is asked for that the thread is not drawing.
    waited: Option<Instant>,
}

impl Gate {
    /// Waits, for a while, until `done` holds of the counts.
    fn wait(&self, what: &str, done: impl Fn(&Counts) -> bool) {
        let counts = self.counts.lock().unwrap();
        let (_counts, waited) = self.changed.wait_timeout_while(counts, PATIENCE, |counts| !done(counts)).unwrap();
        assert!(!waited.timed_out(), "{what}");
    }

    fn change(&self, change: impl FnOnce(&mut Counts)) {
        change(&mut self.counts.lock().unwrap());
        self.changed.notify_all();
    }

    fn drawing(&self) -> bool {
        let counts = self.counts.lock().unwrap();
        counts.begun > counts.ended
    }
}

impl Stage {
    fn new(slow: Option<Slow>, hold: usize) -> Stage {
        let (tx, rx) = std::sync::mpsc::channel();
        let app = DiacraftApp::new(Session::new(), Some(rx));
        let (app, gate) = match slow {
            Some(slow) => {
                let gate = Arc::new(Gate::default());
                let given = Arc::clone(&gate);
                let make: MakeDrawer = Box::new(move || Box::new(Held { renderer: Renderer::new(), gate: given, slow }));
                (app.with_threaded_pictures(make), Some(gate))
            }
            None => (app.with_inline_pictures(bundled_drawer()), None),
        };
        let textures = Textures::default();
        let window = fast_window_with(app, [1000.0, 760.0], textures.clone());
        Stage { window, tx, textures, gate, hold, held: 0, waited: None }
    }

    fn busy(&self) -> bool {
        self.window.state().picture_state()["busy"].as_bool().unwrap()
    }

    /// One frame, and what the thread does before the next one. False when nothing asks for another frame.
    fn turn(&mut self) -> bool {
        self.window.step();
        if let Some(gate) = self.gate.clone() {
            if gate.drawing() {
                self.waited = None;
                if self.held == self.hold {
                    self.held = 0;
                    self.let_one_through(&gate);
                } else {
                    self.held += 1;
                }
                self.window.advance(Duration::from_millis(16));
                return true;
            }
            if self.busy() {
                // The picture is about to be begun, or it is drawn and on its way back. No time passes in the window.
                let since = *self.waited.get_or_insert_with(Instant::now);
                assert!(since.elapsed() < PATIENCE, "a picture was asked for, and neither begun nor brought");
                std::thread::sleep(Duration::from_micros(200));
                return true;
            }
            self.waited = None;
        }
        let delay = self.window.output().viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay);
        if self.window.ctx.has_requested_repaint() {
            self.window.advance(Duration::from_millis(16));
        } else if delay < Duration::from_secs(3_600) {
            self.window.advance(delay);
        } else {
            return false;
        }
        true
    }

    /// Lets the picture that is held be drawn. A window that asked for nothing itself must be asked for a frame when the picture is there.
    fn let_one_through(&self, gate: &Gate) {
        let before = gate.counts.lock().unwrap().ended;
        gate.change(|counts| counts.allowed += 1);
        gate.wait("a picture was not drawn", |counts| counts.ended > before);
        let started = Instant::now();
        while !self.window.ctx.has_requested_repaint() {
            assert!(started.elapsed() < PATIENCE, "a picture came and no frame was asked for to show it");
            std::thread::sleep(Duration::from_micros(200));
        }
    }

    fn settle(&mut self) {
        assert!((0..3_000).any(|_| !self.turn()), "the window never came to rest");
    }

    fn open(&mut self, path: &Path) {
        let answer = send(&self.tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap()}}));
        let started = Instant::now();
        loop {
            self.turn();
            if let Ok(reply) = answer.try_recv() {
                reply.unwrap();
                return;
            }
            assert!(started.elapsed() < PATIENCE, "the file was not opened");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The next pictures are the slow ones.
    fn slow_from_here(&self) {
        if let Some(gate) = &self.gate {
            gate.change(|counts| counts.before_slow = Some(counts.begun));
        }
    }

    /// The pictures begun since [`Stage::slow_from_here`], in words.
    fn story(&self) -> Vec<String> {
        let counts = self.gate.as_ref().unwrap().counts.lock().unwrap();
        counts.drawn[counts.before_slow.unwrap()..].to_vec()
    }

    /// Opens a drawing whose first pictures are the slow ones, and sets it to 100 % `zoom_at` frames later. Gives the window at rest.
    fn open_slowly(&mut self, path: &Path, zoom_at: usize) {
        self.slow_from_here();
        self.open(path);
        for _ in 0..zoom_at {
            self.turn();
        }
        self.at_full_size();
        self.settle();
    }

    fn run(&mut self, command: &str, params: Value) {
        self.window.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("`{command}` failed: {e}"));
    }

    fn at_full_size(&mut self) {
        self.run("view.zoom", json!({"percent": 100}));
    }

    /// Gives the window `events`, one a frame, and a few frames to act on them. (An open text editor asks for frames for ever, for its cursor.)
    fn give(&mut self, events: impl IntoIterator<Item = Event>) {
        for event in events {
            self.window.input_mut().events.push(event);
            self.turn();
        }
        for _ in 0..3 {
            self.turn();
        }
    }

    fn press(&mut self, key: Key) {
        self.give([true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }));
    }

    /// The part of the last frame where the page's shapes stand.
    fn screen(&self) -> Vec<[f32; 4]> {
        let at = |x: f64, y: f64| self.window.state().screen_point_at((x, y)).unwrap();
        let (low, high) = (at(1.8, 7.2), at(6.7, 3.8));
        let (width, _, frame) = paint(&self.window, &self.textures);
        let rows = low.y as usize..high.y as usize;
        rows.flat_map(|y| frame[y * width + low.x as usize..y * width + high.x as usize].to_vec()).collect()
    }

    /// Whether the window says that something is left out of the page.
    fn says_so(&mut self) -> bool {
        let state = call(&mut self.window, &self.tx, "ui.inspect", json!({})).unwrap();
        state["findings"].to_string().contains("left out")
    }
}

impl Drawer for Held {
    fn draw(&mut self, job: &Job) -> Rendered {
        let (mut number, mut slow) = (0, false);
        self.gate.change(|counts| {
            counts.begun += 1;
            number = counts.begun;
            slow = counts.before_slow.is_some_and(|before| number - before <= self.slow.pictures);
        });
        self.gate.wait("the test let no picture through", |counts| counts.allowed >= number);
        let step = if slow { Duration::from_millis(self.slow.step_ms) } else { Duration::ZERO };
        self.renderer.set_clock(Clock::stepping(step));
        self.renderer.set_limits(job.limits);
        self.renderer.set_paper(None);
        self.renderer.set_cancel(job.cancel.clone());
        let rendered = self.renderer.render(&job.doc, job.page, &job.view);
        let left_out: Vec<_> = rendered.skipped.iter().map(|s| format!("{} {:?}", s.count, s.kind)).collect();
        let (limits, pace) = (job.limits, if slow { "slow" } else { "quick" });
        self.gate.change(|counts| {
            counts.ended += 1;
            counts.drawn.push(format!("#{} {pace}, {:?} and {:?} for text: left out {left_out:?}", job.serial, limits.frame_time, limits.text_time));
        });
        rendered
    }

    fn clear_caches(&mut self) {
        self.renderer.clear_caches();
    }
}

/// A rectangle with a word, an ellipse and a connector between them, `by` inches to the right of where the other drawing has them.
fn drawing(path: &Path, by: f64) {
    let mut session = Session::new();
    let mut run = |command: &str, params| session.execute(command, &params).unwrap();
    run("file.new", json!({}));
    run("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0 + by, 5.5], [4.0 + by, 7.0]]}));
    run("shape.set_text", json!({"id": 1, "text": "Hello"}));
    run("shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.5 + by, 4.0], [6.0 + by, 5.2]]}));
    run("connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
    run("file.save_as", json!({"path": path.to_str().unwrap()}));
}

fn differ(a: &[[f32; 4]], b: &[[f32; 4]]) -> bool {
    a.len() != b.len() || a.iter().flatten().zip(b.iter().flatten()).any(|(a, b)| (a - b).abs() > 0.02)
}

/// Opens `first`, then `second`, and sets the second to 100 % `zoom_at` frames after it opened. Gives the stage at rest.
fn at_rest(mut stage: Stage, first: &Path, second: &Path, zoom_at: usize) -> Stage {
    stage.settle();
    stage.open(first);
    stage.at_full_size();
    stage.settle();
    stage.open_slowly(second, zoom_at);
    stage
}

/// Shows the drawing at `path` at 100 %, whole, and then sets it to 80 % with pictures that are `slow`. Nothing is drawn when the zoom changes, so the thread begins every
/// picture that is asked for, and which of them are slow is the same in each run. Gives the stage at rest.
fn zoomed(slow: Option<Slow>, path: &Path) -> Stage {
    let mut stage = Stage::new(slow, 0);
    stage.settle();
    stage.open(path);
    stage.at_full_size();
    stage.settle();
    stage.slow_from_here();
    stage.run("view.zoom", json!({"percent": 80}));
    stage.settle();
    stage
}

/// Makes the drawing in the window as a person does, each step on the screen before the next: the rectangle, the word typed in it, the ellipse, the
/// connector. Saves it, opens it again, moves the ellipse, and saves the same drawing as each of `files`.
fn made_by_hand(stage: &mut Stage, files: &[PathBuf]) {
    stage.settle();
    stage.run("file.new", json!({}));
    stage.at_full_size();
    stage.settle();
    stage.run("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 5.5], [4.0, 7.0]]}));
    stage.settle();
    stage.run("edit.select", json!({"ids": [1]}));
    stage.press(Key::F2);
    stage.give([Event::Text("Hello".to_owned())]);
    assert_eq!(stage.window.state().edited_text(), Some("Hello"));
    stage.press(Key::Escape);
    stage.settle();
    assert_eq!(plain_text(stage.window.state().session().document().unwrap(), 1, 1), "Hello");
    stage.run("shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.5, 4.4], [6.0, 5.6]]}));
    stage.settle();
    stage.run("connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"id": 2}}));
    stage.settle();
    stage.run("file.save_as", json!({"path": files[0].to_str().unwrap()}));
    stage.run("file.new", json!({}));
    stage.settle();
    stage.open(&files[0]);
    stage.at_full_size();
    stage.settle();
    stage.run("shape.move", json!({"page": 1, "ids": [2], "dx": 0.0, "dy": -0.4}));
    stage.settle();
    for file in files {
        stage.run("file.save_as", json!({"path": file.to_str().unwrap()}));
        stage.settle();
    }
}

#[test]
fn a_window_at_rest_shows_the_whole_page_or_says_what_is_left_out() {
    let dir = TempDir::new("settled-page");
    let (first, second) = (dir.file("first.vsdx"), dir.file("second.vsdx"));
    drawing(&first, 0.4);
    drawing(&second, 0.0);
    let whole = at_rest(Stage::new(None, 0), &first, &second, 0).screen();
    assert!(whole.iter().filter(|pixel| pixel[0] < 0.4).count() > 300, "the page has its lines and its word");
    let mut plan = Vec::new();
    for (step_ms, pictures) in [(0, 0), (41, 1), (121, 2), (401, 99), (1_501, 1), (1_501, 3), (6_001, 99)] {
        for (hold, zoom_at) in [(0, 0), (0, 2), (2, 1), (2, 9)] {
            plan.push((Slow { step_ms, pictures }, hold, zoom_at));
        }
    }
    let (next, cut) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(&(slow, hold, zoom_at)) = plan.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let mut stage = at_rest(Stage::new(Some(slow), hold), &first, &second, zoom_at);
                    if differ(&stage.screen(), &whole) {
                        cut.fetch_add(1, Ordering::SeqCst);
                        let (says_so, story) = (stage.says_so(), stage.story());
                        assert!(
                            slow.pictures > 9,
                            "{slow:?}, held {hold}, zoom at {zoom_at}: the pictures were quick again, and the page stayed cut (said: {says_so}): {story:#?}"
                        );
                        assert!(says_so, "{slow:?}, held {hold}, zoom at {zoom_at}: the page is not whole, and the window does not say so: {story:#?}");
                    }
                }
            });
        }
    });
    assert!(cut.into_inner() > 0, "no picture was cut: the clock reached no limit");
}

/// However many pictures in a row the machine was slow for, up to all but the last that a page at rest is asked for: once it is quick again the page is whole, and
/// nobody has touched it. Each slow picture here leaves out every shape, so none gains on the one before it.
#[test]
fn a_page_cut_by_a_slow_machine_is_whole_when_the_machine_is_quick_again() {
    let dir = TempDir::new("settled-page-slow");
    let path = dir.file("drawing.vsdx");
    drawing(&path, 0.0);
    let whole = zoomed(None, &path).screen();
    assert!(whole.iter().filter(|pixel| pixel[0] < 0.4).count() > 200, "the page has its lines and its word");
    for pictures in 1..=5 {
        let stage = zoomed(Some(Slow { step_ms: 6_001, pictures }), &path);
        let story = stage.story();
        assert!(!differ(&stage.screen(), &whole), "{pictures} slow pictures, and the page stayed cut: {story:#?}");
        assert!(story.len() > pictures && story.iter().filter(|line| line.contains("slow")).count() == pictures, "{story:#?}");
    }
}

/// A page that no picture has the time for is asked for six times in all, and then the window rests: nothing asks for a frame, and it says what is left out.
#[test]
fn a_page_too_heavy_for_every_picture_comes_to_rest_and_the_window_says_so() {
    let dir = TempDir::new("settled-page-heavy");
    let path = dir.file("drawing.vsdx");
    drawing(&path, 0.0);
    let mut stage = zoomed(Some(Slow { step_ms: 6_001, pictures: 99 }), &path);
    let story = stage.story();
    assert_eq!(story.len(), 6, "a rough picture, the one at rest, one more at once and three after a wait: {story:#?}");
    assert!(story.iter().all(|line| line.contains("3 FrameBudget")), "{story:#?}");
    assert!(stage.says_so());
    stage.window.advance(Duration::from_secs(3_600));
    stage.settle();
    assert_eq!(stage.story().len(), 6, "an hour later nothing more was asked for");
}

/// The window that made a drawing keeps nothing of it that the same drawing, read from its files, could meet again: neither under a number that starts again at
/// an open, nor under an address that is free again.
#[test]
fn a_drawing_opened_in_the_window_that_made_it_is_drawn_as_in_a_new_window() {
    let dir = TempDir::new("settled-page-made");
    let slow = |step_ms, pictures| Slow { step_ms, pictures };
    let plan = [(slow(0, 0), 0, 0), (slow(0, 0), 2, 1), (slow(41, 1), 1, 2), (slow(121, 2), 3, 5), (slow(1_501, 1), 0, 0), (slow(1_501, 3), 1, 9)];
    std::thread::scope(|scope| {
        for (nth, (slow, hold, zoom_at)) in plan.into_iter().enumerate() {
            let files = ["vsdx", "drawio", "odg"].map(|kind| dir.file(&format!("made-{nth}.{kind}")));
            scope.spawn(move || {
                let mut stage = Stage::new(Some(slow), hold);
                made_by_hand(&mut stage, &files);
                for file in &files[1..] {
                    stage.open_slowly(file, zoom_at);
                    let mut new = Stage::new(None, 0);
                    new.settle();
                    new.open_slowly(file, 0);
                    let place = |stage: &Stage| stage.window.state().screen_point_at((2.0, 5.5)).unwrap();
                    assert_eq!(place(&stage), place(&new), "the page stands at the same place in both windows");
                    let (shown, whole) = (stage.screen(), new.screen());
                    let ink = |screen: &[[f32; 4]]| screen.iter().filter(|pixel| pixel[0] < 0.4).count();
                    assert!(ink(&whole) > 300, "the page has its lines and its word");
                    assert!(
                        !differ(&shown, &whole),
                        "{file:?}, {slow:?}, held {hold}, zoom at {zoom_at}: {} dark pixels, {} in a new window",
                        ink(&shown),
                        ink(&whole)
                    );
                }
            });
        }
    });
}
