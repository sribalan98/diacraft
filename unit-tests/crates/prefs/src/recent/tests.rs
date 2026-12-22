use super::*;

/// What a person does to one of a few drawings, two of them favourites of the file.
#[derive(Clone, Copy, Debug)]
enum Done {
    Open(u8),
    Remove(u8),
    Clear,
    Mark(u8),
    Unmark(u8),
}

fn at(s: &str) -> Timestamp {
    s.parse().unwrap()
}

#[test]
fn the_label_is_the_time_today_yesterday_and_the_date_before() {
    let now = at("2026-11-29T15:00:00Z");
    let utc = TimeZone::UTC;
    assert_eq!(when_text(at("2026-11-29T09:05:00Z"), now, &utc), "09:05");
    assert_eq!(when_text(at("2026-11-28T23:59:00Z"), now, &utc), "Yesterday");
    assert_eq!(when_text(at("2026-11-27T10:00:00Z"), now, &utc), "2026-11-27");
    // A time in the future shows its date.
    assert_eq!(when_text(at("2027-01-02T10:00:00Z"), now, &utc), "2027-01-02");
    // An offset moves the day: 23:30 UTC is the next day at UTC+1.
    let plus_one = TimeZone::fixed(jiff::tz::Offset::from_seconds(3_600).unwrap());
    assert_eq!(when_text(at("2026-11-28T23:30:00Z"), now, &plus_one), "00:30");
    // Local time across a change of summer time: a time of July is told with July's offset, though now is November.
    let europe = TimeZone::posix("CET-1CEST,J87/2,J304/3").unwrap();
    assert_eq!(when_text(at("2026-07-01T22:30:00Z"), now, &europe), "2026-07-02", "July is +2, so 22:30 UTC is past midnight");
    assert_eq!(when_text(at("2026-11-29T09:05:00Z"), now, &europe), "10:05", "November is +1");
}

#[test]
fn a_folder_under_home_starts_with_a_tilde_on_unix() {
    if cfg!(windows) {
        return;
    }
    let home = Path::new("/home/someone");
    assert_eq!(folder_text("/home/someone/Plans/a.vsdx", Some(home)), "~/Plans");
    assert_eq!(folder_text("/home/someone/a.vsdx", Some(home)), "~");
    assert_eq!(folder_text("/home/someoneelse/a.vsdx", Some(home)), "/home/someoneelse");
    assert_eq!(folder_text("/srv/a.vsdx", None), "/srv");
    assert_eq!(name_text("/srv/a.vsdx"), "a.vsdx");
}

/// While writes fail, the changes that wait stay few: a drawing opened again at once takes its change's place, and past a bound the oldest openings are let go (CodeRabbit s5-11 #7).
#[test]
fn the_changes_waiting_to_be_written_are_merged_by_path_and_bounded() {
    let mut store = RecentStore::with_backend(Backend::Disk(PathBuf::from("/nowhere/diacraft-never-written")));
    let a = if cfg!(windows) { "C:\\plans\\a.vsdx" } else { "/plans/a.vsdx" };
    for _ in 0..10 {
        store.add(Path::new(a)).unwrap();
    }
    assert_eq!(store.pending.len(), 1, "ten openings of one drawing are one change");
    store.set_favorite(a, true).unwrap();
    store.set_favorite(a, false).unwrap();
    store.set_favorite(a, true).unwrap();
    assert_eq!(store.pending.len(), 2, "and the last word on its favourite is one more");
    let root = if cfg!(windows) { "C:\\plans\\" } else { "/plans/" };
    for n in 0..1_000 {
        store.add(Path::new(&format!("{root}{n}.vsdx"))).unwrap();
    }
    assert!(store.pending.len() <= MAX_PENDING, "{}", store.pending.len());
    // What waits still makes the list the window shows: the newest openings and the favourite.
    let mut merged = RecentList::default();
    for change in &store.pending {
        merged.apply(change);
    }
    assert_eq!(merged.recent().map(|e| &e.path).collect::<Vec<_>>(), store.recent().map(|e| &e.path).collect::<Vec<_>>());
    assert_eq!(merged.favorites().map(|e| &e.path).collect::<Vec<_>>(), [a]);
    // A removal lets go of the word on the drawing's favourite, and keeps its opening: only the opening can have pushed a row off a full list.
    store.remove(a).unwrap();
    assert!(!store.pending.iter().any(|c| matches!(c, RecentChange::Favorite { path, .. } if path == a)), "the word on its favourite goes");
    assert!(store.pending.iter().any(|c| matches!(c, RecentChange::Add { path, .. } if path == a)), "the opening stays");
    let mut merged = RecentList::default();
    for change in &store.pending {
        merged.apply(change);
    }
    assert_eq!(shown_of(&merged), shown_of(&store.list));
}

