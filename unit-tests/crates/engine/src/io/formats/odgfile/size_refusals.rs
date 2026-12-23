//! What an `.odg` save that is refused for a limit of size says: one sentence for the steps of the copy, for the memory the save may hold and for the items the reader of
//! its own file may take, with no count in it, and with an undo only when the drawing has a change to take back. The drawing is made in code, its shapes taking much from
//! their master, and each limit is lowered for the test.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::Session;
use crate::tally::io;

/// The one reason a refusal for size gives.
const REASON: &str =
    "as an .odg this drawing needs more work or memory than a save may take, because each shape is written with all that it takes from its master";

/// Every limit a test lowers.
const LIMITS: [Limit; 4] = [Limit::Steps, Limit::Memory, Limit::Copies, Limit::Items];

/// The limit a test lowers.
#[derive(Clone, Copy, Debug)]
enum Limit {
    /// The steps the copy of the shapes may take.
    Steps,
    /// The memory a save may hold, so little that nothing is made.
    Memory,
    /// The memory a save may hold, enough for the drawing and not for the copies of its shapes.
    Copies,
    /// The items the reader of the file the save makes may take.
    Items,
}

fn lower(limit: Limit) {
    match limit {
        Limit::Steps => io::set_steps_override(Some(1)),
        Limit::Memory => io::set_memory_override(Some(1)),
        Limit::Copies => io::set_memory_override(Some(256 * 1024)),
        Limit::Items => io::set_items_override(Some(500)),
    }
}

fn restore() {
    io::set_steps_override(None);
    io::set_memory_override(None);
    io::set_items_override(None);
}

/// Forty instances of a master whose outline has a hundred rows, so that the copy of each holds the hundred: opened from a `.vsdx` made here.
fn opened() -> (Session, PathBuf) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-engine-size-refusals-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let rows: String = (2..102)
        .map(|ix| {
            format!(
                r#"<Row T="LineTo" IX="{ix}"><Cell N="X" V="{x}" F="Width*{x}"/><Cell N="Y" V="0.5" F="Height*0.5"/></Row>"#,
                x = f64::from(ix) / 128.0
            )
        })
        .collect();
    let frame = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#;
    let outline = format!(r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>{rows}</Section>"#);
    let master = shape_with(5, r#" Type="Shape""#, &format!("{frame}{outline}"));
    let shapes: String = (0..40)
        .map(|k| {
            let cells = format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/>"#, 1.0 + f64::from(k % 8), 1.0 + f64::from(k / 8));
            shape_with(k + 10, r#" Master="1""#, &cells)
        })
        .collect();
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(sheet).shapes(&shapes)).master(MasterSpec::new(1, "Box").shapes(&master)).build();
    let path = dir.join("a.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    (s, dir)
}

/// What the save of `command` says when `limit` is lowered for it.
fn refusal(s: &mut Session, command: &str, params: &Value, limit: Limit) -> String {
    lower(limit);
    let saved = s.execute(command, params);
    restore();
    saved.map(|answer| answer.to_string()).expect_err(&format!("{limit:?}: a save past the limit")).to_string()
}

/// The words after the types that take the drawing: the reason, and the undo when there is one.
fn cause(words: &str, limit: Limit) -> String {
    words.split_once("the drawing could not be saved: ").unwrap_or_else(|| panic!("{limit:?}: {words}")).1.to_owned()
}

fn assert_no_count_and_no_broken_file(words: &str, limit: Limit) {
    assert!(!words.chars().any(|c| c.is_ascii_digit()), "{limit:?}: no count in the words: {words}");
    assert!(!words.contains("read back") && !words.contains("read again"), "{limit:?}: the file made is not said to be broken: {words}");
}

#[test]
fn a_save_refused_for_its_size_gives_one_reason_and_no_undo_when_nothing_changed() {
    let (mut s, dir) = opened();
    let odg = dir.join("a.odg");
    let to_odg = json!({ "path": odg.to_str().unwrap() });
    for limit in LIMITS {
        let words = refusal(&mut s, "file.save_as", &to_odg, limit);
        assert_eq!(cause(&words, limit), format!("{REASON}."), "{limit:?}: {words}");
        assert!(!words.to_lowercase().contains("undo"), "{limit:?}: nothing was changed, so nothing is to be undone: {words}");
        assert_no_count_and_no_broken_file(&words, limit);
        assert!(!odg.exists(), "{limit:?}: a save that is refused leaves no file");
    }
    s.execute("file.save_as", &to_odg).expect("the drawing is saved when no limit is lowered");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_save_refused_for_its_size_says_to_undo_when_a_shape_was_added() {
    let (mut s, dir) = opened();
    let to_odg = json!({ "path": dir.join("a.odg").to_str().unwrap() });
    let added = |s: &mut Session| {
        s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 4.0 })).unwrap();
    };
    added(&mut s);
    let undo = format!("{REASON}; undo the change (edit.undo) to save as an .odg.");
    for limit in LIMITS {
        let words = refusal(&mut s, "file.save_as", &to_odg, limit);
        assert_eq!(cause(&words, limit), undo, "{limit:?}: {words}");
        assert_no_count_and_no_broken_file(&words, limit);
    }
    // The same for a save into the `.odg` the drawing is now saved as.
    s.execute("file.save_as", &to_odg).expect("the drawing is saved when no limit is lowered");
    added(&mut s);
    for limit in [Limit::Steps, Limit::Memory, Limit::Items] {
        let words = refusal(&mut s, "file.save", &json!({}), limit);
        assert_eq!(cause(&words, limit), undo, "{limit:?}: {words}");
        assert_no_count_and_no_broken_file(&words, limit);
    }
    let _ = std::fs::remove_dir_all(dir);
}
