//! Presentation Mode: the drawing's pages one at a time, full screen, with nothing but
//! the page.
//!
//! `window.presentation {on?}` starts and ends it, and F5, the View tab's button and the status bar's button run it. The keys, the
//! right-click menu with Go To and the Page dialog (`page_chooser.rs`), the background pages, the links and what leaving gives back are the
//! spec's rows, several of them "DiaCraft until PQn answers". The mode writes no cell and makes no undo step: it shows the
//! window's current page and moves it as a click on a page tab would, and leaves the rest of the window's state (the ribbon, the panes,
//! the rulers, each page's zoom and scroll) as it was. On the desktop it asks the system for full screen and gives the window back as it
//! was (`Before`); in the browser it asks the page's host, unless the page is in full screen already, and ends when the browser leaves
//! it. There F5 is taken from the browser's reload, as every function key of a command is (`shortcuts::keys_to_take`).

mod row;

use row::Row;

use std::collections::HashMap;

use diacraft_engine::shown;
use egui::{
    Align2, Context, CursorIcon, Event, Frame, Key, Modifiers, Pos2, Rect, Response, Role, Sense, Ui, Vec2, ViewportCommand, WidgetInfo, pos2, vec2,
};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::{PageFrame, paint_page_lost, paint_page_paper, paint_page_picture};
use crate::canvas::picture::Want;
use crate::canvas::view::View;
use crate::dialogs::page_chooser::{Outcome, PageChooser};
use crate::state::PictureReport;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{label_colour, paint_button_bg, paint_tick};

/// How far round a line a click or the pointer meets a shape, in points: as in the drawing area (`edit::HIT_REACH`).
const REACH: f32 = 5.0;
/// The width of the right-click menu, in points.
const MENU_WIDTH: f32 = 240.0;
/// The height of a row of the menu, in points.
const ROW_H: f32 = 24.0;
/// The most pages the menu lists by name: a drawing past it lists the first ones, and Previous and Next still reach every page.
const MENU_PAGES: usize = 400;
/// The most shapes whose links the pointer's hand remembers for a page: a page past it asks the engine again for the rest.
const LINKS_KEPT: usize = 4096;
/// The most characters of a page's name the mode says and its menu shows: a file may hold a name of 255.
const NAME_CHARS: usize = 64;

/// The keys of the mode (as observed on 2026-11-29), each pressed with no modifier but Shift+F10: Page Down, Right and Down go on, Page Up, Left and Up go
/// back; Esc and F5 leave; Shift+F10 and the Menu key open the menu. Space, Backspace, Enter, Home, End, the wheel and every other key do nothing in the mode, and stay on the page:
/// a key is matched exactly (`Modifiers::matches_exact`), so Shift+F5 is not F5.
const KEYS: &[(Modifiers, Key, KeyDoes)] = &[
    (Modifiers::NONE, Key::PageDown, KeyDoes::Move(Step::Next)),
    (Modifiers::NONE, Key::ArrowRight, KeyDoes::Move(Step::Next)),
    (Modifiers::NONE, Key::ArrowDown, KeyDoes::Move(Step::Next)),
    (Modifiers::NONE, Key::PageUp, KeyDoes::Move(Step::Previous)),
    (Modifiers::NONE, Key::ArrowLeft, KeyDoes::Move(Step::Previous)),
    (Modifiers::NONE, Key::ArrowUp, KeyDoes::Move(Step::Previous)),
    (Modifiers::NONE, Key::Escape, KeyDoes::Leave),
    (Modifiers::NONE, Key::F5, KeyDoes::Leave),
    (Modifiers::SHIFT, Key::F10, KeyDoes::Menu),
    (Modifiers::NONE, Key::Menu, KeyDoes::Menu),
];

/// The window as it was when the mode started: what leaving gives back on the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Before {
    /// In the system's full screen: the mode asks for nothing, and leaves the window in it.
    full_screen: bool,
    /// Maximised: it is maximised again.
    maximized: bool,
    /// The size of its inside, in points, restored at which it comes back.
    size: Option<Vec2>,
    /// Where its outside was on the screen, in points, where the system tells.
    position: Option<Pos2>,
}

/// What the window asks of the system on its next pass (the desktop only): egui's viewport commands need the pass's context, which a
/// window command does not have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ask {
    /// The mode started: read how the window is, then ask for full screen.
    Enter,
    /// The mode ended: give back the window as it was.
    Leave(Before),
}

/// What the mode drew in its last frame: for `window.state` and the tests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Drawn {
    /// The screen of the mode, and the page drawn on it with its picture.
    screen: Option<Rect>,
    page: u32,
    picture: Option<PictureReport>,
}

