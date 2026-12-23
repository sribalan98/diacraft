//! The list of recent drawings: where it is kept (vector V8, with the environment given and never read from the
//! process), what an entry holds and how the file is read as hostile input, the order and the caps (at the store), two
//! windows sharing it, and that no note names a path of the list.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_prefs::recent::{self, MAX_FAVORITES, MAX_RECENT, MAX_RECENT_FILE_BYTES, RECENT_FILE, RecentChange, RecentList};
use diacraft_prefs::{Location, Os, Probe, RecentOptions, RecentRule, RecentStore, recent_dir};
use jiff::Timestamp;

/// A scratch folder, removed with the value.
struct Scratch(PathBuf);

impl Scratch {
    fn new(what: &str) -> Scratch {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("diacraft-recent-{what}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// An environment of these variables and no other.
fn env_of(pairs: Vec<(&'static str, OsString)>) -> impl Fn(&str) -> Option<OsString> + Clone + 'static {
    move |key: &str| pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())
}

fn probe(pairs: Vec<(&'static str, OsString)>, exe_dir: Option<PathBuf>, platform: Option<PathBuf>) -> Probe {
    Probe { env: Box::new(env_of(pairs)), exe_dir, platform_config_dir: platform }
}

fn os(p: &Path) -> OsString {
    p.as_os_str().to_owned()
}

/// A clock the test moves: each reading is one second after the one before, from noon of 2026-11-29.
fn ticking_clock() -> recent::WallClock {
    let next = Arc::new(Mutex::new(Timestamp::from_second(1_795_000_000).unwrap()));
    Arc::new(move || {
        let mut at = next.lock().unwrap();
        let now = *at;
        *at = now.checked_add(jiff::SignedDuration::from_secs(1)).unwrap();
        now
    })
}

/// A store whose list is in `dir` (as `DIACRAFT_CONFIG_DIR` set to it gives), with the test's clock.
fn store_in(dir: &Path) -> RecentStore {
    let env = vec![("DIACRAFT_CONFIG_DIR", os(dir))];
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
    assert_eq!(report.dir.as_deref(), Some(dir), "{report:?}");
    assert!(report.notes.is_empty(), "{report:?}");
    store.with_clock(ticking_clock())
}

fn recent_paths(store: &RecentStore) -> Vec<String> {
    store.recent().map(|e| e.path.clone()).collect()
}

fn file_in(dir: &Path, name: &str) -> PathBuf {
    dir.join(name)
}

// ----: where the list is kept ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn v8_no_prefs_keeps_no_list_at_all_and_writes_no_file_anywhere() {
    let state = Scratch::new("noprefs-state");
    let config = Scratch::new("noprefs-config");
    let env = vec![("DIACRAFT_NO_PREFS", OsString::from("1")), ("XDG_STATE_HOME", os(state.path())), ("HOME", os(state.path()))];
    let place = recent_dir(&Location::Auto, &probe(env.clone(), None, Some(config.path().to_owned())), Os::Linux);
    assert_eq!((place.dir, place.rule), (None, RecentRule::NoPrefs));
    let (mut store, report) =
        RecentStore::open(RecentOptions::new(Location::Memory).probe(probe(env, None, Some(config.path().to_owned()))).os(Os::Linux));
    assert!(!store.is_on() && report.dir.is_none(), "{report:?}");
    assert!(store.add(&file_in(state.path(), "a.vsdx")).is_err(), "nothing is recorded");
    assert_eq!(store.recent().count(), 0, "no row is recorded during the run either");
    store.flush().unwrap();
    for dir in [state.path(), config.path()] {
        let found: Vec<_> = walk(dir).into_iter().filter(|p| p.file_name().is_some_and(|n| n == RECENT_FILE)).collect();
        assert!(found.is_empty(), "no recent.toml in {dir:?}: {found:?}");
    }
}

#[test]
fn v8_an_empty_config_dir_variable_keeps_no_list() {
    let env = vec![("DIACRAFT_CONFIG_DIR", OsString::new()), ("HOME", OsString::from("/home/someone"))];
    let place = recent_dir(&Location::Auto, &probe(env, None, None), Os::Linux);
    assert_eq!((place.dir, place.rule), (None, RecentRule::Isolated));
}

#[test]
fn v8_config_dir_moves_the_list_beside_config_toml_and_config_toml_holds_no_path_of_it() {
    let dir = Scratch::new("configdir");
    let state = Scratch::new("configdir-state");
    let env = vec![("DIACRAFT_CONFIG_DIR", os(dir.path())), ("XDG_STATE_HOME", os(state.path()))];
    let place = recent_dir(&Location::Auto, &probe(env.clone(), None, None), Os::Linux);
    assert_eq!((place.dir.as_deref(), place.rule), (Some(dir.path()), RecentRule::BesideConfig));
    // The settings and the list, as the window opens them.
    let probe_for = || probe(env.clone(), None, None);
    let (mut profile, _) = diacraft_prefs::Profile::<diacraft_prefs::EnginePrefs>::open_with(
        diacraft_prefs::OpenOptions::new(Location::Auto).probe(probe_for()).locale(diacraft_prefs::LocaleSource::Fixed(Some("en".into()))),
    );
    profile.flush().unwrap();
    let (store, _) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe_for()).os(Os::Linux));
    let mut store = store.with_clock(ticking_clock());
    let drawing = file_in(dir.path(), "secret-client-plan.vsdx");
    store.add(&drawing).unwrap();
    store.flush().unwrap();
    assert!(dir.path().join(RECENT_FILE).is_file(), "recent.toml is beside config.toml");
    assert!(walk(state.path()).is_empty(), "and nowhere else");
    let config = std::fs::read_to_string(dir.path().join("config.toml")).unwrap();
    assert!(!config.contains("secret-client-plan"), "config.toml holds no path of the list: {config}");
}

#[test]
fn v8_on_linux_the_list_is_in_the_state_folder_of_xdg_state_home_and_not_beside_the_settings() {
    let state = Scratch::new("xdg-state");
    let config = Scratch::new("xdg-config");
    let env = vec![("XDG_STATE_HOME", os(state.path())), ("HOME", OsString::from("/home/someone"))];
    let place = recent_dir(&Location::Auto, &probe(env.clone(), None, Some(config.path().to_owned())), Os::Linux);
    assert_eq!((place.dir, place.rule), (Some(state.path().join("diacraft")), RecentRule::StateFolder));
    let (store, _) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, Some(config.path().to_owned()))).os(Os::Linux));
    let mut store = store.with_clock(ticking_clock());
    store.add(Path::new("/srv/plans/a.vsdx")).unwrap();
    store.flush().unwrap();
    assert!(state.path().join("diacraft").join(RECENT_FILE).is_file());
    assert!(walk(config.path()).is_empty(), "none in the config folder");
}

