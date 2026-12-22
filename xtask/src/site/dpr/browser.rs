//! A browser this program started, and its profile folder.

use crate::site::cdp::parse_active_port;
use crate::site::dpr::profile::Profile;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

/// How long to wait for the browser to write its `DevToolsActivePort` file.
const BROWSER_TIMEOUT: Duration = Duration::from_secs(30);

/// A browser this program started, and its profile folder. It is stopped, and the profile removed, when this is dropped.
pub(in crate::site) struct Browser {
    child: Child,
    // After `child` in the struct, so that the browser is stopped before its folder is removed.
    _profile: Profile,
}

impl Browser {
    /// Starts `program` with a new profile folder under the system's temporary folder (`TMPDIR` on Unix) and waits for it to say where its DevTools are: the port and the path of its WebSocket.
    pub(in crate::site) fn start(program: &str, extra: &str) -> Result<(Browser, u16, String), String> {
        Browser::start_in(&std::env::temp_dir(), program, extra)
    }

    /// [`Browser::start`] with the profile folder made under `base`. The folder is new, with a random name and private to this user, and what is read from it is only what the browser started here wrote: a
    /// `DevToolsActivePort` file that was in a folder before is never trusted, since no folder of ours was there before.
    pub(in crate::site) fn start_in(base: &Path, program: &str, extra: &str) -> Result<(Browser, u16, String), String> {
        let profile = Profile::create_with(base, random_name)?;
        let child = Command::new(program)
            .args(browser_args(profile.path(), extra))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("could not start {program}: {e}"))?;
        let port_file = profile.path().join("DevToolsActivePort");
        let mut browser = Browser { child, _profile: profile };
        let started = Instant::now();
        loop {
            if let Ok(text) = fs::read_to_string(&port_file)
                && let Ok((port, path)) = parse_active_port(&text)
            {
                return Ok((browser, port, path));
            }
            if let Ok(Some(status)) = browser.child.try_wait() {
                return Err(format!("{program} ended at once ({status}); in a container that runs as root, CHROME_ARGS=--no-sandbox may be needed"));
            }
            if started.elapsed() > BROWSER_TIMEOUT {
                return Err(format!("{program} did not say where its DevTools are in {} seconds", BROWSER_TIMEOUT.as_secs()));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // Best effort: a browser that is already gone is what this wants. The profile folder is removed by its own drop, after this.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The arguments the browser is started with: headless, with a profile of its own, DevTools on a port the system chooses (it writes it in the profile's `DevToolsActivePort`), and software graphics
/// (SwiftShader), so that a machine with no GPU runs the app's WebGL 2 as the browser version falls back to it. `extra` is the user's (`CHROME_ARGS`), split at spaces.
pub(in crate::site) fn browser_args(profile: &Path, extra: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "--headless=new",
        "--remote-debugging-port=0",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-dev-shm-usage",
        "--hide-scrollbars",
        "--enable-unsafe-swiftshader",
        "--use-angle=swiftshader",
        "--ignore-gpu-blocklist",
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect();
    args.push(format!("--user-data-dir={}", profile.display()));
    args.extend(extra.split_whitespace().map(str::to_owned));
    args.push("about:blank".to_owned());
    args
}

/// A random name for a profile folder: 128 bits that a program or a user on this machine cannot guess (`RandomState` is seeded by the operating system, and each state is hashed with the process, the time and
/// a count). A name that could be guessed, such as one made from the process's number, is one that someone else could make before this does.
pub(in crate::site) fn random_name() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher as _;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static COUNT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let salt = (std::process::id(), nanos, COUNT.fetch_add(1, Ordering::Relaxed));
    format!("diacraft-web-dpr-{:016x}{:016x}", RandomState::new().hash_one(salt), RandomState::new().hash_one(salt))
}
