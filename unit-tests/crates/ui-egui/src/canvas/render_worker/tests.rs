use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_testkit::build::{DocBuilder, PageBuilder};
use kurbo::Affine;

use super::*;

/// Panics on the calls the test names, and draws a clear 4 by 4 picture otherwise.
struct Flaky {
    calls: Arc<AtomicUsize>,
    panic_on: Vec<usize>,
}

/// A drawer that spins until it is told to stop, as the renderer does between shapes, and says how it ended.
struct Spinning {
    started: Arc<AtomicUsize>,
}

impl Drawer for Flaky {
    fn draw(&mut self, job: &Job) -> Rendered {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if self.panic_on.contains(&call) {
            panic!("the drawer broke on call {call}");
        }
        Rendered {
            rgba_premul: vec![0; (job.view.width * job.view.height * 4) as usize],
            width: job.view.width,
            height: job.view.height,
            skipped: Vec::new(),
        }
    }
}

impl Drawer for Spinning {
    fn draw(&mut self, job: &Job) -> Rendered {
        let cancel = job.cancel.clone().expect("the worker hands every job a stop");
        // Only the first job spins; the others say at once whether they were stopped.
        if job.serial == 1 {
            self.started.fetch_add(1, Ordering::SeqCst);
            let begun = Instant::now();
            // Without a stop this would run for the whole of thirty seconds.
            while !cancel.is_stale() && begun.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let skipped = if cancel.is_stale() {
            vec![diacraft_render::Skipped { kind: diacraft_render::SkipKind::Cancelled, count: 1, first: "stopped".to_owned() }]
        } else {
            Vec::new()
        };
        Rendered { rgba_premul: Vec::new(), width: job.view.width, height: job.view.height, skipped }
    }
}

pub(super) fn job(serial: u64) -> Job {
    let doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    Job {
        serial,
        doc: Arc::new(doc),
        page: 1,
        view: View { to_px: Affine::IDENTITY, width: 4, height: 4 },
        limits: Limits::default(),
        supersedes: true,
        cancel: None,
        sheet: None,
    }
}

/// The window finds one database and every renderer it starts draws in that one: a shared drawer holds the very `Arc` the faces give (a
/// copy of the database would not count as a holder), and reads nothing from the machine.
#[test]
fn a_shared_drawer_draws_in_the_database_it_was_given() {
    let db = Arc::new(FontDb::bundled());
    let fonts = diacraft_engine::measure::SharedFonts::ready(Arc::clone(&db));
    let before = Arc::strong_count(&db);
    let make = shared_drawer(fonts.clone());
    assert_eq!(fonts.holders(), 2, "the drawer waits with the faces");
    let drawer = make();
    assert_eq!(Arc::strong_count(&db), before + 1, "the renderer holds the same database and not a copy");
    drop(drawer);
    assert_eq!(Arc::strong_count(&db), before);
}

/// The drawer is made on the worker's thread, and there it waits for a scan of the machine's faces that is still going: the window that
/// started the worker never does. Made after the scan, it draws in what the scan found.
#[test]
fn a_shared_drawer_waits_for_the_scan_on_its_own_thread_and_not_the_windows() {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let (release, gate) = channel::<()>();
    let fonts = diacraft_engine::measure::scan_fonts_with(move || {
        let _ = gate.recv();
        FontDb::bundled()
    });
    // Handing the drawer over is at once; making it waits.
    let make = shared_drawer(fonts.clone());
    assert!(!fonts.is_ready(), "the scan is held back");
    let (built, answered) = channel();
    let worker = std::thread::spawn(move || {
        let drawer = make();
        let _ = built.send(());
        drawer
    });
    assert!(answered.recv_timeout(Duration::from_millis(200)).is_err(), "the drawer waits for the faces");
    release.send(()).unwrap();
    let _drawer = worker.join().unwrap();
    assert!(fonts.is_ready());
    diacraft_engine::measure::set_measure_fonts(None);
}

/// A drawer of the window's own sets nothing for the engine: with a worker for the page and one for the Print view each setting its own
/// database, the last to start would have decided what the commits measure in. Only the application's start sets it.
#[test]
fn a_window_without_shared_fonts_leaves_the_commits_fonts_alone() {
    diacraft_engine::measure::set_measure_fonts(None);
    let _drawer = system_drawer()();
    assert!(diacraft_engine::measure::measure_fonts().is_none(), "reading the machine's faces for a drawer sets nothing");
}

fn waiting_for(worker: &mut RenderWorker, n: usize) -> Vec<Done> {
    let mut all = Vec::new();
    for _ in 0..2000 {
        all.extend(worker.poll());
        if all.len() >= n {
            return all;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{} answers of {n} arrived", all.len());
}

fn flaky(panic_on: &[usize]) -> (MakeDrawer, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let (made, panic_on) = (Arc::clone(&calls), panic_on.to_vec());
    (Box::new(move || Box::new(Flaky { calls: made, panic_on })), calls)
}

/// A panic in drawing on the worker is an error in the answer, and the thread draws the next job.
#[test]
fn a_panic_in_drawing_is_an_error_in_the_answer_and_the_thread_draws_on() {
    let (make, calls) = flaky(&[0]);
    let mut worker = RenderWorker::spawn(egui::Context::default(), make).expect("a thread");
    worker.submit(job(1));
    let first = waiting_for(&mut worker, 1);
    assert_eq!(first[0].serial, 1);
    assert!(first[0].result.as_ref().unwrap_err().contains("the drawer broke on call 0"));
    worker.submit(job(2));
    let second = waiting_for(&mut worker, 1);
    assert!(second[0].result.is_ok(), "the next job is drawn as if nothing had happened");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn inline_mode_draws_inside_submit_and_contains_a_panic_too() {
    let (make, _) = flaky(&[1]);
    let mut worker = RenderWorker::inline(make);
    worker.submit(job(1));
    worker.submit(job(2));
    worker.submit(job(3));
    let done = worker.poll();
    assert_eq!(done.iter().map(|d| (d.serial, d.result.is_ok())).collect::<Vec<_>>(), [(1, true), (2, false), (3, true)]);
    assert!(worker.poll().is_empty(), "each answer is given once");
}

/// While the thread is busy with one job, only the newest of those that wait is drawn.
#[test]
fn only_the_newest_waiting_job_is_drawn() {
    struct Slow(Arc<Mutex<Vec<u64>>>);
    impl Drawer for Slow {
        fn draw(&mut self, job: &Job) -> Rendered {
            self.0.lock().unwrap().push(job.serial);
            std::thread::sleep(Duration::from_millis(150));
            Rendered { rgba_premul: Vec::new(), width: 0, height: 0, skipped: Vec::new() }
        }
    }
    let drawn = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&drawn);
    let mut worker = RenderWorker::spawn(egui::Context::default(), Box::new(move || Box::new(Slow(seen)))).expect("a thread");
    worker.submit(job(1));
    std::thread::sleep(Duration::from_millis(40));
    for serial in 2..=6 {
        worker.submit(job(serial));
    }
    let done = waiting_for(&mut worker, 2);
    assert_eq!(done.iter().map(|d| d.serial).collect::<Vec<_>>(), [1, 6]);
    assert_eq!(*drawn.lock().unwrap(), [1, 6], "jobs 2 to 5 were never drawn");
}

/// A drawer that cannot be made (the machine's fonts) is told once, as serial 0, and the bundled fonts draw instead.
#[test]
fn a_drawer_that_cannot_be_made_is_told_once_and_the_bundled_one_draws() {
    let mut worker = RenderWorker::spawn(egui::Context::default(), Box::new(|| panic!("no fonts here"))).expect("a thread");
    worker.submit(job(7));
    let done = waiting_for(&mut worker, 2);
    assert_eq!(done[0].serial, 0);
    assert!(done[0].result.as_ref().unwrap_err().contains("no fonts here"));
    assert_eq!(done[1].serial, 7);
    let picture = done[1].result.as_ref().unwrap();
    assert_eq!((picture.width, picture.height), (4, 4));
}

/// The real drawer leaves the paper clear: the window paints the paper and the grid under the picture.
#[test]
fn the_real_drawer_leaves_the_page_clear_where_nothing_is_drawn() {
    let mut drawer = bundled_drawer()();
    let done = drawer.draw(&job(1));
    assert!(done.rgba_premul.iter().all(|b| *b == 0), "a page with no shapes is clear, not white");
}

/// A view does not wait behind a job in progress, which may take up to 1.5 s. The job in progress is told to stop the moment a newer one is asked
/// for, and the newer one is drawn at once.
#[test]
fn a_newer_request_stops_the_job_in_progress_and_is_drawn_at_once() {
    let started = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&started);
    let mut worker = RenderWorker::spawn(egui::Context::default(), Box::new(move || Box::new(Spinning { started: seen }))).expect("a thread");
    worker.submit(job(1));
    for _ in 0..1000 {
        if started.load(Ordering::SeqCst) == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(started.load(Ordering::SeqCst), 1, "the first job is in progress");
    worker.submit(job(2));
    let done = waiting_for(&mut worker, 2);
    assert_eq!(done[0].serial, 1);
    assert_eq!(done[0].result.as_ref().unwrap().count(diacraft_render::SkipKind::Cancelled), 1, "it was stopped, and says so");
    assert!(done[0].image.is_none() && done[0].lit == 0, "a stopped frame has no picture");
    // The newer job was drawn whole: nothing stops the newest.
    assert_eq!(done[1].serial, 2);
    assert_eq!(done[1].result.as_ref().unwrap().count(diacraft_render::SkipKind::Cancelled), 0);
}

/// Two openings in a row must not leave the next picture stopped before it starts.
#[test]
fn clearing_twice_does_not_stop_the_picture_asked_for_next() {
    let mut worker = RenderWorker::inline(Box::new(|| Box::new(Spinning { started: Arc::new(AtomicUsize::new(0)) })));
    worker.submit(job(5));
    worker.clear_caches();
    worker.clear_caches();
    worker.submit(job(6));
    let done = worker.poll();
    assert_eq!(done.len(), 2);
    assert_eq!(done[1].result.as_ref().unwrap().count(diacraft_render::SkipKind::Cancelled), 0, "job 6 is the newest");
}

/// The worker makes the egui image and counts the lit pixels, and the frame it hands over has given its pixels up.
#[test]
fn the_worker_makes_the_image_and_counts_the_lit_pixels() {
    struct Half;
    impl Drawer for Half {
        fn draw(&mut self, job: &Job) -> Rendered {
            let (w, h) = (job.view.width as usize, job.view.height as usize);
            let mut pixels = vec![0u8; w * h * 4];
            // The first row is lit, the others are clear.
            pixels.chunks_mut(4).take(w).for_each(|p| p.copy_from_slice(&[10, 20, 30, 255]));
            Rendered { rgba_premul: pixels, width: job.view.width, height: job.view.height, skipped: Vec::new() }
        }
    }
    let mut worker = RenderWorker::inline(Box::new(|| Box::new(Half)));
    worker.submit(job(1));
    let done = worker.poll();
    assert_eq!(done[0].lit, 4, "one row of a 4 by 4 picture");
    let image = done[0].image.as_ref().expect("an image was made");
    assert_eq!(image.size, [4, 4]);
    assert!(done[0].result.as_ref().unwrap().rgba_premul.is_empty(), "the bytes live in the image only");
}

/// Clearing the caches reaches the drawer, in order with the jobs: what was asked for before it is dropped, what comes after is drawn.
#[test]
fn clearing_the_caches_reaches_the_drawer_and_drops_the_jobs_asked_for_before_it() {
    struct Counting {
        cleared: Arc<AtomicUsize>,
        drawn: Arc<Mutex<Vec<u64>>>,
    }
    impl Drawer for Counting {
        fn draw(&mut self, job: &Job) -> Rendered {
            self.drawn.lock().unwrap().push(job.serial);
            std::thread::sleep(Duration::from_millis(100));
            Rendered { rgba_premul: Vec::new(), width: 0, height: 0, skipped: Vec::new() }
        }
        fn clear_caches(&mut self) {
            self.cleared.fetch_add(1, Ordering::SeqCst);
        }
    }
    let (cleared, drawn) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(Vec::new())));
    let (c, d) = (Arc::clone(&cleared), Arc::clone(&drawn));
    let mut worker = RenderWorker::spawn(egui::Context::default(), Box::new(move || Box::new(Counting { cleared: c, drawn: d }))).expect("a thread");
    worker.submit(job(1));
    std::thread::sleep(Duration::from_millis(30));
    // Job 2 waits behind job 1, then the old document goes, then job 3 is of the new one.
    worker.submit(job(2));
    worker.clear_caches();
    worker.submit(job(3));
    let done = waiting_for(&mut worker, 2);
    assert_eq!(done.iter().map(|d| d.serial).collect::<Vec<_>>(), [1, 3]);
    assert_eq!(*drawn.lock().unwrap(), [1, 3], "job 2 was of the old document and is never drawn");
    assert_eq!(cleared.load(Ordering::SeqCst), 1);
    // And inline, at once.
    let (c, d) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(Vec::new())));
    let mut inline = RenderWorker::inline({
        let (c, d) = (Arc::clone(&c), Arc::clone(&d));
        Box::new(move || Box::new(Counting { cleared: c, drawn: d }))
    });
    inline.clear_caches();
    assert_eq!(c.load(Ordering::SeqCst), 1);
    assert!(drawn.lock().unwrap().len() == 2 && d.lock().unwrap().is_empty());
}

#[test]
fn a_thread_worker_is_not_inline_and_an_inline_one_is() {
    let (make, _) = flaky(&[]);
    let thread = RenderWorker::spawn(egui::Context::default(), make).expect("a thread");
    assert!(!thread.is_inline());
    let (make, _) = flaky(&[]);
    assert!(RenderWorker::inline(make).is_inline());
}

/// Making the egui image of a picture of 24 million pixels (4,899 by 4,899) and counting its lit pixels happens on the worker's thread, not on the
/// window's. `cargo test -p diacraft-ui-egui --lib -- --ignored --nocapture`.
#[test]
#[ignore = "prints a time"]
fn what_a_picture_of_24_million_pixels_costs_to_turn_into_an_image() {
    let side = 4_899u32;
    let mut rendered = Rendered {
        rgba_premul: (0..(side as usize * side as usize * 4)).map(|i| if i % 7 < 3 { 255 } else { 0 }).collect(),
        width: side,
        height: side,
        skipped: Vec::new(),
    };
    let started = Instant::now();
    let (image, lit) = make_image(&mut rendered);
    println!("image of {} pixels, {lit} lit, made in {:?} (on the worker's thread)", side * side, started.elapsed());
    assert!(image.is_some());
}