/// Presentation Mode while it is on.
pub(crate) struct Presentation {
    /// How the window was when the mode started (read on the pass after the command): `None` until then, and in a browser.
    before: Option<Before>,
    /// In a browser: the mode asked the page for full screen (it was not in it), so leaving gives that up. A full screen the Full Screen box asked for is kept.
    asked_page: bool,
    /// In a browser: the page has been seen in full screen since the mode began, so a pass that finds it out of full screen is the browser leaving by itself.
    seen_full: bool,
    /// The drawing the mode began on (`UiState::generation`): one that replaces it ends the mode.
    generation: u64,
    /// The pages the mode moves through are the drawing's background pages: the page shown is a background page. Otherwise they are the pages that are not
    /// backgrounds. It follows the page shown, and is kept for a page that is gone.
    backgrounds: bool,
    /// The Page dialog, while Go To's Page... has it open (`page_chooser.rs`).
    chooser: Option<PageChooser>,
    /// The keyboard asked for the menu (Shift+F10, the Menu key): the next frame opens it.
    menu_asked: bool,
    /// Where the menu the keyboard opened is, while it is open: a menu opened with no right click has no place of its own in egui's memory, so each frame gives it this one.
    menu_at: Option<Pos2>,
    /// Which shapes of the page shown have a link, for the pointer's hand: read once for a drawing, a revision and a page.
    links: ((u64, u64, u32), HashMap<u32, bool>),
    drawn: Drawn,
}

/// A move between the pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Next,
    Previous,
}

/// What a press of a key in the mode does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyDoes {
    Move(Step),
    Leave,
    Menu,
}

/// A choice in the mode's menu or its Page dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuChoice {
    /// A page chosen in Go To's list or in the Page dialog: shown, and the mode moves through the pages of its kind.
    Page(u32),
    Step(Step),
    /// Go To's Page...: the Page dialog opens.
    PageDialog,
    Close,
}

/// What the right end of a row of the mode's menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trail<'a> {
    None,
    /// The key that does the same.
    Key(&'a str),
    /// A chevron: the row opens a submenu.
    Opens,
}

/// The drawing's pages with their names: the foreground pages, then the background pages.
type Pages = (Vec<(u32, String)>, Vec<(u32, String)>);

impl Before {
    /// How the window is now, as the system last told egui. A window the system says nothing of is a restored window of the size egui draws.
    fn read(ctx: &Context) -> Before {
        let content = ctx.content_rect().size();
        ctx.input(|i| {
            let v = i.viewport();
            Before {
                full_screen: v.fullscreen.unwrap_or(false),
                maximized: v.maximized.unwrap_or(false),
                size: Some(v.inner_rect.map_or(content, |r| r.size())).filter(|s| s.x.is_finite() && s.y.is_finite() && s.x > 0.0 && s.y > 0.0),
                position: v.outer_rect.map(|r| r.min).filter(|p| p.x.is_finite() && p.y.is_finite()),
            }
        })
    }

    /// The viewport commands that give the window back as it was: none for one that was in full screen.
    fn back(self) -> Vec<ViewportCommand> {
        if self.full_screen {
            return Vec::new();
        }
        let mut commands = vec![ViewportCommand::Fullscreen(false)];
        if self.maximized {
            commands.push(ViewportCommand::Maximized(true));
        } else {
            commands.extend(self.size.map(ViewportCommand::InnerSize));
            commands.extend(self.position.map(ViewportCommand::OuterPosition));
        }
        commands
    }
}

impl DiacraftApp {
    /// Whether Presentation Mode is on.
    pub fn presenting(&self) -> bool {
        self.ui.presentation.is_some()
    }

    /// Whether the mode moves through the background pages: the kind of the window's current page, which Go To, the Page dialog and a program's `page.select` move to a
    /// page of either kind; for a current page that is gone, the kind the mode showed last.
    fn presented_kind(&self) -> bool {
        let last = self.ui.presentation.as_ref().is_some_and(|mode| mode.backgrounds);
        self.ui.page.and_then(|id| self.session().document().and_then(|doc| doc.page(id)).map(|p| p.background)).unwrap_or(last)
    }

    /// Shows page `id` in the mode, as a page chosen in Go To or the Page dialog: the mode then moves through the pages of its kind. A page that is gone is not
    /// shown.
    fn present_page(&mut self, id: u32) {
        let Some(background) = self.session().document().and_then(|doc| doc.page(id)).map(|p| p.background) else { return };
        if let Some(mode) = self.ui.presentation.as_mut() {
            mode.backgrounds = background;
        }
        self.ui.page = Some(id);
    }

