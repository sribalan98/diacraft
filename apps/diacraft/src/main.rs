//! DiaCraft desktop app.
//!
//! Usage: `diacraft [--control <port> [--automation-read-root <dir>]... [--automation-write-root <dir>]... [--automation-open-links]]
//! [--reset-graphics] [FILE]`, `diacraft --version`, `diacraft --help` (or `-h`). The options are `args.rs`'s; the control channel's methods
//! are in `docs/control-protocol.md`. A port already in use is logged and said in the status bar, and the app runs without the channel.
//! `--internal-open-address <address>`, as the first argument, is no option: on Linux the app starts itself so to hand a link's address to the
//! browser with the click's activation token (`open_link`), opens it if it passes the window's checks, and ends.
//!
//! A start that fails says so (`failure`) after the graphics tries (`fallback`); a graphics test that crashes or blocks does not keep the next
//! start from opening (`graphics`, `marker`); and a start that ends before its window is ready is reported by the next one (`sentinel`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use diacraft_desktop::args::{self, Action, Options, USAGE, splash_enabled};
use diacraft_desktop::failure::{self, Cause};
use diacraft_desktop::fallback::{self, Climb, Rung, Step};
use diacraft_desktop::graphics::{GraphicsEnv, Memory, System};
use diacraft_desktop::marker::{self, Store};
use diacraft_desktop::sentinel::{self, Sentinel};
use diacraft_desktop::{control_server, dialogs, logging, printing, startup, system_clipboard};
use diacraft_engine::guard;
use diacraft_engine::prefs::{MyShapesStore, RecentStore};
use diacraft_ui_egui::prefs_host::{Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, WindowButton, WindowButtons};

/// mimalloc is the global allocator of the desktop app on every target but the browser's. Opening, saving and re-reading a large
/// drawing is mostly many small allocations and frees, and mimalloc does them in less CPU time than the system's allocator. Our budgets count our own
/// allocations, not the allocator's overhead, so they are unchanged. The web build never compiles it (`Cargo.toml` takes it for the other targets only).
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The id the desktop knows the app by (the Wayland app id, the launcher's name).
const APP_ID: &str = "app.diacraft";

/// The window's size when it opens, and the smallest it can be made, in points.
const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];
const MIN_WINDOW_SIZE: [f32; 2] = [480.0, 320.0];

/// What the window's creator needs, kept until a try makes the window: a try that fails before the app is built leaves it for the next.
struct Launch {
    fonts: diacraft_engine::measure::SharedFonts,
    roots: Option<Arc<diacraft_engine::file_access::AutomationRoots>>,
    control_port: Option<u16>,
    /// `--automation-open-links`.
    open_links: bool,
    /// The language to start the window in (`--lang`, `DIACRAFT_LANG`): `None` leaves the person's setting.
    language: Option<String>,
    path: Option<PathBuf>,
    /// Document requests belong to this launch, so a graphics retry keeps files received before a window exists.
    #[cfg(not(target_arch = "wasm32"))]
    document_opens: diacraft_ui_egui::DocumentOpens,
    /// The notices the window starts with besides the control server's and the graphics': the window icon's, the settings', the list of recent drawings' and My Shapes'.
    notes: [Option<String>; 4],
    profile: Profile<WindowPrefs>,
    /// The list of recent drawings: `recent.toml` in the platform's folder for state, none under `DIACRAFT_NO_PREFS`.
    recent: RecentStore,
    /// The stencils the person keeps: the `My Shapes` folder, in memory for the run where there is none.
    my_shapes: Arc<dyn MyShapesStore>,
    /// Where Delete file's safety copies go (Windows): `deleted-copies` beside the list of recent drawings, in DiaCraft's folder for state; `None` with no such folder.
    copies: Option<std::path::PathBuf>,
    /// This start's mark (`sentinel`): the window takes it away once it is ready, and says which earlier starts did not finish.
    start: Arc<Sentinel>,
}

/// Writes `text` where `out` goes. Not `print!`, which panics when the stream is closed (`| head -0`):
/// there is nobody left to tell then.
fn say(mut out: impl Write, text: &str) {
    let _ = out.write_all(text.as_bytes());
}

