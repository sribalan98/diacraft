//! The selection protocol against the tests' server: an item's formats offered and made on request, large data in pieces, the clipboard lost, reading another
//! owner's data within its cap and time, and the hand-over at exit. Another program is hostile: it floods, lies about sizes, never answers and goes away.

use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_clipboard::x11::port::{Event, Request};
use diacraft_clipboard::x11::{Timing, X11Clipboard};
use diacraft_clipboard::{Backend, ClipboardError, CustomFormat, Format, Item, MAX_LISTED_FORMATS, Persistence};

use crate::fake::{count, counted, shapes};
use crate::xserver::{Handle, MANAGER, OTHER, OURS, PASTER, Port, Reply, lock};

const OWN_NAME: &str = "application/x-diacraft-shapes";

fn new_client() -> (X11Clipboard<Port>, Handle) {
    let server = Handle::default();
    let clip = X11Clipboard::new(Port::new(&server)).unwrap();
    (clip, server)
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

fn short() -> Instant {
    Instant::now() + Duration::from_millis(150)
}

/// An item in three formats, two of them promised, with their counts of renders.
fn item() -> (Item, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let (own, picture) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut item = Item::new();
    item.promise(shapes(), counted(&own, b"shapes")).unwrap();
    item.promise(Format::Png, counted(&picture, b"picture")).unwrap();
    item.add(Format::Text, "Alpha ✓".as_bytes().to_vec()).unwrap();
    (item, own, picture)
}

/// A paster asks for `target`; the client serves it; the property it answered in, by name (`None`: refused).
fn ask_at(clip: &mut X11Clipboard<Port>, server: &Handle, requestor: u32, target: &str, into: &str, time: u32) -> Option<String> {
    let (selection, target, property) = {
        let mut s = lock(server);
        (s.atom("CLIPBOARD"), s.atom(target), s.atom(into))
    };
    let before = lock(server).notices.len();
    lock(server).push(Event::SelectionRequest(Request { requestor, selection, target, property, time }));
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    let s = lock(server);
    let (_, answered) = s.notices.get(before).expect("the request was answered");
    (*answered != 0).then(|| s.name(*answered))
}

fn ask(clip: &mut X11Clipboard<Port>, server: &Handle, target: &str, into: &str) -> Option<String> {
    ask_at(clip, server, PASTER, target, into, 0)
}

fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|word| u32::from_ne_bytes(*word)).collect()
}

fn names_of(server: &Handle, bytes: &[u8]) -> Vec<String> {
    words(bytes).into_iter().map(|a| lock(server).name(a)).collect()
}

fn lose(clip: &mut X11Clipboard<Port>, server: &Handle) {
    let (selection, time) = {
        let mut s = lock(server);
        s.own("CLIPBOARD", OTHER);
        (s.atom("CLIPBOARD"), s.time() + 100)
    };
    lock(server).push(Event::SelectionClear { selection, time });
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
}

#[test]
fn writing_claims_the_clipboard_with_the_servers_time_and_makes_nothing() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    assert!(!clip.needs_serving());
    let written = clip.write(item, soon()).unwrap();
    assert_eq!(written.offered, [shapes(), Format::Png, Format::Text]);
    assert!(written.left_out.is_empty());
    assert_eq!(lock(&server).owner_of("CLIPBOARD"), OURS);
    assert_eq!((count(&own), count(&picture)), (0, 0));
    assert!(clip.needs_serving());
    assert_eq!(clip.owns(soon()), Ok(true));
    assert_eq!(clip.capabilities().persistence, Persistence::IfAManagerTakesIt);
    assert!(clip.capabilities().late_render);
    // The time the claim was made with is told to who asks.
    assert_eq!(ask(&mut clip, &server, "TIMESTAMP", "P"), Some("P".to_owned()));
    let (kind, _, value) = lock(&server).peek(PASTER, "P").unwrap();
    assert_eq!(kind, "INTEGER");
    assert!(words(&value)[0] > 1_000, "a time of the server's, not CurrentTime");
}

