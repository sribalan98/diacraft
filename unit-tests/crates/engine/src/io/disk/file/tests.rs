use std::path::PathBuf;

// Only the tests of a named pipe wait on a channel, and they are Unix's.
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use diacraft_testkit_base::tool;

use super::*;

use super::fixtures::read_opened;

/// The smallest flat drawing the reader takes: the root says it is a drawing, and the body holds a drawing with one page.
const SMALL_FLAT: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
    r#"<office:body><office:drawing><draw:page draw:name="p"/></office:drawing></office:body></office:document>"#
);

/// Text without end that counts what is read of it.
struct Counted<'a>(&'a mut u64);

impl Read for Counted<'_> {
    fn read(&mut self, room: &mut [u8]) -> std::io::Result<usize> {
        room.fill(b'a');
        *self.0 += room.len() as u64;
        Ok(room.len())
    }
}

#[test]
fn a_file_past_the_most_of_its_names_reader_is_refused_from_its_first_bytes() {
    let most = crate::import::file_limit("graph.gv", b"").unwrap();
    let mut read = 0;
    let refused = read_within(Counted(&mut read), 1 << 30, 1 << 40, "graph.gv").unwrap_err();
    assert!(matches!(refused, FileError::TooLarge { limit } if limit == most), "{refused:?}");
    assert!(read <= 64 * 1024, "{read} bytes were read");
    // One that is not too large is read whole, and one that grows past the most while it is read is refused.
    read = 0;
    assert!(matches!(read_within(Counted(&mut read), most, 1 << 40, "graph.gv"), Err(FileError::TooLarge { limit }) if limit == most));
    assert_eq!(read_within(&b"graph {}"[..], 8, 1 << 40, "graph.gv").unwrap(), b"graph {}");
    read = 0;
    assert!(read_within(Counted(&mut read), 1 << 30, 1 << 20, "plan.vsdx").is_err());
    assert_eq!(read, 0, "any other file is refused from its size");
}

pub(super) fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-file-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// `file_len` is the look at the path that comes before a read takes its room: a regular file gives its size, a link is followed, and a path that names nothing, a folder
/// and a pipe are refused at once, **without opening anything**, so that the window's open thread does not wait on a pipe's writer while it asks how large the file is.
#[test]
fn the_size_of_a_file_is_looked_at_without_opening_it_and_a_path_that_is_no_file_is_refused_at_once() {
    let file = scratch("sized.bin");
    std::fs::write(&file, [1u8; 37]).unwrap();
    assert_eq!(file_len(&file), Ok(37));
    assert_eq!(file_len(&scratch("nothing-at-all")), Err(FileError::NotFound));
    assert_eq!(file_len(file.parent().unwrap()), Err(FileError::NotAFile), "a folder");
    #[cfg(unix)]
    {
        let link = scratch("sized.link");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(file_len(&link), Ok(37), "a link to a regular file is the file");
        let _ = std::fs::remove_file(&link);
        let fifo = scratch("sized.fifo");
        let _ = std::fs::remove_file(&fifo);
        if tool::is_here("mkfifo") {
            assert!(std::process::Command::new("mkfifo").arg(&fifo).status().is_ok_and(|s| s.success()), "mkfifo makes the pipe");
            let (tx, rx) = std::sync::mpsc::channel();
            let path = fifo.clone();
            std::thread::spawn(move || {
                let _ = tx.send(file_len(&path));
            });
            let answer = rx.recv_timeout(Duration::from_secs(10)).expect("the look at a pipe blocked");
            assert_eq!(answer, Err(FileError::NotAFile));
            let _ = std::fs::remove_file(&fifo);
        }
    }
    let _ = std::fs::remove_file(&file);
}