#[test]
fn v8_a_relative_or_empty_xdg_state_home_is_ignored_for_the_home_folders_local_state() {
    for value in ["relative/dir", ""] {
        let env = vec![("XDG_STATE_HOME", OsString::from(value)), ("HOME", OsString::from("/home/someone"))];
        let place = recent_dir(&Location::Auto, &probe(env, None, Some(PathBuf::from("/home/someone/.config"))), Os::Linux);
        assert_eq!(place.dir, Some(PathBuf::from("/home/someone/.local/state/diacraft")), "{value:?}");
    }
    // No home folder and no variable: no folder, and the list lives for the run.
    let place = recent_dir(&Location::Auto, &probe(Vec::new(), None, None), Os::Linux);
    assert_eq!((place.dir, place.rule), (None, RecentRule::NoStateFolder));
}

#[test]
fn v8_on_windows_the_list_is_under_localappdata_and_not_appdata() {
    let local = Scratch::new("localappdata");
    let roaming = Scratch::new("appdata");
    let env = vec![("LOCALAPPDATA", os(local.path())), ("APPDATA", os(roaming.path())), ("USERPROFILE", os(local.path()))];
    let place = recent_dir(&Location::Auto, &probe(env.clone(), None, Some(roaming.path().to_owned())), Os::Windows);
    assert_eq!((place.dir.clone(), place.rule), (Some(local.path().join("diacraft")), RecentRule::StateFolder));
    let (store, _) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, Some(roaming.path().to_owned()))).os(Os::Windows));
    let mut store = store.with_clock(ticking_clock());
    store.add(Path::new("/srv/plans/a.vsdx")).unwrap();
    store.flush().unwrap();
    assert!(local.path().join("diacraft").join(RECENT_FILE).is_file());
    assert!(walk(roaming.path()).is_empty(), "none under %APPDATA%");
    // A relative %LOCALAPPDATA% is no folder.
    let place = recent_dir(&Location::Auto, &probe(vec![("LOCALAPPDATA", OsString::from("rel"))], None, None), Os::Windows);
    assert_eq!(place.rule, RecentRule::NoStateFolder);
}