#[test]
fn the_targets_list_every_name_of_every_format_best_first_and_make_nothing() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "TARGETS", "P"), Some("P".to_owned()));
    let (kind, format, value) = lock(&server).peek(PASTER, "P").unwrap();
    assert_eq!((kind.as_str(), format), ("ATOM", 32));
    assert_eq!(
        names_of(&server, &value),
        [
            "TARGETS",
            "TIMESTAMP",
            "MULTIPLE",
            "SAVE_TARGETS",
            OWN_NAME,
            "image/png",
            "text/plain;charset=utf-8",
            "UTF8_STRING",
            "text/plain",
            "TEXT",
            "STRING"
        ]
    );
    assert_eq!((count(&own), count(&picture)), (0, 0));
}

#[test]
fn a_request_makes_only_the_format_it_names_and_only_once() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "image/png", "P"), Some("P".to_owned()));
    assert_eq!(lock(&server).take(PASTER, "P"), Some(("image/png".to_owned(), b"picture".to_vec())));
    assert_eq!((count(&own), count(&picture)), (0, 1));
    ask(&mut clip, &server, "image/png", "P");
    assert_eq!(count(&picture), 1);
    ask(&mut clip, &server, OWN_NAME, "Q");
    assert_eq!(lock(&server).take(PASTER, "Q").unwrap().1, b"shapes");
    assert_eq!((count(&own), count(&picture)), (1, 1));
}

#[test]
fn text_goes_as_utf_8_and_string_as_latin_1_and_text_names_its_own_kind() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("Ü ✓").unwrap(), soon()).unwrap();
    for (target, kind, bytes) in [
        ("UTF8_STRING", "UTF8_STRING", "Ü ✓".as_bytes().to_vec()),
        ("text/plain", "text/plain", "Ü ✓".as_bytes().to_vec()),
        ("TEXT", "UTF8_STRING", "Ü ✓".as_bytes().to_vec()),
        ("STRING", "STRING", vec![0xdc, b' ', b'?']),
    ] {
        assert_eq!(ask(&mut clip, &server, target, "P"), Some("P".to_owned()), "{target}");
        assert_eq!(lock(&server).take(PASTER, "P"), Some((kind.to_owned(), bytes)), "{target}");
    }
}

#[test]
fn an_unknown_target_and_a_request_from_before_the_copy_are_refused() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "application/x-unknown", "P"), None);
    assert_eq!(ask_at(&mut clip, &server, PASTER, "image/png", "P", 1), None, "asked before we owned it");
    assert_eq!((count(&own), count(&picture)), (0, 0));
}

#[test]
fn a_request_with_no_property_is_answered_in_the_targets() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let (selection, target) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("UTF8_STRING"))
    };
    lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property: 0, time: 0 }));
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(lock(&server).notices.last().map(|n| n.1), Some(target));
    assert_eq!(lock(&server).take(PASTER, "UTF8_STRING").unwrap().1, b"a");
}

#[test]
fn another_program_taking_the_clipboard_drops_the_item_and_its_promises() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    lose(&mut clip, &server);
    assert_eq!(clip.owns(soon()), Ok(false));
    assert!(!clip.needs_serving());
    assert_eq!(ask(&mut clip, &server, "image/png", "P"), None);
    assert_eq!((count(&own), count(&picture)), (0, 0));
}

#[test]
fn a_loss_that_happened_before_the_latest_copy_is_ignored() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let selection = lock(&server).atom("CLIPBOARD");
    lock(&server).push(Event::SelectionClear { selection, time: 5 });
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(clip.owns(soon()), Ok(true));
}

#[test]
fn multiple_answers_each_pair_and_marks_the_ones_it_cannot() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    let pairs: Vec<u32> = {
        let mut s = lock(&server);
        ["image/png", "P1", "application/x-unknown", "P2", "UTF8_STRING", "P3"].iter().map(|n| s.atom(n)).collect()
    };
    set_pairs(&mut clip, &server, &pairs);
    assert_eq!(ask(&mut clip, &server, "MULTIPLE", "M"), Some("M".to_owned()));
    let (kind, _, value) = lock(&server).peek(PASTER, "M").unwrap();
    assert_eq!(kind, "ATOM_PAIR");
    assert_eq!(words(&value), [pairs[0], pairs[1], 0, pairs[3], pairs[4], pairs[5]], "a failed pair names no target and keeps its property");
    assert_eq!(lock(&server).take(PASTER, "P1").unwrap().1, b"picture");
    assert_eq!(lock(&server).take(PASTER, "P3").unwrap().1, "Alpha ✓".as_bytes());
    assert_eq!(lock(&server).take(PASTER, "P2"), None);
    assert_eq!((count(&own), count(&picture)), (0, 1));
}