fn main() -> ExitCode {
    // The helper a link's opening starts on Linux (`open_link`): before anything else, so that it reads no settings, writes no log and opens no window.
    #[cfg(target_os = "linux")]
    if let Some(status) = diacraft_desktop::open_link::run_as_helper(std::env::args_os().skip(1)) {
        return ExitCode::from(status);
    }
    // Not `std::env::args`, which panics on an argument that is not valid Unicode.
    let args = std::env::args_os().skip(1);
    // Every way a start ends with no window goes through `failure::exit_with`: a panic too, wherever in the start it is (the parser, the settings, the logger, the window).
    match guard::catch_panic(|| args::parse_with(args, args::Environment::of_process())) {
        Ok(Ok(Action::Version)) => {
            say(std::io::stdout(), &format!("diacraft {}\n", env!("CARGO_PKG_VERSION")));
            ExitCode::SUCCESS
        }
        Ok(Ok(Action::Help)) => {
            say(std::io::stdout(), USAGE);
            ExitCode::SUCCESS
        }
        Ok(Ok(Action::Run(options))) => match guard::catch_panic(|| run(&options)) {
            Ok(code) => code,
            Err(message) => failure::exit_with(Cause::Panic(message), options.control_port.is_some()),
        },
        Ok(Err(e)) => failure::exit_with(Cause::Arguments(e), false),
        Err(message) => failure::exit_with(Cause::Panic(message), false),
    }
}

/// The git release and the year this build says (`build.rs`, `build_info.rs`): given to the engine for `app.version`, and to the window for its splash and About panel.
fn say_build() {
    let build = diacraft_engine::build_info::BuildInfo::new(env!("DIACRAFT_BUILD_GIT"), env!("DIACRAFT_BUILD_YEAR"));
    log::info!("DiaCraft {} ({}), {}", env!("CARGO_PKG_VERSION"), build.git, build.year);
    diacraft_engine::build_info::set(build);
}

/// The folders the control channel is kept to, made from the flags and the variables, or `None` when there are none or there is no control channel. A folder that is not there is an
/// error, and the app does not start: the alternative is a control channel that was asked to be limited and is not.
fn automation_roots(options: &Options) -> Result<Option<Arc<diacraft_engine::file_access::AutomationRoots>>, String> {
    if options.control_port.is_none() {
        return Ok(None);
    }
    options.roots.open()
}

/// `DIACRAFT_I18N_DIR`: a folder of translation catalogs read at start, whose rows replace the built-in ones, so that a correction is seen before it is built in. What is
/// wrong with it goes to the log, and a catalog that is not used leaves the built-in one.
fn use_translation_folder() {
    if let Some(dir) = std::env::var_os("DIACRAFT_I18N_DIR").filter(|d| !d.is_empty()) {
        for problem in diacraft_i18n::use_folder(std::path::Path::new(&dir)) {
            log::warn!("translation folder: {problem}");
        }
    }
}

fn run(options: &Options) -> ExitCode {
    let roots = match resolve_roots(options) {
        Ok(roots) => roots,
        Err(code) => return code,
    };
    let start = start_sentinel();
    log_automation(roots.as_ref(), options);
    // The person's settings: `config.toml` and the files beside it, none under `DIACRAFT_NO_PREFS` or an empty `DIACRAFT_CONFIG_DIR`. What is wrong with them is logged
    // here and shown in the status bar once the window is up; the window saves what changes, and when it closes.
    let (profile, prefs_note, settings_dir) = open_prefs();
    // The list of recent drawings: apart from `config.toml`, in the platform's folder for state. What is wrong with it is said as the settings' is.
    let (recent, recent_note, copies) = open_recent();
    // My Shapes: the folder is made when a stencil is first saved there. A place that cannot be found is said once, in the status bar.
    let (my_shapes, my_shapes_note) = open_my_shapes();
    let (fonts, frame, viewport, icon_notice) = window();
    #[cfg(not(target_arch = "wasm32"))]
    let document_opens = diacraft_ui_egui::DocumentOpens::default();
    let launch = RefCell::new(Some(Launch {
        fonts,
        roots,
        control_port: options.control_port,
        open_links: options.open_links,
        language: options.language.clone(),
        // A name that is not Unicode goes to the window as it is: its open says in words that it cannot open it.
        path: options.path.clone().map(PathBuf::from).or_else(|| options.non_unicode_file.clone().map(PathBuf::from)),
        #[cfg(not(target_arch = "wasm32"))]
        document_opens: document_opens.clone(),
        notes: [icon_notice, prefs_note, recent_note, my_shapes_note],
        profile,
        recent,
        my_shapes,
        copies,
        start: Arc::clone(&start),
    }));
    // The window's graphics are tried one way after another until a window opens (`fallback`): a try that fails before the app is built leaves `launch` as it was, and the adapter it
    // chose is left out of the next.
    run_graphics(
        options,
        settings_dir,
        &viewport,
        &launch,
        &frame,
        start.as_ref(),
        #[cfg(target_os = "macos")]
        document_opens,
    )
}