#[test]
fn v8_on_macos_the_list_is_in_application_support_beside_the_settings() {
    let support = PathBuf::from("/Users/someone/Library/Application Support");
    let env = vec![("HOME", OsString::from("/Users/someone")), ("XDG_STATE_HOME", OsString::from("/elsewhere"))];
    let place = recent_dir(&Location::Auto, &probe(env, None, Some(support.clone())), Os::MacOs);
    assert_eq!((place.dir, place.rule), (Some(support.join("diacraft")), RecentRule::StateFolder));
}

#[test]
fn v8_in_portable_mode_the_list_is_beside_the_portable_config_toml() {
    let program = Scratch::new("portable");
    let state = Scratch::new("portable-state");
    std::fs::write(program.path().join("portable"), b"").unwrap();
    let env = vec![("XDG_STATE_HOME", os(state.path()))];
    let place = recent_dir(&Location::Auto, &probe(env.clone(), Some(program.path().to_owned()), None), Os::Linux);
    assert_eq!(place.rule, RecentRule::BesideConfig);
    let dir = place.dir.unwrap();
    assert!(dir.starts_with(program.path()), "{dir:?}");
    let (store, _) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, Some(program.path().to_owned()), None)).os(Os::Linux));
    let mut store = store.with_clock(ticking_clock());
    store.add(Path::new("/srv/plans/a.vsdx")).unwrap();
    store.flush().unwrap();
    assert!(dir.join(RECENT_FILE).is_file());
    assert!(walk(state.path()).is_empty(), "nowhere else");
}

#[cfg(unix)]
#[test]
fn the_folder_and_the_file_have_the_persons_rights_only() {
    use std::os::unix::fs::PermissionsExt;
    let base = Scratch::new("rights");
    let dir = base.path().join("state").join("diacraft");
    let mut store = store_in_new(&dir);
    store.add(Path::new("/srv/a.vsdx")).unwrap();
    store.flush().unwrap();
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&dir) & 0o077, 0, "the folder: {:o}", mode(&dir));
    assert_eq!(mode(&dir.join(RECENT_FILE)) & 0o077, 0, "the file: {:o}", mode(&dir.join(RECENT_FILE)));
}

/// A store in `dir`, which does not exist yet.
#[cfg(unix)]
fn store_in_new(dir: &Path) -> RecentStore {
    let (store, _) = RecentStore::open(RecentOptions::new(Location::Dir(dir.to_owned())).probe(probe(Vec::new(), None, None)).os(Os::Linux));
    store.with_clock(ticking_clock())
}

// ---- (at the store) -----------------------------------------------------------------------------------------------------------------------

#[test]
fn v2_a_drawing_has_one_row_and_opening_it_again_moves_it_to_the_top() {
    let dir = Scratch::new("v2");
    let mut store = store_in(dir.path());
    let a = file_in(dir.path(), "a.vsdx");
    let b = file_in(dir.path(), "b.odg");
    store.add(&a).unwrap();
    store.add(&b).unwrap();
    for _ in 0..3 {
        store.add(&a).unwrap();
    }
    assert_eq!(recent_paths(&store), [a.to_str().unwrap(), b.to_str().unwrap()]);
    // Save As to a new path: the new one first, the old one stays.
    let c = file_in(dir.path(), "c.diacraft");
    store.add(&c).unwrap();
    assert_eq!(recent_paths(&store), [c.to_str().unwrap(), a.to_str().unwrap(), b.to_str().unwrap()]);
    store.flush().unwrap();
    // A new run reads the same list.
    let again = store_in(dir.path());
    assert_eq!(recent_paths(&again), recent_paths(&store));
}

#[test]
fn v3_the_list_keeps_fifty_and_the_number_changes_what_shows_and_not_what_is_kept() {
    let dir = Scratch::new("v3");
    let mut store = store_in(dir.path());
    assert_eq!(store.limit(), MAX_RECENT);
    for n in 0..(MAX_RECENT + 5) {
        store.add(&file_in(dir.path(), &format!("d{n}.vsdx"))).unwrap();
    }
    let paths = recent_paths(&store);
    assert_eq!(paths.len(), MAX_RECENT);
    assert_eq!(paths.first().unwrap(), file_in(dir.path(), &format!("d{}.vsdx", MAX_RECENT + 4)).to_str().unwrap());
    assert!(!paths.iter().any(|p| p.ends_with("/d0.vsdx") || p.ends_with("\\d0.vsdx")), "the first opened are gone");
    let fav = recent_paths(&store)[0].clone();
    store.set_favorite(&fav, true).unwrap();
    store.flush().unwrap();
    let before = std::fs::read_to_string(dir.path().join(RECENT_FILE)).unwrap();
    // The number set to 3 (the option): three rows show, and every entry is kept (0 hides the rows and does not forget them).
    store.set_limit(3);
    assert_eq!(store.shown().count(), 3);
    assert_eq!(store.recent().count(), MAX_RECENT);
    store.set_limit(0);
    assert_eq!(store.shown().count(), 0);
    assert_eq!(store.favorites().map(|e| e.path.clone()).collect::<Vec<_>>(), [fav], "the favourite stays");
    // The number writes nothing to the list's file.
    assert!(!store.tick().saved);
    store.flush().unwrap();
    assert_eq!(std::fs::read_to_string(dir.path().join(RECENT_FILE)).unwrap(), before, "recent.toml unchanged");
    store.set_limit(MAX_RECENT);
    assert_eq!(recent_paths(&store), store.shown().map(|e| e.path.clone()).collect::<Vec<_>>(), "the same rows back, in the same order");
}

