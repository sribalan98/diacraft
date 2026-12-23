//! Faults a test asks for on its own thread: the collision of tab-stop hashes, the refused reads and edits, and the attributes the editor writes.

use std::borrow::Cow;
use std::cell::Cell;

thread_local! {
    /// Every list of tab stops hashes to 0, so that lists found by the same hash are told apart by comparing them alone.
    static COLLIDE: Cell<bool> = const { Cell::new(false) };
    /// The next read of a first pass, for the formatting it wrote, gives nothing on the calling test's thread, as a file too large to read beside the save does.
    static REFUSE_NEXT_FORMATS: Cell<bool> = const { Cell::new(false) };
    /// Refuse one edit admission on the calling test's thread without exhausting the allocator.
    static REFUSE_NEXT_EDIT: Cell<bool> = const { Cell::new(false) };
    static INJECTED: Cell<Fault> = const { Cell::new(Fault::Off) };
    /// The attribute of DiaCraft's data that a new shape is written without, though the save counts it among what the shape carries.
    static LOST: Cell<Option<&'static str>> = const { Cell::new(None) };
}

/// A fault a test injects into what the editor writes, to show that the check of the bytes made catches it: a value the
/// reader refuses, or an attribute written twice. Nothing of it is in a build that ships.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    Off,
    /// Every value written is `garbled`, which no parser of the reader's reads.
    Unreadable,
    /// Every attribute written is written again after it, under the same name.
    Repeated,
    /// The declaration of a prefix of the writer's own, made on a tag for a namespace the place does not bind, is written twice.
    DeclaredTwice,
}

/// Makes every list of tab stops hash to 0 on this thread, or stops it.
pub(crate) fn arm_collide(armed: bool) {
    COLLIDE.with(|collide| collide.set(armed));
}

/// Whether every list of tab stops hashes to 0 on this thread.
pub(crate) fn collide() -> bool {
    COLLIDE.with(Cell::get)
}

/// Arms or disarms the refusal of the next read of a first pass on this thread.
pub(crate) fn arm_refuse_next_formats(armed: bool) {
    REFUSE_NEXT_FORMATS.with(|refuse| refuse.set(armed));
}

/// Whether the next read of a first pass is refused on this thread; it takes the arming away.
pub(crate) fn refuse_next_formats() -> bool {
    REFUSE_NEXT_FORMATS.with(|refuse| refuse.replace(false))
}

/// Arms or disarms the refusal of the next edit admission on this thread.
pub(crate) fn arm_refuse_next_edit(armed: bool) {
    REFUSE_NEXT_EDIT.with(|refuse| refuse.set(armed));
}

/// Whether the next edit admission is refused on this thread; it takes the arming away.
pub(crate) fn refuse_next_edit() -> bool {
    REFUSE_NEXT_EDIT.with(|refuse| refuse.replace(false))
}

/// Whether the next edit admission is refused on this thread, with the arming left as it is.
pub(crate) fn edit_refused() -> bool {
    REFUSE_NEXT_EDIT.with(Cell::get)
}

/// Arms the fault injected into the attributes the editor writes; `Fault::Off` takes it away.
pub(crate) fn arm_fault(fault: Fault) {
    INJECTED.with(|injected| injected.set(fault));
}

/// The text to write in place of `text` under the fault now injected.
pub(crate) fn text(text: &str) -> Cow<'_, str> {
    if INJECTED.with(Cell::get) == Fault::Unreadable { Cow::Owned("garbled".to_owned()) } else { Cow::Borrowed(text) }
}

/// Whether every attribute written is written again after it.
pub(crate) fn repeated() -> bool {
    INJECTED.with(Cell::get) == Fault::Repeated
}

/// Whether the declaration of a prefix of the writer's own is written twice.
pub(crate) fn declared_twice() -> bool {
    INJECTED.with(Cell::get) == Fault::DeclaredTwice
}

/// Makes each new shape written on this thread lose the attribute `name` of DiaCraft's data, or stops it.
pub(crate) fn arm_lost(name: Option<&'static str>) {
    LOST.with(|lost| lost.set(name));
}

/// The attributes of DiaCraft's data without the one now lost.
pub(crate) fn without_lost(mut attrs: Vec<(String, String)>) -> Vec<(String, String)> {
    if let Some(name) = LOST.with(Cell::get) {
        attrs.retain(|(local, _)| local != name);
    }
    attrs
}