    /// The drawing's pages of both kinds, with their names, in its order.
    fn page_list(&self) -> Pages {
        let mut pages = (Vec::new(), Vec::new());
        if let Some(doc) = self.session().document() {
            doc.pages.iter().for_each(|p| (if p.background { &mut pages.1 } else { &mut pages.0 }).push((p.id, p.name.to_string())));
        }
        pages
    }

    /// The page the mode shows: the window's current page while it is one of the sequence, else the first of it (or, with none of that kind left, the first page of the
    /// other kind), which becomes the current page. `None` for a drawing with no page.
    fn presented_page(&mut self, pages: &Pages) -> Option<u32> {
        let shown = if self.presented_kind() { &pages.1 } else { &pages.0 };
        let page = match self.ui.page.filter(|p| shown.iter().any(|(id, _)| id == p)).or_else(|| shown.first().map(|(id, _)| *id)) {
            Some(page) => page,
            None => (if self.presented_kind() { &pages.0 } else { &pages.1 }).first().map(|(id, _)| *id)?,
        };
        self.ui.page = Some(page);
        let kind = self.presented_kind();
        if let Some(mode) = self.ui.presentation.as_mut() {
            mode.backgrounds = kind;
        }
        Some(page)
    }

    /// The page the mode starts on and which sequence it moves through: the page on view, foreground or background. A window with no page on view starts on the first page that
    /// is not a background, or the first page when every page is one.
    fn start_page(&self) -> Option<(u32, bool)> {
        let doc = self.session().document()?;
        if let Some(page) = self.ui.page.and_then(|id| doc.page(id)) {
            return Some((page.id, page.background));
        }
        let first = doc.pages.iter().find(|p| !p.background).or_else(|| doc.pages.iter().next())?;
        Some((first.id, first.background))
    }

    /// Why `window.presentation` cannot start the mode now, or `Ok`. It can always end it.
    pub(crate) fn presentation_enabled(&self) -> Result<(), String> {
        if self.presenting() {
            return Ok(());
        }
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        if self.ui.backstage.is_some() {
            return Err("the File view is open: close it first".to_owned());
        }
        if self.is_modal_open() || self.ui.find.dialog.is_some() {
            return Err("a dialog is open: close it first".to_owned());
        }
        if doc.pages.is_empty() {
            return Err("the drawing has no page".to_owned());
        }
        Ok(())
    }

    /// `window.presentation {on?}`: starts the mode or ends it; without `on` it turns the other way from how it is.
    pub(crate) fn run_presentation(&mut self, on: Option<bool>) {
        if on.unwrap_or(!self.presenting()) {
            self.start_presentation();
        } else {
            self.end_presentation();
        }
    }

    fn start_presentation(&mut self) {
        if self.presenting() {
            return;
        }
        let Some((start, backgrounds)) = self.start_page() else { return };
        self.ui.page = Some(start);
        // A drag or a gesture that was going is let go: the drawing area is not drawn while the mode is on.
        self.ui.edit.forget_drags();
        let mut asked_page = false;
        if let Some(host) = self.page.host().cloned()
            && host.full_screen().is_none()
        {
            host.enter_full_screen();
            asked_page = true;
        }
        let generation = self.ui.generation;
        self.ui.presentation = Some(Presentation {
            before: None,
            asked_page,
            seen_full: false,
            generation,
            backgrounds,
            chooser: None,
            menu_asked: false,
            menu_at: None,
            links: ((0, 0, 0), HashMap::new()),
            drawn: Drawn::default(),
        });
        // A start on the pass an end was made (a program's `{on: false}` then `{on: true}`, two presses of F5 in one frame): the window was never given back, so it is still in the
        // full screen the mode asked for, and the window to give back later is the one read before it.
        let pending = self.ui.presentation_ask.take();
        self.ui.presentation_ask = match pending {
            _ if self.in_browser() => None,
            Some(Ask::Leave(before)) => {
                if let Some(mode) = self.ui.presentation.as_mut() {
                    mode.before = Some(before);
                }
                None
            }
            _ => Some(Ask::Enter),
        };
    }

    /// Ends the mode, if it is on: in a browser the full screen the mode asked for is given up, and on the desktop the next pass gives back the window as it was. The page
    /// last shown is the current page.
    pub(crate) fn end_presentation(&mut self) {
        let Some(mode) = self.ui.presentation.take() else { return };
        if mode.asked_page
            && let Some(host) = self.page.host().cloned()
        {
            host.leave_full_screen();
        }
        self.ui.presentation_ask = match (self.ui.presentation_ask.take(), mode.before) {
            // The system was never asked for anything.
            (Some(Ask::Enter), _) | (_, None) => None,
            (_, Some(before)) => Some(Ask::Leave(before)),
        };
    }