fn resolve_roots(options: &Options) -> Result<Option<Arc<diacraft_engine::file_access::AutomationRoots>>, ExitCode> {
    // Only `--control` has folders to check, so a script drives this start: no box holds it up.
    automation_roots(options).map_err(|e| failure::exit_with(Cause::Folders(e), true))
}

fn start_sentinel() -> Arc<Sentinel> {
    start_logging();
    say_build();
    use_translation_folder();
    // From here to a window that is ready, a start that crashes, or hangs until it is ended, is reported by the next one (`sentinel`).
    Arc::new(Sentinel::begin(start_marks().as_deref(), env!("CARGO_PKG_VERSION")))
}

fn log_automation(roots: Option<&Arc<diacraft_engine::file_access::AutomationRoots>>, options: &Options) {
    match roots {
        Some(roots) => log::info!("the control channel is kept to the folders granted: {}", roots.describe()),
        None if options.control_port.is_some() => log::info!(
            "the control channel may reach any file you can: give --automation-read-root and --automation-write-root to keep it to folders"
        ),
        None => {}
    }
    if options.open_links {
        log::info!("window.followLink may open web, FTP and mail addresses (--automation-open-links)");
    }
}

// The machine's fonts are read on a thread of its own from here on, and shared with the engine at once: the first frame never waits for
// them (a cold disk takes seconds). What needs them waits, on its own thread (`startup`).
// Who draws the window frame: the desktop (most), or the app (GNOME's Wayland session leaves it to it).
fn window() -> (diacraft_engine::measure::SharedFonts, craft_window::Frame, egui::ViewportBuilder, Option<String>) {
    let fonts = startup::begin();
    let choice = craft_window::Choice::probe(craft_window::Prefix::new("DIACRAFT"));
    let frame = choice.into_frame();
    log::info!("window frame: {frame:?}");
    let (viewport, icon_notice) = window_viewport(&frame);
    (fonts, frame, viewport, icon_notice)
}

fn run_graphics(
    options: &Options,
    settings_dir: Option<PathBuf>,
    viewport: &egui::ViewportBuilder,
    launch: &RefCell<Option<Launch>>,
    frame: &craft_window::Frame,
    start: &Sentinel,
    #[cfg(target_os = "macos")] document_opens: diacraft_ui_egui::DocumentOpens,
) -> ExitCode {
    let env = GraphicsEnv::read();
    let memory = Arc::new(graphics_memory(options, settings_dir));
    let rungs = fallback::ladder(System::this(), &env);
    // A panic that ends the window (a graphics driver's, say) is caught here, and told like any other start that failed: never a crash with nothing said.
    let climbed = fallback::climb(&rungs, |rung| {
        let native_options = native_options(
            viewport,
            rung,
            &env,
            &memory,
            #[cfg(target_os = "macos")]
            document_opens.clone(),
        );
        let outcome = guard::catch_panic(|| eframe::run_native("DiaCraft", native_options, Box::new(|cc| create_app(launch, frame, rung, cc))));
        let step = fallback::step_of(outcome, launch.borrow().is_none());
        if matches!(step, Step::Retry(_))
            && let Some((name, backend)) = memory.fail_chosen()
        {
            log::warn!("the window could not be made on {name} ({backend}): the next try leaves it out");
        }
        step
    });
    let (cause, left_out) = match climbed {
        Climb::Opened => {
            // A window that was closed before it had drawn its frames started all the same.
            start.ready();
            return ExitCode::SUCCESS;
        }
        Climb::Failed(reasons) => (Cause::Window(reasons), memory.left_out().iter().map(marker::describe).collect()),
        Climb::Panicked(message) => (Cause::Panic(message), Vec::new()),
    };
    // The person is told how this start ended, so the next one does not report it. Earlier ones it was to report were shown in no window, and stay.
    start.failed();
    failure::exit_with_left_out(cause, options.control_port.is_some(), left_out)
}

