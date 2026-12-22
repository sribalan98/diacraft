//! Kani harnesses for the list behind a document's pages, masters, styles and members ([`SharedVec`]): after one operation it reads as the plain list the operation makes, its layout
//! is the canonical one, the older list it was cloned from reads as before, and the chunks the operation does not write to are the older list's own.
//!
//! The elements are any bytes. Reading, changing in place and pushing are proved on the lists at the edge of a chunk, up to [`LONG`] elements (a full chunk and one more).
//!
//! [`SharedVec::insert`] and [`SharedVec::remove`] are proved in two halves, as the solver does not finish the whole, even on a list of one element. The first half is what
//! `SharedVec::rebuild_from` does for them ([`rebuild_law`]): it hands the elements from the place's chunk on to the edit, and the list then reads as what the edit leaves. The second is
//! what they ask of it, over a plain model of that first half, at any place of a list of three. The first half holds for the lists its harnesses name, with at most three elements to
//! gather and four to put back: a longer tail, and one put back as more than one chunk, are left to the list's unit tests and to the harness of [`SharedVec::from_vec`], which cuts the
//! chunks by the same code.

use std::mem::forget;
use std::sync::Arc;

use super::{CHUNK, OutOfRange, SharedVec};

/// One harness of [`push_law`] for each length: none, one, one short of a chunk, a chunk, and a chunk and one.
macro_rules! pushes {
    ($($harness:ident => $elements:expr;)*) => {$(
        #[kani::proof]
        #[kani::unwind(70)]
        fn $harness() {
            push_law::<{ $elements }>();
        }
    )*};
}

pushes! {
    a_push_on_an_empty_list_makes_its_first_chunk => 0;
    a_push_on_one_element_adds_the_second => 1;
    a_push_on_a_chunk_one_short_fills_it => CHUNK - 1;
    a_push_on_a_full_chunk_opens_the_next_and_copies_none => CHUNK;
    a_push_past_a_full_chunk_leaves_it_shared => LONG;
}

/// One harness of [`past_the_end_law`] for each length.
macro_rules! past_the_end {
    ($($harness:ident => $elements:expr;)*) => {$(
        #[kani::proof]
        #[kani::unwind(70)]
        #[kani::stub(SharedVec::rebuild_from, SharedVec::never_rebuilt)]
        fn $harness() {
            past_the_end_law::<{ $elements }>();
        }
    )*};
}

past_the_end! {
    no_place_of_an_empty_list_is_changed_or_taken_out => 0;
    a_place_past_a_chunk_and_one_is_refused_and_copies_nothing => LONG;
}

/// A full chunk and one element of the next.
const LONG: usize = CHUNK + 1;

impl<T: Clone> SharedVec<T> {
    /// `SharedVec::rebuild_from` as [`rebuild_law`] has it, of a list of one chunk.
    #[expect(dead_code, reason = "the stub's stand-in for `SharedVec::rebuild_from`: only `kani::stub` names it")]
    fn rebuilt_plainly(&mut self, at: usize, edit: impl FnOnce(&mut Vec<T>, usize)) {
        assert!(self.chunk_count() == 1, "the model is of one chunk");
        let mut tail = self.chunks()[0].to_vec();
        edit(&mut tail, at);
        self.top = Some(Arc::new(vec![Arc::new(tail)]));
    }
}

impl<T: Clone> SharedVec<T> {
    /// [`SharedVec::rebuild_from`] where no list may be rebuilt.
    #[expect(dead_code, reason = "the stub's stand-in for `SharedVec::rebuild_from`: only `kani::stub` names it")]
    fn never_rebuilt(&mut self, _: usize, _: impl FnOnce(&mut Vec<T>, usize)) {
        assert!(false, "a place past the end rebuilds nothing");
    }
}

/// The layout is the canonical one: as many chunks as the elements need, each full but the last, which holds one at least.
fn assert_canonical(list: &SharedVec<u8>) {
    let chunks = list.chunks();
    assert!(chunks.len() == list.len().div_ceil(CHUNK));
    let mut left = list.len();
    for chunk in chunks {
        assert!(chunk.len() == left.min(CHUNK));
        left -= chunk.len();
    }
    assert!(left == 0);
}

