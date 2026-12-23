//! The command line: `diacraft [--control <port> [--automation-open-links]] [--lang <code>] [--reset-graphics] [--version] [--help] [FILE]`.
//!
//! Every option is checked before a window opens, and a mistake stops the start: nothing is ignored, since a mistyped option that started
//! the app without its control channel would look like a channel that does not answer. `FILE` is one drawing, after `--` if its name begins
//! with a dash; the window opens it on a thread and says plainly if it cannot, a name that is not valid Unicode included.
//!
//! `docs/control-protocol.md` gives `--control`, the automation roots and `--automation-open-links`, and `docs/localization-parity.md` gives
//! `--lang`. The root flags and `--automation-open-links` need `--control`, but the root variables are left unused by a start with no channel,
//! so a person who sets them for every start is not stopped. `--reset-graphics` forgets the adapters earlier starts left out ([`crate::marker`]).

use std::ffi::OsString;

use diacraft_engine::file_access::{READ_ENV, READ_FLAG, RootRequest, WRITE_ENV, WRITE_FLAG};
use diacraft_engine::shown;

/// The most characters of an argument an error echoes.
const MOST_SHOWN: usize = 64;

/// The flag that lets `window.followLink` open an address.
pub const OPEN_LINKS_FLAG: &str = "--automation-open-links";

/// `diacraft --help`.
pub const USAGE: &str = "\
Usage: diacraft [options] [FILE]

Opens the DiaCraft window, on FILE (a .vsdx or another drawing file) if one is named, else on an empty drawing.

Options:
  --control <port>   Start the control server on 127.0.0.1:<port>, a port from 1 to 65535
                     (or DIACRAFT_CONTROL_PORT). Examples use 7997. The port has no password:
                     use it only while you drive the app, on a machine you trust.
  --automation-read-root <folder>
                     Keep the files the control channel reads (a drawing, a stencil, a template or a
                     picture that a request names) to this folder and the folders in it. Give it again
                     for more folders. Needs --control. Links and .. are followed before the check, and
                     a refusal says so in words. The window's own Open dialog is not kept to it.
  --automation-write-root <folder>
                     The same for the files the control channel writes (a save, an export, a print, a
                     screenshot). A kind with no folder grants no access of its kind: give both, or
                     give / (and a drive's root on Windows) to keep no limit. With neither flag the
                     channel may reach any path you can.
  --automation-open-links
                     Let window.followLink, on the control channel, open a web or mail address of a
                     link of the drawing (and FTP). Needs --control. Without it the command answers
                     the address and opens nothing. A click that a program sends never opens an
                     address, with or without it. No command and no settings file turns it on.
  --lang <code>      Show the window in this language for this start: auto (the system's preferred
                     languages) or a code that Options > Language lists, such as en or de (or
                     DIACRAFT_LANG). It is not saved
  --reset-graphics   Start after forgetting the graphics adapters that earlier starts left out. When a
                     start ends (a driver crashes or blocks) while DiaCraft tests an adapter, the next
                     start leaves that adapter out, and says so in the log; this tests it again
  --version          Print the version and exit
  -h, --help         Print this help and exit
  --                 What follows is the file, even if its name begins with a dash (--help too)

Environment:
  DIACRAFT_CONTROL_PORT   The port of --control, when the flag is not given
  DIACRAFT_LANG           The language of --lang, when the flag is not given
  DIACRAFT_I18N_DIR       A folder of translation catalogs (<code>/diacraft.tsv) read at start, whose rows
                          replace the built-in ones: to see a correction before it is built in. What
                          is wrong with a catalog goes to the log
  DIACRAFT_AUTOMATION_READ_ROOT, DIACRAFT_AUTOMATION_WRITE_ROOT
                          The folders of the two flags above, a list written as PATH is (: between
                          folders, ; on Windows), for the kind that has no flag. Used only with --control
  DIACRAFT_NO_PREFS       Set it (to anything, empty too) to read and write no settings (config.toml, the
                          dictionaries) and keep no log file; log to standard error only. The run keeps
                          what it changes in memory until it ends
  DIACRAFT_CONFIG_DIR     The folder of the settings and of the log, in place of the platform's
                          (~/.config/diacraft on Linux, ~/Library/Application Support/diacraft
                          on macOS, %APPDATA%\\diacraft on Windows); with it unset, a file named
                          portable next to the program keeps them in config beside it instead. Set but
                          empty, it does what DIACRAFT_NO_PREFS does. A settings file that is broken, too
                          big, from a newer build or not writable is said once in the status bar, and the
                          app goes on
  DIACRAFT_NO_SPLASH      Set it to start without the splash popup (the octopus, the version, the
                          git release and the licence); About DiaCraft in the File view shows it
  DIACRAFT_NO_ERROR_BOX   Set it (to anything) to never open the message box that says DiaCraft could
                          not start (no graphics adapter can show the window, say): the failure goes
                          to the log and standard error, and the exit code is 1. A start with
                          --control opens none either, and neither does one run from a terminal
  WGPU_BACKEND            Which graphics DiaCraft draws with: dx12, vulkan, gl (or metal on a Mac), or
                          a list with commas. Left unset, DiaCraft picks (DirectX 12 before Vulkan
                          on Windows), and falls back to the others when the first does not work.
                          Set, it is the only one tried
  DIACRAFT_GPU_PROBE_FAIL A diagnostic, for trying the defences against a graphics driver that
                          crashes or blocks while DiaCraft tests it: <part of an adapter's name>:abort
                          or :hang makes the test of that adapter end the process, or block (the start
                          gives up after 12 s and leaves it out). The part is looked for, in any case,
                          in the adapter as the log writes it, e.g. UHD:abort, or Intel(R) UHD
                          Graphics (dx12):hang. Start again to see the adapter left out, and use
                          --reset-graphics to test it again. Leave it unset otherwise
";

/// What to do, as the command line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Start the app.
    Run(Options),
    /// Print the version and exit.
    Version,
    /// Print [`USAGE`] and exit.
    Help,
}

