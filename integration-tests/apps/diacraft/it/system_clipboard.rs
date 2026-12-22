//! The window's system clipboard on the desktop, over services whose client is the tests' own, which shares one clipboard between them as the system's is
//! shared between programs: no test reaches a real clipboard. The last tests drive two windows through the desktop adapter and the real service.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use diacraft_clipboard::{Backend, Capabilities, ClipboardError, Format, Item, Persistence, Service, Written};
use diacraft_desktop::system_clipboard::Desktop;
use diacraft_engine::Session;
use diacraft_engine::doc::{Owner, Resolver, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::external::Content;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{PendingOffer, Put, ShapesOffer};
use diacraft_ui_egui::{DiacraftApp, SystemClipboard};
use egui::Event;
use egui_kittest::Harness;
use serde_json::{Value, json};

const SHAPES: &str = "application/x-diacraft-shapes";

/// The clipboard the clients of the tests share, and how each client behaves.
#[derive(Default)]
struct Platform {
    held: BTreeMap<String, Vec<u8>>,
    owner: Option<u32>,
    written: Vec<(u32, Vec<Format>)>,
    refuse: bool,
    /// The next write waits for a message here.
    hold: Option<mpsc::Receiver<()>>,
    /// The next read waits for a message here, as a program that is slow to give its data keeps it.
    hold_read: Option<mpsc::Receiver<()>>,
}

struct Client(u32, Shared);

type Shared = Arc<Mutex<Platform>>;

// ---- two windows through the adapter and the service ------------------------------------------------------------------------------------------

type Window = Harness<'static, DiacraftApp>;

impl Backend for Client {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "test", late_render: false, persistence: Persistence::WhileRunning }
    }

    fn write(&mut self, mut item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        let hold = self.1.lock().unwrap().hold.take();
        if let Some(hold) = hold {
            let _ = hold.recv_timeout(Duration::from_secs(20));
        }
        let mut platform = self.1.lock().unwrap();
        if platform.refuse {
            return Err(ClipboardError::Failed("refused".to_owned()));
        }
        let offered = item.formats();
        let mut held = BTreeMap::new();
        for format in &offered {
            // A format with no MIME name (Windows' bitmap) has no place in this table.
            if let Some(bytes) = item.fetch(format, deadline)?
                && let Some(name) = format.mime_names().first()
            {
                held.insert((*name).to_owned(), bytes.to_vec());
            }
        }
        platform.held = held;
        platform.owner = Some(self.0);
        platform.written.push((self.0, offered.clone()));
        Ok(Written { offered, left_out: Vec::new() })
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        Ok(self.1.lock().unwrap().held.keys().cloned().collect())
    }

    fn read(&mut self, format: &Format, cap: usize, _deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let hold = self.1.lock().unwrap().hold_read.take();
        if let Some(hold) = hold {
            let _ = hold.recv_timeout(Duration::from_secs(20));
        }
        match self.1.lock().unwrap().held.get(format.mime_names()[0]) {
            Some(bytes) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.cloned()),
        }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.1.lock().unwrap().owner == Some(self.0))
    }
}

fn desktop(id: u32, platform: &Shared) -> Desktop {
    let seen = Arc::clone(platform);
    let service = Service::new(Box::new(move || Ok(Box::new(Client(id, Arc::clone(&seen))) as Box<dyn Backend>))).unwrap();
    Desktop::new(service)
}

fn wake() -> Box<dyn FnOnce() + Send> {
    Box::new(|| {})
}

