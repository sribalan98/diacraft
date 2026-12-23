use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit_base::cost;

use super::*;

/// The variable of the C library that says how many arenas a process has, read as the process starts.
const ONE_ARENA: &str = "MALLOC_ARENA_MAX";

/// What `pages` pages of `n` shapes of a kind hold when read and made ready, page after page in one process: by what the heap of the process holds ([`heap_bytes`]; bytes of
/// the middle page, the first left out, which may make what the process keeps for good), and by the estimate the cache charges. **The middle page and not the mean**, so that one page
/// at which the measure of the heap misses free room does not move the figure.
struct Held {
    index_real: f64,
    targets_real: f64,
    charged: usize,
    charged_index: usize,
    report: craft_snap::BuildReport,
    truncated: bool,
    by_corners: usize,
}

fn doc(shapes: u32) -> diacraft_doc::Document {
    let mut page = PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20");
    for i in 0..shapes {
        page = page.shape(
            ShapeBuilder::new(i + 1)
                .cell("PinX", &(f64::from(i % 10) * 1.5 + 1.0).to_string())
                .cell("PinY", &(f64::from(i / 10) * 1.5 + 1.0).to_string())
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5"),
        );
    }
    DocBuilder::new().page(1, page).build()
}

fn read_of(doc: &diacraft_doc::Document) -> Arc<SnapPage> {
    Arc::new(SnapPage::read(doc, 1).unwrap())
}

/// One entry for each page: a second read kept for the page takes the place of the first, and a read of another revision or settings is not given back (and is dropped).
#[test]
fn a_page_has_one_entry_and_a_read_of_another_revision_or_settings_is_dropped() {
    let doc = doc(4);
    let cache = PageReads::default();
    let settings = SnapSettings::default();
    let first = read_of(&doc);
    cache.keep(1, 1, settings, Arc::clone(&first));
    assert_eq!(cache.len(), 1);
    assert!(Arc::ptr_eq(&cache.get(1, 1, &settings).unwrap(), &first), "found for the revision, the page and the settings it was kept for");
    let second = read_of(&doc);
    cache.keep(2, 1, settings, Arc::clone(&second));
    assert_eq!(cache.len(), 1, "the page has one entry: the new one took the old one's place");
    assert!(cache.get(1, 1, &settings).is_none(), "the old revision is not found");
    assert!(cache.get(2, 1, &settings).is_none(), "and asking for it dropped the entry of the page, which was another revision's");
    assert!(cache.is_empty());
    cache.keep(2, 1, settings, Arc::clone(&second));
    let other = SnapSettings { grid: !settings.grid, ..settings };
    assert!(cache.get(2, 1, &other).is_none(), "settings that differ are another read");
    assert!(cache.is_empty());
    assert!(cache.get(2, 7, &settings).is_none(), "a page with no entry has none");
}

/// The memory is charged: a read that is made ready holds more, the cache's sum is the sum of its reads', and over the cap the page used longest ago goes first.
#[test]
fn the_sum_of_the_reads_is_charged_and_the_one_used_longest_ago_goes_over_the_cap() {
    let big = doc(400);
    let bare = read_of(&big);
    let cold = bare.held_bytes();
    let ready = read_of(&big);
    // The index and a set of targets, as the reader makes them.
    let settings = SnapSettings::default();
    let query = crate::snap::Query {
        subject: crate::snap::Subject::Box(crate::snap::Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 }),
        using: crate::snap::Use::Place,
        moving: &[],
        zoom: 96.0,
        own_points: &[],
    };
    crate::snap::snap(&big, &ready, &SnapSettings { alignment_box: true, ..settings }, &query);
    let warm = ready.held_bytes();
    assert!(ready.shapes_read() && warm > cold + 400 * 100, "400 shapes in the index are charged for: {cold} bytes cold, {warm} ready");
    let cache = PageReads::with_cap(warm * 2 + warm / 2);
    for page in [1u32, 2, 3] {
        cache.keep(5, page, settings, Arc::clone(&ready));
    }
    assert_eq!(cache.len(), 2, "two reads of {warm} bytes fit in the cap, three do not");
    assert_eq!(cache.held_bytes(), warm * 2, "the sum is the reads' sum");
    assert!(cache.get(5, 1, &settings).is_none(), "the page kept first went");
    assert!(cache.get(5, 2, &settings).is_some() && cache.get(5, 3, &settings).is_some());
    // A page used again is the youngest: the next one over takes the one not used.
    let _ = cache.get(5, 2, &settings);
    cache.keep(5, 4, settings, Arc::clone(&ready));
    assert!(cache.get(5, 3, &settings).is_none(), "page 3 was used longest ago");
    assert!(cache.get(5, 2, &settings).is_some() && cache.get(5, 4, &settings).is_some());
    // A read over the cap alone is not kept at all.
    let tiny = PageReads::with_cap(warm / 2);
    tiny.keep(5, 1, settings, ready);
    assert!(tiny.is_empty());
}