/// What a start of the app is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The port of the control server, if one was asked for.
    pub control_port: Option<u16>,
    /// The drawing to open, if one was named.
    pub path: Option<String>,
    /// The drawing that was named when its name is not valid Unicode, as the system gave it; `path` is then `None`. The window is given this name and says that it cannot open
    /// the file, and why.
    pub non_unicode_file: Option<OsString>,
    /// The folders the control channel may read and write: the flags' (or, for a kind that has none, the environment's). Empty: any path the person can reach.
    pub roots: RootRequest,
    /// `--reset-graphics`: forget the adapters earlier starts left out before this start tests any.
    pub reset_graphics: bool,
    /// `--automation-open-links`: `window.followLink` may open an address.
    pub open_links: bool,
    /// The language to start the window in (`--lang`, else `DIACRAFT_LANG`): `auto` or an offered code; `None` leaves the person's setting.
    pub language: Option<String>,
}

/// The environment variables the command line reads (`DIACRAFT_CONTROL_PORT`, `DIACRAFT_AUTOMATION_READ_ROOT`, `DIACRAFT_AUTOMATION_WRITE_ROOT`, `DIACRAFT_LANG`);
/// `None`: not set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    pub control_port: Option<OsString>,
    pub read_roots: Option<OsString>,
    pub write_roots: Option<OsString>,
    pub language: Option<OsString>,
}

impl Environment {
    /// The variables of this process.
    pub fn of_process() -> Environment {
        Environment {
            control_port: std::env::var_os("DIACRAFT_CONTROL_PORT"),
            read_roots: std::env::var_os(READ_ENV),
            write_roots: std::env::var_os(WRITE_ENV),
            language: std::env::var_os("DIACRAFT_LANG"),
        }
    }
}

/// Reads the command line (without the program name) and the `DIACRAFT_CONTROL_PORT` variable: [`parse_with`] with no other variable set.
pub fn parse(args: impl IntoIterator<Item = String>, env_port: Option<OsString>) -> Result<Action, String> {
    parse_with(args, Environment { control_port: env_port, ..Environment::default() })
}