/// At the store (observed): favourites are listed by file name, ascending, whatever order they were added in, and case is ignored.
#[test]
fn v4_favourites_are_listed_by_file_name() {
    let dir = Scratch::new("v4");
    let mut store = store_in(dir.path());
    for name in ["c.vsdx", "B.vsdx", "a.vsdx"] {
        store.add(&file_in(dir.path(), name)).unwrap();
    }
    for name in ["c.vsdx", "a.vsdx", "B.vsdx"] {
        store.set_favorite(file_in(dir.path(), name).to_str().unwrap(), true).unwrap();
    }
    let names: Vec<String> = store.favorites().map(|e| recent::name_text(&e.path)).collect();
    assert_eq!(names, ["a.vsdx", "B.vsdx", "c.vsdx"]);
    // The recent rows stay newest first.
    let recent: Vec<String> = store.recent().map(|e| recent::name_text(&e.path)).collect();
    assert_eq!(recent, ["a.vsdx", "B.vsdx", "c.vsdx"]);
    store.add(&file_in(dir.path(), "c.vsdx")).unwrap();
    let recent: Vec<String> = store.recent().map(|e| recent::name_text(&e.path)).collect();
    assert_eq!(recent, ["c.vsdx", "a.vsdx", "B.vsdx"], "reopening puts a row first");
}

#[test]
fn a_path_that_is_not_an_entry_is_not_recorded() {
    let dir = Scratch::new("bad-path");
    let mut store = store_in(dir.path());
    assert!(store.add(Path::new("relative/a.vsdx")).is_err());
    assert!(store.add(&dir.path().join("bell\u{7}.vsdx")).is_err());
    let long = dir.path().join("n".repeat(5_000));
    assert!(store.add(&long).is_err());
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let not_text = dir.path().join(std::ffi::OsStr::from_bytes(b"\xff.vsdx"));
        assert!(store.add(&not_text).is_err(), "a path that is not UTF-8 is not recorded");
    }
    assert_eq!(store.recent().count(), 0);
}

#[test]
fn remove_from_list_and_clear_are_written_at_once_and_touch_no_file() {
    let dir = Scratch::new("remove");
    let a = file_in(dir.path(), "a.vsdx");
    let b = file_in(dir.path(), "b.vsdx");
    std::fs::write(&a, b"bytes of a").unwrap();
    let mut store = store_in(dir.path());
    store.add(&a).unwrap();
    store.add(&b).unwrap();
    store.flush().unwrap();
    assert!(store.remove(a.to_str().unwrap()).unwrap());
    // At once: the next tick writes, whatever the second says.
    assert!(store.tick().saved);
    let reread = store_in(dir.path());
    assert_eq!(recent_paths(&reread), [b.to_str().unwrap()]);
    assert_eq!(std::fs::read(&a).unwrap(), b"bytes of a", "the file is where it was, as it was");
    store.set_favorite(b.to_str().unwrap(), true).unwrap();
    store.add(&a).unwrap();
    assert_eq!(store.clear().unwrap(), 1);
    assert!(store.tick().saved);
    assert_eq!(recent_paths(&store_in(dir.path())), [b.to_str().unwrap()], "the favourite stays, under Recent too");
}

#[test]
fn a_write_waits_a_second_after_the_last_unless_it_is_asked_for_at_once() {
    let dir = Scratch::new("second");
    let mut store = store_in(dir.path());
    store.add(&file_in(dir.path(), "a.vsdx")).unwrap();
    assert!(store.tick().saved, "the first write is at once");
    store.add(&file_in(dir.path(), "b.vsdx")).unwrap();
    let tick = store.tick();
    // Within the second it waits, and says how long (a machine that stalled for a second between the two lines writes, which is right too).
    assert!(tick.saved || tick.next_in.is_some_and(|d| d <= recent::WRITE_EVERY), "{tick:?}");
    store.flush().unwrap();
    assert_eq!(store_in(dir.path()).recent().count(), 2);
}

