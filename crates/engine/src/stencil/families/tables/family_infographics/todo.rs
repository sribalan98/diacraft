//! The to-do lists (S-R4, S-R7): tasks of a check box and a text, and task lists that arrive holding seven.
//!
//! The rules are the spec's (M4, M18: a task's words are DiaCraft's short hint, [`HINT`], E1, and typing goes to them), (Mark
//! Done and Mark Pending, each shown only while it can act), (M12: a list structure of `draw/container`, which a drop by a person or a
//! program fills in its one undo step, and which takes more through `container.add_member`), (M11) and (h087).

use diacraft_doc::{Cell, CellAddr, RowKey};

use super::kit::{self, GROUP, Look};
use crate::draw::actions::{Behaviour, Literal, Local};
use crate::stencil::family_general::figure::{Facts, Pen, f, h};
use crate::stencil::hooks::todo::{CHANGE_BULLETS, HEADING, MARGIN};
use crate::stencil::meta::ActionRow;

/// The words of a task on drop.
pub(super) const HINT: &str = "Task";

/// A task's two items.
pub(crate) static TASK_ACTIONS: [ActionRow; 2] = [
    ActionRow::new("MarkDone", "Mark Done")
        .hidden_when("User.Checked")
        .does(Behaviour::Choose { cell: Local::User("Checked"), value: Literal::Bool(true) }),
    ActionRow::new("MarkPending", "Mark Pending")
        .hidden_when("NOT(User.Checked)")
        .does(Behaviour::Choose { cell: Local::User("Checked"), value: Literal::Bool(false) }),
];

/// A list's item.
pub(crate) static LIST_ACTIONS: [ActionRow; 1] = [ActionRow::new("ChangeBulletStyle", "Change Bullet Style").does(Behaviour::Run(CHANGE_BULLETS))];

/// Draws a task or a list.
pub(super) fn draw(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    if facts.id.contains("task-list") {
        return list(facts, pen, look);
    }
    look.no_words_member = true;
    look.locked = false;
    let square = crate::stencil::family_business_visual::kit::rect(0.0, 0.0, 1.0, 1.0).open().hidden_when(format!("{GROUP}!User.BulletType=1"));
    let circle = crate::stencil::family_business_visual::kit::oval(0.0, 0.0, 1.0, 1.0).open().hidden_when(format!("{GROUP}!User.BulletType<>1"));
    let box_member = kit::part("Check box", (0.022, 0.2, 0.111, 0.8), vec![square, circle])
        .cell("LineColor", Cell::with_formula(&kit::highlight(), None))
        .cell("LineWeight", kit::points(0.75));
    pen.member(box_member);
    let tick = crate::stencil::family_business_visual::kit::polyline(&[(0.1, 0.55), (0.4, 0.2), (0.95, 0.95)])
        .hidden_when(format!("NOT({GROUP}!User.Checked)"));
    let tick_member = kit::part("Tick", (0.022, 0.2, 0.111, 0.8), vec![tick])
        .cell("LineColor", Cell::with_formula(&kit::highlight(), None))
        .cell("LineWeight", kit::points(1.5));
    pen.member(tick_member);
    // The words: struck through and grey when the task is done.
    let words = kit::words(kit::part("Text", (0.15, 0.0, 1.0, 1.0), vec![kit::unpainted()]), HINT, look.text_pt);
    for (addr, cell) in words_cells() {
        look.member_cells.push((pen.members.len(), addr, cell));
    }
    pen.member(words);
}

/// The cells of a task's words member the finisher writes: the strike-through and the colour that follow `User.Checked`, and the left alignment.
fn words_cells() -> [(CellAddr, Cell); 3] {
    [
        (CellAddr::in_row("Character", None, RowKey::Ix(0), "Strikethru"), Cell::with_formula(&format!("{GROUP}!User.Checked"), None)),
        (
            CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"),
            Cell::with_formula(&format!("IF({GROUP}!User.Checked,RGB(128,128,128),THEMEVAL(\"TextColor\",RGB(0,0,0)))"), None),
        ),
        (CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), kit::number(0.0)),
    ]
}

/// A list: its heading at the top, in a tinted band for Task List 4, and ruled lines under its places for Task List 3.
fn list(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    let heading = match facts.id {
        "todo-list.task-list-2" => "Week 1",
        "todo-list.task-list-3" => "Month",
        "todo-list.task-list-4" => "Year 2022",
        _ => "Day",
    };
    let (_, tall) = facts.metric_inches();
    let band = kit::tidy(1.0 - HEADING / tall);
    if facts.id == "todo-list.task-list-3" {
        let lines: Vec<_> = (1..=7)
            .map(|k| {
                let y = kit::tidy(band - f64::from(k) * (band - MARGIN / tall) / 7.0);
                crate::stencil::family_business_visual::kit::polyline(&[(0.0, y), (1.0, y)])
            })
            .collect();
        pen.member(kit::part("Rules", (0.0, 0.0, 1.0, 1.0), lines).cell("LineColor", Cell::with_formula(&kit::light(), None)));
    }
    let fill = if facts.id == "todo-list.task-list-4" { vec![kit::rect(0.0, 0.0, 1.0, 1.0)] } else { vec![kit::unpainted()] };
    let member = kit::part("Heading", (0.0, band, 1.0, 1.0), fill);
    let member = if facts.id == "todo-list.task-list-4" { kit::filled(member, &kit::light()) } else { member };
    look.words = None;
    pen.member(kit::words(member, heading, look.text_pt));
    look.no_words_member = true;
    look.locked = false;
    // The resize handle at the middle of the right edge.
    pen.handle_at(0, f("Width"), h(0.5));
}