#[test]
fn one_render_budget_serves_every_pair_of_a_multiple_request() {
    // CodeRabbit s3-02 #13: each promised format is given the deadline its maker has to stop at. Four slow ones must share one, so that the request
    // ends within one budget and not within four.
    let (mut clip, server) = new_client();
    let given = Arc::new(Mutex::new(Vec::new()));
    let mut item = Item::new();
    let four = Format::Custom(CustomFormat::new("Four", "app.diacraft.four", "application/x-four").unwrap());
    for format in [shapes(), Format::Png, Format::Text, four] {
        let given = Arc::clone(&given);
        item.promise(format, move |budget| {
            given.lock().unwrap().push(budget.deadline);
            std::thread::sleep(Duration::from_millis(5));
            Ok(b"made".to_vec())
        })
        .unwrap();
    }
    clip.write(item, soon()).unwrap();
    let pairs: Vec<u32> = {
        let mut s = lock(&server);
        [OWN_NAME, "image/png", "UTF8_STRING", "application/x-four"]
            .iter()
            .enumerate()
            .flat_map(|(n, name)| [s.atom(name), s.atom(&format!("P{n}"))])
            .collect()
    };
    set_pairs(&mut clip, &server, &pairs);
    assert_eq!(ask(&mut clip, &server, "MULTIPLE", "M"), Some("M".to_owned()));
    let given = given.lock().unwrap();
    assert_eq!(given.len(), 4, "each pair's format was made");
    assert!(given.windows(2).all(|w| w[0] == w[1]), "one deadline for all of them: {given:?}");
}

#[test]
fn a_lost_connection_reading_the_pairs_is_unavailable_not_a_refusal() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("MULTIPLE"), s.atom("M"))
    };
    lock(&server).lose_get.insert(property);
    lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property, time: 0 }));
    assert!(matches!(clip.serve(Instant::now() + Duration::from_millis(20)), Err(ClipboardError::Unavailable(_))));
}

/// The paster writes a list of pairs in its property `M`.
fn set_pairs(clip: &mut X11Clipboard<Port>, server: &Handle, pairs: &[u32]) {
    let (property, kind) = {
        let mut s = lock(server);
        (s.atom("M"), s.atom("ATOM_PAIR"))
    };
    use diacraft_clipboard::x11::port::XPort;
    clip.port().replace_words(PASTER, property, kind, pairs).unwrap();
}

#[test]
fn too_many_pairs_or_none_at_all_are_refused_whole() {
    let (mut clip, server) = new_client();
    let (item, _, picture) = item();
    clip.write(item, soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "MULTIPLE", "Q"), None, "no list");
    let (png, p) = {
        let mut s = lock(&server);
        (s.atom("image/png"), s.atom("P"))
    };
    let pairs: Vec<u32> = std::iter::repeat_n([png, p], 100_000).flatten().collect();
    set_pairs(&mut clip, &server, &pairs);
    assert_eq!(ask(&mut clip, &server, "MULTIPLE", "M"), None);
    assert_eq!(count(&picture), 0);
}

#[test]
fn data_larger_than_a_piece_goes_in_pieces_and_ends_with_an_empty_one() {
    let (mut clip, server) = new_client();
    lock(&server).chunk = 8;
    let data = "0123456789abcdefghij";
    clip.write(Item::text(data).unwrap(), soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "P"), Some("P".to_owned()));
    let (kind, value) = lock(&server).take(PASTER, "P").unwrap();
    assert_eq!((kind.as_str(), words(&value)), ("INCR", vec![20]));
    assert!(lock(&server).watches(PASTER));
    let mut pieces = Vec::new();
    loop {
        clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
        let (kind, piece) = lock(&server).take(PASTER, "P").expect("a piece");
        assert_eq!(kind, "UTF8_STRING");
        if piece.is_empty() {
            break;
        }
        pieces.push(piece);
    }
    assert_eq!(pieces.iter().map(Vec::len).collect::<Vec<_>>(), [8, 8, 4]);
    assert_eq!(pieces.concat(), data.as_bytes());
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert!(!lock(&server).watches(PASTER));
}