#[test]
fn the_counts_are_the_threads_own_and_start_again_on_reset() {
    reset_counts();
    count(|c| c.index_builds += 2);
    assert_eq!(counts().index_builds, 2);
    std::thread::spawn(|| assert_eq!(counts(), Counts::default(), "another thread has its own")).join().unwrap();
    reset_counts();
    assert_eq!(counts(), Counts::default());
}

/// Each price of a set of targets, one at a time and together: a bound on their sum alone would miss a change in one price. The prices are measured (`adapter.rs`), and a change of them is a change of these numbers.
#[test]
fn each_price_of_a_set_of_targets_is_pinned_and_they_add_up() {
    use crate::snap::adapter::price;
    use craft_snap::BuildReport;
    let only = |change: fn(&mut BuildReport)| {
        let mut report = BuildReport::default();
        change(&mut report);
        price(&report)
    };
    assert_eq!(price(&BuildReport::default()), 0, "an empty set holds nothing");
    assert_eq!(only(|r| r.objects = 1), 1_600, "an object");
    assert_eq!(only(|r| r.points = 1), 160, "a point");
    assert_eq!(only(|r| r.lines = 1), 240, "a line");
    assert_eq!(only(|r| r.paths = 1), 96, "a path");
    assert_eq!(only(|r| r.path_elements = 1), 48, "an element of a path");
    let all = BuildReport { objects: 2, points: 3, lines: 5, paths: 7, path_elements: 11, ..BuildReport::default() };
    assert_eq!(price(&all), 2 * 1_600 + 3 * 160 + 5 * 240 + 7 * 96 + 11 * 48, "each is counted at its own price and they add");
    let huge =
        BuildReport { objects: u32::MAX, points: u32::MAX, lines: u32::MAX, paths: u32::MAX, path_elements: u64::MAX, ..BuildReport::default() };
    assert_eq!(price(&huge), usize::MAX, "a count past the range saturates and does not wrap");
}

/// Each price of an index, one at a time and together, and the half again over the sum.
#[test]
fn each_price_of_an_index_is_pinned_and_they_add_up() {
    use crate::snap::index::{Item, price_index};
    let item = std::mem::size_of::<Item>() + 16;
    assert_eq!(price_index(0, 0, 0, 0, 0), 0);
    assert_eq!(price_index(1, 0, 0, 0, 0), item * 3 / 2, "an item, with its path's block");
    assert_eq!(price_index(0, 1, 0, 0, 0), 96, "a bucket: 64 bytes and the half again");
    assert_eq!(price_index(0, 0, 1, 0, 0), 6, "an entry of a bucket: 4 bytes and the half again");
    assert_eq!(price_index(0, 0, 0, 1, 0), 6, "a big shape: 4 bytes and the half again");
    assert_eq!(price_index(0, 0, 0, 0, 1), 24, "an entry of the table of IDs: 16 bytes and the half again");
    assert_eq!(price_index(0, 0, 3, 0, 0), 18, "the half again is of the sum: 12 bytes make 18");
    assert_eq!(price_index(0, 0, 1, 1, 0), 12, "an entry of a bucket and a big shape: 8 bytes make 12");
    let sum = 2 * item + 3 * 64 + 5 * 4 + 7 * 4 + 11 * 16;
    assert_eq!(price_index(2, 3, 5, 7, 11), sum + sum / 2, "each at its own price, and the half again over their sum");
    assert_eq!(price_index(usize::MAX, usize::MAX, usize::MAX, usize::MAX, usize::MAX), usize::MAX, "saturates");
}

