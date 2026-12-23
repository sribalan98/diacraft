mod page_size;

use super::*;

/// The units the page-sheet cell `name` of page 1 of `doc` is shown in.
fn shown_in(doc: &diacraft_doc::Document, name: &str) -> String {
    let res = diacraft_doc::Resolver::new(doc);
    let found = res.resolve(&diacraft_doc::SheetRef::Page(doc.pages.iter().next().unwrap().id), &diacraft_doc::CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.unit.clone())).map(|u| u.to_string()).unwrap_or_default()
}

#[test]
fn an_opened_drawing_measures_in_the_units_of_a_new_one() {
    // A page that says nothing of its units and has no paper size of a family (the region decides).
    let opened = || diacraft_mxfile::read(b"<mxfile><diagram name=\"p\"/></mxfile>", &Limits::default()).unwrap().doc;
    let names = ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "PageLeftMargin", "PageBottomMargin"];
    let mut us = opened();
    let before: Vec<String> = names.iter().map(|name| shown_in(&us, name)).collect();
    show_in(&mut us, &[], crate::stencil::Units::Us);
    assert_eq!(names.map(|name| shown_in(&us, name)).to_vec(), before, "US units are the reader's inches");
    let mut metric = opened();
    let widths = |doc: &diacraft_doc::Document| {
        let res = diacraft_doc::Resolver::new(doc);
        let sheet = diacraft_doc::SheetRef::Page(doc.pages.iter().next().unwrap().id);
        res.resolve(&sheet, &diacraft_doc::CellAddr::direct("PageWidth")).and_then(|f| f.value.cell.and_then(|c| c.value.clone()))
    };
    let was = widths(&metric);
    show_in(&mut metric, &[], crate::stencil::Units::Metric);
    assert_eq!(names.map(|name| shown_in(&metric, name)).to_vec(), vec!["MM"; names.len()]);
    assert_eq!(widths(&metric), was, "the page is as large as it was");
}