#[test]
fn a_transfer_under_way_is_finished_after_the_clipboard_is_lost() {
    let (mut clip, server) = new_client();
    lock(&server).chunk = 4;
    clip.write(Item::text("12345678").unwrap(), soon()).unwrap();
    ask(&mut clip, &server, "UTF8_STRING", "P");
    lock(&server).take(PASTER, "P");
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    lose(&mut clip, &server);
    assert!(clip.needs_serving(), "the paster still waits for the rest");
    let mut rest = lock(&server).take(PASTER, "P").unwrap().1;
    loop {
        clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
        let piece = lock(&server).take(PASTER, "P").unwrap().1;
        if piece.is_empty() {
            break;
        }
        rest.extend(piece);
    }
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(rest, b"12345678");
    assert!(!clip.needs_serving());
}

#[test]
fn a_failed_incr_announcement_takes_the_watch_off_again() {
    let (mut clip, server) = new_client();
    lock(&server).chunk = 8;
    clip.write(Item::text("0123456789abcdefghij").unwrap(), soon()).unwrap();
    lock(&server).fail_words = true;
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "P"), None);
    assert!(!lock(&server).watches(PASTER), "no transfer is kept, so the watch goes");
}

#[test]
fn a_failed_incr_announcement_keeps_the_watch_of_another_transfer_to_the_window() {
    let (mut clip, server) = new_client();
    lock(&server).chunk = 8;
    clip.write(Item::text("0123456789abcdefghij").unwrap(), soon()).unwrap();
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "P"), Some("P".to_owned()));
    assert!(lock(&server).watches(PASTER));
    // Another transfer to the same paster fails to be announced: the one in P still needs the window's events.
    lock(&server).fail_words = true;
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "Q"), None);
    assert!(lock(&server).watches(PASTER), "the transfer in P is still under way");
}

#[test]
fn a_paster_that_stops_reading_is_forgotten() {
    let server = Handle::default();
    let timing = Timing { transfer_idle: Duration::from_millis(40), ..Timing::default() };
    let mut clip = X11Clipboard::with_timing(Port::new(&server), timing).unwrap();
    lock(&server).chunk = 4;
    clip.write(Item::text("12345678").unwrap(), soon()).unwrap();
    ask(&mut clip, &server, "UTF8_STRING", "P");
    std::thread::sleep(Duration::from_millis(60));
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert!(!lock(&server).watches(PASTER));
    lock(&server).take(PASTER, "P");
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(lock(&server).peek(PASTER, "P"), None, "nothing more is sent");
}

#[test]
fn at_most_sixteen_transfers_run_at_once() {
    let (mut clip, server) = new_client();
    lock(&server).chunk = 4;
    clip.write(Item::text("12345678").unwrap(), soon()).unwrap();
    let answered: Vec<bool> = (0..20).map(|n| ask_at(&mut clip, &server, 100 + n, "UTF8_STRING", "P", 0).is_some()).collect();
    assert_eq!(answered.iter().filter(|a| **a).count(), 16, "{answered:?}");
}

#[test]
fn a_paster_that_is_gone_does_not_stop_the_next_one() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    lock(&server).gone.insert(77);
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("UTF8_STRING"), s.atom("P"))
    };
    lock(&server).push(Event::SelectionRequest(Request { requestor: 77, selection, target, property, time: 0 }));
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "P"), Some("P".to_owned()));
}

#[test]
fn a_storm_of_requests_is_taken_a_few_at_a_time() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("UTF8_STRING"), s.atom("P"))
    };
    for _ in 0..10_000 {
        lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property, time: 0 }));
    }
    clip.serve(soon()).unwrap();
    let answered = lock(&server).notices.len();
    assert!((1..=64).contains(&answered), "{answered}");
}