/// Reads the command line (without the program name) and the variables in `env`. An argument that is not valid Unicode is never read as the nearest text, which would name
/// another file or folder: as `FILE` it is kept as it is ([`Options::non_unicode_file`]), and anywhere else it is a mistake.
///
/// `--version` and `--help` win over everything else, even a bad port or an option that does not exist, and a
/// bad environment value does not stop them or a `--control` that replaces it. They win before a `--` only: after it they are the names of files.
pub fn parse_with<A: Into<OsString>>(args: impl IntoIterator<Item = A>, env: Environment) -> Result<Action, String> {
    // An argument that is not Unicode stands in the line as its nearest text, and is noted with its place: no such text is used as a name.
    let mut not_unicode = Vec::new();
    let args: Vec<String> = args
        .into_iter()
        .enumerate()
        .map(|(at, arg)| {
            arg.into().into_string().unwrap_or_else(|arg| {
                let lossy = arg.to_string_lossy().into_owned();
                not_unicode.push((at, arg));
                lossy
            })
        })
        .collect();
    // `--` ends the options: after it `--version` and `--help` are the names of files (`diacraft -- --help` opens a drawing named `--help`), so they are looked for before it only.
    let options = args.split(|a| a == "--").next().unwrap_or_default();
    if let Some(action) = scan(options) {
        return Ok(action);
    }
    let mut options = Options {
        control_port: None,
        path: None,
        non_unicode_file: None,
        roots: RootRequest::default(),
        reset_graphics: false,
        open_links: false,
        language: None,
    };
    let file_at = arguments(&args, &mut options)?;
    for (at, arg) in not_unicode {
        if file_at != Some(at) {
            return Err(format!("the argument `{}` is not valid Unicode; see --help", shown(&arg.to_string_lossy(), MOST_SHOWN)));
        }
        options.path = None;
        options.non_unicode_file = Some(arg);
    }
    options.control_port = env_port(&env, options.control_port)?;
    // The flags are the control channel's: with none, a flag asks for what the program does not do, and nothing is ignored. The variables are not asked for by this start.
    needs_control(options.control_port, &options.roots, options.open_links)?;
    options.roots = options.roots.with_environment(env.read_roots.as_deref(), env.write_roots.as_deref());
    options.language = env_language(&env, options.language)?;
    Ok(Action::Run(options))
}

fn scan(options: &[String]) -> Option<Action> {
    if options.iter().any(|a| a == "--version") {
        return Some(Action::Version);
    }
    if options.iter().any(|a| a == "--help" || a == "-h") {
        return Some(Action::Help);
    }
    None
}

/// Takes the options out of `args` → where `FILE` stands among them, if one was named.
fn arguments(args: &[String], options: &mut Options) -> Result<Option<usize>, String> {
    let mut only_files = false;
    let mut file_at = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        // A name that does not begin with a dash is the file; so is anything after `--`.
        if only_files || !arg.starts_with('-') || arg == "-" {
            if options.path.replace(arg.clone()).is_some() {
                return Err(format!("only one file can be opened, but a second was given: `{}`; see --help", shown(arg, MOST_SHOWN)));
            }
            file_at = Some(args.len() - rest.len() - 1);
            continue;
        }
        if arg == "--" {
            only_files = true;
            continue;
        }
        if arg == "--reset-graphics" {
            options.reset_graphics = true;
            continue;
        }
        if arg == OPEN_LINKS_FLAG {
            options.open_links = true;
            continue;
        }
        if options.roots.flag(arg, &mut rest)? {
            continue;
        }
        if let Some(value) = language_flag(arg, &mut rest) {
            if options.language.is_some() {
                return Err("--lang was given twice".to_owned());
            }
            options.language = Some(language_code("--lang", value)?);
            continue;
        }
        let value = match arg.strip_prefix("--control") {
            Some("") => Some(rest.next().map(String::as_str)),
            Some(tail) => tail.strip_prefix('=').map(Some),
            None => None,
        };
        match value {
            Some(value) => {
                if options.control_port.is_some() {
                    return Err("--control was given twice".to_owned());
                }
                options.control_port = Some(port("--control", value)?);
            }
            None => return Err(format!("unknown argument `{}`; see --help", shown(arg, MOST_SHOWN))),
        }
    }
    Ok(file_at)
}