#[test]
fn favourites_are_capped_at_a_hundred() {
    let dir = Scratch::new("favs");
    let mut store = store_in(dir.path());
    for n in 0..MAX_FAVORITES {
        let p = file_in(dir.path(), &format!("f{n}.vsdx"));
        store.add(&p).unwrap();
        store.set_favorite(p.to_str().unwrap(), true).unwrap();
    }
    let extra = file_in(dir.path(), "extra.vsdx");
    store.add(&extra).unwrap();
    assert!(store.set_favorite(extra.to_str().unwrap(), true).is_err(), "the 101st is refused");
    assert_eq!(store.favorites().count(), MAX_FAVORITES);
    assert_eq!(store.recent().count(), MAX_RECENT, "the favourites past fifty dropped off Recent and stayed favourites");
}

// ----: two windows ---------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn two_windows_on_one_profile_merge_their_rows_by_path() {
    let dir = Scratch::new("two");
    let mut one = store_in(dir.path());
    let mut two = store_in(dir.path());
    let a = file_in(dir.path(), "a.vsdx");
    let b = file_in(dir.path(), "b.vsdx");
    one.add(&a).unwrap();
    one.flush().unwrap();
    two.add(&b).unwrap();
    two.flush().unwrap();
    // The second window's write kept the first's row.
    assert_eq!(recent_paths(&store_in(dir.path())).len(), 2);
    // The first sees the second's row the next time it reads (its File view opens).
    one.reload();
    assert_eq!(recent_paths(&one).len(), 2);
    assert!(dir.path().join(recent::RECENT_LOCK).exists(), "the lock file is beside the list");
}

// ---- a write that fails, and two windows at the cap (CodeRabbit s5-11) ------------------------------------------------------------------------------------------------

/// CodeRabbit s5-11 #1: a Remove or a Clear whose write fails is tried again after the second a write waits, not on every frame.
#[test]
fn a_removal_whose_write_failed_waits_its_second_before_it_is_tried_again() {
    let dir = Scratch::new("urgentfail");
    let a = file_in(dir.path(), "a.vsdx");
    let mut store = store_in(dir.path());
    store.add(&a).unwrap();
    store.flush().unwrap();
    // A folder where the file is: the list cannot be read, so the write fails.
    let file = dir.path().join(RECENT_FILE);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    assert!(store.remove(a.to_str().unwrap()).unwrap());
    let started = std::time::Instant::now();
    let first = store.tick();
    assert!(!first.saved && first.failed.is_some(), "{first:?}");
    std::fs::remove_dir(&file).unwrap();
    let second = store.tick();
    // A machine that stalled for a second between the two ticks may write, which is right too.
    if started.elapsed() < recent::WRITE_EVERY {
        assert!(!second.saved, "the second tick waits, though the list could be written now: {second:?}");
        assert!(second.next_in.is_some_and(|d| d <= recent::WRITE_EVERY), "{second:?}");
    }
    store.flush().unwrap();
    assert_eq!(store_in(dir.path()).recent().count(), 0, "and the removal is written in the end");
}

/// A failed write, a removal and a drawing opened again. The first opening pushed the oldest row off the full list; the second cannot replace its change,
/// or the next good write would bring that row back from the file. After it, the file holds exactly the rows the window showed.
#[test]
fn a_removal_between_two_openings_leaves_the_file_the_rows_the_window_showed() {
    let dir = Scratch::new("recent50");
    let mut store = store_in(dir.path());
    for n in 0..MAX_RECENT {
        store.add(&file_in(dir.path(), &format!("d{n}.vsdx"))).unwrap();
    }
    store.flush().unwrap();
    let oldest = file_in(dir.path(), "d0.vsdx");
    let removed = file_in(dir.path(), "d1.vsdx");
    let a = file_in(dir.path(), "a.vsdx");
    // The next write fails: another window holds the list's lock.
    let held = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.path().join(recent::RECENT_LOCK)).unwrap();
    held.try_lock().unwrap();
    store.add(&a).unwrap();
    assert_eq!(
        store.flush(),
        Err("another DiaCraft window is changing the list of recent drawings; the change is written in a moment".to_owned()),
        "the write fails while another window holds the lock"
    );
    assert!(!recent_paths(&store).iter().any(|p| p == oldest.to_str().unwrap()), "the first opening pushed the oldest row off");
    assert!(store.remove(removed.to_str().unwrap()).unwrap());
    store.add(&a).unwrap();
    let shown = recent_paths(&store);
    assert_eq!(shown.len(), MAX_RECENT - 1, "the full list lost its oldest row and the removed one: {shown:?}");
    // The next good write: the file holds the rows the window showed, and the oldest row does not come back.
    drop(held);
    store.flush().unwrap();
    assert_eq!(recent_paths(&store_in(dir.path())), shown);
}

