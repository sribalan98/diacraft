//! The mini toolbar: a strip of the ribbon's own controls over the drawing's right-click menu, of shapes or of the words of an open text.
//!
//! A right click on the drawing, or on the text that is open, opens the menu and the strip together. The strip is drawn by the ribbon's own code, each control with its command,
//! its menu, its state and its greying (`ribbon/mini_strip.rs`). It stands above the menu, below it, or above it with the menu moved down ([`place`]).
//! A press on the strip closes the menu and leaves the strip, which closes with a choice that ends the job, with Escape, with a press outside, and with a change made
//! elsewhere. Tab and the arrow keys move between its controls (`keys.rs`).

mod drawn;
mod finger;
mod keys;
mod order;
pub(crate) mod place;
mod seen;
mod strip;
mod text;

use diacraft_i18n::nc_;
use egui::{Context, Event, Id, Key, LayerId, Modifiers, Order, Pos2, Rect, RectAlign, Sense, Vec2};

use crate::app::DiacraftApp;
use crate::edit::{Cx as DrawCx, text_area_id};
use crate::ribbon::controls::{Cx, MINI_TAB, ctl_enabled, draw_strip_control};
use crate::ribbon::mini_strip::{self, Place};
use crate::ribbon::pickers;
use crate::ribbon::spec::{Ctl, Kind};
use crate::window::i18n::ribbon_label;
use crate::window::theme::Tokens;

use drawn::Drawn;
use seen::Seen;

/// The strip's name for a screen reader.
pub(crate) const NAME: &str = nc_!("ribbon", "Mini toolbar");

/// What the window keeps of the strip.
#[derive(Default)]
pub(crate) struct MiniToolbar {
    open: Option<Open>,
    /// A command that ends the strip's job ran in this frame ([`ends_the_strip`]).
    shut: bool,
    /// The keys taken from the frame's events before egui read them: Tab and, with the focus in the strip, the arrow keys (`DiacraftApp::mini_input`).
    keys: Vec<(Key, Modifiers)>,
    /// Tab left the strip for the menu: the next frame is given an arrow key down, with which the menu takes the focus.
    to_menu: bool,
    /// The colours the left parts of the text strip's colour buttons give.
    picks: text::Picks,
}

/// The strip while it is open.
struct Open {
    /// How many frames it has been open: it is drawn from the second, when the menu under it has its size.
    age: u32,
    /// The pass the drawing area last kept it in: a strip whose area is not drawn any more (the File view, a drawing closed) is closed.
    last_pass: u64,
    /// The right-click menu is still up.
    menu_up: bool,
    /// What it opened over.
    seen: Seen,
    /// Where its top left corner is, once placed.
    at: Option<Pos2>,
    /// The top the menu was moved to, and the left edge it keeps there, when the strip found no room beside it ([`place::Side::Moved`]).
    moved: Option<(f32, f32)>,
    /// The strip as the last frame drew it.
    drawn: Option<Drawn>,
    /// A finger's tap opened it: it has no menu under it and ends in the down arrow that opens one (`finger.rs`).
    finger: bool,
}

/// A control of the strip as drawn.
struct Reached {
    /// The widget of its own part.
    id: Id,
    /// The widget of the arrow of a split button.
    arrow: Option<Id>,
    rect: Rect,
    /// Its menu opens on a Down key.
    menu: bool,
    /// It takes the keyboard: a greyed control does not, and the keys pass it.
    focusable: bool,
    /// It was pressed in this frame, by the pointer or by a key.
    pressed: bool,
}

/// What the drawing area tells the strip of the right-click menu in one frame.
pub(crate) struct MenuNow {
    /// A right click opened the menu in this frame.
    pub opened: bool,
    /// The menu's popup.
    pub id: Id,
    /// Where the menu is, when it is open.
    pub rect: Option<Rect>,
    /// Where things are in the drawing area.
    pub cx: DrawCx,
}

impl DiacraftApp {
    /// Whether the strip is open: the drawing's keys stand aside, as for a menu (Escape closes the strip first). A strip whose area was not drawn in the last pass is not open.
    pub(crate) fn mini_open(&self, ctx: &Context) -> bool {
        self.ui.mini.open.as_ref().is_some_and(|open| ctx.cumulative_pass_nr().saturating_sub(open.last_pass) <= 1)
    }