/// A read is charged for its own size, each of its guides, its index when it is made and its set of targets when it is built, each once: the figures of the three are added, and
/// none is a product, a difference or counted twice.
#[test]
fn a_read_is_charged_for_each_of_its_guides_its_index_and_its_targets() {
    use crate::snap::{GuideLine, SlantedGuide};
    use diacraft_doc::ShapeType;
    let guide = |id: u32, degrees: f64| {
        ShapeBuilder::new(id)
            .kind(ShapeType::Guide)
            .cell("PinX", "3")
            .cell("PinY", "4")
            .cell("Width", "1")
            .cell("Height", "0")
            .cell("LocPinX", "0")
            .cell("LocPinY", "0")
            .cell("Angle", &degrees.to_radians().to_string())
    };
    let mut page = PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20");
    for (id, degrees) in [(1u32, 0.0), (2, 90.0), (3, 0.0), (4, 30.0), (5, 60.0)] {
        page = page.shape(guide(id, degrees));
    }
    for i in 0..6u32 {
        page = page.shape(
            ShapeBuilder::new(10 + i)
                .cell("PinX", &(f64::from(i) * 2.0 + 1.0).to_string())
                .cell("PinY", "8")
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5"),
        );
    }
    let doc = DocBuilder::new().page(1, page).build();
    let read = SnapPage::read(&doc, 1).unwrap();
    assert_eq!((read.guides.len(), read.slanted.len()), (3, 2), "three guides along an axis and two along none");
    let own = std::mem::size_of::<SnapPage>() + 3 * std::mem::size_of::<GuideLine>() + 2 * std::mem::size_of::<SlantedGuide>();
    assert_eq!(read.held_bytes(), own, "the index and the targets are not made yet: the read, its three guides and its two slanted ones");
    let index = read.shapes(&doc).held_bytes();
    // The index of six shapes holds at least the six items and their six `ID`s, one bucket and an entry of it for each, at the prices of `price_index`, and no more than the most
    // buckets six small boxes can fall in (a bucket for each of the four corners of each box, at the most): not the figure of a function that says 0 or 1.
    let (least, most) = (crate::snap::index::price_index(6, 1, 6, 0, 6), crate::snap::index::price_index(6, 24, 24, 6, 6));
    assert!((least..=most).contains(&index), "the index of six shapes is charged {index} bytes, between {least} and {most}");
    assert_eq!(read.held_bytes(), own + index, "the index, once made, is added");
    let settings = SnapSettings { alignment_box: true, ..SnapSettings::default() };
    crate::snap::make_ready(&doc, &read, &settings, &[10], crate::snap::Kind::Box { framed: false });
    let set = crate::snap::adapter::price(&read.target_report().unwrap());
    assert!(set >= 5 * 1_600, "five shapes are targets: {set}");
    assert_eq!(read.held_bytes(), own + index + set, "the set of targets, once built, is added: the three are one sum");
}

/// The cap of a session's reads is the constant, and the constant is 64 MiB: a cache made by default drops the page used longest ago when the reads it holds pass that, and not
/// before.
#[test]
fn the_cap_of_the_reads_a_session_keeps_is_sixty_four_mebibytes() {
    assert_eq!(MAX_KEPT_BYTES, 67_108_864);
    assert_eq!(PageReads::default().cap, MAX_KEPT_BYTES);
    let big = doc(400);
    let ready = read_of(&big);
    let settings = SnapSettings { alignment_box: true, ..SnapSettings::default() };
    crate::snap::make_ready(&big, &ready, &settings, &[1], crate::snap::Kind::Box { framed: false });
    let each = ready.held_bytes();
    let fit = 67_108_864 / each;
    assert!((20..400).contains(&fit), "a page of 400 shapes is a small part of the cap: {each} bytes, {fit} fit");
    let cache = PageReads::default();
    for page in 1..=u32::try_from(fit).unwrap() {
        cache.keep(5, page, SnapSettings::default(), Arc::clone(&ready));
    }
    assert_eq!(cache.len(), fit, "as many as fit are kept");
    cache.keep(5, u32::try_from(fit).unwrap() + 1, SnapSettings::default(), Arc::clone(&ready));
    assert_eq!(cache.len(), fit, "one more takes the place of the one used longest ago");
    assert!(cache.held_bytes() <= 67_108_864 && cache.held_bytes() + each > 67_108_864, "the sum is within the cap, and one more would pass it");
}

