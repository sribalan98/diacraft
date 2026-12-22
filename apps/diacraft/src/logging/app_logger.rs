//! The installed logger: a [`Filter`], standard error and a [`Sink`].

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use diacraft_engine::shown;

use super::{Filter, Sink};

/// The most characters of a record's message one line holds, as in the CLI's logger.
const MOST_CHARS: usize = 2000;

/// The current log file's name inside the log folder.
pub const LOG_FILE: &str = "diacraft.log";

/// How many earlier runs are kept (`diacraft.1.log` to `diacraft.<KEEP>.log`).
pub const KEEP: usize = 2;

/// The log file stops growing past this size, so a runaway warning cannot fill the disk.
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// The installed logger: a [`Filter`], standard error and a [`Sink`].
pub struct AppLogger {
    pub(super) filter: Filter,
    stderr: bool,
    sink: Mutex<Sink>,
    /// The log file this run made, for the message of a start that failed (`failure`).
    file: Mutex<Option<PathBuf>>,
}

impl AppLogger {
    pub fn new(filter: Filter, stderr: bool) -> AppLogger {
        AppLogger { filter, stderr, sink: Mutex::new(Sink::new(MAX_FILE_BYTES)), file: Mutex::new(None) }
    }

    /// The log file [`AppLogger::attach_dir`] made; `None` before it, after an error, and when the run keeps no file.
    pub fn file(&self) -> Option<PathBuf> {
        self.file.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Rotates the logs in `dir` and sends records to the fresh file; returns its path. On an error, standard
    /// error stays the only sink.
    pub fn attach_dir(&self, dir: &Path) -> Result<PathBuf, String> {
        // A thread that panicked while logging leaves the sink usable: take it back.
        let mut sink = self.sink.lock().unwrap_or_else(PoisonError::into_inner);
        match rotate(dir) {
            Ok((path, file)) => {
                sink.attach(file);
                *self.file.lock().unwrap_or_else(PoisonError::into_inner) = Some(path.clone());
                Ok(path)
            }
            Err(e) => {
                sink.no_file();
                *self.file.lock().unwrap_or_else(PoisonError::into_inner) = None;
                Err(format!("{}: {e}", dir.display()))
            }
        }
    }

    /// No log file for this run: standard error only.
    pub fn no_file(&self) {
        self.sink.lock().unwrap_or_else(PoisonError::into_inner).no_file();
        *self.file.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

impl log::Log for AppLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= self.filter.level_for(metadata.target())
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        // Formatted before the sink is locked, so a message that logs while it is formatted cannot deadlock.
        let thread = std::thread::current();
        let line =
            format_line(&timestamp(SystemTime::now()), record.level(), thread.name().unwrap_or("?"), record.target(), &record.args().to_string());
        if self.stderr {
            // No terminal (a Windows GUI build, a closed pipe) is not an error worth reporting.
            let _ = std::io::stderr().write_all(line.as_bytes());
        }
        self.sink.lock().unwrap_or_else(PoisonError::into_inner).write(&line);
    }

    fn flush(&self) {
        self.sink.lock().unwrap_or_else(PoisonError::into_inner).sync();
    }
}

/// `2026-10-08T07:59:17.728Z`: UTC, with milliseconds. A clock before 1970 reads as the epoch. A clock past
/// the years jiff holds (to 9999) still converts, because the calendar repeats every 400 years: jiff gives the month,
/// day and time, and only the year carries the cycles.
pub fn timestamp(t: SystemTime) -> String {
    let since = t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    // `as_secs` is a `u64`; a value past `i64::MAX` seconds saturates rather than falling back to the epoch.
    let secs = i64::try_from(since.as_secs()).unwrap_or(i64::MAX);
    let (year, time) = utc_parts(secs, since.subsec_nanos());
    // The text of a civil date and a format of this program's own cannot fail; the epoch's text rather than a panic if it ever did.
    let rest = jiff::fmt::strtime::format("%m-%dT%H:%M:%S%.3fZ", time).unwrap_or_else(|_| "01-01T00:00:00.000Z".to_owned());
    // `{:04}` rather than `%Y`: the year is not jiff's (it carries the cycles), and `%Y` stops at 9999.
    format!("{year:04}-{rest}")
}

/// Unix seconds and nanoseconds to the proleptic Gregorian year, and the same wall-clock instant moved into
/// jiff's range by whole 400-year cycles (146,097 days each, after which the calendar repeats). Month, day
/// and time of day come from jiff, so every `i64` is exact and no calendar logic is written here.
fn utc_parts(secs: i64, nanos: u32) -> (i64, jiff::civil::DateTime) {
    use jiff::civil::{Date, DateTime, Time};
    let (days, second_of_day) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (cycles, rest) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    // 1970-01-01 and `rest` days (under 146,097) is a day of 1970 to 2369, always a day jiff has, and the second
    // of the day is under 86,400.
    let date = jiff::Span::new().try_days(rest).ok().and_then(|days| Date::constant(1970, 1, 1).checked_add(days).ok());
    let time = (|| {
        let (hour, minute, second) = (second_of_day / 3600, second_of_day % 3600 / 60, second_of_day % 60);
        Time::new(i8::try_from(hour).ok()?, i8::try_from(minute).ok()?, i8::try_from(second).ok()?, i32::try_from(nanos.min(999_999_999)).ok()?).ok()
    })();
    match (date, time) {
        (Some(date), Some(time)) => {
            let year = i128::from(date.year()) + i128::from(cycles) * 400;
            (i64::try_from(year).unwrap_or(if year < 0 { i64::MIN } else { i64::MAX }), date.to_datetime(time))
        }
        // Not reachable by the reasoning above; a timestamp that reads as the epoch is better than a panic.
        _ => (1970, DateTime::constant(1970, 1, 1, 0, 0, 0, 0)),
    }
}

fn numbered(dir: &Path, n: usize) -> PathBuf {
    if n == 0 { dir.join(LOG_FILE) } else { dir.join(format!("diacraft.{n}.log")) }
}

/// Moves the earlier logs up one (`.log` to `.1.log` to … `.<KEEP>.log`, the oldest dropped) and makes a fresh
/// empty log file in `dir`, which is made if it is missing.
pub fn rotate(dir: &Path) -> std::io::Result<(PathBuf, File)> {
    std::fs::create_dir_all(dir)?;
    for n in (1..=KEEP).rev() {
        match std::fs::rename(numbered(dir, n - 1), numbered(dir, n)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            // Moved, or there was no such log yet.
            _ => {}
        }
    }
    let path = numbered(dir, 0);
    let file = File::create(&path)?;
    Ok((path, file))
}

/// One log line: `<time> <LEVEL> [<thread>] <target>: <message>`. A record may repeat text a client sent, so the message is
/// what [`shown`] makes it, as in the CLI's logger: control, line-separator and direction characters escaped, so a record is
/// one line and cannot fake another or move a terminal's cursor, and at most 2,000 characters. The newline a message ends with
/// is the end of the record, not part of it.
pub fn format_line(time: &str, level: log::Level, thread: &str, target: &str, message: &str) -> String {
    let message = shown(message.strip_suffix('\n').unwrap_or(message), MOST_CHARS);
    format!("{time} {level:<5} [{thread}] {target}: {message}\n")
}
