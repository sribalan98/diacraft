//! The Shape Data of the org chart masters (M10): a position's five fields (and the like), and the hidden Theme list of the team frame and the titles, whose items are
//! DiaCraft's own style names (M12, "Ours").

use crate::stencil::{FieldDef, FieldKind};

/// The five fields of a position, in the spec's order.
pub(crate) const FIELDS: [Field; 5] = [
    Field { row: "Department", label: "Department", value: "Department", prompt: "The department" },
    Field { row: "Telephone", label: "Telephone", value: "Telephone", prompt: "The telephone number" },
    Field { row: "Name", label: "Name", value: "Name", prompt: "The person's name" },
    Field { row: "Title", label: "Title", value: "Title", prompt: "The position's title" },
    Field { row: "Email", label: "E-Mail", value: "Email", prompt: "The e-mail address" },
];

/// The catalogue's account of a position's fields (their labels and prompts are keys of a translation table).
pub(super) static POSITION: [FieldDef; 5] = [def(&FIELDS[0]), def(&FIELDS[1]), def(&FIELDS[2]), def(&FIELDS[3]), def(&FIELDS[4])];

/// The items of the hidden Theme row: DiaCraft's own frame and title styles, which the reference's five names map to on import, in order.
pub(crate) const THEMES: &str = "Simple;Ruled;Boxed;Card;Soft";

/// The hidden Theme row of the team frame and the titles.
pub(super) static THEME: [FieldDef; 1] =
    [FieldDef { row: "Theme", label: "Theme", kind: FieldKind::FixedList(THEMES), value: "Simple", prompt: "The frame's or the title's style" }];

/// A row of a position's Shape Data: its row name, label, default and prompt (our words).
pub(crate) struct Field {
    pub row: &'static str,
    pub label: &'static str,
    pub value: &'static str,
    pub prompt: &'static str,
}

const fn def(f: &Field) -> FieldDef {
    FieldDef { row: f.row, label: f.label, kind: FieldKind::String, value: f.value, prompt: f.prompt }
}