/// `make_ready` makes, for each kind of query, what a query of that kind asks for: the index of the shapes and **one** set of targets, which the
/// query that comes after finds (a page made ready for a resize that asked of no side would build none).
#[test]
fn make_ready_makes_the_index_and_the_one_set_of_targets_each_kind_of_query_asks_for() {
    let doc = doc(30);
    let settings = SnapSettings { alignment_box: true, ..SnapSettings::default() };
    let frame = OwnFrame { centre: (3.0, 3.0), width: 1.0, height: 1.0, angle: 0.5 };
    let rect = Rect { x0: 2.0, y0: 2.0, x1: 3.0, y1: 3.0 };
    let ask = |page: &SnapPage, kind: Kind| match kind {
        Kind::Box { framed } => {
            let query = Query { subject: Subject::Box(rect), using: Use::Place, moving: &[1], zoom: 96.0, own_points: &[] };
            snap_ext(&doc, page, &settings, &query, Extras { frame: framed.then_some(frame), ..Extras::default() });
        }
        Kind::Edges { framed } => {
            let edges = Edges { right: true, ..Edges::default() };
            let query = Query { subject: Subject::Edges(rect, edges), using: Use::Place, moving: &[1], zoom: 96.0, own_points: &[] };
            snap_ext(&doc, page, &settings, &query, Extras { frame: framed.then_some(frame), ..Extras::default() });
        }
        Kind::Point(using) => {
            let query = Query { subject: Subject::Point((3.0, 3.0)), using, moving: &[1], zoom: 96.0, own_points: &[] };
            snap_ext(&doc, page, &settings, &query, Extras::default());
        }
        Kind::Turn => {
            snap_turn(&doc, page, &settings, &[1], Turn { pivot: (3.0, 3.0), angle: 0.7, radius: 1.5, zoom: 96.0 });
        }
    };
    for kind in [
        Kind::Box { framed: false },
        Kind::Box { framed: true },
        Kind::Edges { framed: false },
        Kind::Edges { framed: true },
        Kind::Point(Use::Place),
        Kind::Point(Use::Connect),
        Kind::Turn,
    ] {
        let read = read_of(&doc);
        assert!(!read.shapes_read() && read.target_builds() == 0, "{kind:?}: nothing is made before the work");
        make_ready(&doc, &read, &settings, &[1], kind);
        assert!(read.shapes_read(), "{kind:?}: the index of the shapes is made");
        assert_eq!(read.target_builds(), 1, "{kind:?}: one set of targets");
        ask(&read, kind);
        assert_eq!(read.target_builds(), 1, "{kind:?}: the query that comes after builds no other set");
    }
}

/// A cache holds reads up to its cap and not a byte more: two reads of `each` bytes are kept by a cap of exactly `2 * each`, and one is dropped by a cap of a byte under it.
#[test]
fn a_cache_holds_reads_up_to_its_cap_exactly_and_not_a_byte_more() {
    let big = doc(400);
    let ready = read_of(&big);
    let settings = SnapSettings { alignment_box: true, ..SnapSettings::default() };
    crate::snap::make_ready(&big, &ready, &settings, &[1], crate::snap::Kind::Box { framed: false });
    let each = ready.held_bytes();
    let kept = |cap: usize| {
        let cache = PageReads::with_cap(cap);
        for page in [1u32, 2] {
            cache.keep(5, page, SnapSettings::default(), Arc::clone(&ready));
        }
        cache.len()
    };
    assert_eq!(kept(each * 2), 2, "two reads of {each} bytes are within a cap of {}", each * 2);
    assert_eq!(kept(each * 2 - 1), 1, "and not within a cap of a byte less");
}

