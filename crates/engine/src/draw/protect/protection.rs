//! The locks of the `Protection` section, as the Protection dialog sets them (`shape.protection`, `shape.protect`; a
//! person can set the Protection locks).
//!
//! * **The 25 locks**: each is a cell directly under the shape, `style-any` (the shape's own, its master's,
//!   the root style's, else 0). [`Lock::ALL`] lists them in the order of the dialog's boxes (the order), then the six that only the ShapeSheet sets in the reference
//!   (`LockCalcWH`, `LockCrop`, `LockCustProp`, `LockGroup`, `LockVariation`, `LockVtxEdit`): a program can set those too. `Lock::BOXED` is the dialog's 19.
//! * **When a lock is on**: when the value its formula works out to is not 0. A cell that holds an error reads 0: the reader's number.
//! * **What a write is.** A lock is written on the shape itself as the value 1 or 0, so that a 0 outranks a master's 1. A lock that already reads what is asked is not written, and a
//!   call that writes nothing is no undo step. A lock whose formula is guarded (`GUARD`, its own or one it inherits) is kept as it is and named in the answer; the others are
//!   written. Writing a lock is no edit a lock bars (the locks guard the shape, not themselves).

mod shape_locks;

pub(crate) use shape_locks::ShapeLocks;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::scan;

/// One lock of the `Protection` section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lock {
    Width,
    Height,
    Aspect,
    MoveX,
    MoveY,
    Rotate,
    Begin,
    End,
    TextEdit,
    Format,
    Select,
    Delete,
    FromGroupFormat,
    Replace,
    ThemeColors,
    ThemeEffects,
    ThemeFonts,
    ThemeConnectors,
    ThemeIndex,
    CalcWH,
    Crop,
    CustProp,
    Group,
    Variation,
    VtxEdit,
}

/// A lock a call left as it was because its formula is guarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Guarded {
    pub id: u32,
    pub lock: Lock,
}

/// What a call of [`protect`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Protected {
    /// How many shapes had a lock written.
    pub changed: usize,
    /// The locks kept because their formulas are guarded, by shape in document order and by lock in [`Lock::ALL`]'s.
    pub guarded: Vec<Guarded>,
}

impl Lock {
    /// The 25, the dialog's boxes first in their order, then the six only the ShapeSheet sets in the reference.
    pub const ALL: [Lock; 25] = [
        Lock::Width,
        Lock::Height,
        Lock::Aspect,
        Lock::MoveX,
        Lock::MoveY,
        Lock::Rotate,
        Lock::Begin,
        Lock::End,
        Lock::TextEdit,
        Lock::Format,
        Lock::Select,
        Lock::Delete,
        Lock::FromGroupFormat,
        Lock::Replace,
        Lock::ThemeColors,
        Lock::ThemeEffects,
        Lock::ThemeFonts,
        Lock::ThemeConnectors,
        Lock::ThemeIndex,
        Lock::CalcWH,
        Lock::Crop,
        Lock::CustProp,
        Lock::Group,
        Lock::Variation,
        Lock::VtxEdit,
    ];

    /// How many of [`Lock::ALL`] have a box in the Protection dialog (19, with From replacement).
    pub const BOXES: usize = 19;

