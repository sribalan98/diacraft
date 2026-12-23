//! `diacraft-cli`: DiaCraft's commands for scripts and agents, without a window.
//!
//! `main` reads the line ([`args`]), starts the log, the automation roots, the fonts and the person's settings for the commands that need
//! them, runs the command under the engine's panic guard, and turns the outcome into the exit status. Each command has its own module.
//!
//! Standard output carries results and the protocol and nothing else; messages for people and the log go to standard error. The exit
//! status is 0 on success, 1 when a step, a connection or a file fails, and 2 for a mistake in the line. The help page and the words of a
//! failure are coloured when a terminal can show it ([`term`]), and nothing a program reads ever is. The commands, their options and their
//! output are in `docs/cli.md`, and the MCP server in `docs/mcp.md`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, reason = "oracle counts fit comfortably in an f64 and the command line's casts are bounded")]

mod args;
mod cli;
mod completions;
mod convert;
mod export;
mod help;
mod logger;
mod man;
mod open_notes;
mod oracle;
mod prefs;
mod report;
mod roundtrip;
mod steps;
mod term;
mod warning_class;

use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::sync::Arc;

use crate::prefs::Person;
use args::{Action, ConvertTo, FontChoice, Mode, Source};
use diacraft_engine::file_access::{self, AutomationRoots, READ_ENV, RootRequest, WRITE_ENV};
use diacraft_engine::{Session, guard, measure, shown};
use diacraft_mcp::{Backend, ConnectError, ControlClient, DEFAULT_ADDR, connect_or_headless, json_line, serve_with};
use serde_json::{Value, json};
use term::{Stream, When};

/// mimalloc is the global allocator of the command line on every target but the browser's. Opening, saving and re-reading a large
/// drawing is mostly many small allocations and frees, and mimalloc does them in less CPU time than the system's allocator. Our budgets count our own
/// allocations, not the allocator's overhead, so they are unchanged. The web build never compiles it (`Cargo.toml` takes it for the other targets only).
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Why a command did not finish.
enum Failure {
    /// Say this on standard error and exit with 1.
    Message(String),
    /// The reader of standard output went away (`| head`): there is nobody to tell, and it is not a failure.
    Closed,
}

/// Writes `text` to `out`, ignoring failure: these streams are for people, and a closed one has nobody left.
/// Not `print!`, which panics when its stream is closed.
fn say(mut out: impl Write, text: &str) {
    let _ = out.write_all(text.as_bytes());
}

/// The help page for a person at `stream`: wrapped to the terminal's width and painted where that is on, and as it is written for anything else.
fn help_page(when: When, stream: Stream) -> (String, bool) {
    let look = help::Look { width: term::page_width(stream), colour: term::colours_for(when, stream) };
    (help::render(help::PAGE, look), look.colour)
}

/// Says a failure to the person on standard error: `diacraft-cli: TEXT`, with the program's name in the error colour where colour is on for standard error.
fn complain(when: When, text: &str) {
    let colour = term::colours_for(when, Stream::Err);
    term::write_to(Stream::Err, colour, &term::message(colour, text));
}

