//! **The peak of the save of a `.vsdx` that the reader made.** The writer makes the file and then **reads it back** to check it, a page at a time, and the check holds the drawing's own
//! shapes wherever the file says the same: beside the drawing it holds the file, its parts and the page being read. So a drawing that the reader admits is saved, and one whose largest
//! page is most of a large model is refused, in words, before anything is made ([`no_room`]). Each case runs in a child under `ulimit -v 3000000`.
mod no_room;
mod saved_again;

#[cfg(target_os = "linux")]
use std::process::Command;
use std::time::Instant;

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};

use crate::support::odg_build::Dir;

const SCENARIO: &str = "ENGINE_VSDX_SAVE_PEAK_SHAPES";

/// How the shapes are paged: over three pages, unless this says otherwise.
const PAGES: &str = "ENGINE_VSDX_SAVE_PEAK_PAGES";

/// The extension of the file that is saved: `vsdx`, unless this says otherwise. A save as another type is measured and may be refused.
const SAVED_AS: &str = "ENGINE_VSDX_SAVE_PEAK_AS";

/// The size of each page, without which no `.odg` is written.
const PAGE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// The shapes over three pages the reader admits at the least (it charges a shape of this kind at least what the engine's count gives it, about 4 percent more, and refuses 80,000).
const READ_AT_LEAST: usize = 69_000;

const BESIDE: &str = "ENGINE_VSDX_BESIDE";

/// A line of `/proc/self/status`, in kibibytes.
fn status_kib(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|r| r.trim_start_matches(':').split_whitespace().next().and_then(|x| x.parse().ok()))
        .unwrap_or(0)
}

/// A shape of the kind a diagram has: fourteen cells, two formulas, a path of five rows and a text. **Its path is its own** (a value that depends on `i`): a reader that shares what is
/// equal shares nothing of these, which is the worst a file can make and the model these tests were measured on.
fn shape(i: usize) -> String {
    let (x, y) = (format!("{}.{}", i % 997, i % 89), format!("{}.{}", i / 997, i % 83));
    let cells = format!(
        "<Cell N=\"PinX\" V=\"{x}\"/><Cell N=\"PinY\" V=\"{y}\"/><Cell N=\"Width\" V=\"1\"/><Cell N=\"Height\" V=\"0.75\"/><Cell N=\"LocPinX\" V=\"0.5\" F=\"Width*0.5\"/><Cell N=\"LocPinY\" V=\"0.375\" F=\"Height*0.5\"/><Cell N=\"Angle\" V=\"0\"/><Cell N=\"FlipX\" V=\"0\"/><Cell N=\"FlipY\" V=\"0\"/><Cell N=\"ResizeMode\" V=\"0\"/><Cell N=\"LineWeight\" V=\"0.01\"/><Cell N=\"LineColor\" V=\"0\"/><Cell N=\"FillForegnd\" V=\"1\"/><Cell N=\"FillPattern\" V=\"1\"/>"
    );
    let points = [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "Height"), ("LineTo", "0", "0")];
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(ix, (t, px, py))| {
            format!("<Row T=\"{t}\" IX=\"{}\"><Cell N=\"X\" V=\"1\" F=\"{px}\"/><Cell N=\"Y\" V=\"{i}\" F=\"{py}\"/></Row>", ix + 1)
        })
        .collect();
    format!(
        "<Shape ID=\"{}\" Type=\"Shape\" Name=\"Process\" NameU=\"Process\">{cells}<Section N=\"Geometry\" IX=\"0\"><Cell N=\"NoFill\" V=\"0\"/><Cell N=\"NoLine\" V=\"0\"/>{rows}</Section><Text><cp IX=\"0\"/>Label</Text></Shape>",
        i + 1
    )
}