#[test]
fn the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing() {
    use diacraft_testkit::mxfile::{mxfile, plain_page};

    const CHILD: &str = "DIACRAFT_TEST_IMPORT_FINISH_ROOM";
    if std::env::var_os(CHILD).is_none() {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "io::formats::drawiofile::tests::the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(run.status.success() && String::from_utf8_lossy(&run.stdout).contains("1 passed"), "{run:?}");
        eprintln!("{}", String::from_utf8_lossy(&run.stdout));
        return;
    }
    let cells = concat!(
        r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="100" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
        r#"<mxCell id="b" vertex="1" parent="1"><mxGeometry x="500" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
        r#"<mxCell id="e" edge="1" parent="1" source="a" target="b" style="edgeStyle=orthogonalEdgeStyle;exitX=0;exitY=0.5;entryX=0;entryY=0.5;"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    );
    let bytes = mxfile(&[plain_page("p", cells)]).into_bytes();
    let mut read = diacraft_mxfile::read(&bytes, &Limits::default()).unwrap();
    let (page, id, steps_used, peaks, room, desktop_exact, unattended_exact) = measure_finish_room(&mut read, &bytes);
    route_pass_fits_its_own_limit(&read, &page, id, steps_used, peaks.routing);
    drop(page);
    println!(
        "{} input bytes, {} reader model bytes, values peak {}, routing peak {} ({} scratch), desktop reservation {}, unattended reservation {}",
        bytes.len(),
        read.report.model_bytes,
        peaks.values,
        peaks.routing,
        peaks.routing_scratch,
        desktop_exact,
        unattended_exact
    );
    drop(read);
    open_refuses_a_room_that_fits_only_the_reader(&bytes, room, desktop_exact, unattended_exact);
}

/// A room that fits only the reader is refused by both finish paths, and the old session stays as it was; a room that fits the measured finish opens the drawing.
fn open_refuses_a_room_that_fits_only_the_reader(bytes: &[u8], room: u64, desktop_exact: u64, unattended_exact: u64) {
    use serde_json::json;

    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.add", &json!({"name":"Keep"})).unwrap();
    let old = s.document().unwrap().clone();
    let revision = s.revision();
    let old_undo = s.history().unwrap().undo_len();
    let path = std::env::temp_dir().join(format!("diacraft-finish-{}.drawio", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let free = crate::memory::read_limits().max_memory;
    let old_held = crate::memory::held();
    let held = crate::memory::Hold::new(free - room);
    let desktop = s.execute("file.open", &json!({"path":path}));
    let unattended = read_unattended(bytes, "two boxes");
    assert!(desktop.is_err() && unattended.is_err(), "both finish paths must refuse a budget that fits only the reader");
    assert!(desktop.unwrap_err().to_string().contains("out_of_memory"));
    assert!(unattended.unwrap_err().contains("out_of_memory"));
    assert_eq!(s.document(), Some(&old));
    assert_eq!(s.revision(), revision);
    assert_eq!(s.history().unwrap().undo_len(), old_undo);
    assert_eq!(crate::memory::held() - held.bytes(), old_held, "the failed import released its reservation and preserved the old session hold");
    assert_eq!(crate::memory::reserved(), 0);

    held.set(free - (desktop_exact - 1));
    assert!(s.execute("file.open", &json!({"path":path})).unwrap_err().to_string().contains("out_of_memory"));
    assert_eq!(s.document(), Some(&old));
    assert_eq!(s.revision(), revision);
    held.set(free - (unattended_exact - 1));
    assert!(read_unattended(bytes, "two boxes").unwrap_err().contains("out_of_memory"));
    held.set(free - unattended_exact);
    let (unattended, info) = read_unattended(bytes, "two boxes").unwrap().unwrap();
    assert_eq!((info.routed, info.left_unrouted), (1, 0));
    held.set(free - desktop_exact);
    let opened = s.execute("file.open", &json!({"path":path})).unwrap();
    assert_eq!(opened["imported"]["routed"], 1);
    assert_eq!(s.document().unwrap().pages, unattended.pages);
    std::fs::remove_file(&path).unwrap();
    drop(held);
    s.execute("shape.move", &json!({"ids":[1], "dx":1.0, "dy":0.5})).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.document().unwrap().pages, unattended.pages);
}

/// The open shows the pages in the system's units before the finish is measured, so the measure of this test holds them too.
fn measure_finish_room(read: &mut diacraft_mxfile::Read, bytes: &[u8]) -> (diacraft_doc::Document, u32, u64, room::probes::Peaks, u64, u64, u64) {
    show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
    let room = read.report.model_bytes + bytes.len() as u64;
    let raw = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
    let mut page = read.doc.clone();
    let id = page.first_foreground_page().unwrap().id;
    let top = diacraft_calc::commit_in(&mut page, &Default::default(), crate::measure::eval_options(), diacraft_calc::Scope::Page(id));
    let (finished, peaks) = room::Room::measure(&mut read.doc, &read.report);
    assert_eq!(finished.routed, 1);
    let finish_peak = peaks.values.max(peaks.routing);
    let desktop_exact = room.max(finish_peak);
    let unattended_exact = room.max(finish_peak + bytes.len() as u64);
    assert_eq!(peaks.values, raw + top.stats.bytes_peak);
    assert!(peaks.values > room && peaks.routing > room);
    assert!(peaks.routing_scratch > 0);
    (page, id, top.stats.steps, peaks, room, desktop_exact, unattended_exact)
}

/// The first pass dominates this file's overall peak. Isolate the subsequent production route pass to test its own admission boundary.
fn route_pass_fits_its_own_limit(read: &diacraft_mxfile::Read, page: &diacraft_doc::Document, id: u32, steps_used: u64, routing_peak: u64) {
    for (limit, fits) in [(routing_peak - 1, false), (routing_peak, true)] {
        let mut routed = page.clone();
        let meter = room::Room::new(&routed, limit).unwrap();
        let mut steps = diacraft_calc::Budget::DEFAULT_STEPS - steps_used;
        let count = meter.enter(|| finish::route(&mut routed, None, &read.report, &[id], &mut steps));
        assert_eq!(meter.accepted(&routed), fits, "route allowance {limit}");
        if fits {
            assert_eq!(count, 1);
            assert_eq!(routed, read.doc);
        }
    }
}

/// What the finish needs beside the model is found from the formulas of a drawing before it is worked out (`diacraft_calc::commit_scratch_estimate`),
/// for each kind of drawing the counted tests read and at three sizes, and **is never over what the finish needs** (the model and the most the
/// evaluator holds for a page, [`room::Room::measure`]): a drawing the estimate refuses is a drawing the finish would have refused. For a kind of
/// shapes with no text it is within a quarter of it at 33 shapes. A text adds the formats of every `Character` and `Paragraph` row its runs use, each
/// counted at the least it holds; the other kinds reach 0.63 to 0.84 of it at 33 (the figures are printed).
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test drawing's byte counts are small, exact in f64")]
fn the_estimate_of_a_finish_is_never_over_what_the_finish_needs_for_each_kind_of_drawing() {
    const SHAPES_WITH_NO_TEXT: [&str; 10] = ["rect", "ellipse", "curves", "rounded", "standin", "layers", "picture", "lines", "group", "glued"];
    for kind in diacraft_testkit::mxfile::COUNTED_KINDS {
        for n in [1usize, 8, 33] {
            let source = diacraft_testkit::mxfile::counted_file(kind, n);
            let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
            show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
            let held = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
            let estimate =
                read.doc.pages.iter().map(|p| diacraft_calc::commit_scratch_estimate(&read.doc, diacraft_calc::Scope::Page(p.id))).max().unwrap_or(0);
            let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
            let need = peak.values.max(peak.routing);
            let scratch = need.saturating_sub(held);
            println!(
                "ESTIMATE {kind:9} n={n:3}: model {held:9}, scratch {scratch:9}, estimated {estimate:9} ({:.3} of it)",
                estimate as f64 / scratch.max(1) as f64
            );
            assert!(held + estimate <= need, "{kind} x {n}: the estimate {estimate} and the model {held} are over what the finish needs, {need}");
            if n == 33 && SHAPES_WITH_NO_TEXT.contains(&kind) {
                assert!(
                    estimate * 4 >= scratch * 3,
                    "{kind} x {n}: the estimate {estimate} is under three quarters of the {scratch} the finish holds beside the model"
                );
            }
            // A text of several runs (five `Character` rows) is read by its rows: counted as one run, the estimate would be 0.39 of the scratch.
            if n == 33 && kind == "html" {
                assert!(
                    estimate * 4 >= scratch * 3,
                    "{kind} x {n}: the estimate {estimate} is under three quarters of the {scratch} the finish holds beside the model"
                );
            }
        }
    }
}

#[test]
fn the_finish_reuses_its_model_count_across_pages_and_preserves_partial_step_results() {
    use diacraft_sheetxml::model::whole_walks;
    use diacraft_testkit::mxfile::{mxfile, plain_page};

    let cell = r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="2" y="3" width="20" height="10" as="geometry"/></mxCell>"#;
    let pages: Vec<_> = (0..6).map(|i| plain_page(&format!("p{i}"), cell)).collect();
    let mut read = diacraft_mxfile::read(mxfile(&pages).as_bytes(), &Limits::default()).unwrap();
    let mut doc = read.doc.clone();
    let walks = whole_walks();
    let normal = finish_reserved(&mut doc, &mut read.report, u64::MAX).unwrap();
    assert_eq!(whole_walks() - walks, 1, "one initial model count for all six pages");
    let mut reference = read.doc.clone();
    assert_eq!(normal, finish(&mut reference, &read.report));
    assert_eq!(doc, reference);
    let mut partial = read.doc.clone();
    let room = room::Room::new(&partial, u64::MAX).unwrap();
    let limited = room.enter(|| finish_within(&mut partial, &read.report, 0));
    assert_eq!(limited.values_left, 6);
    assert!(room.accepted(&partial));
    assert_eq!(partial, read.doc);
}

#[test]
fn the_drawio_file_cap_only_refuses_a_file_claimed_by_its_bytes() {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder};

    let drawing = b"<mxfile/>";
    let limits = Limits { max_file_bytes: drawing.len() as u64, ..Limits::default() };
    assert!(read_unattended_with(drawing, "drawing.bin", &limits, u64::MAX).unwrap().is_some());
    let refusal = read_unattended_with(b"<mxfile/> ", "drawing.bin", &limits, u64::MAX).unwrap_err();
    assert_eq!(refusal.class, class::TOO_LARGE);

    let vsdx = VsdxBuilder::new().page(PageSpec::new(1, "p")).build();
    for other in [vsdx.as_slice(), b"<unknown/>"] {
        assert!(other.len() > drawing.len());
        assert!(read_unattended_with(other, "drawing.drawio", &limits, u64::MAX).unwrap().is_none());
    }
}

/// the reader's charge for a drawing of pages of small shapes is at least what the finish needs beside the model (the engine's count of it and the evaluator's scratch
/// for one page), at every number of pages: the reader's budget is the first to refuse (`unattended_read_counts_the_input_beside_the_model`'s control, held at more than eight).
#[test]
fn pages_of_small_shapes_are_charged_at_least_what_the_finish_needs_at_every_count() {
    for n in [1usize, 2, 8, 33] {
        let source = diacraft_testkit::mxfile::counted_file("pages", n);
        let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
        let model = read.report.model_bytes;
        let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
        assert!(model >= peak.values.max(peak.routing), "{n} pages: reader {model}, finish {peak:?}");
    }
}

/// For a drawing of a few shapes of each kind the counted-memory test reads, the charge is at least the engine's own count of the model
/// (`held_bytes_of`): the reader never takes a drawing the engine's count refuses for the memory it holds. At 129 shapes as well, where `curves`
/// would be charged 4 percent under the count were a cell of a row priced by its node alone (the engine prices each); the count grows to the figure
/// it keeps at a large size and the base the reader charges once matters less. (The memory the finish needs beside the model is
/// [`a_drawing_whose_finish_needs_more_than_the_room_is_refused_before_any_page_is_worked_out`]'s.)
#[test]
fn the_charge_for_each_kind_of_drawing_is_at_least_the_engines_count_of_its_model() {
    for kind in diacraft_testkit::mxfile::COUNTED_KINDS {
        for n in [4usize, 129] {
            let source = diacraft_testkit::mxfile::counted_file(kind, n);
            let read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
            let held = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
            assert!(read.report.model_bytes >= held, "{kind} x {n}: charged {}, the engine counts {held}", read.report.model_bytes);
        }
    }
}

/// A drawing of many shapes of one kind whose finish needs more than the room is refused **before the finish starts** (and so is a drawing of labels
/// of several runs, `html`). The reader charges the model, and the finish needs the model and the memo of the evaluator beside it (1.2 to 2.5 times
/// the model for a page of one kind, measured by [`room::Room::measure`]): without the estimate, a room that the reader's charge fits and the
/// finish does not would show only when the evaluator ran out of it, after it had worked its first cells. Each case gives the room as a share of the finish's need (the share the estimate
/// of the finish reaches for the kind: a text's formats are counted at the least the rows of its runs hold, so a page of text is held less closely
/// than a page of shapes with none), and asks for the words of the refusal, for no cell worked out, and for the drawing to open in the room the
/// finish needs.
#[test]
fn a_drawing_whose_finish_needs_more_than_the_room_is_refused_before_any_page_is_worked_out() {
    for (kind, share) in [("rect", 92u64), ("curves", 95), ("label", 85), ("html", 85)] {
        let source = diacraft_testkit::mxfile::counted_file(kind, 33);
        let mut read = diacraft_mxfile::read(source.as_bytes(), &Limits::default()).unwrap();
        show_in(&mut read.doc, &read.report.page_units, crate::template::system_units());
        let charge = read.report.model_bytes;
        let (finished, peak) = room::Room::measure(&mut read.doc, &read.report);
        let need = peak.values.max(peak.routing);
        assert_eq!(finished.values_left, 0, "{kind}: the finish works every page out");
        let room = need / 100 * share;
        assert!(charge <= room && room < need, "{kind}: the reader charges {charge}, which the room {room} holds, and the finish needs {need}");

        diacraft_calc::work::reset();
        let limits = Limits { max_model_bytes: room, ..Limits::default() };
        let Err(refusal) = read_unattended_with(source.as_bytes(), "page", &limits, room) else {
            panic!("{kind}: a finish that needs more than the room is refused");
        };
        assert_eq!(refusal.class, class::OUT_OF_MEMORY, "{kind}: {refusal}");
        assert!(refusal.words.contains("more memory to calculate its values and route its connectors"), "{kind}: {refusal}");
        assert_eq!(diacraft_calc::work::commits(), 0, "{kind}: the refusal came with no page worked out");

        // The room the finish needs is enough: the refusal is not made for a drawing that fits.
        let limits = Limits { max_model_bytes: need, ..Limits::default() };
        let opened = read_unattended_with(source.as_bytes(), "page", &limits, need).map_err(|e| e.words).unwrap();
        assert!(opened.is_some(), "{kind}: the drawing opens in the room its finish needs ({need})");
        assert!(diacraft_calc::work::commits() >= 1, "{kind}: and its page is worked out");
    }
}

#[test]
fn unattended_read_counts_the_input_beside_the_model() {
    // Run with a ledger of our own, including when libtest runs other tests in parallel.
    const CHILD: &str = "DIACRAFT_TEST_UNATTENDED_READ_ROOM";
    if std::env::var_os(CHILD).is_none() {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "io::formats::drawiofile::tests::unattended_read_counts_the_input_beside_the_model", "--nocapture"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            run.status.success() && String::from_utf8_lossy(&run.stdout).contains("1 passed"),
            "{}\n{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
        return;
    }
    // Each page needs scratch for only one box. Enough pages make the reader's model charge the binding phase for this control.
    use diacraft_testkit::mxfile::{mxfile, plain_page};
    let cell = r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="2" y="3" width="20" height="10" as="geometry"/></mxCell>"#;
    let pages: Vec<_> = (0..8).map(|i| plain_page(&format!("p{i}"), cell)).collect();
    let source = mxfile(&pages);
    let input = source.as_bytes();
    let mut read = diacraft_mxfile::read(input, &Limits::default()).unwrap();
    let model = read.report.model_bytes;
    let (_, peak) = room::Room::measure(&mut read.doc, &read.report);
    assert!(model >= peak.values.max(peak.routing), "reader {model}, finish {peak:?}");
    drop(read);
    let room = model + input.len() as u64;
    let held = crate::memory::Hold::new(diacraft_vsdx::MAX_MEMORY - room);
    assert!(read_unattended(input, "private.drawio").unwrap().is_some());
    held.set(held.bytes() + 1);
    let refusal = read_unattended(input, "private.drawio").expect_err("one byte too little for the file and model together");
    assert!(refusal.contains("not enough memory beside what is open (out_of_memory)") && !refusal.contains("private"), "{refusal}");
    assert!(refusal.contains("for its shapes"), "the reader refused the model before the finish: {refusal}");
}

#[test]
fn the_model_may_hold_what_the_reservation_leaves_after_the_file_and_never_more_than_the_readers_cap() {
    const OWN: u64 = 1 << 30;
    assert_eq!(model_room(2_600_000_000, 1_000, OWN), OWN, "room to spare: the reader's cap");
    assert_eq!(model_room(1_500_000_000, 700_000_000, OWN), 800_000_000, "less room than the cap: what is left after the file");
    assert_eq!(model_room(1_000, 1_000, OWN), 0, "a file that is the whole reservation leaves nothing");
    assert_eq!(model_room(1_000, 5_000, OWN), 0, "and one past it does not wrap");
    assert_eq!(model_room(u64::MAX, 0, OWN), OWN);
    assert_eq!(model_room(0, u64::MAX, OWN), 0);
}

#[test]
fn the_name_of_a_drawing_is_its_file_less_the_extension_that_says_what_it_is_in_any_case() {
    for (file, stem) in [
        ("flow.drawio", "flow"),
        ("flow.DRAWIO", "flow"),
        ("flow.dio", "flow"),
        ("flow.xml", "flow"),
        ("flow.drawio.png", "flow"),
        ("flow.drawio.SVG", "flow"),
        ("a.b.drawio", "a.b"),
        ("flow.drawio.drawio", "flow.drawio"),
        ("flow", "flow"),
        ("flow.vsdx", "flow.vsdx"),
        (".drawio", ""),
        ("é.drawio", "é"),
        ("", ""),
    ] {
        assert_eq!(stem_of(file), stem, "{file}");
    }
}