    /// The verdict the strip gives its own controls where the ribbon's would be wrong for them: Styles and Align open whatever the selection, their rows greyed as the ribbon's are,
    /// and the order buttons wait for a shape to move past. `None` for every other control.
    pub(crate) fn mini_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        match ctl.id {
            mini_strip::STYLES | mini_strip::ALIGN => Some(Ok(())),
            mini_strip::BRING_TO_FRONT | mini_strip::SEND_TO_BACK | mini_strip::BRING_FORWARD | mini_strip::SEND_BACKWARD => {
                Some(self.mini_order_verdict())
            }
            _ => None,
        }
    }

    /// Whether a control of the strip has the keyboard: the box of an open text leaves it there.
    pub(crate) fn mini_has_focus(&self, ctx: &Context) -> bool {
        let drawn = self.ui.mini.open.as_ref().and_then(|open| open.drawn.as_ref()).filter(|_| self.mini_open(ctx));
        drawn.is_some_and(|drawn| ctx.memory(|memory| memory.focused()).is_some_and(|id| drawn.position(id).is_some()))
    }

    /// A command ran: the strip closes after those that end its job ([`ends_the_strip`]).
    pub(crate) fn mini_after_command(&mut self, id: &str) {
        if ends_the_strip(id) {
            self.ui.mini.shut = true;
        }
    }

    /// The popup of the right-click menu, put where the strip moved it when the strip found no room above or below it.
    pub(crate) fn mini_menu_popup<'a>(&self, popup: egui::Popup<'a>) -> egui::Popup<'a> {
        match self.ui.mini.open.as_ref().and_then(|open| open.moved) {
            Some((top, left)) => popup.at_position(Pos2::new(left, top)).align(RectAlign::BOTTOM_START).align_alternatives(&[]),
            None => popup,
        }
    }

    /// The height the rows of the right-click menu may have where the strip moved it down: the room left under it, less the menu's frame (`frame` points of it). The rows scroll past that.
    pub(crate) fn mini_menu_cap(&self, window: Rect, frame: f32) -> Option<f32> {
        let (top, _) = self.ui.mini.open.as_ref().and_then(|open| open.moved)?;
        Some(window.bottom() - top - place::EDGE - frame)
    }

    /// Takes the keys of the strip out of a frame's events before egui reads them: Tab would move the focus to a control of the ribbon, and an arrow key with the focus in the strip
    /// would move it by egui's own rule. Also gives the menu the key that makes it take the focus back after Tab left the strip.
    pub(crate) fn mini_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        let to_menu = std::mem::take(&mut self.ui.mini.to_menu);
        if to_menu && self.mini_open(ctx) && self.ui.mini.open.as_ref().is_some_and(|open| open.menu_up) {
            events.push(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
        }
        if !self.mini_open(ctx) || self.keytips_showing() {
            return;
        }
        // Tab is the strip's while the menu is up (from the menu it goes into the strip) and while the focus is in the strip; the arrow keys only with the focus in it.
        let Some(open) = self.ui.mini.open.as_ref() else { return };
        let inside = self.mini_has_focus(ctx);
        let tab = open.menu_up || inside;
        let mut kept = Vec::with_capacity(events.len());
        let mut taken = Vec::new();
        for event in std::mem::take(events) {
            // Ctrl+Tab goes to the drawing's next window: no key held with Ctrl or Command is the strip's.
            if let Event::Key { key, pressed: true, modifiers, .. } = &event
                && !modifiers.ctrl
                && !modifiers.command
                && (*key == Key::Tab && tab || inside && keys::Way::of(*key).is_some())
            {
                taken.push((*key, *modifiers));
                continue;
            }
            kept.push(event);
        }
        *events = kept;
        self.ui.mini.keys.extend(taken);
    }

    /// The strip for one frame, after the drawing area showed the right-click menu: opens it with a right click, keeps or closes it, and draws it.
    pub(crate) fn mini_toolbar(&mut self, ctx: &Context, now: &MenuNow) {
        if now.opened {
            self.mini_open_fresh(ctx, now);
            return;
        }
        let Some(mut open) = self.ui.mini.open.take() else { return };
        if !self.mini_keeps(ctx, &mut open, now) {
            return;
        }
        open.last_pass = ctx.cumulative_pass_nr();
        if open.age == 0 {
            // The menu has no size of its own yet: the strip waits one frame.
            open.age = 1;
            ctx.request_repaint();
            self.ui.mini.open = Some(open);
            return;
        }
        // KeyTips hide the strip, which has none.
        if self.keytips_showing() {
            self.ui.mini.open = Some(open);
            return;
        }
        self.mini_place(ctx, &mut open, now);
        self.mini_draw(ctx, &mut open, now.id);
        if !std::mem::take(&mut self.ui.mini.shut) {
            self.ui.mini.open = Some(open);
        }
    }

    /// A right click on the drawing: the strip opens with the menu, over what is selected now, or over the words of the open text that was clicked. No strip opens over another menu while
    /// a text is open, over a new text box (which is no shape yet), in a presentation, or with a dialog up.
    fn mini_open_fresh(&mut self, ctx: &Context, now: &MenuNow) {
        self.ui.mini.open = None;
        self.ui.mini.shut = false;
        self.ui.mini.keys.clear();
        let words = self.text_menu_shown() && self.open_text_selection().is_some();
        // A second right click on the words draws no menu in its own frame: egui has just closed the one that was up, and the new one opens in the next.
        if (now.rect.is_none() && !words) || (self.ui.edit.editing_text() && !words) || self.presenting() || self.is_modal_open() {
            return;
        }
        let seen = self.mini_sees(&now.cx);
        self.ui.mini.open =
            Some(Open { age: 0, last_pass: ctx.cumulative_pass_nr(), menu_up: true, seen, at: None, moved: None, drawn: None, finger: false });
        ctx.request_repaint();
    }

    /// Whether the strip stays open in this frame, and what the menu's state does to it.
    fn mini_keeps(&mut self, ctx: &Context, open: &mut Open, now: &MenuNow) -> bool {
        // A strip whose area was not drawn for a pass is closed; so is one over a page or a window that is no longer the one in front, one under a dialog, one of shapes over a text box
        // that opened, and one of words whose box closed.
        let elsewhere = now.cx.page != open.seen.page || self.ui.drawing_views.active() != open.seen.window;
        let words = self.open_text_selection().map(|open| open.id);
        let other_box = words != open.seen.text.map(|(id, _)| id) || (words.is_none() && self.ui.edit.editing_text());
        if ctx.cumulative_pass_nr().saturating_sub(open.last_pass) > 1 || elsewhere || self.is_modal_open() || other_box {
            return false;
        }
        let (escape, pressed, pointer, focused) =
            ctx.input(|i| (i.key_pressed(Key::Escape), i.pointer.any_pressed(), i.pointer.interact_pos(), i.viewport().focused));
        // Escape closes the menu first, which closes itself as it is drawn; a menu opened from the strip is the innermost thing, and keeps the strip.
        if escape && !egui::Popup::is_any_open(ctx) {
            return false;
        }
        // A press that lands on no popup (the drawing, the ribbon, a pane, the open text) closes the strip; one on the menu, on the strip, on a menu opened from it or on a tip does not.
        let text_box = LayerId::new(Order::Foreground, text_area_id());
        let on_popup = |at| ctx.layer_id_at(at).is_some_and(|layer| layer != text_box && matches!(layer.order, Order::Foreground | Order::Tooltip));
        if pressed && !pointer.is_some_and(on_popup) {
            return false;
        }
        if focused == Some(false) {
            return false;
        }
        let menu_open = egui::Popup::is_id_open(ctx, now.id);
        if open.menu_up && !menu_open {
            // The menu closed in this frame. A press on the strip leaves the strip (and a control of it may have opened a menu of its own); a row chosen, or a press outside, takes it along.
            let on_strip = pointer.is_some_and(|at| open.drawn.as_ref().is_some_and(|drawn| drawn.rect.contains(at)));
            if !on_strip && !egui::Popup::is_any_open(ctx) {
                return false;
            }
            open.menu_up = false;
        } else if menu_open {
            open.menu_up = true;
        }
        // What changes while the menu is up is the menu's (a wheel turned over it): the strip compares with what it was when the menu went.
        let seen = self.mini_sees(&now.cx);
        if open.menu_up {
            open.seen = seen;
            return true;
        }
        seen == open.seen
    }

    /// What the strip stands over in this frame: the window in front, its page, the selection and the zoom and middle of the view.
    fn mini_sees(&self, cx: &DrawCx) -> Seen {
        let window = self.ui.drawing_views.active();
        let text = self.open_text_selection().map(|open| (open.id, self.box_selection()));
        Seen { window, page: cx.page, selection: self.ui.edit.selection().to_vec(), zoom: cx.view.zoom, centre: cx.view.center, text }
    }

    /// Where the strip stands in this frame: beside the menu while it is up, and where it was when the menu is gone.
    fn mini_place(&mut self, ctx: &Context, open: &mut Open, now: &MenuNow) {
        let Some(menu) = now.rect.filter(|_| open.menu_up) else { return };
        let size = strip_size(ctx, open.seen.table());
        let window = ctx.content_rect();
        let placed = match open.moved {
            Some((top, _)) => place::kept(window, menu.left(), top, size),
            None => place::place(window, menu, size),
        };
        open.moved = placed.menu_top.filter(|_| placed.side == place::Side::Moved).map(|top| (top, menu.left()));
        open.at = Some(placed.strip);
    }

    /// Draws the strip where it stands, closes the menu `menu` after a press on the strip, and acts on the keys taken for it.
    fn mini_draw(&mut self, ctx: &Context, open: &mut Open, menu: Id) {
        let Some(at) = open.at else { return };
        let cx = Cx { t: Tokens::get(ctx), tab: MINI_TAB };
        let table = open.seen.table();
        let lay = strip::layout(table);
        let more = open.finger;
        let shown = egui::Area::new(area_id())
            .order(Order::Foreground)
            .fixed_pos(at)
            .constrain(false)
            .accessible_name(ribbon_label(NAME))
            .role(egui::Role::Toolbar)
            .show(ctx, |ui| {
                egui::Frame::menu(ui.style())
                    .show(ui, |ui| {
                        egui::containers::menu::menu_style(ui.style_mut());
                        let (inner, _) = ui.allocate_exact_size(lay.size + finger::more_room(more), Sense::hover());
                        if more {
                            self.mini_more(ui, finger::more_rect(inner, lay.size));
                        }
                        lay.cells
                            .iter()
                            .filter_map(|cell| table.get(cell.at).map(|place| (cell, place)))
                            .map(|(cell, place)| self.mini_control(ui, cx, place, cell.rect.translate(inner.min.to_vec2()), cell.tall))
                            .collect::<Vec<Reached>>()
                    })
                    .inner
            });
        let rect = shown.response.rect;
        self.note("mini_toolbar", rect, true);
        let controls = shown.inner;
        // A press by a key leaves the menu up (a click closes it by itself): the strip closes it, so that a press is a press.
        if open.menu_up && controls.iter().any(|c| c.pressed) {
            egui::Popup::close_id(ctx, menu);
            open.menu_up = false;
        }
        self.mini_keys(ctx, open, &controls, table);
        open.drawn = Some(Drawn { rect, controls });
    }

    /// One control of the strip, drawn by the ribbon's own code.
    fn mini_control(&mut self, ui: &mut egui::Ui, cx: Cx, place: &Place, rect: Rect, tall: bool) -> Reached {
        let (resp, arrow) = draw_strip_control(self, ui, cx, &place.ctl, rect, tall);
        if place.ctl.kind == Kind::Combo {
            // A screen reader reads the face or the size the box shows.
            let value = if place.ctl.id == "Font" { pickers::font_label(self) } else { pickers::size_label(self) };
            ui.ctx().accesskit_node_builder(resp.id, |node| node.set_value(value.unwrap_or_default()));
        }
        Reached {
            id: resp.id,
            arrow,
            rect,
            menu: matches!(place.ctl.kind, Kind::Menu | Kind::Split | Kind::Combo),
            focusable: resp.sense.is_focusable(),
            pressed: resp.clicked(),
        }
    }

    /// The keys taken for the strip since the last frame: Tab goes in and out of it and through it, an arrow key goes to a neighbour, and Down opens a menu.
    fn mini_keys(&mut self, ctx: &Context, open: &Open, controls: &[Reached], table: &[Place]) {
        let taken = std::mem::take(&mut self.ui.mini.keys);
        if taken.is_empty() {
            return;
        }
        for (key, mods) in taken {
            let focused = ctx.memory(|memory| memory.focused());
            let now = focused.and_then(|id| controls.iter().position(|c| c.id == id || c.arrow == Some(id)));
            let to =
                if key == Key::Tab { self.mini_tab(ctx, open, controls, now, mods.shift) } else { self.mini_arrow(ctx, controls, table, now, key) };
            if let Some(id) = to.and_then(|to| controls.get(to)).map(|c| c.id) {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
        }
        ctx.request_repaint();
    }

    /// The control Tab (or Shift+Tab) goes to from the control `now`, if the focus is in the strip: the next that takes the keyboard. Past the end of the strip it goes back to the menu while
    /// the menu is up, and round to the other end when it is not.
    fn mini_tab(&mut self, ctx: &Context, open: &Open, controls: &[Reached], now: Option<usize>, back: bool) -> Option<usize> {
        let ring: Vec<usize> = controls.iter().enumerate().filter(|(_, c)| c.focusable).map(|(at, _)| at).collect();
        let here = now.and_then(|now| ring.iter().position(|at| *at == now));
        let to = keys::tab(ring.len(), here, back).or_else(|| if open.menu_up { None } else { keys::tab(ring.len(), None, back) });
        if to.is_none() && open.menu_up {
            self.ui.mini.to_menu = true;
            if let Some(id) = ctx.memory(|memory| memory.focused()) {
                ctx.memory_mut(|memory| memory.surrender_focus(id));
            }
        }
        to.and_then(|to| ring.get(to).copied())
    }

    /// The control an arrow key goes to from the control `now`, among those that take the keyboard; a Down key on a control whose menu can open opens the menu and goes nowhere.
    fn mini_arrow(&self, ctx: &Context, controls: &[Reached], table: &[Place], now: Option<usize>, key: Key) -> Option<usize> {
        let (way, from) = (keys::Way::of(key)?, now?);
        let reached = controls.get(from)?;
        if way == keys::Way::Down && reached.menu && self.mini_menu_live(table.get(from)) {
            egui::Popup::open_id(ctx, reached.arrow.unwrap_or(reached.id).with("popup"));
            return None;
        }
        let ring: Vec<usize> = controls.iter().enumerate().filter(|(at, c)| c.focusable || *at == from).map(|(at, _)| at).collect();
        let rects: Vec<Rect> = ring.iter().filter_map(|at| controls.get(*at)).map(|c| c.rect).collect();
        let here = ring.iter().position(|at| *at == from)?;
        keys::step(&rects, here, way).and_then(|to| ring.get(to).copied())
    }

    /// Whether the menu of a control of the strip can open: the control is live, or one of its rows is.
    fn mini_menu_live(&self, place: Option<&Place>) -> bool {
        place.is_some_and(|place| {
            self.mini_verdict(&place.ctl).is_none_or(|v| v.is_ok())
                && (ctl_enabled(self, &place.ctl) || place.ctl.items.iter().any(|row| ctl_enabled(self, row)))
        })
    }
}

/// Whether running the command `id` ends what the strip is for: a drawing tool, Connector or Format Painter picked (the person is now drawing or painting), a style given, or a master chosen
/// in Change Shape.
fn ends_the_strip(id: &str) -> bool {
    id.starts_with("tool.") || matches!(id, "format.painter" | "format.quickStyle" | "format.removeTheme" | "arrange.changeShape")
}

/// The id of the strip's area.
fn area_id() -> Id {
    Id::unique("diacraft.mini_toolbar")
}

/// The size of the strip of `table` with its frame, in logical pixels.
fn strip_size(ctx: &Context, table: &[Place]) -> Vec2 {
    let lay = strip::layout(table);
    lay.size + egui::Frame::menu(&ctx.global_style()).total_margin().sum()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/mini_toolbar/tests.rs"]
mod tests;
