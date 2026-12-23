//! What a hostile page costs an export at each of its own counts (`export_limits`), in time and in memory, on one thread and on as many as an export takes: the measurements beside the counts in
//! `limits.rs`, for a person to run (`cargo nextest run -p diacraft-render --run-ignored only export_cost --no-capture`). Each scenario runs in a process of its own, so that the peak is that page's
//! alone, under an address-space limit that a page past its bounds fails. Linux only.

#![cfg(target_os = "linux")]

use std::time::Instant;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, ShapeType, Value};
use diacraft_render::export::{export_limits, export_png};
use diacraft_render::{Limits, Parallel, Renderer, Skipped, default_threads};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};
use diacraft_testkit_base::cost;

use crate::cells::style::theme_cost::themed_page;
use crate::cells::worked::unsaved_cost::themed_by_a_style;
use crate::support::*;

const SCENARIO: &str = "RENDER_EXPORT_COST_SCENARIO";

/// The address space a child may have, in KiB: 6 GB, most of it the document's own.
const CHILD_LIMIT_KIB: u64 = 6_000_000;

/// The address space of a child that draws on many threads, in KiB. A process that is limited draws on as many as an eighth of it has room for (`Parallel::usable_threads`), 192 MiB each: this is
/// room for thirty. The memory is held to [`EXTRA_KIB_BOUND`] all the same.
const THREADS_LIMIT_KIB: u64 = 56_000_000;

/// What a frame may add to the memory held before it, in KiB: the pictures of the page, the 64 MiB of layouts and of outlines, the glyphs of a page recorded for the threads, and the cells kept.
const EXTRA_KIB_BOUND: u64 = 1_000_000;

/// The cells of the chain that a shape of the page `chain` reads.
const CHAIN: u32 = 100;

/// A formula that reads cells which the shape does not hold, from the root style.
const READS: &str = "LeftMargin+RightMargin+TopMargin+BottomMargin+DefaultTabStop+TextBkgndTrans+LineColorTrans+ShapeShdwOffsetX";

/// A formula that copies text about, a character at a time.
const COPIES: &str = "LEN(SUBSTITUTE(REPT(\"a\",100000),\"a\",\"bc\"))*0+1";

/// The pages with the most text.
const TEXTS: [&str; 4] = ["labels:export", "blocks:export", "uncovered:export", "placeholders:export"];

/// The pages with the dearest themed cells.
const THEMED: [&str; 4] = ["looks:window", "looks:export", "one_look:export", "styled:export"];

/// The pages with the dearest formulas that have no saved value.
const FORMULAS: [&str; 3] = ["formulas:window", "formulas:export", "chain:export"];

/// `n` small boxes on a page of 4 by 4 inches, made by `make` of their number and their place.
fn grid(n: u32, make: impl Fn(u32, f64, f64) -> ShapeBuilder) -> Document {
    one_page((0..n).map(|i| make(i, 0.004 * f64::from(i % 1_000), 0.004 * f64::from(i / 1_000 % 1_000))).collect())
}

/// `n` boxes whose `LineCap` reads the last of a chain of [`CHAIN`] `User` cells, each a formula that reads the one before it and has no saved value. The chain is a master's, and each box works out
/// one of its own.
fn chained(n: u32) -> Document {
    let link = |i: u32| Cell::with_formula(&if i == 0 { "1".to_owned() } else { format!("User.c{}+0", i - 1) }, None);
    let at = |i: u32| CellAddr::in_row("User", None, RowKey::name(&format!("c{i}")), "Value");
    let master = (0..CHAIN).fold(rect(5, 0.0, 0.0, 0.004, 0.004), |shape, i| shape.set(at(i), link(i)));
    let master = master.set(CellAddr::direct("LineCap"), Cell::with_formula(&format!("User.c{}", CHAIN - 1), None));
    let boxes = (0..n).map(|i| {
        let (x, y) = (0.004 * f64::from(i % 1_000), 0.004 * f64::from(i / 1_000));
        ShapeBuilder::new(i + 1).master(1).cell("PinX", &x.to_string()).cell("PinY", &y.to_string())
    });
    base().master(1, MasterBuilder::new().name("Box").shape(master)).page(1, boxes.fold(page(4.0, 4.0), |page, shape| page.shape(shape))).build()
}