/// Says that the line is a mistake (exit status 2). The mistake that is no command at all comes with the page, laid out for standard error.
fn usage_error(when: When, error: &str) -> ExitCode {
    match error.split_once("\n\n") {
        Some(("no command given", _page)) => {
            let (page, colour) = help_page(when, Stream::Err);
            let text = format!("no command given\n\n{page}");
            term::write_to(Stream::Err, colour, &term::message(colour, text.trim_end_matches('\n')));
        }
        _ => complain(when, error),
    }
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let (action, fonts, flags, when) = match parsed_action() {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    match action {
        Action::Version => {
            say(io::stdout(), &format!("diacraft-cli {}\n", env!("CARGO_PKG_VERSION")));
            return ExitCode::SUCCESS;
        }
        Action::Help => {
            let (page, colour) = help_page(when, Stream::Out);
            term::write_to(Stream::Out, colour, &page);
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let roots = match start_logging_and_roots(&action, flags, when) {
        Ok(roots) => roots,
        Err(code) => return code,
    };
    let rooted = roots.is_some();
    let (profile, mut person) = start_build_and_person(&action, rooted);
    let outcome = guarded_run(action, fonts, roots, &mut person);
    finish(&mut person, profile.as_ref(), rooted, when, outcome)
}

/// The arguments read and the colour scanned, or the exit status of a mistake in the line. Not `std::env::args`, which panics on an argument that is not valid Unicode: such an
/// argument is a mistake, whatever it stands for, and is never read as the nearest text, which would name another file.
fn parsed_action() -> Result<(Action, FontChoice, RootRequest, When), ExitCode> {
    let mut not_unicode = None;
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string().unwrap_or_else(|arg| {
                let lossy = arg.to_string_lossy().into_owned();
                not_unicode.get_or_insert_with(|| lossy.clone());
                lossy
            })
        })
        .collect();
    // What `--color` asks, read first and loosely: the help and the messages are coloured as asked even when the line is a mistake.
    let when = args::scan_color(&args);
    let parsed = args::parse(&args);
    // `--version` and `--help` win over every mistake, this one too.
    if let Some(word) = not_unicode
        && !matches!(&parsed, Ok(parsed) if matches!(parsed.action, Action::Version | Action::Help))
    {
        return Err(usage_error(when, &format!("the argument `{}` is not valid Unicode: give it as text", shown(&word, 200))));
    }
    match parsed {
        Ok(parsed) => Ok((parsed.action, parsed.fonts, parsed.roots, when)),
        Err(e) => Err(usage_error(when, &e)),
    }
}

/// The logger started and the folders the process is kept to opened; a folder that is not there is a mistake in the line.
fn start_logging_and_roots(action: &Action, flags: RootRequest, when: When) -> Result<Option<Arc<AutomationRoots>>, ExitCode> {
    if let Some(note) = logger::init(std::env::var("RUST_LOG").ok().as_deref()) {
        say(io::stderr(), &format!("diacraft-cli: {note}\n"));
    }
    // The folders `mcp` is kept to are made before anything is served: one that is not there is a mistake in the command line, and the server does not start without it, since a
    // server that was asked to keep to folders and does not would be worse than none.
    let roots = match open_roots(action, flags) {
        Ok(roots) => roots,
        Err(e) => {
            complain(when, &e);
            return Err(ExitCode::from(2));
        }
    };
    if roots.is_some() {
        say(
            io::stderr(),
            "diacraft-cli: settings changes are not saved: this session is kept to automation folders, so the settings stay in memory only\n",
        );
    }
    Ok(roots)
}

/// The build's git release and year set for the engine, and the person's settings opened for the commands that run a session of this process.
fn start_build_and_person(action: &Action, rooted: bool) -> (Option<prefs::Shared>, Person) {
    // The git release and the year this build says (`build.rs`): the engine answers them in `app.version`, to a script and to the MCP server.
    diacraft_engine::build_info::set(diacraft_engine::build_info::BuildInfo::new(env!("DIACRAFT_BUILD_GIT"), env!("DIACRAFT_BUILD_YEAR")));
    // The person's settings, for the commands that run a session of this process (`prefs.rs`): opened here, said once if something is wrong, saved when the command ends.
    let profile = prefs::wants_profile(action).then(prefs::open).map(|(profile, notes)| {
        for note in notes {
            say(io::stderr(), &format!("diacraft-cli: {note}\n"));
        }
        profile
    });
    let person = prefs::person_of(profile.as_ref(), rooted);
    (profile, person)
}

/// Runs the command guarded: a panic is a bug, caught here and reported as one, so a script sees an exit status and not an abort.
fn guarded_run(action: Action, fonts: FontChoice, roots: Option<Arc<AutomationRoots>>, person: &mut Person) -> Result<Result<(), Failure>, String> {
    guard::catch_panic(|| {
        start_fonts(&action, fonts);
        match action {
            Action::Commands => commands(),
            Action::Mcp(mode) => mcp(mode, fonts, roots, person),
            Action::Run(sources) => run(sources, person),
            Action::Oracle(args) => oracle::run(args),
            Action::Export(args) => export::run(args),
            Action::Report(args) => report::run(args),
            Action::Convert(args) => convert::run(args),
            Action::Roundtrip(args) => roundtrip::run(args),
            Action::Compare(args) => roundtrip::compare(&args),
            Action::Completions(args) => completions::script(&args).map_err(Failure::Message).and_then(|script| write_text(&script)),
            Action::Man(args) => man::output(&args).map_err(Failure::Message).and_then(|page| write_text(&page)),
            Action::Version | Action::Help => Ok(()),
        }
    })
}

/// Closes the person's settings and gives the command's outcome as the exit status.
fn finish(person: &mut Person, profile: Option<&prefs::Shared>, rooted: bool, when: When, outcome: Result<Result<(), Failure>, String>) -> ExitCode {
    let themes = std::mem::take(&mut person.themes);
    let languages = person.changed_languages.take();
    if let Some(note) = profile.and_then(|profile| prefs::close(profile, themes, languages, rooted)) {
        say(io::stderr(), &format!("diacraft-cli: {note}\n"));
    }
    match outcome {
        Ok(Ok(())) | Ok(Err(Failure::Closed)) => ExitCode::SUCCESS,
        Ok(Err(Failure::Message(e))) => {
            complain(when, &e);
            ExitCode::FAILURE
        }
        Err(panic) => {
            complain(when, &format!("internal error: {} (please report this bug)", shown(&panic, 400)));
            ExitCode::FAILURE
        }
    }
}

/// The roots a session of this process is kept to: the flags' and, for a kind that has no flag, the variables'. Only `mcp` has roots: the other commands read and write the paths
/// their person types. `None`: no roots, so any path the person can reach.
fn open_roots(action: &Action, flags: RootRequest) -> Result<Option<Arc<AutomationRoots>>, String> {
    if !matches!(action, Action::Mcp(_)) {
        return Ok(None);
    }
    flags.with_environment(std::env::var_os(READ_ENV).as_deref(), std::env::var_os(WRITE_ENV).as_deref()).open()
}

/// Reads the faces text is measured and drawn in, once and before the first command, for the commands that run a session of this process and
/// set text, and shares them with the engine: its commits measure a text block in the faces an export draws it in
/// (`diacraft_engine::measure`). The machine's faces and the bundled ones, as the window sets text; `--bundled-fonts` reads nothing from the
/// machine, so that a run is the same on every machine. `commands` sets no text, `oracle` reads the machine's faces for itself, and `mcp` does
/// not read them here: it knows only once it has a backend whether the session is its own (`mcp_on`).
fn start_fonts(action: &Action, fonts: FontChoice) {
    // A convert to a drawing type draws nothing and sets no text: it opens and saves, and reads no faces.
    let draws = matches!(action, Action::Convert(convert) if matches!(convert.to, ConvertTo::Picture(_)));
    if draws || matches!(action, Action::Run(_) | Action::Export(_) | Action::Roundtrip(_)) {
        read_faces(fonts);
    }
}

/// Reads the faces `fonts` asks for and shares them with the engine.
fn read_faces(fonts: FontChoice) {
    match fonts {
        FontChoice::System => drop(measure::use_system_fonts()),
        FontChoice::Bundled => drop(measure::use_bundled_fonts()),
    }
}

/// `commands`: the registry as JSON.
fn commands() -> Result<(), Failure> {
    let listing =
        serde_json::to_string_pretty(&Session::new().commands()).map_err(|e| Failure::Message(format!("cannot encode the command list: {e}")))?;
    write_line(&listing)
}

/// The backend `mode` asks for, and, when the default mode fell back to a headless session, why. `default_addr` is where
/// the default mode looks for the app (once): a parameter so that the tests never look at a real app.
fn open_backend(mode: Mode, default_addr: &str) -> Result<(Backend, Option<ConnectError>), String> {
    match mode {
        Mode::Headless => Ok((Backend::Headless(Box::new(new_session())), None)),
        // An address given is never second-guessed: if DiaCraft is not there, that is the error.
        Mode::Connect(addr) => ControlClient::connect(&addr).map(|client| (Backend::Remote(client), None)).map_err(|e| e.to_string()),
        Mode::Auto => {
            let (backend, why) = connect_or_headless(default_addr);
            match backend {
                // The default mode's fallback is a session of this process too, and its clock reads `SOURCE_DATE_EPOCH` as `run`'s does.
                Backend::Headless(_) => Ok((Backend::Headless(Box::new(new_session())), why)),
                remote => Ok((remote, why)),
            }
        }
    }
}

/// `mcp`: serves standard input and output until the client closes its end. The default mode looks for the app at
/// [`DEFAULT_ADDR`], once.
fn mcp(mode: Mode, fonts: FontChoice, roots: Option<Arc<AutomationRoots>>, person: &mut Person) -> Result<(), Failure> {
    // The server is all agent, so the whole process is automation, with the roots in force in it when there are any: a thread that is not told of them is kept to them too.
    file_access::confine_process(roots.clone());
    mcp_with_roots(mode, DEFAULT_ADDR, fonts, roots, person, io::stdin().lock(), io::stdout().lock())
}

/// `mcp_on` kept to `roots`: the server loop runs as automation with them in force on its thread, and says which they are to the person (standard error) and to the client (`initialize`).
/// **A session in the running app cannot be kept to roots from here** (the app keeps to the ones it was started with), so a default mode that finds the app with roots asked for
/// stops, and says what to give instead, and does not go on in an app it cannot keep.
fn mcp_with_roots(
    mode: Mode,
    default_addr: &str,
    fonts: FontChoice,
    roots: Option<Arc<AutomationRoots>>,
    person: &mut Person,
    input: impl BufRead,
    output: impl Write,
) -> Result<(), Failure> {
    let (mut backend, why) = open_backend(mode, default_addr).map_err(Failure::Message)?;
    if roots.is_some() && backend.has_app() {
        return Err(Failure::Message(
            "the DiaCraft app answers, and this process cannot keep it to the folders asked for (--automation-read-root, --automation-write-root, or the variables of them): the app keeps to the \
             roots it was started with. Give --headless for a session of this process that is kept to them"
                .to_owned(),
        ));
    }
    if !backend.has_app() {
        read_faces(fonts);
    }
    // A session of this process works by the person's settings; one in the running app has the app's.
    if let Backend::Headless(session) = &mut backend {
        session.set_apply_theme_to_new_shapes(person.themes.apply_to_new_shapes);
        session.set_editing_languages(&person.languages);
        give_proofing(session, person);
    }
    if let Some(why) = why {
        say(io::stderr(), &format!("diacraft-cli: {why}; using a headless session\n"));
    }
    file_access::confine_automation(roots.as_ref(), || {
        say(io::stderr(), &format!("diacraft-cli: MCP server on stdio, backend: {}\n", backend.describe()));
        let served = serve_with(input, output, &mut backend);
        if let Backend::Headless(session) = &mut backend {
            person.themes.apply_to_new_shapes = session.apply_theme_to_new_shapes();
            person.changed_languages = session.take_editing_change();
        }
        match served {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Err(Failure::Closed),
            Err(e) => Err(Failure::Message(format!("the MCP server stopped: {e}"))),
        }
    })
}

/// Gives the session the person's proofing settings, and saves what its commands change of them.
fn give_proofing(session: &mut Session, person: &Person) {
    session.set_proofing(person.proofing.clone());
    if let Some(sink) = &person.sink {
        session.set_profile_sink(std::sync::Arc::clone(sink));
    }
}

/// `run`: every step, in a session of its own, which works by the person's settings and leaves in `themes` what it holds at the end, whether a step failed or not.
fn run(sources: Vec<Source>, person: &mut Person) -> Result<(), Failure> {
    let steps = steps::collect(sources).map_err(Failure::Message)?;
    let mut session = new_session();
    session.set_apply_theme_to_new_shapes(person.themes.apply_to_new_shapes);
    session.set_editing_languages(&person.languages);
    give_proofing(&mut session, person);
    let outcome = run_steps(&mut session, &steps);
    person.themes.apply_to_new_shapes = session.apply_theme_to_new_shapes();
    person.changed_languages = session.take_editing_change();
    outcome
}

fn run_steps(session: &mut Session, steps: &[steps::Step]) -> Result<(), Failure> {
    for (n, step) in steps.iter().enumerate() {
        let result =
            session.execute(&step.command, &step.params).map_err(|e| Failure::Message(format!("step {n} ({}): {e}", shown(&step.command, 64))))?;
        let line = json_line(&json!({"step": n, "command": step.command, "result": result}))
            .map_err(|e| Failure::Message(format!("step {n}: cannot encode the result: {e}")))?;
        write_line(&line)?;
    }
    Ok(())
}

/// A session of this process. When `SOURCE_DATE_EPOCH` is set to a whole number of seconds (the reproducible-builds convention), its clock is pinned to that time, so every
/// time a command writes into a drawing is the same on every run; unset or not such a number, the system's clock is read.
pub(crate) fn new_session() -> Session {
    let mut session = Session::new();
    // My Shapes is the folder the window's is, by the same rules: nothing is read or made there until a command asks.
    session.set_my_shapes_store(diacraft_engine::prefs::open_my_shapes_from_env().0);
    if let Some(now) = source_date_epoch() {
        session.pin_clock(Some(now));
    }
    session
}

/// The time `SOURCE_DATE_EPOCH` names, in seconds since 1970, when it is a whole number of them; `None` when it is unset or not one (a bad value is ignored, as the variable's
/// convention says, and the system's clock is read).
fn source_date_epoch() -> Option<i64> {
    std::env::var_os("SOURCE_DATE_EPOCH")?.to_str()?.parse().ok()
}

/// Writes `text` and a newline to standard output.
fn write_line(text: &str) -> Result<(), Failure> {
    write_text(&format!("{text}\n"))
}

/// Writes a command's answer to standard output as one line of JSON, which stays one line for a reader that also splits at U+2028 and U+2029 (a path may hold one).
fn write_answer(answer: &Value) -> Result<(), Failure> {
    write_line(&json_line(answer).map_err(|e| Failure::Message(format!("cannot encode the result: {e}")))?)
}

/// Writes `text` to standard output as it is.
fn write_text(text: &str) -> Result<(), Failure> {
    let mut out = io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Err(Failure::Closed),
        Err(e) => Err(Failure::Message(format!("cannot write to standard output: {e}"))),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/main/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/main/mcp_on.rs"]
mod mcp_on;