#[test]
fn paths_are_compared_as_text_and_case_is_folded_only_when_asked() {
    assert!(same_path("/a/B.vsdx", "/a/B.vsdx", false));
    assert!(!same_path("/a/B.vsdx", "/a/b.vsdx", false));
    assert!(same_path("/a/B.vsdx", "/a/b.vsdx", true));
}

/// An absolute path of a drawing that is nowhere.
fn plan(name: &str) -> String {
    if cfg!(windows) { format!("C:\\plans\\{name}.vsdx") } else { format!("/plans/{name}.vsdx") }
}

/// A store whose file holds `disk` and cannot be written: the changes wait.
fn failing(disk: &RecentList) -> RecentStore {
    let mut store = RecentStore::with_backend(Backend::Disk(PathBuf::from("/nowhere/diacraft-never-written")));
    store.list = disk.clone();
    store
}

/// What a file that holds `disk` holds once the changes that wait in `store` are written to it, as a write merges them.
fn merged(disk: &RecentList, store: &RecentStore) -> RecentList {
    let mut out = disk.clone();
    for change in &store.pending {
        out.apply(change);
    }
    out
}

fn on_disk(changes: impl IntoIterator<Item = RecentChange>) -> RecentList {
    let mut list = RecentList::default();
    for change in changes {
        list.apply(&change);
    }
    list
}

fn opened(name: &str) -> RecentChange {
    RecentChange::Add { path: plan(name), at: at("2026-11-29T09:00:00Z") }
}

/// While writes fail, drawings opened and removed again must not push a removal out of what waits: the drawing removed would come back to the file.
#[test]
fn a_removal_is_not_lost_when_more_changes_wait_than_the_bound() {
    let disk = on_disk([opened("a")]);
    let mut store = failing(&disk);
    store.remove(&plan("a")).unwrap();
    for n in 0..300 {
        let other = plan(&n.to_string());
        store.add(Path::new(&other)).unwrap();
        store.remove(&other).unwrap();
    }
    assert!(store.pending.len() <= MAX_PENDING, "{}", store.pending.len());
    assert!(store.list.entries().is_empty(), "the window shows no row");
    assert_eq!(merged(&disk, &store), store.list, "and the file takes the removal of the first drawing");
}

/// A Clear before a favourite was marked takes the drawing off Recent, and the mark brings it back as a favourite alone: a later Clear does not make the first void.
#[test]
fn a_clear_before_a_mark_waits_beside_the_clear_after_it() {
    let disk = RecentList::default();
    let mut store = failing(&disk);
    store.add(Path::new(&plan("a"))).unwrap();
    store.clear().unwrap();
    store.set_favorite(&plan("a"), true).unwrap();
    store.clear().unwrap();
    assert_eq!(store.recent().count(), 0, "the window shows it under Favorites alone");
    assert_eq!(merged(&disk, &store), store.list);
}

/// A Clear keeps the favourites of its moment: the mark made before it cannot be let go when the drawing is unmarked after it.
#[test]
fn a_mark_before_a_clear_waits_beside_the_unmark_after_it() {
    let disk = on_disk([opened("a")]);
    let mut store = failing(&disk);
    store.set_favorite(&plan("a"), true).unwrap();
    store.clear().unwrap();
    store.set_favorite(&plan("a"), false).unwrap();
    assert_eq!(store.recent().count(), 1, "the window keeps the row under Recent");
    assert_eq!(merged(&disk, &store), store.list);
    // Marked again, though the first mark still waits with the same word.
    store.set_favorite(&plan("a"), true).unwrap();
    assert_eq!(store.favorites().count(), 1);
    let written = merged(&disk, &store);
    assert_eq!(written.favorites().count(), 1);
    assert_eq!(written.recent().count(), 1);
}

/// An unmark frees a place on a full list of favourites, which a later mark takes: removing the unmarked drawing does not let the unmark go.
#[test]
fn an_unmark_waits_while_a_later_mark_takes_the_place_it_freed() {
    let disk = on_disk((0..MAX_FAVORITES).map(|n| RecentChange::Favorite { path: plan(&n.to_string()), on: true, at: at("2026-11-29T09:00:00Z") }));
    let mut store = failing(&disk);
    store.set_favorite(&plan("0"), false).unwrap();
    store.set_favorite(&plan("b"), true).unwrap();
    store.remove(&plan("0")).unwrap();
    assert!(store.favorites().any(|e| e.path == plan("b")), "the window shows the new favourite");
    assert_eq!(merged(&disk, &store), store.list);
}