/// CodeRabbit s5-11 #5: the cap of favourites holds for the list the windows share: the window that writes second is refused, and no favourite of
/// the other is lost for it.
#[test]
fn two_windows_cannot_take_the_shared_list_past_a_hundred_favourites() {
    let dir = Scratch::new("twofavs");
    let mut first = store_in(dir.path());
    let held: Vec<PathBuf> = (0..MAX_FAVORITES - 1).map(|n| file_in(dir.path(), &format!("held{n}.vsdx"))).collect();
    for p in &held {
        first.add(p).unwrap();
        first.set_favorite(p.to_str().unwrap(), true).unwrap();
    }
    first.flush().unwrap();
    let (mut one, mut two) = (store_in(dir.path()), store_in(dir.path()));
    let (x, y) = (file_in(dir.path(), "x.vsdx"), file_in(dir.path(), "y.vsdx"));
    for (store, p) in [(&mut one, &x), (&mut two, &y)] {
        store.add(p).unwrap();
        assert!(store.set_favorite(p.to_str().unwrap(), true).unwrap(), "each window sees room for one");
    }
    one.flush().unwrap();
    two.flush().unwrap();
    let shared = store_in(dir.path());
    let favorites: Vec<String> = shared.favorites().map(|e| e.path.clone()).collect();
    assert_eq!(favorites.len(), MAX_FAVORITES);
    assert!(favorites.contains(&x.to_str().unwrap().to_owned()), "the first written is kept");
    assert!(!favorites.contains(&y.to_str().unwrap().to_owned()), "the second is refused");
    assert!(held.iter().all(|p| favorites.contains(&p.to_str().unwrap().to_owned())), "and no favourite was dropped for it");
    let notes = two.take_notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("the list keeps no more than 100 favourites"), "{notes:?}");
    assert_eq!(two.favorites().count(), MAX_FAVORITES, "the second window shows the shared list");
}

/// CodeRabbit s5-11 #2, by design: the lock is taken as craft-settings takes its own for `config.toml`, so a lock file that cannot be opened (a folder in its
/// place) leaves the list written without it, rather than not written at all.
#[test]
fn a_lock_file_that_cannot_be_opened_does_not_stop_the_list_being_written() {
    let dir = Scratch::new("nolock");
    std::fs::create_dir(dir.path().join(recent::RECENT_LOCK)).unwrap();
    let mut store = store_in(dir.path());
    let a = file_in(dir.path(), "a.vsdx");
    store.add(&a).unwrap();
    store.flush().unwrap();
    assert_eq!(recent_paths(&store_in(dir.path())), [a.to_str().unwrap()]);
}

/// CodeRabbit s5-11 #3: a damaged file is not moved aside while another window holds the lock, which may be writing a good one.
#[test]
fn a_damaged_file_is_not_moved_aside_while_another_window_holds_the_lock() {
    let dir = Scratch::new("lockedmove");
    let file = dir.path().join(RECENT_FILE);
    std::fs::write(&file, b"[[drawing]\npath = ").unwrap();
    let held = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.path().join(recent::RECENT_LOCK)).unwrap();
    held.try_lock().unwrap();
    let env = vec![("DIACRAFT_CONFIG_DIR", os(dir.path()))];
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
    assert_eq!(std::fs::read(&file).unwrap(), b"[[drawing]\npath = ", "the file stays where it is: {report:?}");
    assert_eq!(report.notes.len(), 1, "{report:?}");
    assert!(store.is_persistent(), "the list is still kept: {report:?}");
    assert_eq!(store.recent().count(), 0);
    // With the lock free, the next write moves it aside and writes the list.
    drop(held);
    let mut store = store.with_clock(ticking_clock());
    let a = file_in(dir.path(), "a.vsdx");
    store.add(&a).unwrap();
    store.flush().unwrap();
    assert_eq!(recent_paths(&store_in(dir.path())), [a.to_str().unwrap()]);
    let moved = walk(dir.path()).into_iter().any(|p| p.file_name().is_some_and(|n| n.to_string_lossy().contains("broken")));
    assert!(moved, "the damaged file is kept aside");
}