/// A server whose clipboard another program owns, answering as `replies` say.
fn others(replies: &[(&str, Reply)]) -> (X11Clipboard<Port>, Handle) {
    let (clip, server) = new_client();
    lock(&server).own("CLIPBOARD", OTHER);
    for (target, reply) in replies {
        lock(&server).replies.insert((*target).to_owned(), reply.clone());
    }
    (clip, server)
}

fn targets(names: &[&str]) -> (&'static str, Reply) {
    ("TARGETS", Reply::Atoms(names.iter().map(|n| (*n).to_owned()).collect()))
}

#[test]
fn reading_takes_the_best_name_the_owner_offers() {
    let (mut clip, server) = others(&[
        targets(&["TARGETS", "text/plain", "UTF8_STRING"]),
        ("text/plain", Reply::Data(b"plain".to_vec())),
        ("UTF8_STRING", Reply::Data(b"utf8\0".to_vec())),
    ]);
    assert_eq!(clip.read(&Format::Text, 100, soon()), Ok(Some(b"utf8".to_vec())));
    assert_eq!(lock(&server).converts.len(), 2, "the list, then the one format");
}

#[test]
fn a_format_nobody_offers_and_an_empty_clipboard_are_nothing() {
    let (mut clip, server) = others(&[targets(&["UTF8_STRING"]), ("UTF8_STRING", Reply::Data(b"a".to_vec()))]);
    assert_eq!(clip.read(&Format::Png, 100, soon()), Ok(None));
    assert_eq!(clip.read(&shapes(), 100, soon()), Ok(None));
    assert_eq!(lock(&server).converts.len(), 2, "only the lists were asked for");
    let (mut empty, _) = new_client();
    assert_eq!(empty.read(&Format::Text, 100, soon()), Ok(None));
    assert_eq!(empty.formats(soon()), Ok(Vec::new()));
}

#[test]
fn an_owner_with_no_list_is_asked_for_each_name() {
    let (mut clip, _) = others(&[("TEXT", Reply::Data(b"old".to_vec()))]);
    assert_eq!(clip.read(&Format::Text, 100, soon()), Ok(Some(b"old".to_vec())));
}

#[test]
fn latin_1_text_is_read_as_text() {
    let (mut clip, _) = others(&[targets(&["STRING"]), ("STRING", Reply::Data(vec![0xdc, b'!']))]);
    assert_eq!(clip.read(&Format::Text, 100, soon()), Ok(Some("Ü!".as_bytes().to_vec())));
}

#[test]
fn a_large_answer_arrives_in_pieces() {
    let pieces = vec![b"abcd".to_vec(), b"efgh".to_vec(), b"i".to_vec()];
    let (mut clip, _) = others(&[targets(&["image/png"]), ("image/png", Reply::Pieces { announced: 9, pieces })]);
    assert_eq!(clip.read(&Format::Png, 9, soon()), Ok(Some(b"abcdefghi".to_vec())));
}

#[test]
fn more_than_the_cap_is_refused_whatever_the_owner_announces() {
    let honest = Reply::Pieces { announced: 1_000_000, pieces: vec![b"never".to_vec()] };
    let lying = Reply::Pieces { announced: 1, pieces: vec![vec![0; 600], vec![0; 600]] };
    let endless = Reply::Endless { size: 4096 };
    let at_once = Reply::Data(vec![0; 1_001]);
    for reply in [honest, lying, endless, at_once] {
        let (mut clip, _) = others(&[targets(&["image/png"]), ("image/png", reply.clone())]);
        assert_eq!(clip.read(&Format::Png, 1_000, soon()), Err(ClipboardError::TooLarge { limit: 1_000 }), "{reply:?}");
    }
}

#[test]
fn pieces_of_one_byte_without_end_stop_at_the_deadline() {
    let (mut clip, _) = others(&[targets(&["image/png"]), ("image/png", Reply::Endless { size: 1 })]);
    assert_eq!(clip.read(&Format::Png, usize::MAX, short()), Err(ClipboardError::Timeout));
}

