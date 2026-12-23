//! **An `.odg` read is held to the room its open reserved** (the room for a file is taken before the file is loaded, and the read is held to it). The VSDX reader takes
//! its memory cap from the reservation (`Reservation::limits`), as the `.diacraft` reader (`nativefile::open::limits_of`) and the draw.io reader (`drawiofile`) do; `file.open` and
//! `file.new {template}` give the `.odg` reader its own limits, each cap that counts memory lowered to what the reservation leaves beside the file
//! (`odg_limits`). A small file whose parts inflate to many times its size, read beside a budget that has no room for what the read holds, is refused
//! in words.

use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use serde_json::json;

use crate::support::odg_build::{Dir, Drawing, rect};

/// The bytes of an XML comment of `len` lowercase letters, which no reader keeps: it deflates as text does (about 4.7 bits a letter), so the file is a little over half of what its part
/// inflates to, under the container's ratio cap.
fn comment(len: usize) -> String {
    let mut state = 0x5eed_u64;
    let letters: String = (0..len)
        .map(|_| {
            state = diacraft_doc::splitmix64(state);
            char::from(b'a' + u8::try_from(state % 26).unwrap())
        })
        .collect();
    format!("<!--{letters}-->")
}

/// A drawing of one rectangle whose `styles.xml` holds a comment of 8 MiB: the read inflates the part and parses it, and keeps nothing of the comment.
fn heavy_styles() -> Vec<u8> {
    Drawing::new().common(&comment(8 << 20)).page(&rect("r", (1.0, 1.0, 2.0, 1.0), "")).bytes()
}

/// The room is the file and 1 MiB: the read inflates 8 MiB and parses a tree that holds 8 MiB of text, and the read is refused in words.
#[test]
fn an_odg_whose_read_needs_more_than_the_room_reserved_is_refused_in_words() {
    let bytes = heavy_styles();
    let (dir, budget) = (Dir::new(), Budget::private());
    let path = dir.write("heavy.odg", &bytes);
    let mut s = Session::with_budget(budget.clone());
    let room = u64::try_from(bytes.len()).unwrap() + (1 << 20);
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY.saturating_sub(budget.held()).saturating_sub(room));
    let opened = s.execute("file.open", &json!({"path": path}));
    drop(others);
    match opened {
        Ok(answer) => panic!("a read of 8 MiB of parts and its tree ran in a room of {room} bytes: {}", answer["file"]),
        Err(e) => assert!(e.to_string().contains("out_of_memory"), "refused for the memory, in words: {e}"),
    }
}

/// The control: with the whole budget, the same file opens.
#[test]
fn the_same_odg_opens_with_the_whole_budget() {
    let bytes = heavy_styles();
    let (dir, budget) = (Dir::new(), Budget::private());
    let path = dir.write("heavy.odg", &bytes);
    let mut s = Session::with_budget(budget);
    s.execute("file.open", &json!({"path": path})).unwrap_or_else(|e| panic!("the drawing opens: {e}"));
    assert!(s.document().is_some());
}