/// Where the marks of starts that are not over go: beside the log, and nowhere when the run keeps none (`DIACRAFT_NO_PREFS`).
fn start_marks() -> Option<PathBuf> {
    logging::log_dir().filter(|_| logging::prefs_enabled()).map(|dir| dir.join(sentinel::FOLDER))
}

/// The window's description: title, size, app id and icon, and its notice when the icon did not load.
fn window_viewport(frame: &craft_window::Frame) -> (egui::ViewportBuilder, Option<String>) {
    let viewport = egui::ViewportBuilder::default()
        .with_title("DiaCraft")
        .with_inner_size(WINDOW_SIZE)
        .with_min_inner_size(MIN_WINDOW_SIZE)
        .with_app_id(APP_ID)
        .with_decorations(frame.decorations());
    let (viewport, icon_notice) = match diacraft_ui_egui::branding::window_icon() {
        Ok(icon) => (viewport.with_icon(icon), None),
        Err(error) => {
            let message = format!("DiaCraft window icon could not load: {error}");
            log::error!("{message}");
            (viewport.with_icon(egui::IconData::default()), Some(message))
        }
    };
    let viewport = if on_wayland() { viewport.with_clamp_size_to_monitor_size(false) } else { viewport };
    (viewport, icon_notice)
}

/// eframe's options for one try, with the same viewport and the graphics of `rung` (`fallback::configure_rung`).
fn native_options(
    viewport: &egui::ViewportBuilder,
    rung: Rung,
    env: &GraphicsEnv,
    memory: &Arc<Memory>,
    #[cfg(target_os = "macos")] document_opens: diacraft_ui_egui::DocumentOpens,
) -> eframe::NativeOptions {
    // The clipboard's keys come to the window as keys: a clipboard that holds shapes and no text would raise no paste of the toolkit's own.
    let mut native_options = eframe::NativeOptions { viewport: viewport.clone(), clipboard_shortcuts: false, ..eframe::NativeOptions::default() };
    // On macOS and Windows, the GPU that draws the window is checked to run commands first, and on macOS it is the power-saving one
    // (`graphics`). A try after the usual one chooses its own way (`fallback`).
    native_options.wgpu_options = fallback::configure_rung(native_options.wgpu_options, System::this(), env, rung, Arc::clone(memory));
    // On macOS, Quit in the app menu (Cmd+Q) and in the Dock ends the program at once unless winit is told otherwise: the window never hears
    // of it, and a drawing with unsaved changes is lost without a question. Told, winit asks the window to close, as its close button does,
    // and the window asks about unsaved changes first (`save.rs`, `watch_close`).
    #[cfg(target_os = "macos")]
    {
        native_options.event_loop_builder = Some(Box::new(move |builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_close_requested_on_terminate(true);
            builder.with_open_document_handler(move |delivery| match delivery {
                Ok(path) => document_opens.push(&path),
                Err(error) => document_opens.reject(&error.to_string()),
            });
        }));
    }
    native_options
}