#[test]
fn an_owner_that_stops_between_pieces_is_a_timeout() {
    // The owner announces pieces and sends none after the first: the fake never answers a deletion it has no piece for.
    let server = Handle::default();
    let timing = Timing { chunk_idle: Duration::from_millis(50), ..Timing::default() };
    let mut clip = X11Clipboard::with_timing(Port::new(&server), timing).unwrap();
    {
        let mut s = lock(&server);
        s.own("CLIPBOARD", OTHER);
        let (k, r) = targets(&["image/png"]);
        s.replies.insert(k.to_owned(), r);
        s.replies.insert("image/png".to_owned(), Reply::Stall);
    }
    assert_eq!(clip.read(&Format::Png, 100, soon()), Err(ClipboardError::Timeout));
}

#[test]
fn an_owner_that_never_answers_is_a_timeout_and_a_refusal_is_nothing() {
    let (mut clip, _) = others(&[targets(&["image/png"]), ("image/png", Reply::Silent)]);
    assert_eq!(clip.read(&Format::Png, 100, short()), Err(ClipboardError::Timeout));
    let (mut silent, _) = others(&[("TARGETS", Reply::Silent)]);
    assert_eq!(silent.read(&Format::Png, 100, short()), Err(ClipboardError::Timeout));
    assert_eq!(silent.formats(short()), Err(ClipboardError::Timeout));
    let (mut refused, _) = others(&[targets(&["image/png"])]);
    assert_eq!(refused.read(&Format::Png, 100, soon()), Ok(None));
}

#[test]
fn a_late_refusal_of_an_earlier_request_does_not_end_the_next_one() {
    let (mut clip, server) = others(&[targets(&["image/png"]), ("image/png", Reply::Data(b"new".to_vec()))]);
    let png = lock(&server).atom("image/png");
    lock(&server).silent_once.insert(png);
    assert_eq!(clip.read(&Format::Png, 100, short()), Err(ClipboardError::Timeout), "the first request is lost");
    assert_eq!(clip.read(&Format::Png, 100, soon()), Ok(Some(b"new".to_vec())), "its late refusal does not end the second");
}

#[test]
fn a_flood_of_events_ends_at_the_deadline() {
    let (mut clip, server) = others(&[targets(&["image/png"]), ("image/png", Reply::Silent)]);
    lock(&server).flood = true;
    assert_eq!(clip.read(&Format::Png, 100, short()), Err(ClipboardError::Timeout));
    assert_eq!(clip.write(Item::text("a").unwrap(), short()).map(drop), Err(ClipboardError::Timeout));
    clip.serve(short()).unwrap();
}

#[test]
fn reading_what_we_copied_asks_nobody() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    assert_eq!(clip.read(&shapes(), 100, soon()), Ok(Some(b"shapes".to_vec())));
    assert_eq!(clip.read(&Format::Png, 3, soon()), Err(ClipboardError::TooLarge { limit: 3 }));
    assert!(lock(&server).converts.is_empty());
    assert_eq!((count(&own), count(&picture)), (1, 1));
    assert!(clip.formats(soon()).unwrap().contains(&"image/png".to_owned()));
}

#[test]
fn the_names_listed_are_the_owners_and_at_most_the_cap_of_them() {
    let (mut clip, _) = others(&[targets(&["UTF8_STRING", "application/x-unknown"])]);
    assert_eq!(clip.formats(soon()), Ok(vec!["UTF8_STRING".to_owned(), "application/x-unknown".to_owned()]));
    let (mut hostile, _) = others(&[("TARGETS", Reply::Words((100..200_100).collect()))]);
    let listed = hostile.formats(soon()).unwrap();
    assert!(listed.len() <= MAX_LISTED_FORMATS, "{}", listed.len());
}

#[test]
fn closing_hands_every_format_to_a_clipboard_manager() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    lock(&server).own("CLIPBOARD_MANAGER", MANAGER);
    clip.close(soon()).unwrap();
    assert_eq!((count(&own), count(&picture)), (1, 1), "everything promised is made for the manager");
    let mut s = lock(&server);
    assert_eq!(s.take(MANAGER, &format!("MANAGER_{OWN_NAME}")).unwrap().1, b"shapes");
    assert_eq!(s.take(MANAGER, "MANAGER_image/png").unwrap().1, b"picture");
    assert_eq!(s.take(MANAGER, "MANAGER_UTF8_STRING").unwrap().1, "Alpha ✓".as_bytes());
}