    /// The dialog's boxes, in their order.
    pub fn boxed() -> &'static [Lock] {
        Lock::ALL.get(..Lock::BOXES).unwrap_or(&Lock::ALL)
    }

    /// The cell that holds it.
    const fn cell(self) -> &'static str {
        match self {
            Lock::Width => "LockWidth",
            Lock::Height => "LockHeight",
            Lock::Aspect => "LockAspect",
            Lock::MoveX => "LockMoveX",
            Lock::MoveY => "LockMoveY",
            Lock::Rotate => "LockRotate",
            Lock::Begin => "LockBegin",
            Lock::End => "LockEnd",
            Lock::TextEdit => "LockTextEdit",
            Lock::Format => "LockFormat",
            Lock::Select => "LockSelect",
            Lock::Delete => "LockDelete",
            Lock::FromGroupFormat => "LockFromGroupFormat",
            Lock::Replace => "LockReplace",
            Lock::ThemeColors => "LockThemeColors",
            Lock::ThemeEffects => "LockThemeEffects",
            Lock::ThemeFonts => "LockThemeFonts",
            Lock::ThemeConnectors => "LockThemeConnectors",
            Lock::ThemeIndex => "LockThemeIndex",
            Lock::CalcWH => "LockCalcWH",
            Lock::Crop => "LockCrop",
            Lock::CustProp => "LockCustProp",
            Lock::Group => "LockGroup",
            Lock::Variation => "LockVariation",
            Lock::VtxEdit => "LockVtxEdit",
        }
    }

    /// The word a command takes for it.
    pub const fn word(self) -> &'static str {
        match self {
            Lock::Width => "width",
            Lock::Height => "height",
            Lock::Aspect => "aspect",
            Lock::MoveX => "move_x",
            Lock::MoveY => "move_y",
            Lock::Rotate => "rotate",
            Lock::Begin => "begin",
            Lock::End => "end",
            Lock::TextEdit => "text_edit",
            Lock::Format => "format",
            Lock::Select => "select",
            Lock::Delete => "delete",
            Lock::FromGroupFormat => "from_group_format",
            Lock::Replace => "replace",
            Lock::ThemeColors => "theme_colors",
            Lock::ThemeEffects => "theme_effects",
            Lock::ThemeFonts => "theme_fonts",
            Lock::ThemeConnectors => "theme_connectors",
            Lock::ThemeIndex => "theme_index",
            Lock::CalcWH => "calc_wh",
            Lock::Crop => "crop",
            Lock::CustProp => "cust_prop",
            Lock::Group => "group",
            Lock::Variation => "variation",
            Lock::VtxEdit => "vtx_edit",
        }
    }

    /// The caption of its box in the Protection dialog (the words, in DiaCraft's spelling), or what it locks for one that has no box.
    pub const fn label(self) -> &'static str {
        match self {
            Lock::Width => "Width",
            Lock::Height => "Height",
            Lock::Aspect => "Aspect ratio",
            Lock::MoveX => "X position",
            Lock::MoveY => "Y position",
            Lock::Rotate => "Rotation",
            Lock::Begin => "Begin point",
            Lock::End => "End point",
            Lock::TextEdit => "Text",
            Lock::Format => "Format",
            Lock::Select => "From selection",
            Lock::Delete => "From deletion",
            Lock::FromGroupFormat => "From group formatting",
            Lock::Replace => "From replacement",
            Lock::ThemeColors => "From theme colors",
            Lock::ThemeEffects => "From theme effects",
            Lock::ThemeFonts => "From theme fonts",
            Lock::ThemeConnectors => "From theme connectors",
            Lock::ThemeIndex => "From theme index",
            Lock::CalcWH => "Width and height recalculation",
            Lock::Crop => "Cropping",
            Lock::CustProp => "Shape data",
            Lock::Group => "Group editing",
            Lock::Variation => "Theme variant",
            Lock::VtxEdit => "Vertex editing",
        }
    }

    /// The lock a key names: its word, or its cell's name, exactly.
    pub(crate) fn from_key(key: &str) -> Option<Lock> {
        Lock::ALL.into_iter().find(|lock| lock.word() == key || lock.cell() == key)
    }
}

/// The locks of each shape of `ids` on page `page`, in the order asked (each once). A shape that is not on the page is an error.
pub(crate) fn shape_locks(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapeLocks>, Problem> {
    let wanted = scan::distinct(ids);
    let (_, found) = scan::named(doc, page, &wanted)?;
    let at: std::collections::HashMap<u32, ShapeRef> = found.into_iter().collect();
    let reader = Reader::new(doc);
    Ok(wanted
        .iter()
        .filter_map(|id| {
            let sheet = SheetRef::Shape(at.get(id)?.clone());
            Some(ShapeLocks { id: *id, on: Lock::ALL.map(|lock| is_on(&reader, &sheet, lock)) })
        })
        .collect())
}

/// Whether `lock` of `sheet` is on: its value, worked out, is not 0.
fn is_on(reader: &Reader<'_>, sheet: &SheetRef, lock: Lock) -> bool {
    let value = reader.number(sheet, lock.cell());
    value.is_finite() && value != 0.0
}

/// Sets each lock of `change` on the shapes `ids` of page `page`: written on the shape itself, as 1 or 0, where it does not read so already. All or nothing for a shape that is not
/// on the page or a write the document refuses; a guarded lock is kept and named.
pub(crate) fn protect(doc: &mut Document, page: u32, ids: &[u32], change: &[(Lock, bool)]) -> Result<Protected, Problem> {
    let (_, found) = scan::named(doc, page, ids)?;
    // Each write, with the shape it is for and its lock.
    let mut writes: Vec<(u32, Lock, SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            let sheet = SheetRef::Shape(at.clone());
            for (lock, on) in change {
                if is_on(&reader, &sheet, *lock) != *on {
                    let edit = CellEdit::Value(Value::from_text(if *on { "1" } else { "0" }));
                    writes.push((*id, *lock, sheet.clone(), CellWrite { addr: CellAddr::direct(lock.cell()), edit, origin: WriteOrigin::Drawing }));
                }
            }
        }
    }
    if writes.is_empty() {
        return Ok(Protected::default());
    }
    let tags: Vec<(u32, Lock)> = writes.iter().map(|(id, lock, _, _)| (*id, *lock)).collect();
    let outcomes = doc.write_batch(writes.into_iter().map(|(_, _, sheet, write)| (sheet, write)).collect())?;
    let mut out = Protected::default();
    let mut last_written: Option<u32> = None;
    for ((id, lock), outcome) in tags.into_iter().zip(outcomes) {
        match outcome {
            WriteOutcome::Written => {
                if last_written != Some(id) {
                    out.changed += 1;
                    last_written = Some(id);
                }
            }
            WriteOutcome::KeptGuarded | WriteOutcome::Skipped => out.guarded.push(Guarded { id, lock }),
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/protection/tests.rs"]
mod tests;
