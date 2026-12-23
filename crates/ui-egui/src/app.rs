//! The DiaCraft window: a title bar, a tab row and ribbon, the Shapes window, the drawing area with its page tabs, and a
//! status bar; over them all the File view when it is open.
//!
//! The window reads the engine session and changes it only by running commands. Every frame runs under the
//! panic guard, so a bug that panics while drawing costs one frame and shows an error, not the app.

mod execute;
mod window_buttons;

pub use window_buttons::WindowButtons;

use std::cell::RefCell;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_engine::{EngineError, Session, guard, shown};
use egui::{CursorIcon, Margin, Pos2, Rect, ResizeDirection, Role, Sense, Stroke, Ui, Vec2, ViewportCommand, WidgetInfo};
use serde_json::Value;

use crate::files::file_open::Opening;
use crate::files::save::Saving;
use crate::help::ScreenTips as _;
use crate::host::control::{ControlInbox, DEFAULT_SCREENSHOT_TIMEOUT, Shot};
use crate::state::UiState;
use crate::window::theme::Tokens;
use crate::window::title_bar::APP_NAME;

/// The height of the title bar's row, in points.
pub(crate) const TOP_BAR_ROW_HEIGHT: f32 = 32.0;

/// The inner margin of the top bar, in points: the title bar is the row and this margin around it.
pub(crate) const TOP_BAR_MARGIN: Margin = Margin { left: 8, right: 8, top: 3, bottom: 3 };

/// How thick the strip along each edge of an app-drawn frame is, in points, where a press resizes the window.
const EDGE: f32 = 4.0;

/// The side of the square at each corner of an app-drawn frame, in points. It lies in the top bar's margin, clear
/// of the window buttons.
const CORNER: f32 = 8.0;

/// How soon after a panic in a frame the next frame is asked for, so the notice shows without waiting for input.
/// Not at once: a panic that happens every frame is then a frame every 100 ms, not a frame as fast as the screen goes.
const PANIC_REPAINT: Duration = Duration::from_millis(100);

/// The most controls a frame remembers by name for `ui.elements`.
const MAX_ELEMENTS: usize = 4096;

/// The name the engine gives a drawing that has none yet; the window calls such a drawing `Drawing1`, `Drawing2`...
const UNNAMED: &str = "Untitled";

/// A window button an app-drawn frame has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowButton {
    Minimize,
    Maximize,
    Close,
}

/// Where a [`Probe`] runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage<'a> {
    /// At the start of drawing a frame.
    Frame,
    /// At the start of handling a control request, with its method.
    Request(&'a str),
    /// Inside a panel's contents, in the middle of drawing the frame: `top_bar`, `status_bar` or `canvas`.
    Panel(&'a str),
}

/// A control the last frame drew: where it is and whether it can be used. `ui.elements` lists them, so that a test or an
/// agent can find a control by name and click it.
#[derive(Clone, Debug)]
pub struct Element {
    pub name: String,
    pub rect: Rect,
    pub enabled: bool,
}

/// The DiaCraft window.
pub struct DiacraftApp {
    pub(crate) session: Session,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) recovery: crate::files::recovery::Recovery,
    pub(crate) artwork: crate::window::branding::Artwork,
    /// Where the artwork and the licence list come from: the host of the browser, which fetches them, or (with none) the program itself (`asset_host.rs`).
    pub(crate) assets: crate::host::asset_host::Source,
    /// The page's side of the stencil files the browser fetches (`stencil_host.rs`); `None` where the engine reads them itself.
    pub(crate) stencil_host: Option<Arc<dyn crate::host::stencil_host::StencilHost>>,
    /// The list of licences, made when its window first opens (`licenses.rs`).
    pub(crate) licence_list: crate::window::licenses::Listing,
    /// The git release and the year the splash and About panel say (`splash.rs`): what the application handed the engine, until a test gives its own.
    pub(crate) build: diacraft_engine::build_info::BuildInfo,
    /// The time the window's own logic reads (`clock.rs`): the machine's, or a test's that stands still until it is advanced.
    pub(crate) clock: crate::window::clock::Clock,
    /// Where the locale of dates is read from, which says on what day the date picker's weeks begin (`date_picker.rs`): the system's, until a test gives its own.
    pub(crate) date_locale: diacraft_engine::prefs::LocaleSource,
    /// Opening files: the dialog, the thread that reads, the message about a file that would not open.
    pub(crate) opening: Opening,
    /// Saving, and the question about unsaved changes.
    pub(crate) saving: Saving,
    /// Exporting a page as a picture.
    pub(crate) exporting: crate::files::export::Exporting,
    /// Files in a window with no file system and no threads (the browser): the host, the card that names a file, what is being handed over (`file_host.rs`).
    pub(crate) hosting: crate::host::file_host::Hosting,
    /// The page of the browser the window is in: its host, and what the window asked of it (`page_host.rs`).
    pub(crate) page: crate::host::page_host::Page,
    pub(crate) control: Option<ControlInbox>,
    /// The folders the control channel's requests may read and write (`--automation-read-root`, `--automation-write-root`; `diacraft_engine::file_access`): `None`, anywhere
    /// the person can. What the person does in the window is never confined by them.
    pub(crate) automation_roots: Option<Arc<AutomationRoots>>,
    /// `window.followLink` may open an address (`--automation-open-links`, set by [`DiacraftApp::with_automation_open_links`] at the start and by nothing else).
    pub(crate) automation_open_links: bool,
    /// The status bar's notice, with its kind and when it was first shown (`notice.rs`).
    pub(crate) notice: Option<crate::window::notice::Notice>,
    pub(crate) frames: u64,
    pub(crate) ui_panics: u64,
    pub(crate) screenshot: Option<Shot>,
    pub(crate) screenshot_timeout: Duration,
    /// When the window closes after `app.quit`: a reading of the window's clock (`clock.rs`), so a test's clock decides when, and not the machine's speed.
    pub(crate) quit_at: Option<Duration>,
    pub(crate) quit_sent: bool,
    /// Whether the window's fonts have been handed to egui (on the first pass).
    fonts_installed: bool,
    /// Optional interface faces prepared off the UI thread and installed once.
    interface_fonts: Option<crate::window::fonts::Preparation>,
    window_buttons: Option<WindowButtons>,
    pub(crate) title_bar_double_click: fn(bool) -> Option<ViewportCommand>,
    probe: RefCell<Option<Probe>>,
    /// What the window itself remembers (`state`).
    pub(crate) ui: UiState,
    /// The theme egui was last given.
    applied_theme: Option<egui::Theme>,
    /// The window title last sent to the desktop.
    sent_title: Option<String>,
    /// Which drawing this is among those made in this window: `Drawing1`, `Drawing2`...
    pub(crate) drawing_number: u32,
    /// The controls the last frame drew, and the ones this frame has drawn so far.
    drawn: Vec<Element>,
    last_elements: Vec<Element>,
    /// Input events from the control channel, handed to egui at the start of the next frame.
    pub(crate) synthetic: Vec<egui::Event>,
    /// The host's system clipboard (`system_clipboard.rs`), which takes a copy as one item in several formats; `None` in a browser and in a test.
    pub(crate) system_clipboard: Option<Box<dyn crate::host::system_clipboard::SystemClipboard>>,
    /// The copy and the paste on their way to and from the system clipboard, and how its keys arrive (`system_clipboard/window.rs`).
    pub(crate) board: crate::host::system_clipboard::Board,
    /// The system's bin, when the host gave the window one, and a file on its way there (`system_bin.rs`).
    pub(crate) binning: crate::host::system_bin::Binning,
    /// The list of recent drawings' menu and its number (`recent_menu.rs`).
    pub(crate) recent_menu: crate::backstage::recent_menu::RecentMenu,
    /// A request of the control channel is being answered: what it asks is a program's, as the input it hands over is (`synthetic_frame`).
    pub(crate) in_control_request: bool,
    /// The person's settings, when the program that made the window opened them (`prefs_host.rs`): saved after a quiet period and when the window closes.
    pub(crate) prefs: Option<crate::host::prefs_host::Profile<crate::host::prefs_host::WindowPrefs>>,
    /// The list of recent drawings (`recent.rs`): none unless the program that made the window opened one (the desktop app does; the browser version keeps none).
    pub(crate) recent: diacraft_engine::prefs::RecentStore,
    /// The files of My Shapes the program gave the window, kept so that a new session the window opens a file in has them too.
    pub(crate) my_shapes: Option<Arc<dyn diacraft_engine::prefs::MyShapesStore>>,
    /// The frame now being drawn was handed input from the control channel ([`DiacraftApp::next_input_frame`]), so it runs under the automation roots, and so does everything
    /// it does (a save, an export, a card answered, a thread started). Set when the input is handed over, and put down when the pass that draws with it has ended.
    pub(crate) synthetic_frame: bool,
}