/// Opens a drawing of so many shapes, edits it, saves it as another file and opens that.
#[test]
#[ignore = "run by the tests below under `ulimit -v`; alone it needs the number of shapes in the environment"]
fn vsdx_save_peak_child() {
    let n: usize = std::env::var(SCENARIO).ok().and_then(|v| v.parse().ok()).expect("the number of shapes");
    let pages: usize = std::env::var(PAGES).ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let saved_as = std::env::var(SAVED_AS).unwrap_or_else(|_| "vsdx".to_owned());
    let dir = Dir::new();
    let path = vsdx_file_of(&dir, "a.vsdx", n, pages);
    let mut s = Session::new();
    let opened = s.execute("file.open", &serde_json::json!({ "path": path }));
    // A drawing past what the reader admits is refused where it is opened, in words: a refusal and no abort.
    if n > READ_AT_LEAST
        && let Err(refusal) = &opened
    {
        let words = refusal.to_string();
        println!("PEAK {n} shapes over {pages} pages: refused at the open: {words:?}");
        assert!(words.contains("too_much_memory") || words.contains("too big to open"), "{words}");
        println!("peak: no abort");
        return;
    }
    opened.expect("the reader admits the package");
    let held = s.model_held().unwrap_or(0) >> 20;
    let of_open = status_kib("VmPeak") >> 10;
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().take(1).map(|x| x.id).collect();
    s.execute("shape.move", &serde_json::json!({ "ids": ids, "dx": 0.5, "dy": 0.0 })).expect("an edit");
    let started = Instant::now();
    let out = s.execute("file.save_as", &serde_json::json!({ "path": dir.path(&format!("out.{saved_as}")) }));
    let words = out.as_ref().map(|_| "saved".to_owned()).map_err(ToString::to_string);
    println!(
        "PEAK {n} shapes over {pages} pages as .{saved_as}: held {held} MiB, {words:?} in {:?}, VmPeak {} MiB ({of_open} after the open)",
        started.elapsed(),
        status_kib("VmPeak") >> 10
    );
    if saved_as != "vsdx" {
        println!("peak: no abort");
        return;
    }
    out.expect("a drawing the reader admits is saved");
    // The file holds the drawing: it opens, with every shape, once the first is let go of.
    let places = first_places(&s);
    drop(s);
    let mut again = Session::new();
    again.execute("file.open", &serde_json::json!({ "path": dir.path("out.vsdx") })).expect("the file opens");
    assert_eq!(again.document().unwrap().pages.iter().map(|page| page.shapes.len()).sum::<usize>(), n);
    assert_eq!(first_places(&again), places);
    println!("peak: no abort");
}

/// The first shape of each page, by its id and the value of its `PinX`.
fn first_places(s: &Session) -> Vec<(u32, Option<String>)> {
    let first = |page: &diacraft_doc::Page| {
        page.shapes.iter().next().map(|shape| (shape.id, shape.sheet.cell("PinX").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())))
    };
    s.document().unwrap().pages.iter().filter_map(|page| first(page)).collect()
}