/// eframe's creator: the window's app, made once the graphics are up. It takes `launch` (a try that failed before this leaves it for the next).
fn create_app(
    launch: &RefCell<Option<Launch>>,
    frame: &craft_window::Frame,
    rung: Rung,
    cc: &eframe::CreationContext<'_>,
) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    let Some(launch) = launch.borrow_mut().take() else {
        return Err("the window's start-up state was already used".into());
    };
    // The window opens on an empty new drawing, not on a screen with nothing in it, without waiting for the fonts.
    let first = startup::start(launch.fonts);
    let (inbox, notice) = control_server_start(launch.control_port, &cc.egui_ctx);
    let mut app = open_named(app_builder(first, inbox, launch.roots, launch.open_links), launch.path);
    #[cfg(not(target_arch = "wasm32"))]
    {
        app = app.with_document_opens(launch.document_opens, &cc.egui_ctx);
    }
    app = with_start_notices(app, &launch.start, notice, launch.notes, cc, rung);
    app = app.with_prefs(launch.profile).with_recent(launch.recent).with_my_shapes_store(launch.my_shapes);
    app = with_language(app, launch.language);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(root) = launch.copies.as_deref().and_then(std::path::Path::parent) {
        app = app.with_recovery(root.join("Recovery"));
    }
    app = with_clipboard(app);
    app = with_bin(app, launch.copies);
    app = with_frame_buttons(app, frame);
    app = with_splash(app);
    app = with_new_screen(app);
    // The window is ready once it has drawn: this start's mark goes then.
    sentinel::watch(&cc.egui_ctx, launch.start);
    Ok(Box::new(app))
}

/// A busy port is a notice and an app without the channel, never an exit.
fn control_server_start(port: Option<u16>, ctx: &egui::Context) -> (Option<diacraft_ui_egui::ControlInbox>, Option<String>) {
    let started = port.map(|port| control_server::start(port, ctx.clone()));
    started.map_or((None, None), |s| (s.inbox, s.notice))
}

fn app_builder(
    first: startup::Started,
    inbox: Option<diacraft_ui_egui::ControlInbox>,
    roots: Option<Arc<diacraft_engine::file_access::AutomationRoots>>,
    open_links: bool,
) -> DiacraftApp {
    let mut app = DiacraftApp::new(first.session, inbox)
        .with_automation_roots(roots)
        .with_fonts(first.fonts)
        .with_file_picker(dialogs::open_picker())
        .with_stencil_picker(dialogs::stencil_picker())
        .with_compare_pickers(dialogs::compare_picker(), dialogs::compare_results_picker())
        .with_picture_picker(dialogs::picture_picker())
        .with_dictionary_picker(dialogs::dictionary_picker())
        .with_link_file_picker(dialogs::link_file_picker())
        .with_employee_picker(dialogs::employee_picker())
        .with_data_pickers(dialogs::data_pickers())
        .with_save_picker(dialogs::save_picker())
        .with_export_picker(dialogs::export_picker())
        .with_csv_picker(dialogs::csv_picker())
        .with_print_service(Arc::new(printing::SystemPrint))
        .with_print_pdf_picker(dialogs::print_pdf_picker())
        // A web or mail address a person's click asks for goes to the system's browser.
        .with_url_opener(diacraft_desktop::open_link::opener())
        // A web page the window wrote is shown in the browser when the Save as Web Page card says so: a file of its own writing, not an address of a drawing.
        .with_file_opener(diacraft_desktop::open_link::file_opener());
    if open_links {
        app = app.with_automation_open_links();
    }
    app
}

/// `diacraft FILE`: read on a thread once the window is up, so the window shows at once.
fn open_named(mut app: DiacraftApp, path: Option<PathBuf>) -> DiacraftApp {
    if let Some(path) = path {
        app = app.opening_at_start(path);
    }
    app
}

fn with_start_notices(
    mut app: DiacraftApp,
    start: &Sentinel,
    notice: Option<String>,
    notes: [Option<String>; 4],
    cc: &eframe::CreationContext<'_>,
    rung: Rung,
) -> DiacraftApp {
    let [icon_notice, prefs_note, recent_note, my_shapes_note] = notes;
    // First: a start that did not finish is what a person is most likely looking for, and the status bar cuts a long notice at its end.
    if let Some(notice) = join_notices([start.notice(), notice, icon_notice, prefs_note, recent_note, my_shapes_note, fallback_notice(cc, rung)]) {
        app = app.with_notice(notice);
    }
    app
}

/// With nothing chosen the window follows the system's preferred languages, and `--lang` overrides the setting for this run.
fn with_language(mut app: DiacraftApp, language: Option<String>) -> DiacraftApp {
    app = app.with_system_languages(diacraft_i18n::system_languages());
    if let Some(code) = language {
        app = app.with_language_override(code);
    }
    app
}