/// Code that runs inside the panic guard at the start of each frame and control request, and inside each panel. It
/// exists so a test can make the guard's entry points, and a panic in the middle of a frame, and see the window go
/// on; the app installs none.
pub type Probe = Box<dyn FnMut(Stage<'_>)>;

impl DiacraftApp {
    /// A window on `session`. With a `control` inbox, the window answers the requests the control channel
    /// puts in it.
    pub fn new(session: Session, control: Option<ControlInbox>) -> DiacraftApp {
        let drawing_number = u32::from(session.document().is_some());
        let mut app = DiacraftApp {
            session,
            #[cfg(not(target_arch = "wasm32"))]
            recovery: crate::files::recovery::Recovery::default(),
            artwork: crate::window::branding::Artwork::default(),
            assets: crate::host::asset_host::Source::default(),
            stencil_host: None,
            licence_list: crate::window::licenses::Listing::default(),
            build: diacraft_engine::build_info::get(),
            clock: crate::window::clock::Clock::real(),
            date_locale: diacraft_engine::prefs::LocaleSource::System,
            opening: Opening::default(),
            saving: Saving::default(),
            exporting: crate::files::export::Exporting::default(),
            hosting: crate::host::file_host::Hosting::default(),
            page: crate::host::page_host::Page::default(),
            control,
            automation_roots: None,
            automation_open_links: false,
            notice: None,
            frames: 0,
            ui_panics: 0,
            screenshot: None,
            screenshot_timeout: DEFAULT_SCREENSHOT_TIMEOUT,
            quit_at: None,
            quit_sent: false,
            fonts_installed: false,
            interface_fonts: None,
            window_buttons: None,
            title_bar_double_click: |maximized| Some(ViewportCommand::Maximized(!maximized)),
            probe: RefCell::new(None),
            ui: UiState::default(),
            applied_theme: None,
            sent_title: None,
            drawing_number,
            drawn: Vec::new(),
            last_elements: Vec::new(),
            synthetic: Vec::new(),
            system_clipboard: None,
            board: Default::default(),
            binning: Default::default(),
            recent_menu: Default::default(),
            in_control_request: false,
            prefs: None,
            recent: diacraft_engine::prefs::RecentStore::off(),
            my_shapes: None,
            synthetic_frame: false,
        };
        // The View settings of the drawing the window starts on are the drawing's.
        app.showed_drawings_window_settings();
        // The native host opens a blank page before showing its first frame. Setup Cancel
        // leaves the requested template page when that automatic drawing is still untouched.
        if let [(command, params)] = app.session.journal()
            && command == "file.new"
            && params.as_object().is_some_and(serde_json::Map::is_empty)
        {
            app.ui.new_page.initial_blank = Some(app.session.revision());
        }
        app
    }

    /// The session the window shows.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Runs the command `id` with `params`: how the window changes anything. The window's own commands (zoom, panels, tabs,
    /// the page shown) are run here; the others go to the engine. A command that panics leaves the session as it was and
    /// puts a notice in the status bar.
    pub fn execute(&mut self, id: &str, params: &Value) -> diacraft_engine::Result<Value> {
        // What a lock made a command pass over is said once the outermost command has ended, whatever window command wrapped the engine's.
        self.ui.exec_depth = self.ui.exec_depth.saturating_add(1);
        let result = self.execute_one(id, params);
        self.ui.exec_depth = self.ui.exec_depth.saturating_sub(1);
        // A command that ends what the mini toolbar is for closes it (`mini_toolbar.rs`).
        self.mini_after_command(id);
        if self.ui.exec_depth == 0 {
            // A command that needs a stencil's file that has not come waits for it, and runs again when it has (`stencil_host.rs`).
            if let Err(error @ EngineError::NotLoaded { .. }) = &result {
                self.wait_for_stencil(id, params, error);
            }
            // A command that selects, or that shows another page or drawing, forgets the click a paste would go to.
            self.forget_stale_click();
            // The outer command has cleared the previous notice. Show the notes gathered by its inner commands.
            let kept: Vec<String> = [self.ui.lock_note.take(), self.ui.follow_note.take(), self.ui.copy_note.take()].into_iter().flatten().collect();
            if !kept.is_empty() {
                self.set_notice(&kept.join(" "));
            }
        }
        result
    }

    /// [`DiacraftApp::execute`] of one command, at any depth.
    fn execute_one(&mut self, id: &str, params: &Value) -> diacraft_engine::Result<Value> {
        // An Undo of a command that closed the text editor opens it again (`edit/typing/reopen.rs`): what is open is read before it is sent.
        let closed = self.editor_closed_by(id);
        // A label being typed is sent before a command changes the drawing or the page on view. Copy and Cut of characters selected
        // in the box are the box's own.
        if crate::commands::ends_text_edit(id) && !self.acts_on_the_box_text(id) {
            self.commit_pending_text();
        }
        let editor_step = self.editor_step(id, closed);
        // A command that may make the page grow (Auto Size) is watched, so that the view follows a drawing the engine carried.
        let growth = self.watch_growth(id, params);
        let result = match self.run_window_command(id, params) {
            Some(result) => result,
            None => self.session.execute(id, params),
        };
        self.after_command(id, params, &result, growth);
        self.editor_stepped(result.is_ok(), editor_step);
        result
    }

    /// A new unnamed drawing is the next in the count that names it ("Drawing2").
    pub(crate) fn numbered_another_drawing(&mut self) {
        self.drawing_number = self.drawing_number.saturating_add(1);
    }

    /// A template's answer (`file.new {template}`, `file.open` of a template) carries `stencils`: the stencils the template opened. The stencil shown is then
    /// the first of them, and not the one the drawing before it was showing; a plain `file.open` and a blank `file.new` carry
    /// none and leave what is shown as it is.
    pub(crate) fn showed_template_stencils(&mut self, result: &Value) {
        if result.get("stencils").is_some() {
            self.ui.stencils.current = None;
            self.ui.stencils.order.clear();
        }
        // Both drawing-replacement paths invalidate the catalogue before this hook. Refresh it now:
        // API state and the filter must follow the new stencil even while Shapes is collapsed.
        self.stencil_list();
    }

    /// A new drawing replaced the old one: it has its own name and shows its first page, fitted. `result` is the answer of `file.new`.
    pub(crate) fn began_new_drawing(&mut self, result: &Value) {
        // A drawing made from a template is what the next template's detail takes its units from.
        self.ui.new_page.remember_units(result);
        self.drawing_replaced();
        // The files of the drawing that was replaced are not fetched for it any more.
        self.forget_prefetch();
        self.numbered_another_drawing();
        // The stencils open are the new drawing's: a template names the ones it opens.
        self.ui.stencils.forget_list();
        self.showed_template_stencils(result);
        self.ui.page = None;
        self.ui.views.clear();
        self.ui.pictures.reset();
        self.ui.print.began_another_drawing();
        self.ui.backstage = None;
        self.edit_reset();
        self.clear_drawing_notice();
        self.opening.forget_reading();
        self.opening.banner = None;
        // The view toggles are the new drawing's, not where the last file left them: a drawing with no windows part shows the grid, the rulers and
        // the guides on (the new drawing), the connection points off, and one made from a template shows what the template's window holds
        // (`window_settings.rs`).
        self.showed_drawings_window_settings();
    }

    /// The clock the window reads the time from.
    pub fn clock(&self) -> &crate::window::clock::Clock {
        &self.clock
    }

    /// Starts with `notice` in the status bar: something the person should know. It is escaped and cut short.
    pub fn with_notice(mut self, notice: impl AsRef<str>) -> DiacraftApp {
        self.set_notice(notice.as_ref());
        self
    }

    /// Keeps the files the control channel's requests reach to `roots` (the flags `--automation-read-root` and `--automation-write-root`): a request that names a file to read
    /// or write runs with them in force, on the thread it runs on and on any thread it starts, and what the person does in the window (its dialogs, a file named on the command
    /// line, a drop) does not. `None`: no roots, so any path the person can reach, as it has been.
    pub fn with_automation_roots(mut self, roots: Option<Arc<AutomationRoots>>) -> DiacraftApp {
        self.automation_roots = roots;
        self
    }

    /// The app draws the window frame: the top bar carries the window buttons, and its empty part moves the
    /// window. The frame always has a close button; if `buttons` has none, one is added at the right end.
    pub fn with_window_buttons(mut self, mut buttons: WindowButtons) -> DiacraftApp {
        if !buttons.left.contains(&WindowButton::Close) && !buttons.right.contains(&WindowButton::Close) {
            buttons.right.push(WindowButton::Close);
        }
        self.window_buttons = Some(buttons);
        self
    }

    /// The host's action for a double click on an app-drawn title bar, given whether the window is maximized.
    pub fn with_title_bar_double_click(mut self, action: fn(bool) -> Option<ViewportCommand>) -> Self {
        self.title_bar_double_click = action;
        self
    }

    /// Sets all the text of the window in `fonts`, the one set of faces the application found at its start: the page's pictures, the sheets of
    /// the Print view, a print, and the list of the Font box. The application gives the same faces to the engine
    /// (`diacraft_engine::measure::start_system_fonts` does both), so that a block sized by a commit is drawn in the faces it was sized in.
    ///
    /// **This does not wait for the faces.** They may still be being read from the machine's folders (seconds, on a cold disk): the first frame
    /// is drawn without them, and each document consumer takes them on its own thread, where it waits, when it first has work.
    /// Native interface text prefers an open sans family from the same database, loaded on its own worker.
    /// Web builds keep the initial bundled/craft-fonts interface faces.
    pub fn with_fonts(mut self, fonts: diacraft_engine::measure::SharedFonts) -> DiacraftApp {
        let interface = fonts.clone();
        self.interface_fonts = crate::window::fonts::Preparation::start(move || crate::window::fonts::font_definitions_with(&interface.get()));
        self.set_picture_source(crate::canvas::picture::PictureSource::shared(fonts.clone()));
        self.ui.theme_preview.pictures = crate::canvas::picture::Pictures::threaded(crate::canvas::render_worker::shared_drawer(fonts.clone()));
        self.ui.print.preview =
            crate::backstage::print::print_preview::Preview::threaded_with(crate::canvas::render_worker::shared_drawer(fonts.clone()));
        self.ui.print.fonts = crate::backstage::print::PrintFonts::Shared(fonts.clone());
        self.ui.format.fonts = crate::window::font_list::FontList::with_scan(crate::window::font_list::shared_scan(fonts.clone()));
        self.ui.format.shared = Some(fonts);
        self
    }

    /// Draws the pages of every view with the drawers `make` gives, one for each worker that starts: a view's picture worker starts when it first has a picture to draw, and starts
    /// again after the view was hidden. With `inline` the drawers run on the calling thread, at once. For tests that open several views and want to say when each picture comes.
    pub fn with_view_drawers(
        mut self,
        make: impl Fn() -> crate::canvas::render_worker::MakeDrawer + Send + Sync + 'static,
        inline: bool,
    ) -> DiacraftApp {
        self.set_picture_source(crate::canvas::picture::PictureSource::custom(make, inline));
        self
    }

    /// While the scan of the machine's faces goes (`with_fonts`, `with_font_watch`), a frame is asked for every tenth of a second, so that the face the Font box
    /// names is read again when the scan ends (the format view's key holds whether the faces are in hand, `format.rs`). It asks for nothing once they are.
    pub(crate) fn watch_fonts(&mut self, ctx: &egui::Context) {
        if self.ui.format.shared.as_ref().is_some_and(|fonts| fonts.try_get().is_none()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if let Some(preparation) = &self.interface_fonts {
            if let Some(result) = preparation.poll() {
                self.interface_fonts = None;
                match result {
                    Ok(definitions) => ctx.set_fonts(definitions),
                    Err(error) => log::warn!("interface fonts could not load ({error}); keeping the bundled faces"),
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
    }

    /// Whether the app draws the window frame.
    pub(crate) fn has_window_buttons(&self) -> bool {
        self.window_buttons.is_some()
    }

    /// The window buttons of a frame the app draws.
    pub(crate) fn window_buttons_layout(&self) -> Option<WindowButtons> {
        self.window_buttons.clone()
    }

    /// The name the window gives the drawing: its own title, or `Drawing1`, `Drawing2`... for one the engine calls
    /// `Untitled`. A project rule: the numbering is the window's, counted from the first drawing it made.
    ///
    /// **A drawing opened from a file is named by the file** (`plan.vsdx`), not by the title in its properties: the file's name is
    /// what a person knows it by. A project rule.
    pub fn display_name(&self) -> String {
        self.name_of(self.session.source(), self.session.document())
    }

    /// The name of the drawing itself, **whichever document is active** (`display_name` names the active one, and a master window has no file): what the question about unsaved changes
    /// and a recovery copy call it.
    pub(crate) fn drawing_name(&self) -> String {
        self.name_of(self.session.drawing_source(), self.session.drawing_document())
    }

    /// The name of the document `doc` read from `source`, by the rules of [`DiacraftApp::display_name`].
    fn name_of(&self, source: Option<&diacraft_engine::file::OpenFile>, doc: Option<&diacraft_engine::doc::Document>) -> String {
        let file_name = source.and_then(|f| f.path().file_name()).map(|n| shown(&n.to_string_lossy(), 64));
        match doc {
            None => APP_NAME.to_owned(),
            Some(_) if file_name.is_some() => file_name.unwrap_or_default(),
            // A copy of a file (Open a copy) is named after it until it has a file of its own.
            Some(_) if self.recent_menu.copy_name().is_some() => self.recent_menu.copy_name().map(str::to_owned).unwrap_or_default(),
            Some(doc) if doc.title.is_empty() || &*doc.title == UNNAMED => format!("Drawing{}", self.drawing_number.max(1)),
            Some(doc) => shown(&doc.title, 64),
        }
    }

    /// The window's title: the name of the view in front followed by the application's: the drawing's name, and with several views a colon and the view's number.
    ///
    /// **A drawing with changes that are not saved has a star before its name** (a project rule: no spec says how the reference app shows it). A label
    /// being typed, not yet sent to the drawing, counts: it is a change that a close would lose.
    pub fn window_title(&self) -> String {
        match self.session.document() {
            None => APP_NAME.to_owned(),
            Some(_) => format!("{} - {APP_NAME}", self.active_view_title()),
        }
    }

    /// What the status line says of the document: `No document open`, or `Drawing1 · 2 pages`.
    pub fn status_text(&self) -> String {
        match self.session.document() {
            None => "No document open".to_owned(),
            Some(doc) => {
                let pages = doc.pages.len();
                format!("{} · {pages} {}", self.display_name(), if pages == 1 { "page" } else { "pages" })
            }
        }
    }

    /// Whether `app.quit` has been asked for: the window is about to close, or has been told to.
    pub fn quit_requested(&self) -> bool {
        self.quit_at.is_some() || self.quit_sent
    }

    /// The input events the control channel queued for the next frame: up to and including the first press, release or key, so
    /// the events after it meet a frame that has seen the pointer where it was. The desktop app hands them to egui from
    /// `raw_input_hook`; a test that drives the window by hand does the same.
    ///
    /// **A frame that is handed any of it is under the automation roots** (`synthetic_frame`): the input is the control channel's, so what it presses, types or answers is a
    /// request's, and a key that saves or a button that replaces a file is kept to the folders granted as the request that queued it was.
    pub fn next_input_frame(&mut self) -> Vec<egui::Event> {
        let n = self.synthetic_frame_len();
        if n > 0 {
            self.synthetic_frame = true;
        }
        self.synthetic.drain(..n).collect()
    }

    /// The controls the last frame drew, by name.
    pub fn elements(&self) -> &[Element] {
        &self.last_elements
    }

    /// The control the last frame drew under `name`.
    pub fn element(&self, name: &str) -> Option<&Element> {
        self.last_elements.iter().find(|e| e.name == name)
    }

    /// Remembers that this frame drew a control, for [`DiacraftApp::elements`].
    pub(crate) fn note(&mut self, name: impl Into<String>, rect: Rect, enabled: bool) {
        if self.drawn.len() < MAX_ELEMENTS {
            self.drawn.push(Element { name: name.into(), rect, enabled });
        }
    }

    /// Where this frame has drawn the control `name` so far.
    pub(crate) fn drawn_element(&self, name: &str) -> Option<Rect> {
        self.drawn.iter().find(|e| e.name == name).map(|e| e.rect)
    }

    /// Whether this frame has drawn a control whose name starts with `prefix` so far.
    pub(crate) fn drew_under(&self, prefix: &str) -> bool {
        self.drawn.iter().any(|e| e.name.starts_with(prefix))
    }

    pub(crate) fn run_probe(&self, stage: Stage<'_>) {
        // A probe that is running (and panicked, say) is not run again from inside itself.
        if let Ok(mut probe) = self.probe.try_borrow_mut()
            && let Some(probe) = probe.as_mut()
        {
            probe(stage);
        }
    }

    /// Runs `f` under the panic guard. A panic is counted and shown as a notice, another frame is asked for soon so
    /// the notice shows and the frame that was cut short is drawn again, and `None` comes back.
    fn guarded<T>(&mut self, ctx: &egui::Context, what: &str, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        match guard::catch_panic(|| f(self)) {
            Ok(value) => Some(value),
            Err(msg) => {
                self.ui_panics += 1;
                self.set_notice(&format!("internal error in the {what}: {msg} (the window carries on; please report this bug)"));
                ctx.request_repaint_after(PANIC_REPAINT);
                None
            }
        }
    }

    fn draw(&mut self, ui: &mut Ui, tokens: Tokens) {
        self.drawn.clear();
        self.follow_display_language();
        if self.presenting() {
            // Presentation Mode: the page alone, and none of the window's furniture (`presentation.rs`).
            self.draw_presentation(ui, tokens);
        } else {
            self.draw_window(ui, tokens);
        }
        // The Help pane above a dialog, before the dialogs read their keys: its links take Enter first (`help/over_dialog.rs`).
        self.help_over_dialog(&ui.ctx().clone(), tokens);
        // The dialogs of page setup, then the questions over them: a question asked while a dialog is open is the one to answer first.
        self.page_dialogs(&ui.ctx().clone(), tokens);
        self.doc_properties_dialog(ui.ctx(), tokens);
        #[cfg(not(target_arch = "wasm32"))]
        self.recovery_dialog(ui.ctx(), tokens);
        self.wizard_dialog(ui.ctx(), tokens);
        self.questions(&ui.ctx().clone(), tokens);
        // The card that offers to open a drawing among pasted files (`system_clipboard/paste_offer.rs`).
        self.paste_offer_card(&ui.ctx().clone(), tokens);
        // The Paste Special dialog (`paste_special.rs`).
        self.paste_special_dialog(&ui.ctx().clone(), tokens);
        // The question before Convert to Group breaks a shape from its master (`clipboard.rs`).
        self.break_master_card(&ui.ctx().clone(), tokens);
        // The question of Delete file, over the File view it is asked from (`system_bin.rs`).
        self.bin_question(&ui.ctx().clone(), tokens);
        // The question of Clear non-favorite items, and what the list's menu said, over the File view (`recent_menu.rs`).
        self.clear_question(&ui.ctx().clone(), tokens);
        self.recent_message(&ui.ctx().clone(), tokens);
        // Over everything, the splash or About panel (`splash.rs`).
        self.splash(&ui.ctx().clone(), tokens);
        // What the dialogs of this frame recorded for F1, and who has the keyboard of the pane and the dialogs (`help/context.rs`).
        self.help_take_dialogs(&ui.ctx().clone());
        // The File view draws no pane, so a press in it takes the pane's keyboard from nobody, unless a dialog is up over it.
        if !self.presenting() && (self.ui.backstage.is_none() || self.help_dialog_up()) {
            self.help_focus_update(&ui.ctx().clone());
        }
        // The ribbon's KeyTips, over the controls this frame drew.
        self.paint_keytips(&ui.ctx().clone(), &tokens);
        // The outline of a control a help link points at, over the same.
        self.help_paint_outline(&ui.ctx().clone(), &tokens);
        // Last, so that it is over the panels where they meet the edge.
        if self.window_buttons.is_some() && !self.presenting() {
            resize_edges(ui);
        }
        self.last_elements = std::mem::take(&mut self.drawn);
    }

    /// The window outside Presentation Mode: the title bar, then the File view or the ribbon, the panes, the page tabs and the drawing area.
    fn draw_window(&mut self, ui: &mut Ui, tokens: Tokens) {
        // A new drawing or a file that waits for stencils' files in the browser: the card, over the File view or the drawing (`stencil_wait.rs`). First, so that its Escape is
        // its own and does not close the File view under it.
        self.gathering_card(&ui.ctx().clone(), tokens);
        // A data set made since the last frame (an import) opens the External Data window on its tab (`panes/external_data.rs`).
        self.external_data_follow_imports();
        self.title_bar(ui, tokens);
        if let Some(page) = self.ui.backstage {
            self.backstage(ui, tokens, page);
        } else {
            // The list of recent drawings is read again the next time the File view opens (`recent.rs`).
            self.ui.recent_read = false;
            // The ShapeSheet's controls in the ribbon ask what the selection allows: the sheet is read before they do (`sheet.rs`).
            self.sheet_prepare();
            self.ribbon_panel(ui);
            // The formula bar, directly under the ribbon body while a ShapeSheet is open (`sheet/area.rs`).
            self.sheet_bar_panel(ui, tokens);
            self.status_bar(ui, tokens);
            self.shapes_window(ui, tokens);
            // The panes at the right, before the page tabs and the drawing area: the tabs run under the drawing area only.
            self.right_dock(ui, tokens);
            // The panes that float over the drawing, in a frame of their own (`inner_window.rs`).
            self.floating_panes(&ui.ctx().clone(), &tokens);
            // The External Data window below the drawing (`external_data/dock.rs`). The first panel drawn at the bottom is the lowest, so it is drawn before a ShapeSheet
            // area docked below or filling the band, which sits over it. An area beside the drawing is drawn first, so that the window runs across the drawing area only.
            let beside = self.sheet_stands_beside(ui.available_width());
            if !beside {
                self.external_data_below(ui, tokens);
            }
            // The ShapeSheet area, below or beside the drawing, or filling the band in place of it.
            let sheet_fills = self.sheet_area(ui, tokens);
            if beside {
                self.external_data_below(ui, tokens);
            }
            if !sheet_fills {
                self.page_tabs(ui, tokens);
                // The row of tabs of the drawing's views stands over the drawing area, which takes what is left (`drawing_views/tabs.rs`).
                self.view_tabs(ui, tokens);
                self.canvas(ui, tokens);
            }
            self.open_overlay(ui, tokens);
            self.sheet_focus_update(&ui.ctx().clone());
            // After the sheet's, so that a press in the External Data window's grid takes the keyboard from a sheet that had it (`external_data/grid.rs`).
            self.external_data_focus_update(&ui.ctx().clone());
            // Rows dragged out of the External Data window: where they would land is shown, and where they are let go they land (`external_data/drag.rs`).
            self.external_data_drag_frame(&ui.ctx().clone());
        }
    }

    /// Gives egui the theme the window follows, and the window's title to the desktop, when either has changed.
    fn sync_with_desktop(&mut self, ctx: &egui::Context) {
        if self.applied_theme != Some(self.ui.theme) {
            self.applied_theme = Some(self.ui.theme);
            crate::window::theme::apply(ctx, self.ui.theme);
        }
        let title = self.window_title();
        if self.sent_title.as_deref() != Some(title.as_str()) {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.sent_title = Some(title);
        }
    }

    /// Names the root of the accessibility tree, the window, by the title the desktop was sent. Assistive technology names the
    /// window by that node (on Linux the AT-SPI window's name, which a screen reader says and desktop tools match against the
    /// title bar's), and egui makes it afresh each pass with no name. Does nothing while no assistive technology asked for the tree.
    fn name_accessibility_root(&self, ctx: &egui::Context) {
        if let Some(title) = self.sent_title.as_deref() {
            ctx.accesskit_node_builder(egui::accesskit_root_id(), |node| node.set_label(title));
        }
    }
}

impl DiacraftApp {
    /// What a frame does, in the order it does it (the window's `ui`, run under the automation roots when the frame was handed the control channel's input).
    fn draw_frame(&mut self, ui: &mut Ui, ctx: &egui::Context, tokens: Tokens) {
        self.run_probe(Stage::Frame);
        // What the tips of this frame may show (`help/tips.rs`).
        self.apply_tip_rules(ctx);
        // A key press that typed a character (AltGr's) is the text's: out of the frame before any key, field or text box reads it (`shortcuts.rs`).
        crate::commands::shortcuts::let_typed_text_win(ctx);
        if self.presenting() {
            self.draw_presenting_frame(ui, ctx, tokens);
            return;
        }
        // The clipboard's keys, where they arrive as keys, are taken before any key, field or text box reads them.
        self.run_raw_clipboard_keys(ctx);
        // A value typed in a field of a pane is sent before the title bar, the ribbon or the File view act on a click that leaves the field: a Save,
        // an Undo or an Open that the click makes finds the value in the drawing (`panes/fields.rs`).
        self.flush_edits(ctx);
        self.watch_fonts(ctx);
        self.prepare_shape_filter_keys(ctx);
        // Escape dismisses the splash before anything else can take it (`splash.rs`).
        self.splash_keys(ctx);
        // The search box's keys while it has the keyboard, before the sheet's, the help pane's, the shortcuts and the drawing's: Escape, the arrows and F1 are its (`help/search.rs`).
        self.run_search_keys(ctx);
        // F1, before any other key takes it (`help/context.rs`).
        self.run_context_help_key(ctx);
        // The ShapeSheet's keys while it has the focus: before the shortcuts and the drawing's keys, which then stand aside (`sheet/keys.rs`).
        self.run_sheet_keys(ctx);
        // The Help pane's keys while it has the keyboard, before the shortcuts and the drawing's keys (`help.rs`).
        self.run_help_keys(ctx);
        // Escape gives the keyboard of the External Data window's grid back to the drawing (`external_data/grid.rs`).
        self.run_external_data_keys(ctx);
        // A paste the page raised itself (the browser's paste event) is the frame's, beside egui's own.
        self.take_page_paste();
        self.run_shortcuts(ctx);
        self.run_edit_keys(ctx);
        // What the page fetched of the stencil files is handed to the engine, and the command that waited for one runs again (`stencil_host.rs`).
        self.poll_stencil_files(ctx);
        // The data files that were read are put to their use, and the data sets that are due by their own clock are refreshed (`features/data/refresh.rs`).
        self.advance_refresh(ctx);
        // A notice whose time is up is not drawn; one the frame shows starts its time, and the frame asks for the next at the moment it ends.
        self.expire_notice();
        self.draw(ui, tokens);
        self.time_notice(ctx);
        // What this frame did to the drawing (an edit, a save, a new drawing) is known to the browser now, which asks before the page is left while there are changes.
        self.sync_leave_guard();
        // The answers of the system clipboard, and then what a copy or a cut of this frame put aside for it (`system_clipboard/window.rs`).
        self.advance_system_clipboard(ctx);
        if let Some(copy) = self.take_system_copy() {
            self.send_system_copy(ctx, copy);
        }
        // F5 or a command of this frame started or ended Presentation Mode: the system is asked now, in this frame (`presentation.rs`).
        self.advance_presentation(ctx);
    }

    /// A frame of Presentation Mode: its own keys and nothing else's, the page, and what the mode asks of the system.
    fn draw_presenting_frame(&mut self, ui: &mut Ui, ctx: &egui::Context, tokens: Tokens) {
        self.watch_fonts(ctx);
        self.splash_keys(ctx);
        // In the mode's Page dialog F1 is the dialog's, as in any dialog; the mode takes no other key of the window's.
        if self.presentation_page_dialog_open() {
            self.run_context_help_key(ctx);
        }
        self.presentation_keys(ctx);
        self.expire_notice();
        self.draw(ui, tokens);
        self.time_notice(ctx);
        self.sync_leave_guard();
        self.advance_system_clipboard(ctx);
        self.advance_presentation(ctx);
    }
}

impl eframe::App for DiacraftApp {
    /// Answers the control channel, and moves a screenshot or a quit along. Runs before every frame, and
    /// also while the window is hidden, so the channel still answers a minimised window.
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // No command is running between frames: a command that unwound past `execute` (a panic the guard turned into a notice) leaves no depth behind.
        self.ui.exec_depth = 0;
        // Snapping and the painted grid use this frame's display, including input handled before the canvas or while a dialog covers it.
        self.ui.scaling = f64::from(ctx.pixels_per_point());
        // Before any text is laid out: egui's own default fonts (empty, with `default_fonts` off) never draw.
        if !self.fonts_installed {
            self.fonts_installed = true;
            // Native optional faces are loaded and validated by with_fonts' worker. Browser inputs
            // are compile-time bundled bytes only; there is no filesystem or native worker there.
            let definitions = if cfg!(target_arch = "wasm32") {
                crate::window::fonts::font_definitions_with(&diacraft_fonts::FontDb::bundled())
            } else {
                crate::window::fonts::font_definitions()
            };
            ctx.set_fonts(definitions);
        }
        self.guarded(ctx, "control channel", |app| {
            app.sync_with_desktop(ctx);
            // With a host (the browser): the work that waited for a frame is done, and what the page has for the window is taken (`file_host.rs`).
            app.run_deferred(ctx);
            app.advance_host(ctx);
            app.advance_page(ctx);
            app.advance_open(ctx);
            // Before the close is asked about: a close ends Presentation Mode first (`presentation.rs`).
            app.advance_presentation(ctx);
            // A file on its way to the system's bin (Delete file, `system_bin.rs`).
            app.advance_bin(ctx);
            app.advance_save(ctx);
            app.advance_export(ctx);
            app.advance_print(ctx);
            app.advance_stencil_dialog(ctx);
            app.advance_compare(ctx);
            app.advance_insert(ctx);
            app.advance_dictionary(ctx);
            app.advance_fetched_dictionaries(ctx);
            app.advance_catalog(ctx);
            // After every dialog's answer has been taken: the choosers nobody waits for, and the log of which file dialog opened or closed.
            app.advance_file_dialogs();
            // After what a click asked: a web address waits for the window's activation token (`link_open.rs`).
            app.advance_activation(ctx, frame);
            app.advance_prefs(ctx);
            #[cfg(not(target_arch = "wasm32"))]
            app.advance_recovery(ctx);
            app.drain_control(ctx);
            app.advance_screenshot(ctx);
            app.advance_quit(ctx);
            #[cfg(not(target_arch = "wasm32"))]
            app.advance_document_opens(ctx);
        });
    }

    /// The window closes: the settings are saved now, whatever the quiet period says, and the host's clipboard is let go, which hands over what it holds.
    fn on_exit(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if !std::thread::panicking() {
            self.retire_recovery_at_exit();
        }
        self.flush_prefs();
        // What waits for an answer is let go before the host.
        self.board = Default::default();
        self.system_clipboard = None;
    }

    /// Collect native file drops and hand the control channel's queued pointer and keyboard input to egui.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(opens) = &self.opening.desktop {
            opens.take_dropped_files(raw_input);
        }
        raw_input.events.extend(self.next_input_frame());
        // Fingers on the drawing and the masters are the window's: their touches and the pointer events made of them are taken out before egui reads them (`touch.rs`).
        self.guarded(ctx, "touch", |app| app.touch_input(ctx, &mut raw_input.events));
        // The ribbon's KeyTips read the keys before egui does: while their boxes show, no key reaches a text box, the focus or a shortcut (`ribbon/keytips.rs`).
        self.guarded(ctx, "keytips", |app| app.keytips_input(ctx, &mut raw_input.events));
        // The mini toolbar's Tab and arrow keys (`mini_toolbar.rs`), before the vertex editor's, which would take Tab too.
        self.guarded(ctx, "mini toolbar", |app| app.mini_input(ctx, &mut raw_input.events));
        // The vertex editor's keys (Tab, the arrows and Insert while the Pencil shows marks) are the window's too, before egui moves its focus with them (`edit/drawing/points.rs`).
        self.guarded(ctx, "points", |app| app.points_input(ctx, &mut raw_input.events));
        if !self.synthetic.is_empty() {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frames += 1;
        let ctx = ui.ctx().clone();
        let tokens = Tokens::for_theme(ctx.theme());
        // A frame that was handed the control channel's input is drawn as automation, under the roots when there are any: what that input does is a request's (gaps A2 and A5).
        let (synthetic, roots) = (self.synthetic_frame, self.automation_roots.clone());
        self.guarded(&ctx, "window", |app| {
            if synthetic {
                file_access::confine_automation(roots.as_ref(), || app.draw_frame(ui, &ctx, tokens));
            } else {
                app.draw_frame(ui, &ctx, tokens);
            }
            // What the pointer selected, or a page it went to, forgets the click on empty paper.
            app.forget_stale_click();
        });
        self.name_accessibility_root(&ctx);
        // A pass that is to be drawn again with the same input (egui's `request_discard`) is still the frame that was handed it.
        if !ctx.will_discard() {
            self.synthetic_frame = false;
        }
        if !self.synthetic.is_empty() {
            ctx.request_repaint();
        }
    }
}

/// The window manager runs the move or the resize from here, and on X11 and Wayland it keeps the button release.
/// egui would go on holding the press and the drag until the next press, and that press would start no drag on the
/// bar and no resize (found by running the window: the first drag moved it, the second did nothing; the same
/// workaround is in the sibling craft apps, which cite emilk/egui#7959). So end both now. Where the window system
/// hands the release back (Windows), this ends nothing.
pub(crate) fn handed_to_os(ctx: &egui::Context) {
    ctx.stop_dragging();
    ctx.input_mut(|i| i.pointer = Default::default());
}

/// The strips along the edges and the squares at the corners of an app-drawn frame, with what a press in each
/// resizes and the cursor over it. The frame has no border of the desktop's to grab, so these are its borders.
fn resize_zones(screen: Rect) -> [(ResizeDirection, CursorIcon, Rect); 8] {
    let (l, r, t, b) = (screen.left(), screen.right(), screen.top(), screen.bottom());
    let side = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
    [
        (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest, side(l, t, l + CORNER, t + CORNER)),
        (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast, side(r - CORNER, t, r, t + CORNER)),
        (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest, side(l, b - CORNER, l + CORNER, b)),
        (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast, side(r - CORNER, b - CORNER, r, b)),
        (ResizeDirection::North, CursorIcon::ResizeNorth, side(l + CORNER, t, r - CORNER, t + EDGE)),
        (ResizeDirection::South, CursorIcon::ResizeSouth, side(l + CORNER, b - EDGE, r - CORNER, b)),
        (ResizeDirection::West, CursorIcon::ResizeWest, side(l, t + CORNER, l + EDGE, b - CORNER)),
        (ResizeDirection::East, CursorIcon::ResizeEast, side(r - EDGE, t + CORNER, r, b - CORNER)),
    ]
}

/// Lets a press on the edge of an app-drawn frame resize the window, as the desktop's own frame would. Not in a
/// maximised or full-screen window, which has no edges to pull.
fn resize_edges(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let (maximized, fullscreen) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
    if maximized || fullscreen {
        return;
    }
    for (index, (direction, cursor, rect)) in resize_zones(ctx.content_rect()).into_iter().enumerate() {
        let response = ui.interact(rect, ui.scope_id().with(("resize_edge", index)), Sense::drag());
        if response.hovered() || response.dragged() {
            ctx.set_cursor_icon(cursor);
        }
        // On the press itself: the desktop resizes only while the button is still down.
        if response.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
            handed_to_os(&ctx);
        }
    }
}

/// One window button, drawn in code: a minus, a square or a cross.
pub(crate) fn window_button(ui: &mut Ui, button: WindowButton, t: Tokens) {
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let label = match button {
        WindowButton::Minimize => "Minimize",
        WindowButton::Maximize if maximized => "Restore",
        WindowButton::Maximize => "Maximize",
        WindowButton::Close => "Close",
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(32.0, 24.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response.screen_tip(label);
    let closing = button == WindowButton::Close;
    let (fill, ink) = match (response.hovered(), closing) {
        (true, true) => (t.close_hover_fill, t.close_hover_icon),
        (true, false) => (t.top_bar_hover, t.top_bar_text),
        (false, _) => (t.control_idle_fill, t.top_bar_text),
    };
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, fill);
        let c = rect.center();
        let stroke = Stroke::new(1.25, ink);
        let r = 5.0;
        match button {
            WindowButton::Minimize => {
                painter.hline(c.x - r..=c.x + r, c.y + 2.0, stroke);
            }
            WindowButton::Maximize => {
                painter.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(2.0 * r)), 1.0, stroke, egui::StrokeKind::Inside);
            }
            WindowButton::Close => {
                painter.line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
                painter.line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
            }
        }
    }
    if response.clicked() {
        let ctx = ui.ctx();
        ctx.send_viewport_cmd(match button {
            WindowButton::Minimize => ViewportCommand::Minimized(true),
            WindowButton::Maximize => ViewportCommand::Maximized(!maximized),
            WindowButton::Close => ViewportCommand::Close,
        });
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/app/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/ui-egui/src/app/seams.rs"]
mod seams;
