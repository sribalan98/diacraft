//! The Windows client against this machine's real clipboard: an EMF goes there as a metafile handle, bytes that are no EMF are left out, and the
//! handle is read back as the EMF it holds, within the cap, never as a block of memory. Run by hand on Windows, since it replaces what the
//! clipboard holds:
//! `cargo nextest run -p diacraft-clipboard --run-ignored only -E 'test(windows::)'`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use diacraft_clipboard::{ClipboardError, Format, Item, system};

/// Windows has one clipboard for the whole machine, so the three tests that replace what it holds take this lock, one at a time (a poisoned lock, left by
/// a test that failed, is taken anyway, so that one failure does not make the others fail).
static CLIPBOARD: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The smallest enhanced metafile: its header (with both extensions of MS-EMF §2.3.4.2) and its end record.
fn emf() -> Vec<u8> {
    // EMR_HEADER and its size; the bounds; the frame in hundredths of a millimetre; " EMF", the version, the file's bytes and records; one handle (and the
    // reserved half); no description and no palette; the device in pixels and in millimetres; no pixel format and no OpenGL; the device in micrometres.
    const HEADER: [u32; 27] =
        [1, 108, 0, 0, 9, 9, 0, 0, 264, 264, 0x464D_4520, 0x1_0000, 128, 2, 1, 0, 0, 0, 1920, 1080, 508, 286, 0, 0, 0, 508_000, 285_750];
    // EMR_EOF, its size, no palette, the palette's offset, and its size again.
    const EOF: [u32; 5] = [14, 20, 0, 16, 20];
    HEADER.iter().chain(EOF.iter()).flat_map(|value| value.to_le_bytes()).collect()
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

#[test]
#[ignore = "replaces what this machine's clipboard holds: run by hand on Windows"]
fn an_emf_goes_on_the_clipboard_as_a_metafile_handle_and_bytes_that_are_no_emf_are_left_out_v12() {
    let _lock = lock();
    let mut clipboard = system::open().unwrap();
    let mut item = Item::new();
    item.add(Format::Emf, emf()).unwrap();
    item.add(Format::Text, b"an EMF".to_vec()).unwrap();
    let written = clipboard.write(item, soon()).unwrap();
    assert_eq!(written.offered, [Format::Emf, Format::Text]);
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    let listed = clipboard.formats(soon()).unwrap();
    assert!(listed.iter().any(|name| name == "CF_ENHMETAFILE"), "{listed:?}");
    // A handle is not a block of memory: it is read as the EMF it holds.
    assert_eq!(clipboard.read(&Format::Emf, 1 << 20, soon()).unwrap(), Some(emf()));
    assert_eq!(clipboard.read(&Format::Text, 1 << 20, soon()).unwrap().as_deref(), Some(&b"an EMF"[..]));

    // Bytes that are no EMF make no handle: the EMF is left out, and the text still goes.
    let mut item = Item::new();
    item.add(Format::Emf, vec![0; 128]).unwrap();
    item.add(Format::Text, b"no EMF".to_vec()).unwrap();
    let written = clipboard.write(item, soon()).unwrap();
    assert_eq!(written.offered, [Format::Text]);
    assert!(matches!(written.left_out.as_slice(), [(Format::Emf, ClipboardError::Failed(_))]), "{:?}", written.left_out);
    let listed = clipboard.formats(soon()).unwrap();
    assert!(!listed.iter().any(|name| name == "CF_ENHMETAFILE"), "{listed:?}");
}

/// CodeRabbit s3-02 #10: a write of which nothing can be written leaves what the clipboard held (the unit test of `backend::put_formats` holds the
/// decision on every platform; this one holds it against Windows' own calls).
#[test]
#[ignore = "replaces what this machine's clipboard holds: run by hand on Windows"]
fn a_write_of_which_nothing_can_be_written_keeps_the_old_data() {
    let _lock = lock();
    let mut clipboard = system::open().unwrap();
    let mut item = Item::new();
    item.add(Format::Text, b"old".to_vec()).unwrap();
    clipboard.write(item, soon()).unwrap();
    // Bytes that are no EMF make no handle: the system refuses them, in its own words.
    let mut item = Item::new();
    item.add(Format::Emf, vec![0; 128]).unwrap();
    let refused = clipboard.write(item, soon());
    assert!(matches!(&refused, Err(ClipboardError::Failed(why)) if !why.trim().is_empty()), "the system's refusal says why: {refused:?}");
    assert_eq!(clipboard.read(&Format::Text, 1 << 20, soon()).unwrap().as_deref(), Some(&b"old"[..]));
    // A block of no bytes is no data: that refusal is ours, in these words.
    let mut item = Item::new();
    item.add(Format::Png, Vec::new()).unwrap();
    assert_eq!(clipboard.write(item, soon()), Err(ClipboardError::Failed("data of no bytes cannot be put on the clipboard".to_owned())));
    assert_eq!(clipboard.read(&Format::Text, 1 << 20, soon()).unwrap().as_deref(), Some(&b"old"[..]));
}

/// The metafile handle another program put is read as the bytes of its EMF, at most the cap; past it, nothing is read and the clipboard says
/// so; a clipboard with no metafile gives none; and reading leaves the handle there, so that it reads again the same.
#[test]
#[ignore = "replaces what this machine's clipboard holds: run by hand on Windows"]
fn the_metafile_handle_is_read_as_its_emf_within_the_cap() {
    let _lock = lock();
    let mut clipboard = system::open().unwrap();
    let mut item = Item::new();
    item.add(Format::Emf, emf()).unwrap();
    clipboard.write(item, soon()).unwrap();
    let size = emf().len();
    assert_eq!(clipboard.read(&Format::Emf, size, soon()).unwrap(), Some(emf()), "exactly the cap");
    assert_eq!(clipboard.read(&Format::Emf, size - 1, soon()), Err(ClipboardError::TooLarge { limit: size - 1 }));
    assert_eq!(clipboard.read(&Format::Emf, 0, soon()), Err(ClipboardError::TooLarge { limit: 0 }));
    for _ in 0..64 {
        assert_eq!(clipboard.read(&Format::Emf, size, soon()).unwrap(), Some(emf()), "the handle stays the system's");
    }
    let mut item = Item::new();
    item.add(Format::Text, b"no metafile".to_vec()).unwrap();
    clipboard.write(item, soon()).unwrap();
    assert_eq!(clipboard.read(&Format::Emf, 1 << 20, soon()).unwrap(), None);
}