fn with_clipboard(mut app: DiacraftApp) -> DiacraftApp {
    // The window takes the clipboard's keys itself, as the native options ask the toolkit to give them.
    app = app.with_raw_clipboard_keys();
    // Copy and Cut of shapes hand the system clipboard one item in several formats, and Paste reads it; with none, the window gives their text to egui's.
    match system_clipboard::Desktop::system() {
        Ok(clipboard) => app = app.with_system_clipboard(Box::new(clipboard)),
        Err(why) => log::warn!("no system clipboard of our own: {why}"),
    }
    app
}

fn with_bin(app: DiacraftApp, copies: Option<PathBuf>) -> DiacraftApp {
    // Delete file on a recent drawing's row moves the file to the platform's bin; where the bin cannot take it, the window warns and asks again before a permanent
    // delete.
    app.with_system_bin(Arc::new(diacraft_desktop::system_bin::DesktopBin::system(copies)))
}

fn with_frame_buttons(mut app: DiacraftApp, frame: &craft_window::Frame) -> DiacraftApp {
    if let Some(buttons) = window_buttons(frame) {
        app = app.with_window_buttons(buttons);
        #[cfg(target_os = "macos")]
        {
            app = app.with_title_bar_double_click(mac_title_bar_double_click);
        }
    }
    app
}

fn with_splash(mut app: DiacraftApp) -> DiacraftApp {
    // The splash popup over the first frames, unless `DIACRAFT_NO_SPLASH` is set: the window, the file and the fonts load behind it.
    if splash_enabled() {
        app = app.with_start_splash();
    }
    app
}

fn with_new_screen(mut app: DiacraftApp) -> DiacraftApp {
    // Last, after the settings, the file and the requests: with Show New screen on launch on and no file named for this start, the File view's Home page (and -3).
    app = app.with_launch_page();
    // After every other notice: the status bar says once that DiaCraft was updated, when it was.
    app = app.with_update_notice();
    app
}

/// The status bar's notice for a window drawn by a try after the usual one (`fallback::notice`), with the adapter it draws on.
fn fallback_notice(cc: &eframe::CreationContext<'_>, rung: Rung) -> Option<String> {
    let on = cc.wgpu_render_state.as_ref().map(|state| {
        let info = state.adapter.get_info();
        format!("{} ({})", info.name.trim(), info.backend)
    });
    fallback::notice(rung, on.as_deref())
}

/// What the tries of this start remember between them: the adapters earlier starts left out (`marker`), read from the settings folder `dir` (none under `DIACRAFT_NO_PREFS`, which
/// keeps nothing on the disk), after `--reset-graphics` made them forgotten when it was given. Never fails: what is wrong with the files is a line in the log.
fn graphics_memory(options: &Options, dir: Option<PathBuf>) -> Memory {
    let store = Store::new(dir, env!("CARGO_PKG_VERSION"));
    if options.reset_graphics {
        let forgotten: Vec<String> = store.reset().iter().map(marker::describe).collect();
        match (store.dir(), forgotten.is_empty()) {
            (None, _) => log::info!("--reset-graphics: no settings folder is kept for this run, so no adapter is remembered as left out"),
            (Some(_), true) => log::info!("--reset-graphics: no adapter was left out"),
            (Some(_), false) => log::info!("--reset-graphics: tested again from now on: {}", forgotten.join("; ")),
        }
    }
    let left_out = store.open();
    Memory::new(store, left_out)
}

/// Opens the person's settings and logs what is wrong with them, once. The sentence is for the status bar; the folder is where they are (`None` for a run that keeps none).
fn open_prefs() -> (Profile<WindowPrefs>, Option<String>, Option<PathBuf>) {
    let (profile, report) = Profile::<WindowPrefs>::open_from_env();
    match &report.dir {
        Some(dir) => log::info!("settings in {}", dir.display()),
        None => log::info!("settings: none are read or written ({})", report.rule),
    }
    for note in &report.notes {
        log::warn!("settings: {note}");
    }
    let sentence = report.sentence();
    (profile, sentence, report.dir)
}