/// One box whose `LineCap` takes every step there is, and holds the theme's marker or no saved value: it evaluates the last of forty cells, each of which evaluates the one before it twice, and the
/// first is `formula`.
fn one_box(formula: &str, marked: bool) -> Document {
    let at = |i: u32| CellAddr::in_row("User", None, RowKey::name(&format!("r{i}")), "Value");
    let held = |formula: &str, value: &str| Cell::with_formula(formula, Some(Value::from_text(value)));
    let shape = (1..40).fold(rect(1, 1.0, 1.0, 1.0, 1.0).set(at(0), held(formula, "1")), |shape, i| {
        shape.set(at(i), held(&format!("EVALCELL(User.r{0})+EVALCELL(User.r{0})", i - 1), "1"))
    });
    let last = Cell::with_formula("EVALCELL(User.r39)", marked.then(|| Value::from_text("Themed")));
    one_page(vec![shape.set(CellAddr::direct("LineCap"), last)])
}

fn small_text(shape: ShapeBuilder, words: &str) -> ShapeBuilder {
    shape.cell("FillPattern", "0").cell("LinePattern", "0").text(words).row_cell("Character", None, RowKey::Ix(0), "Size", "0.01")
}

/// The page of a scenario.
fn hostile(scenario: &str) -> Document {
    match scenario {
        // The most text there is a count for, in labels that all differ, and in blocks of letters that no face has.
        "labels" => grid(400_000, |i, x, y| small_text(rect(i + 1, x, y, 0.004, 0.004), &format!("{i:010}"))),
        "blocks" => grid(400, |i, x, y| small_text(rect(i + 1, x, y, 2.0, 2.0), &format!("{i:04} {}", "plan ".repeat(1_999)))),
        "uncovered" => grid(2_000, |i, x, y| {
            let letters: String = (0..2_000).filter_map(|k| char::from_u32(0x1_2000 + (i + k) % 0x380)).collect();
            small_text(rect(i + 1, x, y, 2.0, 2.0), &letters)
        }),
        "placeholders" => grid(100_000, |i, x, y| {
            shape_at(i + 1, x, y, 0.5, 0.3).kind(ShapeType::Foreign).row_cell("User", None, RowKey::name("ODFObject"), "Value", &format!("{i:010}"))
        }),
        "looks" => themed_page(40_000, false),
        "one_look" => themed_page(100_000, true),
        "styled" => themed_by_a_style(300_000),
        "chain" => chained(400_000),
        // One shape, whose formulas take all the steps that a shape may have: the clock is looked at after it.
        "one_copies" => one_box(COPIES, true),
        "one_reads" => one_box(READS, true),
        "one_copies_unsaved" => one_box(COPIES, false),
        "one_reads_unsaved" => one_box(READS, false),
        // Formulas with no saved value that copy text about.
        "formulas" => grid(20_000, |i, x, y| {
            let copied = format!("LEN(SUBSTITUTE(\"{}\",\"a\",\"bcd\"))*0+{}", "a".repeat(4_000), i % 3 + 1);
            ["FillPattern", "LinePattern", "LineCap", "FillBkgndTrans", "FillForegndTrans"]
                .iter()
                .fold(rect(i + 1, x, y, 0.004, 0.004), |shape, name| shape.set(CellAddr::direct(name), Cell::with_formula(&copied, None)))
        }),
        other => panic!("no scenario {other:?}"),
    }
}

#[test]
#[ignore = "run by the test below, in a process of its own"]
fn child() {
    let scenario = std::env::var(SCENARIO).expect("run by a parent test, with the scenario in the environment");
    let [page, limits, threads] = scenario.split(':').collect::<Vec<_>>()[..] else {
        panic!("a page, the limits it is drawn with and the threads: {scenario}")
    };
    let doc = hostile(page);
    let as_png = limits == "png";
    let limits = match limits {
        // A PNG is drawn with the limits of an export, whatever the renderer has.
        "export" | "png" => export_limits(),
        "clocked" => Limits::default(),
        // The window's counts with no clock: what a count costs that the time does not cut.
        "window" => Limits { frame_time: None, text_time: None, label_time: None, ..Limits::default() },
        "untimed" => Limits { frame_time: None, text_time: None, label_time: None, ..export_limits() },
        other => panic!("no limits {other:?}"),
    };
    let mut renderer = Renderer::new();
    renderer.set_limits(limits);
    let threads = Parallel::with_threads(threads.parse().expect("a count of threads"));
    renderer.set_parallel(threads);
    let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
    let held = cost::status_kib("VmRSS").unwrap_or(0);
    let draw = |renderer: &mut Renderer| -> Vec<Skipped> {
        if as_png { export_png(renderer, &doc, 1, PPI).expect("a PNG").skipped } else { draw_with(renderer, &doc).r.skipped }
    };
    let started = Instant::now();
    let skipped = draw(&mut renderer);
    let (first, laid) = (started.elapsed(), renderer.texts_laid_out());
    let started = Instant::now();
    draw(&mut renderer);
    let second = started.elapsed();
    let extra = cost::status_kib("VmHWM").unwrap_or(0).saturating_sub(if reset { held } else { 0 });
    println!(
        "\nRESULT extra_kib={extra} document_kib={held} threads={} shared={} first_ms={} second_ms={} laid={laid} laid_again={} skipped={:?}",
        threads.usable_threads(),
        renderer.par_stats().walks_shared,
        first.as_millis(),
        second.as_millis(),
        renderer.texts_laid_out() - laid,
        skipped.iter().map(|s| (s.kind, s.count)).collect::<Vec<_>>(),
    );
}

