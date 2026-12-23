//! Kani proofs of two functions of `model.rs`: the place of a typed child among the unknown nodes the model writer weaves back (`typed_place`), and the format a
//! picture's first bytes say (`picture_by_bytes`). `from_model.rs` declares them and they reach the functions as `super::model`. Run with `cargo xtask kani`
//! (`docs/proofs.md`, "Run them").

use diacraft_doc::{Passthrough, Placed, RawNode};

use super::model::{picture_by_bytes, typed_place};

/// `typed_place`, for three unknown nodes that followed **any** numbers of typed children and **any** typed child: its place is its own number and one more for
/// each unknown node that followed no more typed children than it, which is where `diacraft_sheetxml::build::weave` puts it (its documentation; the tests hold the
/// two to each other on real pages); so the places of two children are in their order and never one (each child is past the one before it, and no further than the unknown
/// nodes that stand between), and nothing wraps, at the largest number too.
///
/// **Not proved: the place against `weave` itself.** A harness that weaves three typed children and one unknown node and looks the child up at its place ran past 180 s, and
/// one of two unknown nodes past 300 s: what is left of the nodes `weave` did not take is dropped, a count the solver does not know, and the drop of a node, which holds
/// nodes, is unrolled at every level to the bound.
#[kani::proof]
#[kani::unwind(5)]
fn the_places_of_the_typed_children_are_in_their_order_and_never_shared() {
    let afters: [u32; 3] = kani::any();
    let passthrough =
        Passthrough::from_nodes(afters.iter().map(|after| Placed { after: *after, node: RawNode::Text(std::sync::Arc::from("")) }).collect());
    let at: usize = kani::any();
    let place = typed_place(&passthrough, at);
    let before = afters.iter().filter(|after| (**after as usize) <= at).count();
    assert!(place == at.saturating_add(before));
    if let Some(next) = at.checked_add(1) {
        let then = typed_place(&passthrough, next);
        assert!(then > place || place == usize::MAX);
        assert!(then <= place.saturating_add(1 + 3));
    }
    std::mem::forget(passthrough);
    kani::cover!(at.checked_add(3) == Some(place), "every unknown node before the child");
    kani::cover!(at == usize::MAX, "the largest place");
}

/// `write::model::picture_by_bytes` for **every** bytes of up to 44: a picture exactly for the first bytes of the six formats a drawing draws (PNG's `89 'PNG'`, JPEG's
/// `FF D8 FF`, GIF's `'GIF8'`, BMP's `'BM'`, TIFF's `'II' 2A 00` or `'MM' 00 2A`, and EMF's record 1 with `' EMF'` at 40), with the extension and the content type of that format; and
/// no picture for any other bytes, the empty ones and an EMF's first record that is cut short included.
#[kani::proof]
#[kani::unwind(13)] // the content types compared, up to 11 bytes
fn the_first_bytes_of_a_picture_say_its_format_exactly_for_the_six_a_drawing_draws() {
    let buf: [u8; 44] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 44);
    let bytes = buf.get(..len).unwrap_or(&[]);
    let starts = |sig: &[u8]| len >= sig.len() && buf[..sig.len()] == *sig;
    let want = if starts(&[0x89, b'P', b'N', b'G']) {
        Some((".png", "image/png"))
    } else if starts(&[0xFF, 0xD8, 0xFF]) {
        Some((".jpeg", "image/jpeg"))
    } else if starts(b"GIF8") {
        Some((".gif", "image/gif"))
    } else if starts(b"BM") {
        Some((".bmp", "image/bmp"))
    } else if starts(&[b'I', b'I', 0x2A, 0x00]) || starts(&[b'M', b'M', 0x00, 0x2A]) {
        Some((".tiff", "image/tiff"))
    } else if starts(&[1, 0, 0, 0]) && len >= 44 && buf[40..44] == *b" EMF" {
        Some((".emf", "image/x-emf"))
    } else {
        None
    };
    let got = picture_by_bytes(bytes);
    assert!(got == want);
    kani::cover!(got == Some((".emf", "image/x-emf")), "an EMF");
    kani::cover!(got.is_none() & starts(&[1, 0, 0, 0]), "an EMF's first record cut short, or of another signature");
}
