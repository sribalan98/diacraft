use super::*;
use crate::door::pipeline::Passed;
use crate::door::xml::Profile;
use crate::door::zipfile::{Archive, Entry};

fn door_of(pipeline: impl Fn(&[u8], &str, usize) -> Outcome + Send + Sync + 'static) -> Door {
    let archive = Archive { entries: vec![Entry::new("a.xml", b"<a b=\"1\"/>".to_vec(), true), Entry::new("m", b"x".to_vec(), false)] };
    let seeds = vec![Seed { name: "s", extension: "zip", bytes: archive.honest(), archive: Some(archive), profile: Profile::default() }];
    Door { name: "unit", seeds, pipeline: Arc::new(pipeline) }
}

fn passes() -> Outcome {
    Outcome::Passed(Passed { drawn: true, saved: 1, reopened: 1, ..Passed::default() })
}

fn config(cases: usize) -> Config {
    Config { cases, seed: 1, only: None, big: false, dump: None, budget_secs: None, part: None }
}

#[test]
fn a_sweep_counts_what_gets_past_the_reader_and_what_is_refused_and_does_the_same_twice() {
    let door = door_of(|bytes, _, case| {
        if bytes.len() % 2 == 0 || case >= usize::MAX - 1 { passes() } else { Outcome::Refused(format!("refused for {case} reasons of odd length")) }
    });
    let (a, b) = (sweep(&door, &config(60)), sweep(&door, &config(60)));
    assert_eq!(a.made + a.skipped, 60);
    assert_eq!(a.passed + a.refused, a.made);
    assert!(a.passed > 0 && a.refused > 0, "{}", a.summary());
    assert_eq!((a.made, a.passed, a.refused, &a.by_class), (b.made, b.passed, b.refused, &b.by_class), "the same files on every run");
    assert_eq!(a.refusals.len(), 1, "the words are counted with their numbers taken out");
    a.assert_clean();
}

#[test]
#[should_panic(expected = "got past the reader")]
fn a_sweep_whose_mutants_never_pass_the_reader_fails() {
    let door = door_of(|_, _, case| if case >= usize::MAX - 1 { passes() } else { Outcome::Refused("not a drawing at all".to_owned()) });
    sweep(&door, &config(40)).assert_door(5, 1);
}

#[test]
#[should_panic(expected = "1 distinct")]
fn a_failure_and_a_panic_fail_the_sweep_and_are_named_once_each_by_their_words() {
    let door = door_of(|_, _, case| match case {
        3 | 9 => Outcome::Failed(format!("a bug at step {case}")),
        usize::MAX | 0 => passes(),
        _ => passes(),
    });
    let report = sweep(&door, &config(12));
    assert_eq!(report.failures.len(), 2);
    report.assert_clean();
}

#[test]
fn a_panic_in_a_case_is_a_failure_with_its_message_and_a_case_that_never_ends_stops_the_sweep() {
    let door = door_of(|_, _, case| if case == 2 { panic!("boom {case}") } else { passes() });
    let report = sweep(&door, &config(6));
    let failure = report.failures.first().unwrap();
    assert!(failure.what.contains("the case panicked: boom 2"), "{}", failure.what);
    assert_eq!(report.failures.len(), 1);
    let hung = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = hung.clone();
    let door = door_of(move |_, _, case| {
        if case == 1 {
            while !release.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        passes()
    });
    let started = Instant::now();
    let result = run_one(&door.pipeline, "zip", vec![0], 1, Duration::from_millis(100));
    assert!(matches!(result, Err(Trouble::Timeout)));
    assert!(started.elapsed() < Duration::from_secs(5));
    hung.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[test]
fn a_seed_that_does_not_pass_the_pipeline_is_a_failure_before_any_mutant_is_made() {
    let door = door_of(|_, _, _| Outcome::Refused("the seed is not even a drawing".to_owned()));
    let report = sweep(&door, &config(4));
    assert!(report.failures.iter().any(|f| f.case == usize::MAX && f.what.contains("the unmutated seed was refused")));
}

/// A door of two seeds whose pipeline notes the case of every call. A run of an unmutated seed is the case `usize::MAX` (the first) or one less (the second) and is answered by
/// `control` with that case; a mutant, any other case, passes.
fn recording(control: impl Fn(usize) -> Outcome + Send + Sync + 'static) -> (Door, Arc<std::sync::Mutex<Vec<usize>>>) {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let mut door = door_of(move |_, _, case| {
        log.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(case);
        if case >= usize::MAX - 1 { control(case) } else { passes() }
    });
    let archive = Archive { entries: vec![Entry::new("b.xml", b"<b c=\"2\"/>".to_vec(), true)] };
    door.seeds.push(Seed { name: "t", extension: "zip", bytes: archive.honest(), archive: Some(archive), profile: Profile::default() });
    (door, seen)
}

