//! The chained edit table and the whole list of edit tables.

use serde_json::json;

use super::{
    CONNECTS, DOC, DOCUMENT, DS, Edit, M1, MASTER5, MR5, Native, P1, P2, PAGE1, PAGES, PS1, R10, R11, R12, R13, R14, R40, SH11, SH14, SH40, ST3,
    STYLE3, add_row, add_section, at, cell_edits, delete_row, edit, row_edits, section_edits, set,
};

/// Several commands, one save; and an edit undone.
pub(super) fn chained_edits() -> Vec<Edit> {
    use Native::{Document, Master, Page};
    vec![
        edit("a chain: rows, cells, a delete and a section, one save", &[SH11], vec![at(P1, &[R11, R12, CONNECTS])], &[Page(0)], |s| {
            add_row(s, SH11, "Scratch", json!({"after": 1}));
            set(s, SH11, "Scratch.A2", "Width*2");
            add_row(s, SH11, "User", json!({"name": "Fee"}));
            set(s, SH11, "User.Fee", "Width*0.5");
            delete_row(s, SH11, "Prop", json!("Owner"));
            add_section(s, SH11, "Geometry");
            set(s, SH11, "Geometry3.X2", "Width");
            add_row(s, SH11, "Connections", json!({"after": 1}));
            set(s, SH11, "Height", "2");
        }),
        edit(
            "a chain over every part: a page, another page, the document, a style, a master and a group member",
            &[SH11, SH40, PAGE1, DOCUMENT, STYLE3, MASTER5, SH14],
            vec![at(P1, &[R11, R12, R10, R14, R13]), at(P2, &[R40]), at(PAGES, &[PS1]), at(DOC, &[DS, ST3]), at(M1, &[MR5])],
            &[Page(0), Page(1), Document, Master(0)],
            |s| {
                set(s, SH11, "Width", "Height*2");
                add_row(s, SH40, "Scratch", json!({"after": 1}));
                set(s, PAGE1, "PageHeight", "9");
                add_row(s, DOCUMENT, "User", json!({"name": "Fee"}));
                set(s, STYLE3, "LineWeight", "0.05");
                delete_row(s, MASTER5, "Scratch", json!(2));
                add_section(s, SH14, "Hyperlink");
                set(s, DOCUMENT, "User.Fee", "6");
            },
        ),
        edit("every command undone", &[SH11], vec![], &[], |s| {
            set(s, SH11, "Width", "4");
            add_row(s, SH11, "Scratch", json!({"after": 1}));
            delete_row(s, SH11, "Geometry1", json!(3));
            add_section(s, SH11, "Geometry");
            for _ in 0..4 {
                s.execute("edit.undo", &json!({})).unwrap();
            }
        }),
    ]
}

pub(super) fn all_edits() -> Vec<Edit> {
    let mut all = cell_edits();
    all.extend(row_edits());
    all.extend(section_edits());
    all.extend(chained_edits());
    all
}