    /// Whether the full screen the page is in is the one the mode asked for: the browser's words for the Full Screen box are not said for it (`page_host.rs`).
    pub(crate) fn presentation_owns_full_screen(&self) -> bool {
        self.ui.presentation.as_ref().is_some_and(|mode| mode.asked_page)
    }

    /// The mode's side of a pass, before the window is drawn and after it: a close the system asked for and a drawing that is gone end the mode, a browser that left full
    /// screen by itself ends it, and what the window asks of the system is sent.
    pub(crate) fn advance_presentation(&mut self, ctx: &Context) {
        if self.presenting() {
            // Alt+F4 or the frame's close: the mode ends, and the close is asked about as it always is (`save.rs`, `watch_close`).
            let closing = ctx.input(|i| i.viewport().close_requested());
            let gone = self.session().document().is_none() || self.ui.presentation.as_ref().is_some_and(|mode| mode.generation != self.ui.generation);
            if closing || gone {
                self.end_presentation();
            }
        }
        if let Some(host) = self.page.host().cloned()
            && let Some(mode) = self.ui.presentation.as_mut()
        {
            match host.full_screen() {
                Some(_) => mode.seen_full = true,
                None if mode.seen_full => {
                    // The browser left full screen by itself: there is nothing to give up.
                    mode.asked_page = false;
                    self.end_presentation();
                    ctx.request_repaint();
                }
                None => {}
            }
        }
        match self.ui.presentation_ask.take() {
            Some(Ask::Enter) => {
                let before = Before::read(ctx);
                if let Some(mode) = self.ui.presentation.as_mut() {
                    mode.before = Some(before);
                }
                if !before.full_screen {
                    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
                }
                ctx.request_repaint();
            }
            Some(Ask::Leave(before)) => {
                for command in before.back() {
                    ctx.send_viewport_cmd(command);
                }
                ctx.request_repaint();
            }
            None => {}
        }
    }

    /// Moves the mode to the page `step` names among the pages that are not backgrounds.
    fn present_step(&mut self, step: Step, pages: &Pages) {
        let shown = if self.presented_kind() { &pages.1 } else { &pages.0 };
        let Some(page) = self.presented_page(pages) else { return };
        let at = shown.iter().position(|(id, _)| *id == page).unwrap_or(0);
        self.ui.page = shown.get(stepped(at, shown.len(), step)).map(|(id, _)| *id).or(self.ui.page);
    }

    /// Whether the mode's Page dialog is open: a modal dialog, whose keys are its own (`is_modal_open`).
    pub(crate) fn presentation_page_dialog_open(&self) -> bool {
        self.ui.presentation.as_ref().is_some_and(|mode| mode.chooser.is_some())
    }

