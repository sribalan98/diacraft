//! The declared shortcut-menu effects of the dropped figures: each shown row runs from the menu and each hidden row is refused.

use serde_json::json;

use crate::Session;
use crate::draw::actions::{Behaviour, Dialog, Literal, Local};
use crate::stencil::ActionRow;
use crate::stencil::look::Flag;

use super::{STENCIL_OF, drop_in, facts_of, formulas, held, id_of, menu_item, mine, page, run, session};
use crate::stencil::family_general::figure::Facts;
use crate::stencil::{find_master_in, find_stencil};

/// The rows the catalogue declares, the rows the menu hides, and what differed.
pub(super) struct Checked {
    pub(super) declared: usize,
    pub(super) hidden: usize,
    pub(super) bad: Vec<String>,
}

/// Checks every declared effect of every figure of the batch from its shortcut menu.
pub(super) fn every_declared_effect() -> Checked {
    let mut checked = Checked { declared: 0, hidden: 0, bad: Vec::new() };
    for (family, stencil, _) in STENCIL_OF {
        for f in facts_of(family).iter().filter(|f| mine(f)) {
            check_figure(stencil, f, &mut checked);
        }
    }
    checked
}

/// Checks the declared rows of one figure dropped from `stencil`.
fn check_figure(stencil: &str, f: &'static Facts, checked: &mut Checked) {
    let spec = find_master_in(find_stencil(stencil).unwrap(), f.id).unwrap();
    let rows = spec.catalog().map_or(&[][..], |c| c.actions);
    if rows.iter().all(|r| r.does.is_none()) {
        return;
    }
    let read = formulas(f);
    let mut s = session();
    let id = id_of(&drop_in(&mut s, stencil, f.name, 4.0, 4.0));
    let page = page(&s);
    for row in rows {
        check_row(&mut s, id, page, f, &read, row, checked);
    }
}

/// Checks one declared row of the dropped figure `id` on `page`: a hidden row is refused, a shown row runs its effect.
fn check_row(s: &mut Session, id: u32, page: u32, f: &Facts, read: &[String], row: &ActionRow, checked: &mut Checked) {
    let Some(does) = row.does else { return };
    checked.declared += 1;
    let said = format!("{} {}", f.id, row.menu);
    if !matches!(row.invisible, Flag::Off) {
        let refused = s.execute("shape.run_action", &json!({"id": id, "page": page, "row": row.row})).map(|answer| answer.to_string());
        if !refused.as_ref().is_err_and(|e| e.to_string().contains("is not on the shape's menu")) {
            checked.bad.push(format!("{said}: a hidden row answers {refused:?}"));
        }
        checked.hidden += 1;
        return;
    }
    let Some(item) = menu_item(s, id, row.row) else {
        checked.bad.push(format!("{said}: not on the menu"));
        return;
    };
    if item["enabled"] != true {
        checked.bad.push(format!("{said}: {}", item["why"]));
        return;
    }
    let name = match does {
        Behaviour::Choose { cell: Local::User(name), .. }
        | Behaviour::Toggle { cell: Local::User(name) }
        | Behaviour::Step { cell: Local::User(name), .. } => name,
        Behaviour::Open(Dialog::ShapeData(fields)) => {
            let revision = s.revision();
            let answer = run(s, "shape.run_action", json!({"id": id, "page": page, "row": row.row}));
            if answer["opens"] != "ask_shape_data" || answer["rows"] != json!(fields) || s.revision() != revision {
                checked.bad.push(format!("{said}: {answer}"));
            }
            return;
        }
        other => {
            checked.bad.push(format!("{said}: {other:?}"));
            return;
        }
    };
    if !read.iter().any(|formula| formula.contains(&format!("User.{name}"))) {
        checked.bad.push(format!("{said}: no formula reads User.{name}"));
    }
    let before = held(s, id, name);
    let was_ticked = item["checked"] == true;
    let answer = run(s, "shape.run_action", json!({"id": id, "page": page, "row": row.row}));
    let after = held(s, id, name);
    let changed = (after - before).abs() > 1e-9;
    if answer["changed"] != changed {
        checked.bad.push(format!("{said}: {name} {before} to {after}, answered {answer}"));
    }
    let ticked = menu_item(s, id, row.row).is_some_and(|item| item["checked"] == true);
    let (want, tick) = match does {
        Behaviour::Choose { value: Literal::Bool(on), .. } => (Some(f64::from(u8::from(on))), Some(true)),
        Behaviour::Choose { value: Literal::Number(n), .. } => (Some(n), Some(true)),
        // A tick says the option is on, which for some items is the cell being off: it turns over with the cell.
        Behaviour::Toggle { .. } => (Some(1.0 - before), Some(!was_ticked)),
        _ => (None, None),
    };
    if want.is_some_and(|want| (after - want).abs() > 1e-9) || tick.is_some_and(|tick| tick != ticked) {
        checked.bad.push(format!("{said}: {name} {before} to {after}, ticked {ticked}"));
    }
    if changed {
        run(s, "edit.undo", json!({}));
        if (held(s, id, name) - before).abs() > 1e-9 {
            checked.bad.push(format!("{said}: undo leaves {name} changed"));
        }
        run(s, "edit.redo", json!({}));
    }
}