/// Polls a read to its answer.
fn answer(mut pending: Box<dyn PendingOffer>) -> ShapesOffer {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(offer) = pending.poll() {
            return offer;
        }
        assert!(Instant::now() < end, "no answer");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn an_item_the_system_takes_is_taken_and_one_it_refuses_says_why() {
    let platform = Shared::default();
    let mut one = desktop(1, &platform);
    let Put::Done(written) = one.put(Item::text("a").unwrap(), wake()) else { panic!("taken at once") };
    assert_eq!(written.offered, [Format::Text]);
    platform.lock().unwrap().refuse = true;
    let Put::Failed(why) = one.put(Item::text("b").unwrap(), wake()) else { panic!("refused") };
    assert!(why.contains("refused"), "{why}");
    let none = Service::new(Box::new(|| Err(ClipboardError::Unavailable("no data-control".to_owned())))).unwrap();
    let mut none = Desktop::new(none);
    let Put::Failed(why) = none.put(Item::text("a").unwrap(), wake()) else { panic!("none") };
    assert!(why.contains("no data-control"), "{why}");
    assert_eq!(answer(none.read_shapes(false, wake()).unwrap()), ShapesOffer::Unavailable);
}

#[test]
fn a_slow_system_leaves_the_put_running_and_ends_it_once() {
    let platform = Shared::default();
    let mut one = desktop(1, &platform);
    let (release, hold) = mpsc::channel();
    platform.lock().unwrap().hold = Some(hold);
    let (told, woken) = mpsc::channel();
    let Put::Running(mut pending) = one.put(
        Item::text("slow").unwrap(),
        Box::new(move || {
            let _ = told.send(());
        }),
    ) else {
        panic!("still running")
    };
    assert!(pending.poll().is_none());
    release.send(()).unwrap();
    woken.recv_timeout(Duration::from_secs(10)).unwrap();
    let written = loop {
        if let Some(answer) = pending.poll() {
            break answer.unwrap();
        }
    };
    assert_eq!(written.offered, [Format::Text]);
    assert_eq!(platform.lock().unwrap().written.len(), 1, "one write");
}

#[test]
fn a_read_answers_what_the_system_holds() {
    let platform = Shared::default();
    let mut one = desktop(1, &platform);
    let mut two = desktop(2, &platform);
    let mut item = Item::new();
    item.add(diacraft_ui_egui::system_clipboard::shapes_format().unwrap(), b"s".to_vec()).unwrap();
    let Put::Done(_) = one.put(item, wake()) else { panic!() };
    assert_eq!(answer(one.read_shapes(true, wake()).unwrap()), ShapesOffer::Own);
    assert_eq!(answer(two.read_shapes(true, wake()).unwrap()), ShapesOffer::Shapes(b"s".to_vec()));
}

fn window(session: Session, id: u32, platform: &Shared) -> Window {
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(desktop(id, platform)));
    Harness::builder().with_size([1280.0, 900.0]).with_step_dt(1.0 / 60.0).build_eframe(|_| app)
}

/// Steps frames until `done`, with the service's thread given time to answer.
fn until(w: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        w.step();
        if done(w) {
            return;
        }
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn shapes(w: &Window) -> usize {
    w.state().session().document().map_or(0, |d| d.page(1).unwrap().shapes.len())
}

/// The spec's fixture: two labelled rectangles, a connector from the first to the second and a group of two circles.
fn fixture() -> Session {
    // The pictures of a copy are drawn in the bundled faces: no scan of the machine's faces holds a copy up.
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for (x, y, master) in [(2.0, 6.0, "rectangle"), (7.0, 6.0, "rectangle"), (2.0, 3.0, "ellipse"), (3.0, 3.0, "ellipse")] {
        s.execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
    }
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha"})).unwrap();
    s.execute("shape.set_text", &json!({"id": 2, "text": "Ünïcødé ✓"})).unwrap();
    s.execute("connector.add", &json!({"from": {"id": 1}, "to": {"id": 2}})).unwrap();
    s.execute("shape.group", &json!({"ids": [3, 4]})).unwrap();
    s
}

#[test]
fn two_windows_exchange_shapes_through_the_desktop_adapter_and_the_service() {
    let platform = Shared::default();
    let mut a = window(fixture(), 1, &platform);
    let mut b = window(
        {
            let mut s = Session::new();
            s.execute("file.new", &json!({})).unwrap();
            s
        },
        2,
        &platform,
    );
    a.run_steps(2);
    b.run_steps(2);
    let ids: Vec<u32> = a.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|s| s.id).collect();
    a.state_mut().execute("edit.select", &json!({"ids": ids})).unwrap();
    let source = a.state().session().document().unwrap().clone();
    a.input_mut().events.push(Event::Copy);
    until(&mut a, "the copy is written", |_| platform.lock().unwrap().held.contains_key(SHAPES));
    {
        let held = platform.lock().unwrap();
        assert!(held.held.contains_key(SHAPES), "the shapes are on the clipboard: {:?}", held.held.keys());
        assert!(!held.held.contains_key("text/plain;charset=utf-8"), "a copy that holds shapes offers no plain text");
    }
    b.input_mut().events.push(Event::Paste("Alpha\nÜnïcødé ✓".to_owned()));
    until(&mut b, "the shapes are pasted", |w| shapes(w) == 4);
    let made: Vec<u32> = b.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|s| s.id).collect();
    assert_eq!(b.state().selection(), made);
    let doc = b.state().session().document().unwrap();
    let res = Resolver::new(doc);
    let label = |id: u32| {
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect::<String>()
    };
    assert_eq!((label(made[0]).trim(), label(made[1]).trim()), ("Alpha", "Ünïcødé ✓"));
    assert_eq!(doc.page(1).unwrap().connects.len(), 2);
    assert_eq!(a.state().session().document(), Some(&source));
    b.state_mut().execute("edit.undo", &Value::Null).unwrap();
    assert_eq!(shapes(&b), 0);
}