#[cfg(target_os = "linux")]
fn run(shapes: usize) -> String {
    let exe = std::env::current_exe().unwrap();
    let script = "ulimit -v 3000000 && exec \"$0\" --exact io::disk::vsdx_save_peak::vsdx_save_peak_child --ignored --nocapture --test-threads=1";
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SCENARIO, shapes.to_string()).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("peak: no abort"), "{shapes}: {text}");
    eprintln!("{}", text.lines().filter(|l| l.contains("PEAK")).collect::<Vec<_>>().join("\n"));
    text
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_sixty_seven_thousand_shapes_is_saved_as_a_vsdx_under_the_address_limit() {
    run(67_000);
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_sixty_nine_thousand_shapes_is_saved_under_the_address_limit_and_reopens_with_all_its_shapes() {
    let text = run(READ_AT_LEAST);
    assert!(text.contains("Ok(\"saved\")"), "{text}");
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_eighty_thousand_shapes_is_refused_in_words_at_the_save_and_does_not_run_out_of_address_space() {
    run(80_000);
}

/// The `.vsdx` of `n` shapes over three pages, written to `dir` as `name`.
fn vsdx_file(dir: &Dir, name: &str, n: usize) -> String {
    vsdx_file_of(dir, name, n, 3)
}

/// The `.vsdx` of `n` shapes over so many pages, written to `dir` as `name`.
fn vsdx_file_of(dir: &Dir, name: &str, n: usize, pages: usize) -> String {
    let per = n.div_ceil(pages);
    let mut builder = VsdxBuilder::new();
    for p in 0..pages {
        let body: String = (p * per..((p + 1) * per).min(n)).map(shape).collect();
        builder = builder.page(PageSpec::new(u32::try_from(p + 1).unwrap(), &format!("Page {}", p + 1)).sheet(PAGE).shapes(&body));
    }
    let bytes = builder.build();
    drop(builder);
    dir.write(name, &bytes)
}

/// **A drawing that a save had room for is saved again**: it is edited by one move after the save, which makes it no larger, so whatever the session keeps of the file it wrote does not
/// take the room the next save needs. A refusal here leaves the person with work that no save takes.
#[test]
#[ignore = "run by the test below under `ulimit -v`; alone it needs the number of shapes in the environment"]
fn vsdx_saved_twice_child() {
    let n: usize = std::env::var(SCENARIO).ok().and_then(|v| v.parse().ok()).expect("the number of shapes");
    let dir = Dir::new();
    let path = vsdx_file(&dir, "a.vsdx", n);
    let mut s = Session::new();
    s.execute("file.open", &serde_json::json!({ "path": path })).expect("the reader admits the package");
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().take(1).map(|x| x.id).collect();
    let mut said = Vec::new();
    for _ in 0..2 {
        s.execute("shape.move", &serde_json::json!({ "ids": ids, "dx": 0.5, "dy": 0.0 })).expect("an edit");
        let held = s.model_held().unwrap_or(0) >> 20;
        let out = s.execute("file.save", &serde_json::json!({}));
        said.push((held, out.map(|_| "saved".to_owned()).unwrap_or_else(|e| e.to_string())));
    }
    println!("TWICE {n} shapes: MiB held before each save and what it said: {said:?}, VmPeak {} MiB", status_kib("VmPeak") >> 10);
    println!("twice: no abort");
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_fifty_thousand_shapes_that_was_saved_is_saved_again_after_the_next_edit() {
    let exe = std::env::current_exe().unwrap();
    let script = "ulimit -v 3000000 && exec \"$0\" --exact io::disk::vsdx_save_peak::vsdx_saved_twice_child --ignored --nocapture --test-threads=1";
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SCENARIO, "50000").output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("twice: no abort"), "{text}");
    let line = text.lines().find(|l| l.contains("TWICE")).unwrap_or_default();
    assert_eq!(line.matches("\"saved\"").count(), 2, "both saves write the drawing: {line}");
}

/// **A drawing that was saved does not take the room of a read beside it**: a session saves a drawing of `a` shapes (the model the save kept is held beside the drawing, in
/// the session's figure for an edit), and another session in the process opens a file of `c` shapes, which is refused where the reader refuses it and not because the first was saved.
#[test]
#[ignore = "run by the tests below under `ulimit -v`; alone it needs the numbers of shapes in the environment"]
fn vsdx_beside_child() {
    let spec = std::env::var(BESIDE).expect("the shapes of the drawing and of the file read beside it");
    let (a, c) = spec.split_once(':').map(|(a, c)| (a.parse::<usize>().unwrap(), c.parse::<usize>().unwrap())).expect("a:c");
    let dir = Dir::new();
    let first = vsdx_file(&dir, "a.vsdx", a);
    let second = vsdx_file(&dir, "c.vsdx", c);
    let mut saved = Session::new();
    saved.execute("file.open", &serde_json::json!({ "path": first })).expect("the reader admits the first drawing");
    let ids: Vec<u32> = saved.document().unwrap().pages.get(0).unwrap().shapes.iter().take(1).map(|x| x.id).collect();
    saved.execute("shape.move", &serde_json::json!({ "ids": ids, "dx": 0.5, "dy": 0.0 })).expect("an edit");
    saved.execute("file.save_as", &serde_json::json!({ "path": dir.path("out.vsdx") })).expect("the first drawing is saved");
    let (held, process) = (saved.model_held().unwrap_or(0) >> 20, diacraft_engine::memory::held() >> 20);
    let mut other = Session::new();
    let read = other.execute("file.open", &serde_json::json!({ "path": second }));
    println!(
        "BESIDE {a} saved ({held} MiB held, the process holds {process} MiB), then {c} opened beside it: {:?}, process {} MiB, VmPeak {} MiB",
        read.as_ref().map(|_| "opened").map_err(ToString::to_string),
        diacraft_engine::memory::held() >> 20,
        status_kib("VmPeak") >> 10
    );
    read.expect("the file opens beside the saved drawing, as it did before the count");
    println!("beside: no abort");
}

#[cfg(target_os = "linux")]
fn run_beside(a: usize, c: usize) -> String {
    let exe = std::env::current_exe().unwrap();
    let script = "ulimit -v 3000000 && exec \"$0\" --exact io::disk::vsdx_save_peak::vsdx_beside_child --ignored --nocapture --test-threads=1";
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(BESIDE, format!("{a}:{c}")).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("beside: no abort"), "{a}:{c}: {text}");
    eprintln!("{}", text.lines().filter(|l| l.contains("BESIDE")).collect::<Vec<_>>().join("\n"));
    text
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_forty_thousand_shapes_opens_beside_a_session_that_saved_a_drawing_of_forty_thousand() {
    run_beside(40_000, 40_000);
}

#[test]
#[cfg(target_os = "linux")]
fn a_vsdx_of_twenty_thousand_shapes_opens_beside_a_session_that_saved_a_drawing_of_sixty_seven_thousand() {
    // With the formula trees counted and the reader's charge, a save of 68,000 is refused and 67,000 fits (see the module's documentation).
    run_beside(67_000, 20_000);
}