    /// The mode's keys, taken out of the frame before anything else reads one. With a dialog or a question on the screen the keys are its own (the
    /// Page dialog's Esc closes the dialog, and the mode stays); with the menu open they are the menu's (Esc closes it, and the mode stays).
    pub(crate) fn presentation_keys(&mut self, ctx: &Context) {
        if self.is_modal_open() || self.presentation_menu_open(ctx) {
            return;
        }
        let mut does = Vec::new();
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                let Event::Key { key, pressed, modifiers, .. } = e else { return true };
                match KEYS.iter().find(|(m, k, _)| k == key && modifiers.matches_exact(*m)) {
                    Some((.., what)) => {
                        if *pressed {
                            does.push(*what);
                        }
                        false
                    }
                    // Every other key does nothing in the mode, and nothing else reads it.
                    None => false,
                }
            });
        });
        let pages = self.page_list();
        for what in does {
            match what {
                KeyDoes::Move(step) => self.present_step(step, &pages),
                KeyDoes::Leave => {
                    self.end_presentation();
                    break;
                }
                KeyDoes::Menu => {
                    if let Some(mode) = self.ui.presentation.as_mut() {
                        mode.menu_asked = true;
                    }
                }
            }
        }
        if !self.presenting() {
            ctx.request_repaint();
        }
    }

    /// The id of the mode's surface, the page and the dark round it.
    fn presentation_id() -> egui::Id {
        egui::Id::unique("presentation")
    }

    /// The id of the mode's right-click menu.
    fn presentation_menu_id() -> egui::Id {
        Self::presentation_id().with("popup")
    }

    fn presentation_menu_open(&self, ctx: &Context) -> bool {
        egui::Popup::is_id_open(ctx, Self::presentation_menu_id())
    }

    /// The window while the mode is on: the page alone, fitted whole and centred on the dark surround (the provisional target), drawn as a print draws it, with no
    /// grid, guides, connection points, page breaks, handles or comment marks. The picture is the very one the drawing area asks the
    /// renderer for, which draws a page over its background pages.
    pub(crate) fn draw_presentation(&mut self, ui: &mut Ui, t: Tokens) {
        let all = self.page_list();
        let frame = Frame::new().fill(t.presentation_fill);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            let screen = ui.max_rect();
            let Some(page) = self.presented_page(&all) else { return };
            let pages = if self.presented_kind() { &all.1 } else { &all.0 };
            let at = pages.iter().position(|(id, _)| *id == page).unwrap_or(0);
            let name = pages.get(at).map(|(_, n)| shown(n, NAME_CHARS)).unwrap_or_default();
            let settings = self.page_settings_now(page).unwrap_or_default();
            let view = View::fit_page(screen, settings.size);
            let place = PageFrame { id: page, rect: view.page_rect(screen, settings.size), scale: view.scale() };
            let response = ui.interact(screen, Self::presentation_id(), Sense::click());
            let words = spoken(&name, at.saturating_add(1), pages.len());
            response.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, &words));
            self.note("presentation", screen, true);
            // The pointer: the arrow, and the hand over a shape that has a link.
            let over_link = response.hover_pos().and_then(|at| self.link_shape_at(page, &view, screen, at).ok().flatten());
            if over_link.is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked()
                && let Some(at) = response.interact_pointer_pos()
            {
                self.presentation_click(page, &view, screen, at, &all);
            }
            self.presentation_menu(&t, &response, page, pages, &all);
            if !self.presenting() {
                return;
            }
            self.paint_presentation(ui, &t, screen, &place);
        });
        let ctx = ui.ctx().clone();
        self.presentation_page_dialog(&ctx, &t, &all);
    }

    /// The Page dialog over the page, while it is open (as observed): OK, Enter and a double-click show the page selected in the mode, as Go To does; Cancel and one
    /// Esc close it, and the mode stays on the page shown (a second Esc is the mode's, and leaves it).
    fn presentation_page_dialog(&mut self, ctx: &Context, t: &Tokens, pages: &Pages) {
        let Some(mut chooser) = self.ui.presentation.as_mut().and_then(|mode| mode.chooser.take()) else { return };
        let on_show = self.ui.page;
        match self.page_chooser(ctx, t, &mut chooser, on_show) {
            Outcome::Open => {
                if let Some(mode) = self.ui.presentation.as_mut() {
                    mode.chooser = Some(chooser);
                }
            }
            Outcome::Take(id) => {
                self.choose_in_presentation(MenuChoice::Page(id), pages);
                ctx.request_repaint();
            }
            Outcome::Cancel => ctx.request_repaint(),
        }
    }

    fn paint_presentation(&mut self, ui: &Ui, t: &Tokens, screen: Rect, place: &PageFrame) {
        let painter = ui.painter_at(screen);
        paint_page_paper(&painter, t, place);
        let max_side = ui.ctx().input(|i| i.max_texture_side) as f32;
        let want = Want { page: place.id, page_rect: place.rect, scale: place.scale, area: screen, ppp: ui.ctx().pixels_per_point(), max_side };
        if let Some(failure) = self.update_picture(ui.ctx(), &want) {
            self.set_notice(&format!(
                "internal error while drawing the page: {failure} (the window carries on with the picture it had; please report this bug)"
            ));
        }
        let image = self.ui.pictures.image(place.id);
        paint_page_picture(&painter, t, image, place);
        let picture = image.map(|i| PictureReport { size: i.size, lit: i.lit, rough: i.rough });
        if let Some(words) = self.ui.pictures.lost(place.id).map(str::to_owned) {
            paint_page_lost(&painter, t, place, &words);
        }
        if let Some(mode) = self.ui.presentation.as_mut() {
            mode.drawn = Drawn { screen: Some(screen), page: place.id, picture };
        }
    }

    /// The shape under the screen point `at` of the page shown that has a link, if one is: the top shape there, or the member of a group under it when the group has none.
    fn link_shape_at(&mut self, page: u32, view: &View, area: Rect, at: Pos2) -> std::result::Result<Option<u32>, String> {
        if !self.ensure_scene(page) {
            return Ok(None);
        }
        let p = view.to_page(area, at);
        let reach = f64::from(REACH) / view.scale();
        let (top, member) = {
            let Some(scene) = self.ui.edit.scene() else { return Ok(None) };
            let Some(top) = scene.hit(p, reach) else { return Ok(None) };
            let member = if top.kind == crate::edit::scene::Kind::Group { scene.hit_child(top.id, p, reach).map(|m| m.id) } else { None };
            (top.id, member)
        };
        if self.has_link(page, top)? {
            return Ok(Some(top));
        }
        if let Some(member) = member
            && self.has_link(page, member)?
        {
            return Ok(Some(member));
        }
        Ok(None)
    }

    /// Whether shape `id` of `page` has a link, as `hyperlink.list` says: read once for a drawing, a revision and a page. A failure is not kept as "no link".
    fn has_link(&mut self, page: u32, id: u32) -> std::result::Result<bool, String> {
        let key = (self.ui.generation, self.session().revision(), page);
        if let Some(known) = self.ui.presentation.as_ref().filter(|m| m.links.0 == key).and_then(|m| m.links.1.get(&id)) {
            return Ok(*known);
        }
        let has = self
            .session
            .execute("hyperlink.list", &json!({"id": id, "page": page}))
            .map_err(|e| e.to_string())?
            .get("links")
            .and_then(Value::as_array)
            .map(|l| !l.is_empty())
            .unwrap_or(false);
        if let Some(mode) = self.ui.presentation.as_mut() {
            if mode.links.0 != key || mode.links.1.len() >= LINKS_KEPT {
                mode.links = (key, HashMap::new());
            }
            mode.links.1.insert(id, has);
        }
        Ok(has)
    }

    /// A plain click on the page (provisional target): on a shape that has a link it follows the link; anywhere else it goes to the next page. A failed
    /// look for links moves nothing, and says why.
    fn presentation_click(&mut self, page: u32, view: &View, area: Rect, at: Pos2, pages: &Pages) {
        match self.link_shape_at(page, view, area, at) {
            Ok(Some(id)) => self.follow_in_presentation(page, id, pages),
            Ok(None) => self.present_step(Step::Next, pages),
            Err(e) => self.set_notice(&e),
        }
    }

    /// Follows the first link of shape `id` as `window.followLink` does: a page of this drawing (or a shape on it, which is not selected) is shown in the mode; a web, FTP or
    /// mail address is handed to the system and the mode stays; anything else (another file, a background page) ends the mode first and is then followed as the window
    /// follows it outside the mode.
    fn follow_in_presentation(&mut self, page: u32, id: u32, pages: &Pages) {
        let go = match self.execute("hyperlink.follow", &json!({"id": id, "page": page})) {
            Ok(go) => go,
            Err(e) => {
                self.end_presentation();
                self.set_notice(&e.to_string());
                return;
            }
        };
        let kind = go.get("kind").and_then(Value::as_str).unwrap_or("");
        let target = go.get("target_page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let shown = if self.presented_kind() { &pages.1 } else { &pages.0 };
        match (kind, target) {
            ("page" | "shape", Some(target)) if shown.iter().any(|(p, _)| *p == target) => self.ui.page = Some(target),
            ("web" | "mail", _) => self.go_to_link(&go),
            _ => {
                self.end_presentation();
                self.go_to_link(&go);
            }
        }
    }

    /// The mode's right-click menu (as observed on 2026-11-29): Previous Page, Next Page, Go To and Close. Previous Page is quiet on the first page and Next Page on the last.
    /// **Go To** is a submenu of one flat list: see [`Self::go_to_rows`]. Shift+F10 and the Menu key open the menu too, at the middle of the page.
    fn presentation_menu(&mut self, t: &Tokens, response: &Response, page: u32, shown: &[(u32, String)], all: &Pages) {
        let mut popup = egui::Popup::context_menu(response).id(Self::presentation_menu_id()).close_behavior(egui::PopupCloseBehavior::CloseOnClick);
        let open = egui::Popup::is_id_open(&response.ctx, Self::presentation_menu_id());
        if let Some(mode) = self.ui.presentation.as_mut() {
            if std::mem::take(&mut mode.menu_asked) {
                let at = response.rect.center();
                mode.menu_at = Some(at);
                popup = popup.at_position(at).open_memory(Some(egui::SetOpenCommand::Bool(true)));
            } else if let Some(at) = mode.menu_at.filter(|_| open && !response.secondary_clicked()) {
                popup = popup.at_position(at);
            } else {
                mode.menu_at = None;
            }
        }
        let at = shown.iter().position(|(id, _)| *id == page).unwrap_or(0);
        let last = shown.len().saturating_sub(1);
        let mut chosen: Option<MenuChoice> = None;
        popup.show(|ui| {
            crate::window::widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| {
                if self.presentation_row(ui, t, Row::new("Previous Page", Trail::None, None, at > 0, "presentation.menu.previous")).clicked() {
                    chosen = Some(MenuChoice::Step(Step::Previous));
                }
                if self.presentation_row(ui, t, Row::new("Next Page", Trail::None, None, at < last, "presentation.menu.next")).clicked() {
                    chosen = Some(MenuChoice::Step(Step::Next));
                }
                let go_to = self.presentation_row(ui, t, Row::new("Go To", Trail::Opens, None, true, "presentation.menu.goto"));
                // A click on Go To's labels keeps the menu open (observed): its list closes the menu only for a click outside it, and a choice closes it below.
                let config = egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
                egui::containers::menu::SubMenu::new().config(config).show(ui, &go_to, |ui| {
                    crate::window::widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| {
                        if let Some(choice) = self.go_to_rows(ui, t, page, all) {
                            chosen = Some(choice);
                        }
                    });
                });
                if self.presentation_row(ui, t, Row::new("Close", Trail::Key("Esc"), None, true, "presentation.menu.close")).clicked() {
                    chosen = Some(MenuChoice::Close);
                }
            });
        });
        if let Some(choice) = chosen {
            egui::Popup::close_id(&response.ctx, Self::presentation_menu_id());
            self.choose_in_presentation(choice, all);
        }
    }

    /// What a choice in the mode's menu or its Page dialog does. Nothing in the drawing changes.
    fn choose_in_presentation(&mut self, choice: MenuChoice, pages: &Pages) {
        match choice {
            MenuChoice::Page(id) => self.present_page(id),
            MenuChoice::Step(step) => self.present_step(step, pages),
            MenuChoice::PageDialog => {
                // The first row, every opening (`page_chooser.rs`).
                let chooser = self.session().document().map(|doc| PageChooser::open(doc, None));
                if let Some(mode) = self.ui.presentation.as_mut() {
                    mode.chooser = chooser;
                    mode.menu_at = None;
                }
            }
            MenuChoice::Close => self.end_presentation(),
        }
    }

    /// Go To's list: the label **Foreground**, a divider, the label **Background**, the foreground pages and then the background pages,
    /// numbered on through both, "1 Page-1" to "5 Background-2" (observed), and by name with `page`, the page shown, ticked, then **Page...**, which opens the Page dialog. The labels are
    /// inert: a click on one keeps the menu open and changes nothing; they and the divider stay in a drawing with no background page. Each kind lists at most [`MENU_PAGES`] pages.
    /// → the choice made in it.
    fn go_to_rows(&mut self, ui: &mut Ui, t: &Tokens, page: u32, pages: &Pages) -> Option<MenuChoice> {
        let mut chosen = None;
        self.presentation_label(ui, t, "Foreground", "presentation.menu.goto.foreground");
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
        ui.painter().hline(line.left() + 6.0..=line.right() - 6.0, line.center().y, egui::Stroke::new(1.0, t.separator));
        self.note("presentation.menu.goto.divider", line, true);
        self.presentation_label(ui, t, "Background", "presentation.menu.goto.background");
        let foreground = &pages.0;
        let background = &pages.1;
        // The numbering runs on through the background pages (observed): a background page's number is its place after the pages that are not backgrounds.
        let background_first = foreground.len().saturating_add(1);
        for (list, first) in [(foreground, 1_usize), (background, background_first)] {
            for (at, (id, name)) in list.iter().take(MENU_PAGES).enumerate() {
                let number = first.saturating_add(at);
                let label = format!("{number} {}", shown(name, NAME_CHARS));
                let name = format!("presentation.menu.goto.page.{id}");
                if self.presentation_row(ui, t, Row::new(&label, Trail::None, Some(*id == page), true, &name)).clicked() {
                    chosen = Some(MenuChoice::Page(*id));
                }
            }
        }
        if self.presentation_row(ui, t, Row::new("Page...", Trail::None, None, true, "presentation.menu.goto.dialog")).clicked() {
            chosen = Some(MenuChoice::PageDialog);
        }
        chosen
    }

    /// An inert label of Go To's list: no ground under the pointer, and a click on it does nothing.
    fn presentation_label(&mut self, ui: &mut Ui, t: &Tokens, label: &str, name: &str) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
        let font = theme::font(size::LABEL);
        ui.painter_at(rect).text(pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, label, font, t.text_dim);
        self.note(name, rect, true);
    }

    /// One row of the mode's menu: `ticked` is `Some` for a row that can be ticked, and `trail` is what its right end shows. A row that cannot be used is quiet. → its
    /// response.
    fn presentation_row(&mut self, ui: &mut Ui, t: &Tokens, row: Row<'_>) -> Response {
        let Row { label, trail, ticked, enabled, name } = row;
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), if enabled { Sense::click() } else { Sense::hover() });
        match ticked {
            Some(on) => crate::window::widgets::name_toggle(&resp, enabled, on, label),
            None => crate::window::widgets::name_button(&resp, enabled, label),
        }
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let ink = label_colour(t, enabled);
        if ticked == Some(true) {
            paint_tick(ui.painter(), pos2(rect.left() + 12.0, rect.center().y), 1.0, egui::Stroke::new(1.5, ink));
        }
        let font = theme::font(size::LABEL);
        let text_right = match trail {
            Trail::None => rect.right() - 8.0,
            Trail::Key(k) => {
                let galley = ui.painter().layout_no_wrap(k.to_owned(), font.clone(), t.text_dim);
                let x = rect.right() - 8.0 - galley.size().x;
                ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, t.text_dim);
                x - 8.0
            }
            Trail::Opens => {
                // A chevron: the row opens a submenu.
                let c = pos2(rect.right() - 12.0, rect.center().y);
                let stroke = egui::Stroke::new(1.2, ink);
                ui.painter().line_segment([c + vec2(-1.5, -3.0), c + vec2(1.5, 0.0)], stroke);
                ui.painter().line_segment([c + vec2(1.5, 0.0), c + vec2(-1.5, 3.0)], stroke);
                rect.right() - 24.0
            }
        };
        // A name too long for the row is cut at the edge of its room.
        let left = rect.left() + 24.0;
        let room = Rect::from_min_max(pos2(left, rect.top()), pos2(text_right.max(left), rect.bottom()));
        ui.painter_at(room).text(pos2(left, rect.center().y), Align2::LEFT_CENTER, label, font, ink);
        self.note(name, rect, enabled);
        resp
    }
}

