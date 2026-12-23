//! Protection (M-PROTECT): of the behaviour keys (S-R21) five have a place in the model. `movable=0` gives `LockMoveX` and `LockMoveY` 1,
//! `resizable=0` `LockWidth` and `LockHeight`, `rotatable=0` `LockRotate`, `deletable=0` `LockDelete`, `editable=0` `LockTextEdit`, and `locked=1` gives all of them and `LockSelect`.
//! `aspect=fixed` keeps the shape's ratio when it is resized (S-R21), which `LockAspect` 1 says; `locked` does not include it.
//! The others (`cloneable`, `bendable`, `foldable`, `connectable` and the rest) are lost. A lock is written only when it is on, so a shape that is free has no protection cell.

use diacraft_doc::{Cell, Sheet};

use crate::style::{Key, Style};

/// The lock cells a style asks for, as the names of the cells.
pub(in crate::model) fn locks(style: &Style) -> Vec<&'static str> {
    let locked = style.flag(Key::Locked);
    let mut out = Vec::new();
    let on = |key: Key| locked || !style.flag(key);
    if on(Key::Movable) {
        out.extend(["LockMoveX", "LockMoveY"]);
    }
    if on(Key::Resizable) {
        out.extend(["LockWidth", "LockHeight"]);
    }
    if on(Key::Rotatable) {
        out.push("LockRotate");
    }
    if on(Key::Deletable) {
        out.push("LockDelete");
    }
    if on(Key::Editable) {
        out.push("LockTextEdit");
    }
    if locked {
        out.push("LockSelect");
    }
    if style.text(Key::Aspect) == Some("fixed") {
        out.push("LockAspect");
    }
    out
}

/// Writes the lock cells of a shape.
pub(in crate::model) fn write(sheet: &mut Sheet, style: &Style) {
    for name in locks(style) {
        sheet.cells.put(name, Cell::number(1.0));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/protect/tests.rs"]
mod tests;