fn cases_seen(seen: &Arc<std::sync::Mutex<Vec<usize>>>) -> Vec<usize> {
    seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

/// A seed that fails on either of its two runs fails the baseline (the second run's failure was thrown away, so that a sweep of a pipeline that passed once and
/// failed after it came out clean), and no mutant is made of a baseline that failed.
#[test]
fn a_seed_that_fails_either_of_its_two_runs_fails_the_baseline_and_no_mutant_runs() {
    let not_all = || Outcome::Passed(Passed { drawn: true, saved: 1, reopened: 0, ..Passed::default() });
    type Control = Box<dyn Fn(usize) -> Outcome + Send + Sync>;
    let runs: Vec<(&str, Control)> = vec![
        ("the unmutated seed failed: second", Box::new(|case| if case == usize::MAX { passes() } else { Outcome::Failed("second".to_owned()) })),
        ("the unmutated seed panicked: second boom", Box::new(|case| if case == usize::MAX { passes() } else { panic!("second boom") })),
        ("the unmutated seed got through but did not do it all", Box::new(move |case| if case == usize::MAX { passes() } else { not_all() })),
        ("the unmutated seed was refused: first", Box::new(|case| if case == usize::MAX { Outcome::Refused("first".to_owned()) } else { passes() })),
        ("the unmutated seed was refused: always", Box::new(|_| Outcome::Refused("always".to_owned()))),
    ];
    for (words, control) in runs {
        let (door, seen) = recording(control);
        let report = sweep_with(&door, &config(12), Duration::from_secs(5));
        let baseline: Vec<&Failure> = report.failures.iter().filter(|f| f.case == usize::MAX).collect();
        // Both seeds fail the same way, once each (the same words on the second run are not a second failure).
        assert_eq!(baseline.len(), 2, "{words}: {:?}", report.failures);
        assert!(baseline.iter().all(|f| f.what.contains(words)), "{words}: {baseline:?}");
        assert_eq!(report.made, 0, "{words}: a mutant was made of a baseline that failed");
        let seen = cases_seen(&seen);
        assert!(seen.iter().all(|case| *case >= usize::MAX - 1), "{words}: a mutant ran: {seen:?}");
    }
}

/// A seed that does not end in the control's budget ends the control: the report is failed at once, and no other run of a seed and no mutant is started (the thread that
/// does not end cannot be stopped, and each run that hangs after it takes the whole budget again).
#[test]
fn a_control_that_does_not_end_fails_the_report_at_once_and_starts_no_other_worker() {
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hold = Arc::clone(&release);
    let (door, seen) = recording(move |_| {
        while !hold.load(std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
        }
        passes()
    });
    let started = Instant::now();
    let report = sweep_with(&door, &config(12), Duration::from_millis(200));
    release.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(report.timed_out, "{}", report.summary());
    let baseline: Vec<&Failure> = report.failures.iter().filter(|f| f.case == usize::MAX).collect();
    assert_eq!(baseline.len(), 1, "{:?}", report.failures);
    assert!(baseline.iter().all(|f| f.what.contains("did not end")), "{baseline:?}");
    assert_eq!(report.made, 0, "a mutant was made after a control that did not end");
    assert_eq!(cases_seen(&seen), [usize::MAX], "only the first run of the first seed was started");
    assert!(started.elapsed() < Duration::from_secs(5), "the report was not at once: {:?}", started.elapsed());
}

/// The cases a recording door was asked to make (the runs of the unmutated seeds, the two highest numbers, are left out).
fn mutants_seen(seen: &Arc<std::sync::Mutex<Vec<usize>>>) -> Vec<usize> {
    cases_seen(seen).into_iter().filter(|case| *case < usize::MAX - 1).collect()
}

#[test]
fn the_parts_of_a_sweep_make_the_cases_of_the_whole_each_once_with_the_number_it_has_there() {
    let (door, seen) = recording(|_| passes());
    let whole = sweep(&door, &config(40));
    let mut whole_cases = mutants_seen(&seen);
    whole_cases.sort_unstable();
    assert_eq!(whole.made + whole.skipped, 40);
    let mut parted = Vec::new();
    for part in 0..4 {
        let (door, seen) = recording(|_| passes());
        let report = sweep(&door, &config(40).of_part(part, 4));
        assert_eq!(report.made + report.skipped, 10, "part {part} holds a quarter of the cases");
        let cases = mutants_seen(&seen);
        assert!(cases.iter().all(|case| case % 4 == part), "part {part}: {cases:?}");
        assert_eq!(
            cases_seen(&seen).iter().filter(|case| **case >= usize::MAX - 1).count(),
            4,
            "part {part}: both seeds run twice first, as in the whole sweep"
        );
        parted.extend(cases);
    }
    parted.sort_unstable();
    assert_eq!(parted, whole_cases, "the parts together are the whole");
}

#[test]
fn a_case_named_alone_runs_in_its_part_and_in_no_other() {
    let mut only = config(40);
    only.only = Some(7);
    for (part, runs) in [(3, vec![7]), (0, vec![]), (1, vec![]), (2, vec![])] {
        let (door, seen) = recording(|_| passes());
        sweep(&door, &only.clone().of_part(part, 4));
        assert_eq!(mutants_seen(&seen), runs, "part {part}");
    }
}

#[test]
#[should_panic(expected = "xml-nest")]
fn the_whole_sweeps_check_names_the_classes_no_case_makes_whatever_part_it_is_given_and_runs_nothing() {
    // The seed's one XML part has no element to nest or widen.
    let (door, seen) = recording(|_| passes());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_every_class_is_made(&door, &config(200).of_part(1, 4))));
    assert!(cases_seen(&seen).is_empty(), "the mutants are made and none is run");
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