#[test]
fn closing_asks_the_manager_with_a_fresh_time() {
    let (mut clip, server) = new_client();
    let (item, own, picture) = item();
    clip.write(item, soon()).unwrap();
    {
        let mut s = lock(&server);
        s.own("CLIPBOARD_MANAGER", MANAGER);
        let started = s.time();
        s.manager_not_before = started + 1;
    }
    clip.close(soon()).unwrap();
    assert_eq!((count(&own), count(&picture)), (1, 1), "everything promised is made for the manager");
    let mut s = lock(&server);
    assert_eq!(s.take(MANAGER, &format!("MANAGER_{OWN_NAME}")).unwrap().1, b"shapes");
    assert_eq!(s.take(MANAGER, "MANAGER_image/png").unwrap().1, b"picture");
    assert_eq!(s.take(MANAGER, "MANAGER_UTF8_STRING").unwrap().1, "Alpha ✓".as_bytes());
}

#[test]
fn closing_without_a_manager_or_without_a_copy_asks_nobody() {
    let (mut clip, server) = new_client();
    clip.close(soon()).unwrap();
    let (item, own, _) = item();
    clip.write(item, soon()).unwrap();
    clip.close(soon()).unwrap();
    assert!(lock(&server).converts.is_empty());
    assert_eq!(count(&own), 0);
}

#[test]
fn a_manager_that_never_answers_does_not_hold_the_exit() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    lock(&server).own("CLIPBOARD_MANAGER", MANAGER);
    lock(&server).manager_answers = false;
    assert_eq!(clip.close(short()), Err(ClipboardError::Timeout));
}

/// A format with no name on X11 is left out and said so, never claimed under an empty list.
#[test]
fn a_format_with_no_name_here_is_left_out_and_said() {
    let (mut clip, _server) = new_client();
    let mut item = Item::new();
    item.add(Format::Png, b"p".to_vec()).unwrap();
    item.add(Format::DibV5, b"d".to_vec()).unwrap();
    item.add(Format::Text, b"t".to_vec()).unwrap();
    let written = clip.write(item, soon()).unwrap();
    assert_eq!(written.offered, [Format::Png, Format::Text]);
    assert!(matches!(written.left_out.as_slice(), [(Format::DibV5, ClipboardError::Unsupported(_))]), "{:?}", written.left_out);
}

/// A time for the operation numbered `n`, told apart from the others by its number.
fn deadline(n: u64) -> Instant {
    Instant::now() + Duration::from_secs(60 + n)
}

#[test]
fn every_operation_bounds_its_requests_by_its_deadline() {
    let (mut clip, server) = new_client();
    lock(&server).own("CLIPBOARD_MANAGER", MANAGER);
    type Op = fn(&mut X11Clipboard<Port>, Instant) -> bool;
    let ops: [(&str, Op); 5] = [
        ("write", |c, d| c.write(Item::text("a").unwrap(), d).is_ok()),
        ("formats", |c, d| c.formats(d).is_ok()),
        ("read", |c, d| c.read(&Format::Text, 100, d).is_ok()),
        ("owns", |c, d| c.owns(d).is_ok()),
        ("close", |c, d| c.close(d).is_ok()),
    ];
    for (n, (name, op)) in (0..).zip(ops) {
        lock(&server).limits.clear();
        let by = deadline(n);
        assert!(op(&mut clip, by), "{name}");
        assert_eq!(lock(&server).limits, [by], "{name}");
    }
}

#[test]
fn serving_bounds_its_requests_by_a_limit_still_to_come() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    lock(&server).limits.clear();
    let before = Instant::now();
    assert_eq!(ask(&mut clip, &server, "UTF8_STRING", "P"), Some("P".to_owned()));
    let limits = lock(&server).limits.clone();
    assert!(!limits.is_empty() && limits.iter().all(|limit| *limit > before), "{limits:?}");
}

