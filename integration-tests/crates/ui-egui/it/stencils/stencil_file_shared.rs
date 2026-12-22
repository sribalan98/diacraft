//! **The previews of a stencil file the person opened use the read the window holds**: the file is read and parsed once, when it is opened, and the session that draws
//! a master's outline takes the model the window's session has, as it does for a bundled stencil. Before, it opened the file again by its path, and the model was held twice.
//!
//! Counted work, no time: how many times a stencil's bytes were parsed (`diacraft_engine::stencil::models_parsed`) and the bytes the process's ledger holds (`memory::held`).

use std::sync::Arc;

use diacraft_engine::stencil::models_parsed;
use diacraft_ui_egui::stencils::parse;
use serde_json::json;

use crate::edit::text::editing::drag_tile_to;
use crate::stencils::stencil_files::{many_masters, open_from_the_flyout, window};
use crate::support::TempDir;

const CHILD: &str = "DIACRAFT_UI_FILE_SHARE_CHILD";

/// The masters of the stencil the tests open: a model of some megabytes, so that a second copy is far over what the drawing of a preview adds.
const MASTERS: u32 = 400;

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. The memory the open stencils take is a total of the
/// process (`memory::held`), which the other tests of this binary would move, and so is the count of parses.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("stencils::stencil_file_shared::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    // The counted work the child measured, shown where the test is run with its output (`--no-capture`).
    stdout.lines().filter(|line| line.starts_with("MEASURE")).for_each(|line| println!("{line}"));
    false
}

/// **A stencil file is read once, whatever its tiles and previews draw.** Opening it parses it once; the tiles in view and a drag's preview are drawn from a session of their own that takes
/// the window's model, so the file is not parsed again and the memory it takes is charged once.
#[test]
fn a_stencil_file_the_window_opened_is_read_once_for_its_tiles_and_its_previews() {
    if !alone("a_stencil_file_the_window_opened_is_read_once_for_its_tiles_and_its_previews") {
        return;
    }
    let dir = TempDir::new("stencil-file-read-once");
    let path = dir.file("Mine.vssx");
    std::fs::write(&path, many_masters(MASTERS)).unwrap();
    let mut w = window(path);
    let (parsed, held) = (models_parsed(), diacraft_engine::memory::held());

    open_from_the_flyout(&mut w);
    let list = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let first = parse(&list).iter().find(|s| !s.builtin).expect("the stencil is listed").masters[0].name.clone();
    let cost = w.state().session().stencils().memory_bytes();
    assert!(cost > 4 << 20, "the stencil is a model of some megabytes: {cost}");
    assert_eq!(w.state().tile_art(Some("file-1"), "1"), Some("outline"), "the tile of the first master is drawn from its outline");
    assert!(w.state().scratch_opens() >= 1, "a session of its own drew it");
    drag_tile_to(&mut w, &first, 4.0, 4.0);

    let (parses, held_now) = (models_parsed() - parsed, diacraft_engine::memory::held() - held);
    println!("\nMEASURE parses={parses} charged={held_now} model={cost}");
    assert_eq!(parses, 1, "the file was parsed once, when it was opened, and not again for the tiles and the preview");
    assert!(held_now < cost + cost / 8, "the model is charged once: {held_now} bytes beside the stencil's {cost}");
    let model = w.state().session().stencils().get("file-1").expect("the window has the stencil open");
    assert_eq!(Arc::strong_count(model), 2, "the window's model is the one the session that draws the preview holds");
    assert_eq!(w.state().ui_panics(), 0);
}

/// **A session takes only a stencil file the window's session holds now.** One that has none, a stencil that was closed and a bundled stencil's id give no session, and the figure of such
/// a master is the box a tile shows; a path is never looked at.
#[test]
fn a_session_for_the_tiles_takes_only_a_stencil_file_the_window_holds() {
    if !alone("a_session_for_the_tiles_takes_only_a_stencil_file_the_window_holds") {
        return;
    }
    use diacraft_engine::Session;
    use diacraft_ui_egui::stencils::Scratch;
    let dir = TempDir::new("stencil-file-held");
    let path = dir.file("Mine.vssx");
    std::fs::write(&path, many_masters(3)).unwrap();
    let mut holder = Session::new();
    assert!(Scratch::open_file("file-1", &holder).is_none(), "nothing is open yet");
    holder.execute("stencil.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let list = holder.execute("stencil.list", &json!({})).unwrap();
    let masters = parse(&list).into_iter().find(|s| !s.builtin).expect("the stencil is listed").masters;
    let parsed = models_parsed();
    let mut scratch = Scratch::open_file("file-1", &holder).expect("the stencil the session holds");
    assert!(scratch.figure(&masters[0]).is_some(), "an outline is drawn from the master");
    drop(scratch);
    assert_eq!(models_parsed(), parsed, "and nothing was parsed for it");
    assert!(Scratch::open_file("file-2", &holder).is_none(), "no such stencil");
    assert!(Scratch::open_file("basic", &holder).is_none() && Scratch::open_file("", &holder).is_none(), "a built-in stencil or no name is none");
    assert!(Scratch::open_file("file-1", &Session::new()).is_none(), "another session has none of it");
    holder.execute("stencil.close", &json!({"id": "file-1"})).unwrap();
    assert!(Scratch::open_file("file-1", &holder).is_none(), "a stencil that was closed is not drawn from");
}