#[test]
#[should_panic(expected = "no mutant of the class")]
fn a_class_no_case_makes_fails_the_whole_sweeps_check() {
    // A seed of one entry that is no XML: the classes that change XML have nothing to change in it.
    let archive = Archive { entries: vec![Entry::new("m", b"x".to_vec(), false)] };
    let seeds = vec![Seed { name: "plain", extension: "zip", bytes: archive.honest(), archive: Some(archive), profile: Profile::default() }];
    let door = Door { name: "unit", seeds, pipeline: Arc::new(|_, _, _| passes()) };
    assert_every_class_is_made(&door, &config(200));
}

#[test]
fn the_budget_of_a_case_grows_with_its_size_and_the_machines_slowness_and_stops_at_the_ceiling() {
    let quick = Duration::from_millis(20);
    assert_eq!(budget_for(quick, 0), BUDGET_FLOOR + quick * BUDGET_FACTOR);
    assert!(budget_for(quick, 7 << 20) > budget_for(quick, 1 << 10));
    assert!(budget_for(Duration::from_millis(200), 1 << 10) > budget_for(quick, 1 << 10), "a slower machine is given more");
    assert_eq!(budget_for(Duration::from_secs(10), 7 << 20), BUDGET_CEILING);
    assert_eq!(budget_for(Duration::MAX, usize::MAX), BUDGET_CEILING, "no overflow");
    assert!(BUDGET_CEILING < Duration::from_secs(120), "under what nextest allows a test");
}

#[test]
fn dump_folders_are_under_the_temporary_folder_and_named_with_plain_characters() {
    assert!(dump_folder("../x").is_none() && dump_folder(".hidden").is_none() && dump_folder("a/b").is_none() && dump_folder("").is_none());
    if let Some(folder) = dump_folder("name-1.2_x") {
        assert!(folder.ends_with("diacraft-door/name-1.2_x") && !folder.starts_with("/tmp"));
    }
}