/// The read under roots (`file_access`): a file inside a read root reads, one outside does not, and **a link put where the checked file was, after the check**,
/// is refused when the handle that was opened is looked at: the part of `read_file` a test cannot time, so it runs `read_opened` on the path the check gave.
#[cfg(unix)]
#[test]
fn a_file_swapped_for_a_link_after_the_check_is_not_read_under_roots() {
    use crate::file_access::{Access, AutomationRoots, Refusal, allow, confine_automation};
    let base = scratch("roots-swap");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("in")).unwrap();
    std::fs::create_dir_all(base.join("outside")).unwrap();
    std::fs::write(base.join("in/a.bin"), b"inside").unwrap();
    std::fs::write(base.join("outside/secret.bin"), b"SECRET").unwrap();
    let roots = AutomationRoots::new(&[&base.join("in")], &[]).unwrap().unwrap();
    // The reads: inside, and outside.
    assert_eq!(confine_automation(Some(&roots), || read_file(&base.join("in/a.bin"), 100)).unwrap(), b"inside");
    assert!(matches!(
        confine_automation(Some(&roots), || read_file(&base.join("outside/secret.bin"), 100)),
        Err(FileError::Refused(Refusal::Outside(Access::Read)))
    ));
    assert!(matches!(confine_automation(Some(&roots), || file_len(&base.join("outside/secret.bin"))), Err(FileError::Refused(_))));
    // The swap: checked as the file inside, then a link to the file outside put in its place, then opened.
    confine_automation(Some(&roots), || {
        let checked = allow(&base.join("in/a.bin"), Access::Read).unwrap();
        std::fs::remove_file(&checked).unwrap();
        std::os::unix::fs::symlink(base.join("outside/secret.bin"), &checked).unwrap();
        assert_eq!(read_opened(&checked, 100), Err(FileError::Refused(Refusal::Swapped(Access::Read))), "the secret was not read");
    });
    assert_eq!(read_opened(&base.join("in/a.bin"), 100).unwrap(), b"SECRET", "with no roots in force nothing is looked at: the check is the roots'");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn an_open_file_holds_its_bytes_and_the_model_it_was_read_as_and_its_clones_hold_the_one_figure() {
    // (The process's total is shared with the tests that run in this binary at the same time: the figure of the file's own hold is what is exact; the total is the engine's
    // test of `vsdx_memory.rs`, in a process of its own.)
    let open = OpenFile::new(std::path::Path::new("/x/y.vsdx"), vec![0u8; 12]);
    assert_eq!((open.held_bytes(), open.model_bytes()), (12, 0), "the bytes alone, as `new` leaves it");
    let template = OpenFile::from_template(vec![0u8; 7]);
    assert_eq!(template.held_bytes(), 7);
    let open = open.with_model_bytes(1_000);
    assert_eq!((open.held_bytes(), open.model_bytes()), (1_012, 1_000), "the bytes and the model");
    let clone = open.clone();
    drop(open);
    assert_eq!(clone.held_bytes(), 1_012, "a clone of the file holds the one figure, and the first's drop leaves it");
    assert_eq!(clone.with_model_bytes(0).held_bytes(), 12, "a model of nothing is the bytes alone");
}

#[test]
fn an_open_file_shows_its_size_and_not_its_bytes() {
    let open = OpenFile::new(std::path::Path::new("/x/y.vsdx"), vec![0u8; 12]);
    let shown = format!("{open:?}");
    assert!(shown.contains("12") && !shown.contains("0, 0"), "{shown}");
    let copy = open.clone();
    assert!(Arc::ptr_eq(&open.shared(), &copy.shared()), "a clone shares the bytes");
}

/// A drawing comes from a flat file when its file is XML and the drawing is read as an OpenDocument one: the bytes decide, and not the name; neither does a file of
/// another kind whose bytes are not a package (no VSDX file is XML), nor a package of an `.odg` called `.fodg`.
#[test]
fn a_drawing_is_from_a_flat_file_by_the_bytes_of_its_file_and_not_by_its_name() {
    let (_, report) = diacraft_odg::read(SMALL_FLAT.as_bytes(), &diacraft_odg::Limits::default()).unwrap();
    let state = crate::odgfile::OdgState::new(report.index);
    for name in ["/x/a.fodg", "/x/a.odg", "/x/a"] {
        let flat = OpenFile::new(Path::new(name), SMALL_FLAT.as_bytes().to_vec()).with_odg(state.clone());
        assert!(flat.is_flat(), "{name}");
        // Not an OpenDocument drawing read by the odg reader: not flat, whatever its bytes are.
        assert!(!OpenFile::new(Path::new(name), SMALL_FLAT.as_bytes().to_vec()).is_flat(), "{name}: no odg state");
    }
    // The same state over the bytes of a package, or of nothing: not flat.
    for bytes in [&b"PK\x03\x04 a package"[..], &b""[..], &b"no XML here"[..]] {
        let file = OpenFile::new(Path::new("/x/a.fodg"), bytes.to_vec()).with_odg(state.clone());
        assert!(!file.is_flat(), "{bytes:?}");
    }
}