/// Draws the pages that `scenarios` name, each in a child, prints what it measured, and holds the memory of each to its bound.
fn measured(scenarios: impl IntoIterator<Item = String>) {
    let mut past = Vec::new();
    for scenario in scenarios {
        let limit = if scenario.ends_with(":1") { CHILD_LIMIT_KIB } else { THREADS_LIMIT_KIB };
        let (ended_well, stdout) = cost::run_child("output::export::export_cost::child", SCENARIO, &scenario, limit);
        let line = stdout.lines().find_map(|l| l.strip_prefix("RESULT ")).unwrap_or("");
        eprintln!("MEASURED {scenario}: {line}");
        let extra = line.strip_prefix("extra_kib=").and_then(|rest| rest.split(' ').next()).and_then(|n| n.parse::<u64>().ok());
        if !ended_well || extra.is_none_or(|kib| kib > EXTRA_KIB_BOUND) {
            past.push(scenario);
        }
    }
    assert!(past.is_empty(), "past the bound of {EXTRA_KIB_BOUND} KiB, or not ended: {past:?}");
}

/// The scenarios of the pages `names`, drawn on `threads` threads.
fn on(threads: usize, names: &[&str]) -> Vec<String> {
    names.iter().map(|name| format!("{name}:{threads}")).collect()
}

#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_most_text_an_export_lays_out_is_drawn_within_its_memory() {
    measured(on(1, &TEXTS));
}

#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_dearest_themed_cells_is_drawn_within_its_memory() {
    measured(on(1, &THEMED));
}

#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_dearest_formulas_is_drawn_within_its_memory() {
    measured(on(1, &FORMULAS));
}

/// Each thread walks with a table, an evaluator and a recording of its own.
#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_most_text_is_drawn_on_every_thread_of_the_machine_within_the_same_memory() {
    measured(on(default_threads(), &TEXTS));
}

#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_dearest_themed_cells_is_drawn_on_every_thread_of_the_machine_within_the_same_memory() {
    measured(on(default_threads(), &THEMED));
}

#[test]
#[ignore = "real time: some minutes in all"]
fn a_page_of_the_dearest_formulas_is_drawn_on_every_thread_of_the_machine_within_the_same_memory() {
    measured(on(default_threads(), &FORMULAS));
}

#[test]
#[ignore = "real time: some minutes"]
fn a_page_of_long_chains_of_cells_is_drawn_on_four_threads_within_the_same_memory() {
    measured(on(4, &["chain:export"]));
}

#[test]
#[ignore = "real time: some minutes"]
fn a_png_of_a_page_of_long_chains_of_cells_is_drawn_on_sixteen_threads_within_the_same_memory() {
    measured(on(16, &["chain:png"]));
}

/// The clock of a frame is looked at between shapes, so what one shape costs is what a frame may run past it.
#[test]
#[ignore = "real time: some seconds"]
fn one_shape_whose_themed_formulas_take_every_step_it_may_have_is_drawn_within_its_memory() {
    measured(on(1, &["one_copies:clocked", "one_reads:clocked", "one_copies:export", "one_reads:export"]));
}

#[test]
#[ignore = "real time: some seconds"]
fn one_shape_whose_formulas_with_no_value_take_every_step_it_may_have_is_drawn_within_its_memory() {
    measured(on(1, &["one_copies_unsaved:clocked", "one_reads_unsaved:clocked", "one_copies_unsaved:export", "one_reads_unsaved:export"]));
}