/// Whether the two lists hold the very same chunk at `at`.
fn same_chunk(a: &SharedVec<u8>, b: &SharedVec<u8>, at: usize) -> bool {
    match (a.chunks().get(at), b.chunks().get(at)) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

/// [`SharedVec::from_vec`] and [`SharedVec::get`], for **every** [`LONG`] bytes and **every** place: the list reads as the bytes, and past the end there is nothing.
#[kani::proof]
#[kani::unwind(70)]
fn a_list_reads_as_its_elements_at_every_place_and_as_nothing_past_the_end() {
    let elements: [u8; LONG] = kani::any();
    let list = SharedVec::from_vec(elements.to_vec());
    assert!(list.len() == LONG);
    assert_canonical(&list);
    let at: usize = kani::any();
    let got = list.get(at).copied();
    assert!(got == elements.get(at).copied());
    kani::cover!(at == CHUNK, "the first place of the second chunk");
    kani::cover!(got.is_none() & (at == usize::MAX), "the largest place is past the end");
}

/// The list `after` an element of `before` at `at` was made `item` (or was not, past the end): it reads as the elements with that one replaced, `before` reads as it did, the chunk
/// of the place is copied and the other is still shared; past the end nothing is copied.
fn assert_replaced(elements: &[u8; LONG], before: &SharedVec<u8>, after: &SharedVec<u8>, at: usize, item: u8) {
    assert!(after.len() == LONG);
    assert_canonical(after);
    let place: usize = kani::any();
    let was = elements.get(place).copied();
    assert!(before.get(place).copied() == was);
    assert!(after.get(place).copied() == if place == at && at < LONG { Some(item) } else { was });
    if at < LONG {
        assert!(same_chunk(before, after, 0) == (at >= CHUNK));
        assert!(same_chunk(before, after, 1) == (at < CHUNK));
    } else {
        assert!(after.is_same_list_as(before));
    }
}

/// [`SharedVec::get_mut`], for **every** [`LONG`] bytes, every place and every byte written there: see [`assert_replaced`].
#[kani::proof]
#[kani::unwind(70)]
fn an_element_changed_in_place_changes_that_one_and_copies_its_chunk_only() {
    let elements: [u8; LONG] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let (at, item): (usize, u8) = (kani::any(), kani::any());
    let found = after.get_mut(at);
    assert!(found.as_deref().copied() == elements.get(at).copied());
    if let Some(slot) = found {
        *slot = item;
    }
    assert_replaced(&elements, &before, &after, at, item);
    kani::cover!(at == CHUNK, "a place in the second chunk");
    kani::cover!(at < CHUNK, "a place in the first chunk");
    kani::cover!(at >= LONG, "a place past the end");
}

/// [`SharedVec::set`], for **every** [`LONG`] bytes, every place and every byte put there: the old byte is given back, or [`OutOfRange`] past the end; see [`assert_replaced`].
#[kani::proof]
#[kani::unwind(70)]
fn an_element_set_gives_the_old_one_back_and_copies_its_chunk_only() {
    let elements: [u8; LONG] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let (at, item): (usize, u8) = (kani::any(), kani::any());
    let old = after.set(at, item);
    assert!(old == elements.get(at).copied().ok_or(OutOfRange));
    assert_replaced(&elements, &before, &after, at, item);
    kani::cover!(at == CHUNK, "a place in the second chunk");
    kani::cover!(at < CHUNK, "a place in the first chunk");
    kani::cover!(old.is_err(), "a place past the end");
}

/// [`SharedVec::push`] on **every** `N` bytes of every byte: the list reads as the bytes and then that one, the older list as before, and every chunk that was full is still shared.
fn push_law<const N: usize>() {
    let elements: [u8; N] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let item: u8 = kani::any();
    after.push(item);
    assert!(after.len() == N + 1);
    assert_canonical(&after);
    let place: usize = kani::any();
    let was = elements.get(place).copied();
    assert!(before.len() == N && before.get(place).copied() == was);
    assert!(after.get(place).copied() == if place == N { Some(item) } else { was });
    assert!(after.shared_chunks_with(&before) == N / CHUNK);
    kani::cover!(place == N, "the place of the byte pushed");
    kani::cover!(place > N, "a place past the end");
}

/// [`SharedVec::insert`] of every byte in an empty list, at its only place: the list reads as that byte, and the older list is still empty.
#[kani::proof]
#[kani::unwind(7)]
fn an_element_put_in_an_empty_list_is_its_only_one() {
    let before = SharedVec::new();
    let mut after = before.clone();
    let (item, place): (u8, usize) = (kani::any(), kani::any());
    assert!(after.insert(0, item) == Ok(()));
    assert!(after.len() == 1);
    assert_canonical(&after);
    assert!(after.get(place).copied() == if place == 0 { Some(item) } else { None });
    assert!(before.is_empty() && before.get(place).is_none());
    kani::cover!(place == 0, "the place of the byte put in");
    kani::cover!(place > 0, "a place past the end");
}

/// `SharedVec::rebuild_from` of the list `before` at `at`, a place of the chunk numbered `first`, whose elements from that chunk on are `given`: the edit is handed those and the
/// place among them, and once it leaves **any** `M` bytes the list reads as them from that chunk on, and a chunk before it is still shared. The lists are forgotten, not dropped: the
/// solver would walk every chunk's drop.
fn rebuild_law<const M: usize>(before: SharedVec<u8>, at: usize, first: usize, given: &[u8]) {
    let left: [u8; M] = kani::any();
    let start = first * CHUNK;
    let mut after = before.clone();
    after.rebuild_from(at, |tail, offset| {
        assert!(offset == at - start);
        assert!(tail.len() == given.len());
        for (held, byte) in tail.iter().zip(given) {
            assert!(held == byte);
        }
        *tail = left.to_vec();
    });
    assert!(after.chunk_count() == first + M.div_ceil(CHUNK));
    assert!(first == 0 || same_chunk(&before, &after, 0));
    for (place, byte) in left.iter().enumerate() {
        assert!(after.get(start + place) == Some(byte));
    }
    assert!(after.get(start + M).is_none());
    kani::cover!(after.chunk_count() == first + M.div_ceil(CHUNK), "the list is rebuilt");
    forget((before, after));
}

/// The list of these two chunks of bytes.
fn of_two_chunks(one: &[u8], two: &[u8]) -> SharedVec<u8> {
    SharedVec { top: Some(Arc::new(vec![Arc::new(one.to_vec()), Arc::new(two.to_vec())])), len: one.len() + two.len() }
}

/// Three bytes in one chunk, and an edit that leaves one more.
#[kani::proof]
#[kani::unwind(6)]
fn a_chunk_is_handed_to_an_edit_and_rebuilt_with_one_more() {
    let elements: [u8; 3] = kani::any();
    rebuild_law::<4>(SharedVec::from_vec(elements.to_vec()), 1, 0, &elements);
}

/// Three bytes in one chunk, and an edit that leaves one less.
#[kani::proof]
#[kani::unwind(6)]
fn a_chunk_is_handed_to_an_edit_and_rebuilt_with_one_less() {
    let elements: [u8; 3] = kani::any();
    rebuild_law::<2>(SharedVec::from_vec(elements.to_vec()), 1, 0, &elements);
}

/// Three bytes in two chunks: they are gathered in order. The first chunk is not full, as only a short one is within the solver's reach; the gathering does not read how full a chunk is.
#[kani::proof]
#[kani::unwind(6)]
fn the_chunks_from_a_place_on_are_handed_to_an_edit_in_order() {
    let elements: [u8; 3] = kani::any();
    rebuild_law::<2>(of_two_chunks(&elements[..2], &elements[2..]), 1, 0, &elements);
}

/// A full chunk and one byte, and an edit of the second chunk that leaves one more: the first chunk is neither handed to it nor copied.
#[kani::proof]
#[kani::unwind(6)]
fn the_second_chunk_is_rebuilt_with_one_more_and_the_first_is_still_shared() {
    let elements: [u8; LONG] = kani::any();
    rebuild_law::<2>(of_two_chunks(&elements[..CHUNK], &elements[CHUNK..]), CHUNK, 1, &elements[CHUNK..]);
}

/// A full chunk and one byte, and an edit of the second chunk that leaves nothing: the second chunk is gone and the first is still shared.
#[kani::proof]
#[kani::unwind(6)]
fn the_second_chunk_is_gone_once_an_edit_leaves_nothing_and_the_first_is_still_shared() {
    let elements: [u8; LONG] = kani::any();
    rebuild_law::<0>(of_two_chunks(&elements[..CHUNK], &elements[CHUNK..]), CHUNK, 1, &elements[CHUNK..]);
}

/// The byte at `place` of `elements` with `item` put in at `at`.
fn with_one_in(elements: &[u8], at: usize, item: u8, place: usize) -> Option<u8> {
    match place.checked_sub(1) {
        _ if place < at => elements.get(place).copied(),
        Some(one_down) if place > at => elements.get(one_down).copied(),
        _ => Some(item),
    }
}

/// The byte at `place` of `elements` with the one at `at` taken out.
fn with_one_out(elements: &[u8], at: usize, place: usize) -> Option<u8> {
    if place < at { elements.get(place).copied() } else { elements.get(place.checked_add(1)?).copied() }
}

/// [`SharedVec::insert`] of every byte at **every** place of **every** three bytes, its end among them: the list reads as the bytes with that one put in, and the older list as before.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(SharedVec::rebuild_from, SharedVec::rebuilt_plainly)]
fn an_element_put_in_at_any_place_moves_the_ones_from_there_on_up() {
    let elements: [u8; 3] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let (at, item): (usize, u8) = (kani::any(), kani::any());
    kani::assume(at <= 3);
    assert!(after.insert(at, item) == Ok(()));
    assert!(after.len() == 4);
    assert_canonical(&after);
    for place in 0..=4 {
        assert!(after.get(place).copied() == if place < 4 { with_one_in(&elements, at, item, place) } else { None });
        assert!(before.get(place) == elements.get(place));
    }
    kani::cover!(at == 0, "before the first");
    kani::cover!(at == 3, "after the last");
    forget((before, after));
}

/// [`SharedVec::remove`] at **every** place of **every** three bytes: the byte there is given back, the list reads as the bytes without it, and the older list as before.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(SharedVec::rebuild_from, SharedVec::rebuilt_plainly)]
fn an_element_taken_out_at_any_place_moves_the_ones_after_it_down() {
    let elements: [u8; 3] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let at: usize = kani::any();
    kani::assume(at < 3);
    assert!(after.remove(at) == elements.get(at).copied());
    assert!(after.len() == 2);
    assert_canonical(&after);
    for place in 0..=3 {
        assert!(after.get(place).copied() == with_one_out(&elements, at, place));
        assert!(before.get(place) == elements.get(place));
    }
    kani::cover!(at == 0, "the first");
    kani::cover!(at == 2, "the last");
    forget((before, after));
}

/// Every operation at **every** place past the end of **every** `N` bytes: nothing to change, nothing given back, an insert refused, and the list still the very list it was
/// cloned from. [`SharedVec::rebuild_from`] is stubbed by a failure, so no such place reaches it.
fn past_the_end_law<const N: usize>() {
    let elements: [u8; N] = kani::any();
    let before = SharedVec::from_vec(elements.to_vec());
    let mut after = before.clone();
    let (at, item): (usize, u8) = (kani::any(), kani::any());
    kani::assume(at >= N);
    assert!(after.get(at).is_none());
    assert!(after.get_mut(at).is_none());
    assert!(after.set(at, item) == Err(OutOfRange));
    assert!(after.remove(at).is_none());
    if at > N {
        assert!(after.insert(at, item) == Err(OutOfRange));
    }
    assert!(after.len() == N && after.is_same_list_as(&before));
    kani::cover!(at == N, "the place just past the end");
    kani::cover!(at == usize::MAX, "the largest place");
}