#[test]
fn a_server_that_does_not_say_who_owns_the_clipboard_is_a_timeout() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    lock(&server).hung.insert("owner");
    assert_eq!(clip.formats(soon()), Err(ClipboardError::Timeout));
    assert_eq!(clip.read(&Format::Text, 100, soon()), Err(ClipboardError::Timeout));
    assert_eq!(clip.owns(soon()), Err(ClipboardError::Timeout));
    assert_eq!(clip.write(Item::text("b").unwrap(), soon()).map(drop), Err(ClipboardError::Timeout));
    assert_eq!(clip.close(soon()), Err(ClipboardError::Timeout));
}

#[test]
fn a_server_that_does_not_give_a_property_is_a_timeout() {
    let (mut clip, server) = new_client();
    lock(&server).own("CLIPBOARD", OTHER);
    lock(&server).replies.insert("TARGETS".to_owned(), Reply::Atoms(vec!["UTF8_STRING".to_owned()]));
    lock(&server).replies.insert("UTF8_STRING".to_owned(), Reply::Data(b"a".to_vec()));
    lock(&server).hung.insert("get_property");
    assert_eq!(clip.read(&Format::Text, 100, soon()), Err(ClipboardError::Timeout));
}

#[test]
fn a_server_that_does_not_name_an_atom_is_a_timeout_and_not_a_shorter_list() {
    let (mut clip, server) = new_client();
    lock(&server).own("CLIPBOARD", OTHER);
    lock(&server).replies.insert("TARGETS".to_owned(), Reply::Atoms(vec!["image/png".to_owned(), "UTF8_STRING".to_owned()]));
    assert_eq!(clip.formats(soon()), Ok(vec!["image/png".to_owned(), "UTF8_STRING".to_owned()]), "the list, while it is answered");
    lock(&server).hung.insert("atom_name");
    assert_eq!(clip.formats(soon()), Err(ClipboardError::Timeout));
}

#[test]
fn a_request_of_a_paster_the_server_does_not_answer_keeps_what_is_held() {
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("MULTIPLE"), s.atom("M"))
    };
    lock(&server).hung.insert("get_property");
    lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property, time: 0 }));
    assert_eq!(clip.serve(Instant::now() + Duration::from_millis(20)), Ok(()));
    assert!(clip.needs_serving(), "the item is still held: a server that answers again gets it");
}

#[test]
fn a_connection_that_can_no_longer_be_used_asks_to_be_served_so_that_it_is_dropped() {
    let (clip, server) = new_client();
    assert!(!clip.needs_serving());
    lock(&server).broken = true;
    assert!(clip.needs_serving());
}

#[test]
fn the_time_a_format_takes_to_be_made_is_not_counted_against_the_server() {
    // A paster is answered while an operation waits for the server: the format is made, and then the server's limit is put off.
    let (mut clip, server) = new_client();
    let made = Arc::new(AtomicUsize::new(0));
    let calls = Arc::clone(&made);
    let mut item = Item::new();
    item.promise(Format::Png, move |_| {
        std::thread::sleep(Duration::from_millis(20));
        calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(b"made".to_vec())
    })
    .unwrap();
    clip.write(item, soon()).unwrap();
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("image/png"), s.atom("P"))
    };
    lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property, time: 0 }));
    lock(&server).limits.clear();
    let by = deadline(0);
    assert_eq!(clip.owns(by), Ok(true));
    assert_eq!(count(&made), 1, "the format was made for the paster");
    let limits = lock(&server).limits.clone();
    // The format's making was not counted against the operation: the server's limit is put off past it.
    assert!(matches!(limits.as_slice(), [first, put_off] if *first == by && *put_off > by), "{limits:?}");
}

#[test]
fn one_limit_serves_every_event_of_one_serving() {
    // A server that answers none of them is waited for once, not once for each paster in the queue.
    let (mut clip, server) = new_client();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    let (selection, target, property) = {
        let mut s = lock(&server);
        (s.atom("CLIPBOARD"), s.atom("UTF8_STRING"), s.atom("P"))
    };
    for _ in 0..3 {
        lock(&server).push(Event::SelectionRequest(Request { requestor: PASTER, selection, target, property, time: 0 }));
    }
    lock(&server).limits.clear();
    clip.serve(Instant::now() + Duration::from_millis(20)).unwrap();
    assert_eq!(lock(&server).notices.len(), 3);
    let limits = lock(&server).limits.clone();
    assert_eq!(limits.len(), 1, "{limits:?}");
}