/// Opens the list of recent drawings and logs where it is and what is wrong with it, once: never a path of the list. The sentence is for the status bar.
fn open_recent() -> (RecentStore, Option<String>, Option<std::path::PathBuf>) {
    let (recent, report) = RecentStore::open_from_env();
    match &report.dir {
        Some(dir) => log::info!("recent drawings in {} ({})", dir.display(), report.rule),
        None => log::info!("recent drawings: {}", report.rule),
    }
    for note in &report.notes {
        log::warn!("recent drawings: {note}");
    }
    let copies = report.dir.map(|dir| dir.join(diacraft_desktop::system_bin::COPIES_FOLDER));
    (recent, (!report.notes.is_empty()).then(|| report.notes.join("; ")), copies)
}

/// Opens My Shapes and logs where it is, once. The sentence is for the status bar, and is set only where the Documents folder could not be found.
fn open_my_shapes() -> (Arc<dyn MyShapesStore>, Option<String>) {
    let (store, report) = diacraft_engine::prefs::open_my_shapes_from_env();
    match &report.dir {
        Some(dir) => log::info!("My Shapes in {} ({})", dir.display(), report.rule),
        None => log::info!("My Shapes: {}", report.rule),
    }
    (store, report.notice)
}

/// The notices the window starts with, one sentence: those there are, in order.
fn join_notices(parts: [Option<String>; 7]) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// Whether the session is Wayland, where winit picks the Wayland back end: the one rule the clipboard follows too (`diacraft_clipboard::system::choose`).
///
/// **Why the monitor clamp is off there (gaps U3):** eframe cuts a window's asked size to the largest monitor's size in points, and
/// works that out with the output's scale factor. Wayland tells a client a whole number for it (2 for a monitor set to 1.15, say),
/// so a 2560 by 1440 monitor reads as 1280 by 720 points and the window came up 1280 by 720, not the 1280 by 800 asked for. A
/// compositor places a window as it likes whatever size is asked; the clamp is for systems where a window larger than the monitor
/// fails (some X11 setups, Windows), and those keep it.
fn on_wayland() -> bool {
    use diacraft_clipboard::system::{Choice, choose};
    cfg!(target_os = "linux") && choose(|name| std::env::var_os(name)) == Choice::Wayland
}

/// Installs the logger and, unless `DIACRAFT_NO_PREFS` is set, attaches its log file.
fn start_logging() {
    let Some(logger) = logging::install() else { return };
    match logging::log_dir().filter(|_| logging::prefs_enabled()) {
        Some(dir) => match logger.attach_dir(&dir) {
            Ok(path) => log::info!("DiaCraft {}, log file {}", env!("CARGO_PKG_VERSION"), path.display()),
            // Standard error only by now (`attach_dir` gave up on the file).
            Err(e) => log::warn!("no log file: {e}"),
        },
        None => logger.no_file(),
    }
}

/// The window buttons an app-drawn frame has, as the desktop lays them out; none when the desktop draws the frame.
fn window_buttons(frame: &craft_window::Frame) -> Option<WindowButtons> {
    let layout = frame.layout()?;
    let button = |b: &craft_window::Button| match b {
        craft_window::Button::Minimize => Some(WindowButton::Minimize),
        craft_window::Button::Maximize => Some(WindowButton::Maximize),
        craft_window::Button::Close => Some(WindowButton::Close),
        // A future desktop button has no drawing or action here yet.
        _ => None,
    };
    Some(WindowButtons { left: layout.left.iter().filter_map(button).collect(), right: layout.right.iter().filter_map(button).collect() })
}

/// The Apple title-bar preference also applies when this app was asked to draw the frame.
#[cfg(target_os = "macos")]
fn mac_title_bar_double_click(maximized: bool) -> Option<egui::ViewportCommand> {
    use objc2_foundation::{NSUserDefaults, ns_string};

    let action = NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("AppleActionOnDoubleClick"));
    match action.as_deref() {
        Some(value) if value.isEqualToString(ns_string!("Minimize")) => Some(egui::ViewportCommand::Minimized(true)),
        Some(value) if value.isEqualToString(ns_string!("None")) => None,
        _ => Some(egui::ViewportCommand::Maximized(!maximized)),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/main/tests.rs"]
mod tests;