fn done() -> impl proptest::strategy::Strategy<Value = Done> {
    use proptest::prelude::*;
    let drawing = 0_u8..6;
    prop_oneof![
        drawing.clone().prop_map(Done::Open),
        drawing.clone().prop_map(Done::Remove),
        Just(Done::Clear),
        drawing.clone().prop_map(Done::Mark),
        drawing.prop_map(Done::Unmark),
    ]
}

/// The drawings the steps are about: four of their own and two of the fillers a nearly full list of favourites holds.
fn drawing(n: u8) -> String {
    if n < 4 { plan(&format!("drawing{n}")) } else { plan(&format!("filler{}", n - 4)) }
}

fn act(store: &mut RecentStore, step: Done) {
    // A mark past the cap is refused, and a refused mark is not queued.
    match step {
        Done::Open(n) => store.add(Path::new(&drawing(n))).unwrap(),
        Done::Remove(n) => {
            store.remove(&drawing(n)).unwrap();
        }
        Done::Clear => {
            store.clear().unwrap();
        }
        Done::Mark(n) => {
            let _ = store.set_favorite(&drawing(n), true);
        }
        Done::Unmark(n) => {
            store.set_favorite(&drawing(n), false).unwrap();
        }
    }
}

/// What the window shows of a list: each drawing's two places, and the order of the recent rows.
fn shown_of(list: &RecentList) -> (Vec<(String, bool, bool)>, Vec<String>) {
    let mut rows: Vec<(String, bool, bool)> = list.entries().iter().map(|e| (e.path.clone(), e.recent, e.favorite)).collect();
    rows.sort();
    (rows, list.recent().map(|e| e.path.clone()).collect())
}

/// A clock that starts at `from` and moves a second at each look, so that no two changes have one time.
fn seconds(from: i64) -> WallClock {
    let ticks = std::sync::atomic::AtomicI64::new(from);
    Arc::new(move || Timestamp::from_second(ticks.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).unwrap())
}

/// The case the property below minimised. The first removal freed a place on the list, the opening after it filled that place, and the second
/// removal found the drawing gone: letting the first removal go makes the opening push a row off the list that the window kept.
#[test]
fn a_removal_between_two_openings_waits_for_the_row_the_second_opening_would_push_off() {
    let mut full = on_disk((0..49).map(|n| RecentChange::Add { path: plan(&format!("recent{n}")), at: at("2026-11-29T08:00:00Z") }));
    for change in (0..2).map(|n| RecentChange::Favorite { path: plan(&format!("filler{n}")), on: true, at: at("2026-11-29T09:00:00Z") }) {
        full.apply(&change);
    }
    let writer = failing(&full).with_clock(seconds(1_800_000_000));
    let disk = writer.list.clone();
    let mut store = failing(&disk).with_clock(seconds(1_900_000_000));
    for step in [Done::Open(1), Done::Remove(1), Done::Open(0), Done::Remove(1)] {
        act(&mut store, step);
    }
    assert_eq!(shown_of(&merged(&disk, &store)), shown_of(&store.list), "{} wait", store.pending.len());
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { cases: 2_048, failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..proptest::prelude::ProptestConfig::default() })]

    /// While writes fail, whatever a person does, the changes that wait, made on the file's list, give the list the window shows.
    #[test]
    fn what_waits_makes_the_list_the_window_shows(
        fillers in proptest::sample::select(vec![2_usize, 97, 98, 99, MAX_FAVORITES]),
        recent in proptest::sample::select(vec![0_usize, 1, MAX_RECENT - 1, MAX_RECENT, MAX_RECENT + 1]),
        before in proptest::collection::vec(done(), 0..8),
        steps in proptest::collection::vec(done(), 0..24),
    ) {
        let mut full = on_disk((0..recent).map(|n| RecentChange::Add { path: plan(&format!("recent{n}")), at: at("2026-11-29T08:00:00Z") }));
        for change in (0..fillers).map(|n| RecentChange::Favorite { path: plan(&format!("filler{n}")), on: true, at: at("2026-11-29T09:00:00Z") }) {
            full.apply(&change);
        }
        let mut writer = failing(&full).with_clock(seconds(1_800_000_000));
        before.into_iter().for_each(|step| act(&mut writer, step));
        let disk = writer.list.clone();
        let mut store = failing(&disk).with_clock(seconds(1_900_000_000));
        steps.iter().for_each(|step| act(&mut store, *step));
        proptest::prop_assert_eq!(shown_of(&merged(&disk, &store)), shown_of(&store.list), "{} wait after {:?}", store.pending.len(), steps);
    }
}