/// The pictures of a copy reach the system's client through the window, the adapter and the real service, as one item of every format in order.
#[test]
fn a_copy_gives_the_system_the_pictures_of_the_selection_through_the_service() {
    let platform = Shared::default();
    let mut a = window(fixture(), 1, &platform);
    a.run_steps(2);
    a.state_mut().execute("edit.select", &json!({"ids": [1, 2]})).unwrap();
    a.input_mut().events.push(Event::Copy);
    until(&mut a, "the copy is written", |_| !platform.lock().unwrap().written.is_empty());
    let platform = platform.lock().unwrap();
    let names: Vec<&str> = platform.written[0].1.iter().filter_map(|f| f.mime_names().first().copied()).collect();
    assert_eq!(names.first(), Some(&SHAPES), "{names:?}");
    let place = |name: &str| names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no {name} in {names:?}"));
    assert!(place("image/svg+xml") < place("image/png") && place("image/png") < place("text/html"));
    assert!(!names.contains(&"text/plain;charset=utf-8"), "a copy that holds shapes offers no plain text: {names:?}");
    assert_eq!(names.last(), Some(&"text/html"), "the HTML is the last picture format the offer gives");
    let held = |name: &str| platform.held.get(name).unwrap_or_else(|| panic!("no {name}")).as_slice();
    assert!(held("image/png").starts_with(b"\x89PNG\r\n\x1a\n"));
    let svg = std::str::from_utf8(held("image/svg+xml")).unwrap();
    assert!(svg.starts_with("<?xml") && svg.contains(">Alpha</text>"), "{svg}");
    let html = std::str::from_utf8(held("text/html")).unwrap();
    assert!(html.contains("<img src=\"data:image/png;base64,iVBORw0KGgo") && html.contains("<p>Alpha<br>Ünïcødé ✓</p>"));
}

/// Another program's text is read on the service's thread: the window's call returns at once while the program is slow to give it, and the window is woken
/// when the answer is there.
#[test]
fn another_programs_data_is_read_off_the_windows_thread_and_wakes_it() {
    let platform = Shared::default();
    let (release, hold) = mpsc::channel();
    {
        let mut shared = platform.lock().unwrap();
        shared.held = BTreeMap::from([("text/plain;charset=utf-8".to_owned(), b"theirs".to_vec())]);
        shared.hold_read = Some(hold);
    }
    let mut one = desktop(1, &platform);
    let (told, woken) = mpsc::channel();
    let mut pending = one
        .read_shapes(
            false,
            Box::new(move || {
                let _ = told.send(());
            }),
        )
        .unwrap();
    assert!(pending.poll().is_none() && woken.try_recv().is_err());
    release.send(()).unwrap();
    woken.recv_timeout(Duration::from_secs(10)).unwrap();
    let offer = answer(pending);
    assert!(matches!(&offer, ShapesOffer::External(read) if matches!(&read.content, Content::Text(text) if &**text == "theirs")), "{offer:?}");
}

#[test]
fn a_window_pastes_another_programs_text_through_the_desktop_adapter_and_the_service() {
    let platform = Shared::default();
    let mut blank = Session::new();
    blank.execute("file.new", &json!({})).unwrap();
    let mut w = window(blank, 1, &platform);
    w.run_steps(2);
    platform.lock().unwrap().held = BTreeMap::from([("text/plain;charset=utf-8".to_owned(), "Alpha\r\nÜnïcødé".as_bytes().to_vec())]);
    w.input_mut().events.push(Event::Paste("Alpha\nÜnïcødé".to_owned()));
    until(&mut w, "the text is pasted", |w| shapes(w) == 1);
    let doc = w.state().session().document().unwrap();
    let res = Resolver::new(doc);
    let id = doc.page(1).unwrap().shapes.iter().next().unwrap().id;
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let words: String =
        shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect();
    assert_eq!(words, "Alpha\nÜnïcødé");
    assert_eq!(w.state().selection(), [id]);
    w.state_mut().execute("edit.undo", &Value::Null).unwrap();
    assert_eq!(shapes(&w), 0);
}
