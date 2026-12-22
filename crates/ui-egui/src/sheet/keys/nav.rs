//! The browsing keys of the sheet: the moves and the actions.

use egui::Context;
use serde_json::json;

use super::super::edit::{Begin, Then};
use super::super::view::Sel;
use super::{Dir, Nav, corner, line_end, tab_step};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The moves: the arrows, Tab, Home and End, Ctrl+Home and Ctrl+End and the page keys. → whether the cell moved.
    pub(super) fn nav_moves(&mut self, active: usize, nav: &Nav) -> bool {
        let mut moved = false;
        for dir in &nav.dirs {
            self.sheet_move_selection(match dir {
                Dir::Up => Then::Up,
                Dir::Down => Then::Down,
                Dir::Left => Then::Left,
                Dir::Right => Then::Right,
            });
            moved = true;
        }
        if let Some(forward) = nav.tab {
            self.sheet_navigate(|view, doc, sel| match sel {
                Some(s) => tab_step(view, doc, s, forward),
                None => corner(view, doc, false),
            });
            moved = true;
        }
        if nav.home || nav.end {
            let last = nav.end;
            self.sheet_navigate(|view, doc, sel| sel.and_then(|s| line_end(view, doc, s, last)));
            moved = true;
        }
        if nav.ctrl_home || nav.ctrl_end {
            let last = nav.ctrl_end;
            self.sheet_navigate(|view, doc, _| corner(view, doc, last));
            moved = true;
        }
        if let Some(down) = nav.page {
            self.sheet_page(down);
            moved = true;
        }
        if let Some(right) = nav.ctrl_page
            && let Some(tab) = self.ui.sheet.tabs.get_mut(active)
        {
            let by = tab.page_w.max(1.0);
            tab.hscroll = (tab.hscroll + if right { by } else { -by }).max(0.0);
            moved = true;
        }
        moved
    }

    /// The actions: Enter and Space, the menu, the formula, F2, Delete, typing, copy, paste and Escape. → whether Enter or Space moved the cell.
    pub(super) fn nav_actions(&mut self, ctx: &Context, selected: &Option<Sel>, header: bool, nav: &mut Nav) -> bool {
        let mut moved = false;
        if nav.enter || nav.space {
            if let Some(Sel::Header { section }) = selected {
                // A header folds or opens (the command a press on it runs).
                if let Err(e) = self.execute("window.sheetCollapse", &json!({"section": section})) {
                    self.set_notice(&e.to_string());
                }
            } else {
                self.sheet_move_selection(Then::Down);
            }
            moved = true;
        }
        if nav.menu {
            let at = self.sheet_selected_at().unwrap_or_default();
            self.ui.sheet.menu = Some(at);
        }
        if nav.formula {
            self.sheet_formula_key();
        }
        if nav.f2 {
            self.sheet_try_begin(Begin::Text { in_bar: false });
        }
        if nav.delete {
            self.sheet_clear_cell();
        }
        if let Some(text) = nav.typed.take().filter(|_| !header) {
            self.sheet_try_begin(Begin::Typing(text));
        }
        if nav.copy {
            self.sheet_copy_formula(ctx);
        }
        if let Some(text) = nav.paste.take() {
            self.sheet_paste_formula(text);
        }
        if nav.escape {
            self.ui.sheet.focus = false;
        }
        moved
    }
}