// ----: the file is hostile input --------------------------------------------------------------------------------------------------------------------------

#[test]
fn v10_a_file_past_256_kib_is_moved_aside_unread_and_the_list_starts_empty() {
    let dir = Scratch::new("big");
    let mut text = recent::render(&RecentList::default());
    while text.len() <= MAX_RECENT_FILE_BYTES + 40 * 1024 {
        text.push_str("# padding padding padding padding padding padding padding padding padding\n");
    }
    std::fs::write(dir.path().join(RECENT_FILE), &text).unwrap();
    let env = vec![("DIACRAFT_CONFIG_DIR", os(dir.path()))];
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
    assert_eq!(store.recent().count(), 0);
    assert_eq!(report.notes.len(), 1, "one sentence: {report:?}");
    assert!(report.notes[0].contains("moved aside"), "{report:?}");
    assert!(!dir.path().join(RECENT_FILE).exists(), "moved");
    let moved: Vec<_> = walk(dir.path()).into_iter().filter(|p| p.to_string_lossy().contains("recent.broken-")).collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert_eq!(std::fs::read_to_string(&moved[0]).unwrap(), text, "unread and unchanged");
}

#[test]
fn v10_ten_thousand_entries_are_read_to_the_caps_and_the_bad_ones_are_dropped_in_one_sentence() {
    let dir = Scratch::new("many");
    let base = dir.path();
    let mut text = String::from("version = 1\n");
    let entry = |path: &str, at: &str, fav: bool| format!("[[drawing]]\npath = {path:?}\nat = {at:?}\nrecent = true\nfavorite = {fav}\n");
    text.push_str(&entry("relative/plan.vsdx", "2026-11-29T10:00:00Z", false));
    text.push_str(&entry(&format!("{}/{}", base.display(), "n".repeat(5_000)), "2026-11-29T10:00:00Z", false));
    let repeated = format!("{}/repeated.vsdx", base.display());
    text.push_str(&entry(&repeated, "2026-11-29T10:00:00Z", false));
    text.push_str(&entry(&repeated, "2026-11-29T09:00:00Z", false));
    // As many short entries as fit in the cap: far more than 10,000 bytes of rows, all valid, a third of them favourites.
    let mut n = 0_u32;
    loop {
        let row = entry(&format!("/d/{n}.vsdx"), "2026-11-28T10:00:00Z", n.is_multiple_of(3));
        if text.len() + row.len() > MAX_RECENT_FILE_BYTES {
            break;
        }
        text.push_str(&row);
        n += 1;
    }
    assert!(n > 2_000, "{n} entries");
    let parsed = recent::parse(text.as_bytes()).unwrap();
    assert!(parsed.list.recent().count() <= MAX_RECENT);
    assert!(parsed.list.favorites().count() <= MAX_FAVORITES);
    assert!(parsed.list.entries().iter().all(|e| Path::new(&e.path).is_absolute() && e.path.len() <= recent::MAX_PATH_BYTES));
    let note = parsed.note.expect("what was dropped is said");
    assert!(!note.contains('\n') && note.contains("not absolute") && note.contains("longer than") && note.contains("repeated"), "{note}");
    assert!(!note.contains("relative/plan") && !note.contains("repeated.vsdx"), "the note names no path: {note}");
    // The window's view of it: the report has that one sentence.
    std::fs::write(base.join(RECENT_FILE), &text).unwrap();
    let env = vec![("DIACRAFT_CONFIG_DIR", os(base))];
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
    assert_eq!(report.notes, [note]);
    assert_eq!(store.recent().count(), MAX_RECENT);
}

/// A path of `len` bytes under `dir`, ending in `n`, for a list that renders past the file's cap.
fn long_path(dir: &Path, n: u32, len: usize) -> String {
    let suffix = format!("/{n:04}.vsdx");
    let prefix = format!("{}/", dir.display());
    let fill = len.saturating_sub(prefix.len() + suffix.len());
    format!("{prefix}{}{suffix}", "d".repeat(fill))
}

#[test]
fn v10_a_write_past_256_kib_is_refused_and_the_old_file_is_kept() {
    let dir = Scratch::new("writebig");
    let mut store = store_in(dir.path());
    let old = file_in(dir.path(), "old.vsdx");
    store.add(&old).unwrap();
    store.flush().unwrap();
    let file = dir.path().join(RECENT_FILE);
    let before = std::fs::read(&file).unwrap();

    // 66 favourites of 4,000-byte paths render past the 256 KiB cap: the write is refused and the file is left as it was.
    let mut big = store_in(dir.path());
    for n in 0..66_u32 {
        let path = long_path(dir.path(), n, 4_000);
        big.add(Path::new(&path)).unwrap();
        big.set_favorite(&path, true).unwrap();
    }
    let err = big.flush().expect_err("a write past the cap is refused");
    assert!(err.contains("more than the"), "{err}");
    assert_eq!(std::fs::read(&file).unwrap(), before, "the old file is kept");
}