/// The process's anonymous resident memory in bytes (`RssAnon` of its status file): what the heap holds, which is what the charge is for.
fn anon_bytes() -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    text.lines().find_map(|l| l.strip_prefix("RssAnon:")).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0)
        * 1024
}

/// What the heap of the process holds in bytes: its anonymous resident memory less the room the heap keeps free. The read of a page of stock shapes uses ten times what it keeps and the
/// heap keeps that room, so that by the resident memory alone one page holds nothing and the next, which is like it, 24 MiB. **The room is measured by filling it** with small blocks until
/// eight steps of them in a row make the process grow by all that they take: from then on nothing is free. Room too small for a block counts as held, and so does the room of an arena
/// that is not this thread's: a process that is measured has one arena ([`ONE_ARENA`]). 0 where the process cannot say its memory.
fn heap_bytes() -> u64 {
    const STEP: usize = 8_192;
    const STEPS_THAT_GROW: usize = 8;
    /// Steps of a little over a MiB: 128 bytes a block with the allocator's own word, and its place in the list.
    const MOST_STEPS: usize = 768;
    // A list for each step: one list of them all would itself lie in the free room, and be taken for what the heap holds.
    let mut steps: Vec<Vec<Box<[u8; 120]>>> = Vec::new();
    let mut now = anon_bytes();
    let (mut grew, mut before_they_grew) = (0, now);
    while now > 0 && grew < STEPS_THAT_GROW {
        assert!(steps.len() < MOST_STEPS, "the free room of the heap has no end");
        steps.push((0..STEP).map(|_| Box::new([1; 120])).collect());
        let then = std::mem::replace(&mut now, anon_bytes());
        if now >= then + (STEP * 120) as u64 {
            grew += 1;
        } else {
            (grew, before_they_grew) = (0, now);
        }
    }
    // A step takes what the last of them made the process grow by, its list with it.
    let step = (now - before_they_grew) / STEPS_THAT_GROW as u64;
    now - step * steps.len() as u64
}

