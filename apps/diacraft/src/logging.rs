//! The desktop app's logger: `log::` records go to standard error and to a log file.
//!
//! A launch from a desktop menu has no terminal, so without the file every `log::warn!` and `log::error!` of the workspace would vanish: the
//! file is what a bug report attaches. `docs/control-protocol.md`, "The logger", gives where it is, how each start rotates it and the levels;
//! a run that keeps no settings keeps no file, so a test run does not rotate away the person's logs. In `RUST_LOG`, a directive ending in `*`
//! matches every target that starts with it (`diacraft*=debug`). The file stops growing at [`MAX_FILE_BYTES`].
//!
//! Records logged before the log folder is known are kept (up to [`MAX_PENDING`]) and written once the file is attached. Writing never panics:
//! a file that cannot be made or written leaves standard error the only sink. A record is handed to the system as it is logged, and a flush
//! ([`AppLogger::flush`](log::Log::flush)) has the system write the file to the disk: the start flushes before each graphics test.

mod app_logger;
mod filter;
mod sink;

pub use app_logger::{AppLogger, KEEP, LOG_FILE, MAX_FILE_BYTES, format_line, rotate, timestamp};
pub use filter::Filter;
pub use sink::{MAX_PENDING, Sink};

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The empty file that asks for the settings and the logs in [`PORTABLE_CONFIG`] beside the program (craft-settings' portable rule).
pub const PORTABLE_MARKER: &str = "portable";

/// The folder [`PORTABLE_MARKER`] asks for, beside the program.
pub const PORTABLE_CONFIG: &str = "config";

/// The filter when `RUST_LOG` is unset or empty.
pub const DEFAULT_FILTER: &str = "warn,diacraft*=info";

/// The installed logger ([`install`]); `None` before it.
static LOGGER: OnceLock<AppLogger> = OnceLock::new();

/// Installs the logger (filter from `RUST_LOG`, else [`DEFAULT_FILTER`]). `None` when another logger was
/// installed first. Call [`AppLogger::attach_dir`] once the log folder is known.
pub fn install() -> Option<&'static AppLogger> {
    let spec = std::env::var("RUST_LOG").ok().filter(|s| !s.trim().is_empty());
    let filter = Filter::parse(spec.as_deref().unwrap_or(DEFAULT_FILTER));
    let max = filter.max();
    let logger = LOGGER.get_or_init(|| AppLogger::new(filter, true));
    log::set_logger(logger).ok()?;
    log::set_max_level(max);
    Some(logger)
}

/// Where the logs go on `os` (as `std::env::consts::OS` names it), given the environment and the folder of the running program when it is known:
/// `DIACRAFT_CONFIG_DIR`'s `logs`, else with a [`PORTABLE_MARKER`] file beside the program [`PORTABLE_CONFIG`]'s `logs` there, else `<config>/diacraft/logs`.
/// The marker's folder is the program's, or on macOS the folder that holds the `.app` (the program is `<folder>/DiaCraft.app/Contents/MacOS/DiaCraft`).
/// `None` without a home to put the logs in.
pub fn log_dir_in(os: &str, env: &dyn Fn(&str) -> Option<OsString>, exe_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = env("DIACRAFT_CONFIG_DIR").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir).join("logs"));
    }
    if let Some(base) = exe_dir.map(|dir| portable_base(os, dir)).filter(|base| base.join(PORTABLE_MARKER).is_file()) {
        return Some(base.join(PORTABLE_CONFIG).join("logs"));
    }
    let config = match os {
        "macos" => env("HOME").map(|home| PathBuf::from(home).join("Library").join("Application Support")),
        "windows" => env("APPDATA").map(PathBuf::from),
        // The XDG specification says a relative or empty `XDG_CONFIG_HOME` is invalid and to be ignored.
        _ => env("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env("HOME").map(|home| PathBuf::from(home).join(".config"))),
    };
    config.map(|c| c.join("diacraft").join("logs"))
}

/// The folder a [`PORTABLE_MARKER`] is looked for in, and where [`PORTABLE_CONFIG`] sits: the program's folder, or on macOS the folder holding the `.app`.
fn portable_base(os: &str, exe_dir: &Path) -> PathBuf {
    if os == "macos"
        && exe_dir.file_name() == Some(OsStr::new("MacOS"))
        && exe_dir.parent().and_then(Path::file_name) == Some(OsStr::new("Contents"))
        && exe_dir.parent().and_then(Path::parent).and_then(Path::extension) == Some(OsStr::new("app"))
        && let Some(holder) = exe_dir.parent().and_then(Path::parent).and_then(Path::parent)
    {
        return holder.to_path_buf();
    }
    exe_dir.to_path_buf()
}

/// The log file this run's logger made, for the message of a start that failed (`failure`): `None` before the logger is installed and attached, and when the run keeps no file.
pub fn log_file() -> Option<PathBuf> {
    LOGGER.get()?.file()
}

/// Where this run's logs go, with the folder of this program so that a `portable` marker beside it is seen.
pub fn log_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    log_dir_in(std::env::consts::OS, &|key| std::env::var_os(key), exe_dir.as_deref())
}

/// Whether this run may read and write preferences and keep a log file: not when `DIACRAFT_NO_PREFS` is set, whatever it holds, and not when `DIACRAFT_CONFIG_DIR` is set and empty
/// (craft-settings' way of saying the same: nothing is read or written).
pub fn prefs_enabled_with(env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    env("DIACRAFT_NO_PREFS").is_none() && env("DIACRAFT_CONFIG_DIR").is_none_or(|dir| !dir.is_empty())
}

/// [`prefs_enabled_with`] for this process's environment.
pub fn prefs_enabled() -> bool {
    prefs_enabled_with(&|key| std::env::var_os(key))
}