#[test]
fn v10_text_that_is_not_a_list_is_moved_aside_and_odd_values_are_dropped_without_a_crash() {
    for bad in [&b"\xff\xfe not text"[..], b"[[drawing]\npath = ", b"drawing = 3\n"] {
        let dir = Scratch::new("odd");
        std::fs::write(dir.path().join(RECENT_FILE), bad).unwrap();
        let env = vec![("DIACRAFT_CONFIG_DIR", os(dir.path()))];
        let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
        assert_eq!(store.recent().count(), 0, "{bad:?}");
        assert_eq!(report.notes.len(), 1, "{bad:?}: {report:?}");
    }
    for odd in [
        "[[drawing]]\npath = 3\nat = \"2026-11-29T10:00:00Z\"\n",
        "[[drawing]]\npath = \"/a.vsdx\"\nat = \"yesterday\"\n",
        "[[drawing]]\npath = \"/a.vsdx\"\n",
        "[[drawing]]\npath = \"/a\\u0007.vsdx\"\nat = \"2026-11-29T10:00:00Z\"\n",
        "version = -4\n[[drawing]]\npath = \"/a.vsdx\"\nat = \"2026-11-29T10:00:00Z\"\nrecent = \"yes\"\n",
    ] {
        let parsed = recent::parse(odd.as_bytes()).unwrap_or_else(|e| panic!("{odd:?}: {e:?}"));
        assert!(parsed.list.entries().len() <= 1, "{odd:?}");
    }
}

#[test]
fn a_file_of_a_newer_build_is_read_and_never_written_over() {
    let dir = Scratch::new("newer");
    let text = "version = 9\n[[drawing]]\npath = \"/srv/a.vsdx\"\nat = \"2026-11-29T10:00:00Z\"\nlater_key = 3\n";
    std::fs::write(dir.path().join(RECENT_FILE), text).unwrap();
    let env = vec![("DIACRAFT_CONFIG_DIR", os(dir.path()))];
    let (store, report) = RecentStore::open(RecentOptions::new(Location::Auto).probe(probe(env, None, None)).os(Os::Linux));
    let mut store = store.with_clock(ticking_clock());
    assert_eq!(recent_paths(&store), ["/srv/a.vsdx"]);
    assert_eq!(report.notes.len(), 1, "{report:?}");
    assert!(store.is_newer() && !store.is_persistent());
    store.add(Path::new("/srv/b.vsdx")).unwrap();
    store.flush().unwrap();
    assert_eq!(std::fs::read_to_string(dir.path().join(RECENT_FILE)).unwrap(), text, "left as it is");
    assert_eq!(store.recent().count(), 2, "the run keeps its rows in memory");
}

#[test]
fn what_is_written_reads_back_as_it_was() {
    let mut list = RecentList::default();
    let at = |s: &str| s.parse::<Timestamp>().unwrap();
    for (n, path) in ["/a b/\"quoted\".vsdx", "/ünïcödé/план.odg", "/x/y.diacraft"].into_iter().enumerate() {
        list.apply(&RecentChange::Add { path: path.to_owned(), at: at(&format!("2026-11-2{}T10:00:00Z", n + 1)) });
    }
    list.apply(&RecentChange::Favorite { path: "/x/y.diacraft".to_owned(), on: true, at: at("2026-11-29T10:00:00Z") });
    let text = recent::render(&list);
    let back = recent::parse(text.as_bytes()).unwrap();
    assert_eq!(back.list, list, "{text}");
    assert_eq!(back.note, None);
}

#[test]
fn an_entry_stored_in_the_future_is_kept_and_listed_by_its_time() {
    let text =
        "[[drawing]]\npath = \"/later.vsdx\"\nat = \"2090-01-01T00:00:00Z\"\n[[drawing]]\npath = \"/now.vsdx\"\nat = \"2026-11-29T10:00:00Z\"\n";
    let parsed = recent::parse(text.as_bytes()).unwrap();
    assert_eq!(parsed.list.recent().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["/later.vsdx", "/now.vsdx"]);
}

/// Every file under `dir`.
fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return found };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}