/// A measurement, not a test: what the library's set of targets holds for each thing the adapter gives it, by the process's resident memory, building `sets` sets of `n` of the
/// thing `what` (0 objects upright, 1 objects turned, 2 points, 3 lines) and keeping them. Run with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a test: SNAP_MEASURE_KIND=0..3 SNAP_MEASURE_N=<things> prints bytes a thing; run with --ignored --nocapture"]
#[expect(clippy::cast_precision_loss, reason = "the byte counts are small, exact in f64")]
fn measure_what_the_library_holds_for_each_part() {
    use craft_snap as cs;
    let n: u32 = std::env::var("SNAP_MEASURE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000);
    let what: u32 = std::env::var("SNAP_MEASURE_KIND").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let sets = 9u32;
    let mut kept = Vec::new();
    let mut bytes = 0u64;
    for s in 0..sets {
        let before = anon_bytes();
        let mut b = cs::TargetsBuilder::new(cs::Limits::default());
        for i in 0..n {
            let (x, y) = (f64::from(i % 100) * 1.5, f64::from(i / 100) * 1.5);
            match what {
                0 | 1 => {
                    let frame = cs::TurnedBox {
                        centre: kurbo::Point::new(x + 0.5, y + 0.5),
                        size: kurbo::Size::new(1.0, 1.0),
                        angle: if what == 1 { 0.5 } else { 0.0 },
                    };
                    let parts = cs::Parts {
                        bounds_lines: true,
                        own_lines: true,
                        spacing: true,
                        size: true,
                        angle: true,
                        corners: true,
                        side_middles: true,
                        detail: true,
                    };
                    let _ = b.object(cs::Id(u64::from(i)), cs::Object { frame, bounds: Some(frame.bounds()), angle: Some(frame.angle), parts });
                }
                2 => {
                    let _ = b.point(Some(cs::Id(u64::from(i))), kurbo::Point::new(x, y), cs::Kind::Corner, 0);
                }
                _ => {
                    let _ = b.line(Some(cs::Id(u64::from(i))), cs::Axis::X, x + f64::from(i) * 1e-3, None, cs::Kind::Guide);
                }
            }
        }
        let built = b.build();
        let after = anon_bytes();
        if s > 0 {
            bytes += after.saturating_sub(before);
        }
        kept.push(built);
    }
    let report = *kept.last().unwrap().report();
    eprintln!("MEASURE part={what} n={n}: {:.0} bytes a thing; report {report:?}", bytes as f64 / f64::from(sets - 1) / f64::from(n));
}

/// `pages` pages of `n` shapes each, of the kind `kind`: 0 upright 1 by 1 boxes, 1 the same turned (no paths), 2 stock shapes turned, 3 stock shapes upright. The stock shapes of a page
/// are instances of the first `n` masters of the built-in stencils, one of each while there are so many. The drawing is given those masters alone and no instance of them: a drop reads
/// the masters and the shapes the drawing has already, so that the drops of all the masters would take many minutes and the masters alone take seconds.
fn measured_doc(pages: u32, n: u32, kind: u32) -> diacraft_doc::Document {
    let mut doc = diacraft_testkit::fixtures::blank_document();
    let named = if kind < 2 { 0 } else { n as usize };
    let masters = crate::stencil::all_masters().filter(|m| !m.is_connector() && !m.is_pattern_only()).take(named);
    let held: Vec<u32> = masters.map(|m| crate::stencil::ensure_master(&mut doc, m).unwrap()).collect();
    let mut built = DocBuilder::new();
    for p in 1..=pages {
        let mut page = PageBuilder::new().cell("PageWidth", "400").cell("PageHeight", "400");
        for i in 0..n {
            let mut shape = ShapeBuilder::new(i + 1)
                .cell("PinX", &(f64::from(i % 100) * 1.5 + 1.0).to_string())
                .cell("PinY", &(f64::from(i / 100) * 1.5 + 1.0).to_string());
            shape = match kind {
                0 | 1 => shape.cell("Width", "1").cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5"),
                _ => shape.master(held[i as usize % held.len()]),
            };
            if kind == 1 || kind == 2 {
                shape = shape.cell("Angle", &(0.2 + f64::from(i % 7) * 0.19).to_string());
            }
            page = page.shape(shape);
        }
        built = built.page(p, page);
    }
    doc.pages = built.build().pages;
    doc
}

#[expect(clippy::cast_precision_loss, reason = "the byte counts are small, exact in f64")]
fn held_by_pages(pages: u32, n: u32, kind: u32) -> Held {
    let doc = measured_doc(pages, n, kind);
    let settings = SnapSettings { alignment_box: true, snap_handles: true, ..SnapSettings::default() };
    let mut reads = Vec::new();
    let mut index_and_targets = Vec::new();
    for p in 1..=pages {
        let page = Arc::new(SnapPage::read(&doc, p).unwrap());
        let after_read = heap_bytes();
        let _ = page.shapes(&doc);
        let after_index = heap_bytes();
        crate::snap::make_ready(&doc, &page, &settings, &[1], crate::snap::Kind::Box { framed: false });
        let after_targets = heap_bytes();
        if p > 1 {
            index_and_targets.push((after_index.saturating_sub(after_read), after_targets.saturating_sub(after_index)));
        }
        reads.push(page);
    }
    index_and_targets.sort_unstable_by_key(|(index, targets)| index + targets);
    let (index_bytes, target_bytes) = index_and_targets[index_and_targets.len() / 2];
    let last = reads.last().unwrap();
    let index = last.shapes(&doc);
    Held {
        index_real: index_bytes as f64,
        targets_real: target_bytes as f64,
        charged: last.held_bytes(),
        charged_index: index.held_bytes(),
        report: last.target_report().unwrap(),
        truncated: index.truncated,
        by_corners: index.bounds_by_corners,
    }
}

/// A measurement, not a test: what a page's index and set of targets hold, by the estimate and by the heap of the process, page after page in one process. Run with
/// `--ignored --nocapture`; the prices of `adapter.rs` and `index.rs` were set from it, and it is run again to see that the charge is over what is held.
#[test]
#[ignore = "a measurement, not a test: SNAP_MEASURE_KIND=0..3 SNAP_MEASURE_N=<shapes> prints bytes per page by the estimate and by the heap; run with --ignored --nocapture"]
#[expect(clippy::cast_precision_loss, reason = "the byte counts are small, exact in f64")]
fn measure_what_a_kept_read_holds() {
    let n: u32 = std::env::var("SNAP_MEASURE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000);
    let kind: u32 = std::env::var("SNAP_MEASURE_KIND").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let held = held_by_pages(9, n, kind);
    let items = std::mem::size_of::<crate::snap::index::Item>();
    eprintln!(
        "MEASURE kind={kind} n={n}: index real {:.0} bytes a shape ({} held by the estimate), targets real {:.0} bytes a shape; estimate of the page {} bytes ({:.1} MiB); the real index and targets {:.1} MiB a page; size_of Item {items}; report {:?}; truncated {} by corners {}",
        held.index_real / f64::from(n),
        held.charged_index / n as usize,
        held.targets_real / f64::from(n),
        held.charged,
        held.charged as f64 / 1048576.0,
        (held.index_real + held.targets_real) / 1048576.0,
        held.report,
        held.truncated,
        held.by_corners,
    );
}

/// **The charge is over what a page holds**: the middle one of five pages of 4,000 shapes of the kinds the measurement found dearest and cheapest, the index and the targets
/// by the heap against the charge. The case `test` starts itself again in a process whose heap is one arena ([`ONE_ARENA`]) and measures there. Where the process cannot say its memory
/// (no `/proc`), there is nothing to compare. **Run by hand** (the two tests below are ignored: what a process holds depends on its allocator). Measured on a Linux machine with glibc on 2026-12-22: a page
/// of turned stock shapes holds 5.6 MiB and is charged 7.6, one of upright boxes 3.2 and 7.7.
///
/// **To check the prices** when they change (the object, point and line prices of `adapter.rs`, the index's of `index.rs`): the gate holds each price
/// and the sum of a page's parts by pure counts (`each_price_of_a_set_of_targets_is_pinned_and_they_add_up` and its fellows), which do not depend on
/// the allocator. What a page really holds is measured by four ignored tests: from the repository,
/// `MALLOC_ARENA_MAX=1 cargo nextest run -p diacraft-engine --lib --run-ignored only --no-capture -E 'test(/snap::reads::tests::(measure_|a_page_of_.*in_memory)/)'`
/// runs all four. The two named `measure_...` print the bytes a shape (`SNAP_MEASURE_KIND` 0 to 3 chooses the kind of page and `SNAP_MEASURE_N` the
/// number of shapes; the kinds are in `measured_doc`), and the two named `a_page_of_..._in_memory` assert that the charge of a page is over what it
/// holds. Set the prices from the first, and see the second two pass.
#[expect(clippy::cast_precision_loss, reason = "the byte counts are small, exact in f64")]
fn assert_charged_over_held(kind: u32, test: &str) {
    if anon_bytes() == 0 {
        return;
    }
    if std::env::var_os(ONE_ARENA).is_none() {
        let (ended_well, _) = cost::run_child(&format!("snap::reads::tests::{test}"), ONE_ARENA, "1", 3_000_000);
        assert!(ended_well, "kind {kind}: the case in a process of one arena failed, as it says above");
        return;
    }
    let held = held_by_pages(6, 4_000, kind);
    let real = held.index_real + held.targets_real;
    assert!(
        real <= held.charged as f64,
        "kind {kind}: a page holds {:.1} MiB (index {:.1}, targets {:.1}) and is charged {:.1} MiB",
        real / 1048576.0,
        held.index_real / 1048576.0,
        held.targets_real / 1048576.0,
        held.charged as f64 / 1048576.0
    );
}

#[test]
#[ignore = "resident-memory measurement; allocator-dependent"]
fn a_page_of_upright_shapes_is_charged_more_than_it_holds_in_memory() {
    assert_charged_over_held(0, "a_page_of_upright_shapes_is_charged_more_than_it_holds_in_memory");
}

#[test]
#[ignore = "resident-memory measurement; allocator-dependent"]
fn a_page_of_turned_stock_shapes_is_charged_more_than_it_holds_in_memory() {
    assert_charged_over_held(2, "a_page_of_turned_stock_shapes_is_charged_more_than_it_holds_in_memory");
}