fn env_port(env: &Environment, given: Option<u16>) -> Result<Option<u16>, String> {
    if given.is_some() {
        return Ok(given);
    }
    Ok(match env.control_port.as_ref().filter(|v| !v.is_empty()) {
        Some(value) => Some(port("DIACRAFT_CONTROL_PORT", Some(&value.to_string_lossy()))?),
        None => None,
    })
}

fn env_language(env: &Environment, given: Option<String>) -> Result<Option<String>, String> {
    if given.is_some() {
        return Ok(given);
    }
    Ok(match env.language.as_ref().filter(|v| !v.is_empty()) {
        Some(value) => Some(language_code("DIACRAFT_LANG", Some(&value.to_string_lossy()))?),
        None => None,
    })
}

fn needs_control(control_port: Option<u16>, roots: &RootRequest, open_links: bool) -> Result<(), String> {
    if control_port.is_none() && !roots.is_empty() {
        return Err(format!(
            "{READ_FLAG} and {WRITE_FLAG} keep the control channel to folders, and there is no control channel: give --control <port> (or set DIACRAFT_CONTROL_PORT)"
        ));
    }
    if control_port.is_none() && open_links {
        return Err(format!(
            "{OPEN_LINKS_FLAG} lets a program on the control channel open web and mail addresses, and there is no control channel: give --control <port> (or set DIACRAFT_CONTROL_PORT)"
        ));
    }
    Ok(())
}

/// The value of `--lang <code>` or `--lang=<code>` at `arg`: `None` when `arg` is not that flag, `Some(None)` when nothing follows it.
fn language_flag<'a>(arg: &'a str, rest: &mut std::slice::Iter<'a, String>) -> Option<Option<&'a str>> {
    match arg.strip_prefix("--lang") {
        Some("") => Some(rest.next().map(String::as_str)),
        Some(tail) => tail.strip_prefix('=').map(Some),
        None => None,
    }
}

/// `auto` or the code of a language the program is offered in, in lower case.
fn language_code(what: &str, value: Option<&str>) -> Result<String, String> {
    let offered = diacraft_i18n::catalogs().offered().iter().map(|info| info.code).collect::<Vec<_>>().join(", ");
    let Some(text) = value else {
        return Err(format!("{what} needs a language: auto or one of {offered}"));
    };
    let code = text.trim().to_ascii_lowercase();
    if code == diacraft_i18n::AUTO || diacraft_i18n::catalogs().lang(&code).is_some() {
        Ok(code)
    } else {
        Err(format!("{what}: `{}` is not a language DiaCraft is offered in: use auto or one of {offered}", shown(text, MOST_SHOWN)))
    }
}

/// Whether the window shows its splash popup when it starts: not when `DIACRAFT_NO_SPLASH` is set, whatever it holds (as `DIACRAFT_NO_PREFS` is). The
/// splash uses up the first click, so a script that drives a window with clicks sets it. The control channel does not turn it off by itself.
pub fn splash_enabled_with(env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    env("DIACRAFT_NO_SPLASH").is_none()
}

/// [`splash_enabled_with`] for this process's environment.
pub fn splash_enabled() -> bool {
    splash_enabled_with(&|key| std::env::var_os(key))
}

/// A port from 1 to 65535, written in decimal digits and nothing else.
fn port(what: &str, value: Option<&str>) -> Result<u16, String> {
    let Some(text) = value else {
        return Err(format!("{what} needs a port: a number from 1 to 65535"));
    };
    let digits = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    match text.parse::<u16>() {
        Ok(port) if digits && port >= 1 => Ok(port),
        // Arguments and variables are the caller's: a terminal escape in one must not reach the terminal as one.
        _ => Err(format!("{what}: `{}` is not a port: it must be a number from 1 to 65535", shown(text, MOST_SHOWN))),
    }
}