/// What `window.state` says of the mode.
impl DiacraftApp {
    /// `null` while the mode is off; else the page shown, its name, its place among the pages shown and their count, whether those are the background pages, where it is on
    /// the screen, its picture, and the Page dialog while it is open (its pages in the list's order and the page chosen; `null` while it is closed).
    pub(crate) fn presentation_state(&self) -> Value {
        let Some(mode) = &self.ui.presentation else { return Value::Null };
        let pages = self.page_list();
        let pages = if self.presented_kind() { &pages.1 } else { &pages.0 };
        let page = self.ui.page;
        let at = pages.iter().position(|(id, _)| Some(*id) == page);
        let d = mode.drawn;
        // Where the page named is: a page chosen, or changed, since the last frame is placed as the next frame places it, from the screen of the last one.
        let placed = d.screen.zip(page).map(|(screen, page)| {
            let size = self.page_settings_now(page).unwrap_or_default().size;
            let view = View::fit_page(screen, size);
            (view.page_rect(screen, size), view.scale())
        });
        // The picture is of the page last drawn, so it is said of no other.
        let picture = d.picture.filter(|_| page == Some(d.page));
        json!({
            "page": page,
            "name": at.and_then(|i| pages.get(i)).map(|(_, n)| n.clone()),
            "number": at.map(|i| i.saturating_add(1)),
            "count": pages.len(),
            "backgrounds": self.presented_kind(),
            "pageRect": placed.map(|(r, _)| [r.min.x, r.min.y, r.width(), r.height()]),
            "pointsPerInch": placed.map(|(_, scale)| scale),
            "picture": picture.map(|p| json!({"width": p.size[0], "height": p.size[1], "litPixels": p.lit})),
            "fullScreenAsked": mode.asked_page || mode.before.is_some_and(|b| !b.full_screen),
            "pageDialog": mode.chooser.as_ref().map(PageChooser::state),
        })
    }
}

/// The place among `count` pages that `step` goes to from the place `at` (0 is the first): no wrap at either end, and no leaving.
fn stepped(at: usize, count: usize, step: Step) -> usize {
    let last = count.saturating_sub(1);
    match step {
        Step::Next => at.saturating_add(1).min(last),
        Step::Previous => at.saturating_sub(1).min(last),
    }
}

/// The words a screen reader says of the mode (a proposal): "Presentation Mode, {page name}, page {n} of {m}".
fn spoken(name: &str, number: usize, count: usize) -> String {
    format!("Presentation Mode, {name}, page {number} of {count}")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/presentation/tests.rs"]
mod tests;
