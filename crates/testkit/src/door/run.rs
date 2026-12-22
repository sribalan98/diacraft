//! The sweep: every case on a thread of its own with a wall-clock budget, the count of what got past the reader, and the dump of what failed.
//!
//! A [`Door`] is a format's seeds and the pipeline a mutant goes through. [`sweep`] makes the cases in a fixed order from a fixed stream of random
//! numbers, so the same sweep is the same files on every run. A case fails if it panics, if the pipeline says it is a bug ([`Outcome::Failed`]) or if
//! it does not end in its budget. A test also fails a sweep whose mutants never got past the reader ([`Report::assert_door`]).
//!
//! docs/testing.md, "Hostile-file sweeps", has the budget, the parts and the environment variables ([`Config`]).

// `assert_clean` fails the test with the failures' words, as an assertion does; the shipped-code ban on panicking (AGENTS.md, Never crash) is for code that runs for users.
#![allow(clippy::panic, reason = "test support: a broken fixture must fail the test that builds it")]

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::mutate::{Class, Mutant, mutate};
use super::pipeline::{Outcome, words_key};
use super::rng::Rng;
use super::seeds::Seed;

/// The stack a case runs on: a test thread's, the one the engine's recursion limits were checked on.
const CASE_STACK: usize = 2 << 20;
/// The least a case is given, whatever the machine.
const BUDGET_FLOOR: Duration = Duration::from_secs(20);
/// The most a case is given: under nextest's 120 seconds for a whole test.
const BUDGET_CEILING: Duration = Duration::from_secs(80);
/// How many times what the unmutated seeds take a case is given, on top of the floor, for each `BUDGET_UNIT` bytes of the mutant.
const BUDGET_FACTOR: u32 = 200;
/// The size of a mutant that the yardstick stands for: a seed is a few kilobytes, and the time of a case is mostly what it costs to open, draw and save at all.
const BUDGET_UNIT: usize = 64 << 10;
/// The stream a sweep uses unless `DIACRAFT_DOOR_SEED` says another.
const DEFAULT_SEED: u64 = 0x00D0_0DCA_FE26_1126;

/// A format's seeds and the pipeline its mutants go through.
pub struct Door {
    pub name: &'static str,
    pub seeds: Vec<Seed>,
    pub pipeline: Pipeline,
}

/// What a sweep is asked to do.
#[derive(Clone, Debug)]
pub struct Config {
    /// The cases for each format (`DIACRAFT_DOOR_CASES`).
    pub cases: usize,
    /// The stream of random numbers (`DIACRAFT_DOOR_SEED`).
    pub seed: u64,
    /// The one case to run (`DIACRAFT_DOOR_CASE`), to replay a failure that a sweep named. With a dump its file is kept whatever happens to it, and a
    /// step it was refused is given in full.
    pub only: Option<usize>,
    /// The heavy sizes as well (`DIACRAFT_DOOR_BIG=1`), which take seconds to read in a sound reader: nests of 100,000 levels, chains of 20,000
    /// items, floods of 60,000 attributes, copies, and bombs of 16 MiB.
    pub big: bool,
    /// The folder each distinct failure's file and a note go to (`DIACRAFT_DOOR_DUMP`; see [`dump_folder_from_env`]).
    pub dump: Option<PathBuf>,
    /// A budget for a case in seconds in place of the one the machine's speed gives (`DIACRAFT_DOOR_BUDGET`): to let a case that was called a hang run to its end, with its times.
    pub budget_secs: Option<u64>,
    /// Only the cases of one part of the sweep, as `(part, of)`: the cases whose number leaves `part` when it is divided by `of`.
    ///
    /// The parts of a sweep are tests of their own that nextest runs side by side. Together they make the cases of the whole sweep, each once and
    /// with the number it has there. A case's seed is its number modulo the count of seeds, so with `of` a multiple of that count a part holds the
    /// cases of one seed. The unmutated seeds are all run first in every part, so the yardstick and the budget are the whole sweep's. A part holds
    /// its share of the classes, so [`Report::assert_classes`] leaves them to [`assert_every_class_is_made`].
    pub part: Option<(usize, usize)>,
}

/// How many mutants of a class there were and what became of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassCount {
    pub cases: usize,
    pub passed: usize,
    pub refused: usize,
}

/// A case that failed.
#[derive(Clone, Debug)]
pub struct Failure {
    pub case: usize,
    pub seed: &'static str,
    pub class: Class,
    pub detail: String,
    pub what: String,
    pub bytes: Vec<u8>,
}

/// What a sweep did.
#[derive(Debug)]
pub struct Report {
    pub name: &'static str,
    pub config: Config,
    pub made: usize,
    pub skipped: usize,
    pub passed: usize,
    pub refused: usize,
    pub by_class: BTreeMap<&'static str, ClassCount>,
    pub refusals: BTreeMap<String, usize>,
    /// What a step of a case that got through was refused for: how many times, the first case and the words of that one whole.
    pub step_refusals: BTreeMap<String, (usize, usize, String)>,
    /// The time the steps of the cases that got through took, added up by the step's name.
    pub step_time: BTreeMap<String, Duration>,
    /// The slowest cases: how long, the case, the class and what was done.
    pub slowest: Vec<(Duration, usize, &'static str, String)>,
    pub failures: Vec<Failure>,
    pub yardstick: Duration,
    pub budget: Duration,
    pub elapsed: Duration,
    pub timed_out: bool,
}

/// Why a case did not give an outcome.
enum Trouble {
    Panic(String),
    Timeout,
}

/// What a mutant is put through: the file's bytes, the extension the file would have, and the number of the case.
pub type Pipeline = Arc<dyn Fn(&[u8], &str, usize) -> Outcome + Send + Sync>;

impl Config {
    /// The sweep the environment asks for, with `default_cases` cases for each format when it says nothing.
    pub fn from_env(default_cases: usize) -> Config {
        Config {
            cases: env_number("DIACRAFT_DOOR_CASES").and_then(|n| usize::try_from(n).ok()).unwrap_or(default_cases),
            seed: env_number("DIACRAFT_DOOR_SEED").unwrap_or(DEFAULT_SEED),
            only: env_number("DIACRAFT_DOOR_CASE").and_then(|n| usize::try_from(n).ok()),
            big: env_number("DIACRAFT_DOOR_BIG").is_some_and(|n| n != 0),
            dump: dump_folder_from_env(),
            budget_secs: env_number("DIACRAFT_DOOR_BUDGET"),
            part: None,
        }
    }

    /// The same sweep cut in `of` parts, this one the `part`th (counted from 0): the cases whose number leaves `part` when it is divided by `of`.
    #[must_use]
    pub fn of_part(mut self, part: usize, of: usize) -> Config {
        self.part = Some((part, of.max(1)));
        self
    }

    /// Whether the case is one this run makes: every case of a sweep that is not cut in parts, else the cases of its part.
    fn holds(&self, case: usize) -> bool {
        self.part.is_none_or(|(part, of)| case % of.max(1) == part)
    }
}

impl Failure {
    /// What two failures have in common if they are one bug: the class of trouble, in the words with their numbers taken out.
    pub fn key(&self) -> String {
        words_key(&self.what)
    }
}

impl Report {
    /// How many mutants got past the reader.
    pub fn door(&self) -> usize {
        self.passed
    }

    /// The report as lines of text: the counts, the classes and the most common refusals.
    pub fn summary(&self) -> String {
        let mut out = format!(
            "door sweep `{}`: {} cases ({} skipped), {} past the reader, {} refused, {} failed; yardstick {:?}, budget {:?}, {:?} in all\n",
            self.name,
            self.made,
            self.skipped,
            self.passed,
            self.refused,
            self.failures.len(),
            self.yardstick,
            self.budget,
            self.elapsed
        );
        for (class, c) in &self.by_class {
            out.push_str(&format!("  {class:<18} {:>4} cases  {:>4} past the reader  {:>4} refused\n", c.cases, c.passed, c.refused));
        }
        let mut top: Vec<(&String, &usize)> = self.refusals.iter().collect();
        top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (words, n) in top.into_iter().take(8) {
            out.push_str(&format!("  refused {n:>4} x {words}\n"));
        }
        let mut times: Vec<(&String, &Duration)> = self.step_time.iter().collect();
        times.sort_by(|a, b| b.1.cmp(a.1));
        let spent: Vec<String> = times.into_iter().take(6).map(|(label, t)| format!("{label} {:.1}s", t.as_secs_f64())).collect();
        if !spent.is_empty() {
            out.push_str(&format!("  where the time of the cases that got through went: {}\n", spent.join(", ")));
        }
        for (took, case, class, detail) in &self.slowest {
            out.push_str(&format!("  slow: case {case} {:.2}s ({class}) {detail}\n", took.as_secs_f64()));
        }
        let mut steps: Vec<(&String, &(usize, usize, String))> = self.step_refusals.iter().collect();
        steps.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
        for (words, (n, first, whole)) in steps.into_iter().take(8) {
            out.push_str(&format!("  a step of a case that got through was refused {n:>4} x (first: case {first}) {words}\n"));
            if self.config.only.is_some() {
                out.push_str(&format!("    in full: {whole}\n"));
            }
        }
        out
    }

    /// Fails unless no case failed and none timed out; each distinct failure is named with the case that replays it.
    #[track_caller]
    pub fn assert_clean(&self) {
        if self.failures.is_empty() {
            return;
        }
        let mut distinct: BTreeMap<String, Vec<&Failure>> = BTreeMap::new();
        for f in &self.failures {
            distinct.entry(f.key()).or_default().push(f);
        }
        let mut text = format!("door sweep `{}`: {} failure(s), {} distinct:\n", self.name, self.failures.len(), distinct.len());
        for (key, all) in &distinct {
            let Some(first) = all.first() else { continue };
            text.push_str(&format!(
                "- {} x {key}\n    first: case {} (seed `{}`, class {}): {}\n    what was done: {}\n    replay: DIACRAFT_DOOR_CASE={} DIACRAFT_DOOR_SEED={} (and DIACRAFT_DOOR_DUMP=1 to keep the file)\n",
                all.len(),
                first.case,
                first.seed,
                first.class.name(),
                first.what,
                first.detail,
                first.case,
                self.config.seed
            ));
        }
        text.push_str(&self.summary());
        panic!("{text}");
    }

    /// Fails unless every class that fits one of `seeds` made a mutant: a class that never ran is a place the sweep did not look.
    #[track_caller]
    pub fn assert_classes(&self, seeds: &[Seed]) {
        if self.config.only.is_some() || self.config.part.is_some() || self.config.cases < Class::ALL.len() * seeds.len().max(1) {
            return;
        }
        let missing = classes_never_made(seeds, |name| self.by_class.get(name).map_or(0, |c| c.cases));
        assert!(missing.is_empty(), "door sweep `{}`: no mutant of the class(es) {missing:?} was made:\n{}", self.name, self.summary());
    }

    /// Fails unless at least `min_percent` of the mutants got past the reader and at least `min_classes` classes got one past: a sweep whose mutants never pass the reader
    /// exercises the reader and nothing after it.
    #[track_caller]
    pub fn assert_door(&self, min_percent: usize, min_classes: usize) {
        if self.config.only.is_some() {
            return;
        }
        let classes = self.by_class.values().filter(|c| c.passed > 0).count();
        let share = self.passed * 100 / self.made.max(1);
        assert!(
            share >= min_percent && classes >= min_classes,
            "door sweep `{}`: {} of {} mutants ({share}%) got past the reader and {classes} class(es) had one past it; at least {min_percent}% and {min_classes} class(es) are asked, \
             or the sweep is exercising the reader and nothing after it:\n{}",
            self.name,
            self.passed,
            self.made,
            self.summary()
        );
    }
}

impl Report {
    fn new(door: &Door, config: &Config) -> Report {
        Report {
            name: door.name,
            config: config.clone(),
            made: 0,
            skipped: 0,
            passed: 0,
            refused: 0,
            by_class: BTreeMap::new(),
            refusals: BTreeMap::new(),
            step_refusals: BTreeMap::new(),
            step_time: BTreeMap::new(),
            slowest: Vec::new(),
            failures: Vec::new(),
            yardstick: Duration::ZERO,
            budget: BUDGET_FLOOR,
            elapsed: Duration::ZERO,
            timed_out: false,
        }
    }

    /// Notes how long a case took, keeping the five slowest.
    fn note_time(&mut self, took: Duration, case: usize, class: Class, detail: &str) {
        self.slowest.push((took, case, class.name(), detail.chars().take(100).collect()));
        self.slowest.sort_by_key(|slow| std::cmp::Reverse(slow.0));
        self.slowest.truncate(5);
    }

    /// Counts what became of a case. `Some(words)` when it failed.
    fn record(&mut self, class: Class, case: usize, ran: Result<Outcome, Trouble>, budget: Duration) -> Option<String> {
        let counts = self.by_class.entry(class.name()).or_default();
        match ran {
            Ok(Outcome::Passed(p)) => {
                counts.passed += 1;
                self.passed += 1;
                for (key, whole) in p.refused {
                    self.step_refusals.entry(key).or_insert((0, case, whole)).0 += 1;
                }
                for (label, time) in p.times {
                    *self.step_time.entry(label).or_default() += time;
                }
                None
            }
            Ok(Outcome::Refused(words)) => {
                counts.refused += 1;
                self.refused += 1;
                *self.refusals.entry(words_key(&words)).or_default() += 1;
                None
            }
            Ok(Outcome::Failed(what)) => Some(what),
            Err(Trouble::Panic(message)) => Some(format!("the case panicked: {message}")),
            Err(Trouble::Timeout) => {
                self.timed_out = true;
                Some(format!("the case did not end in {budget:?}"))
            }
        }
    }
}

fn env_number(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.trim().parse().ok()
}

/// The folder a dump goes to: `$TMPDIR/diacraft-door[/name]`, where `name` is plain letters, digits, dots, dashes and underscores. `None` when the machine's temporary files are `/tmp`.
fn dump_folder(asked: &str) -> Option<PathBuf> {
    let base = std::env::var_os("TMPDIR").map(PathBuf::from)?;
    if base.starts_with("/tmp") {
        eprintln!("DIACRAFT_DOOR_DUMP: TMPDIR is under /tmp, which is memory on some machines: set TMPDIR to a folder on a disk");
        return None;
    }
    let mut folder = base.join("diacraft-door");
    if asked != "1" {
        if asked.is_empty() || asked.starts_with('.') || !asked.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
            eprintln!("DIACRAFT_DOOR_DUMP: `{asked}` is no folder name (letters, digits, dots, dashes and underscores)");
            return None;
        }
        folder = folder.join(asked);
    }
    Some(folder)
}

/// The folder a dump goes to when `DIACRAFT_DOOR_DUMP` asks for one.
pub fn dump_folder_from_env() -> Option<PathBuf> {
    std::env::var("DIACRAFT_DOOR_DUMP").ok().and_then(|asked| dump_folder(&asked))
}

/// What a case of `len` bytes is given, with `yardstick` the time the unmutated seeds take: the floor, and `BUDGET_FACTOR` yardsticks for each
/// `BUDGET_UNIT` bytes, never past the ceiling. It is for a hang and is no measure of speed: a loaded machine is given more, and a large file the
/// time a large file takes. The work a reader does is held to its own counted budgets.
fn budget_for(yardstick: Duration, len: usize) -> Duration {
    let units = u32::try_from(len / BUDGET_UNIT + 1).unwrap_or(u32::MAX);
    BUDGET_FLOOR.saturating_add(yardstick.saturating_mul(BUDGET_FACTOR).saturating_mul(units)).min(BUDGET_CEILING)
}

fn run_one(pipeline: &Pipeline, extension: &str, bytes: Vec<u8>, case: usize, budget: Duration) -> Result<Outcome, Trouble> {
    let (tx, rx) = mpsc::channel();
    let pipeline = Arc::clone(pipeline);
    let extension = extension.to_owned();
    let spawned = std::thread::Builder::new().name(format!("door-case-{case}")).stack_size(CASE_STACK).spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| pipeline(&bytes, &extension, case)));
        // The receiver is gone only after a timeout, which has ended the sweep already.
        let _ = tx.send(result.map_err(|payload| diacraft_engine::guard::panic_message(payload.as_ref())));
    });
    if let Err(e) = spawned {
        return Err(Trouble::Panic(format!("the sweep could not start a thread: {e}")));
    }
    match rx.recv_timeout(budget) {
        Ok(Ok(outcome)) => Ok(outcome),
        Ok(Err(message)) => Err(Trouble::Panic(message)),
        Err(_) => Err(Trouble::Timeout),
    }
}

/// The seed and class a case is made from, and the mutant, or `None` when no class of the seed's has anything to change. The order is fixed: the seeds in turn, and for each round
/// the next class of those that fit the seed.
fn make_case(door: &Door, config: &Config, case: usize) -> Option<(usize, Mutant)> {
    let count = door.seeds.len();
    let seed_index = case % count.max(1);
    let seed = door.seeds.get(seed_index)?;
    let fitting: Vec<Class> = Class::ALL.into_iter().filter(|c| c.applies(seed)).collect();
    let start = (case / count.max(1) + seed_index) % fitting.len().max(1);
    let mut rng = Rng::for_case(config.seed, door.name, case).big(config.big);
    (0..fitting.len()).find_map(|k| mutate(seed, *fitting.get((start + k) % fitting.len())?, &mut rng)).map(|m| (seed_index, m))
}

/// What is wrong with a run of an unmutated seed, in words, or `None` when it did all there is to do.
fn baseline_fault(result: &Result<Outcome, Trouble>) -> Option<String> {
    match result {
        Ok(Outcome::Passed(p)) if p.drawn && p.saved > 0 && p.saved == p.reopened => None,
        Ok(Outcome::Passed(p)) => Some(format!("the unmutated seed got through but did not do it all: {p:?}")),
        Ok(Outcome::Refused(words)) => Some(format!("the unmutated seed was refused: {words}")),
        Ok(Outcome::Failed(what)) => Some(format!("the unmutated seed failed: {what}")),
        Err(Trouble::Panic(message)) => Some(format!("the unmutated seed panicked: {message}")),
        Err(Trouble::Timeout) => Some("the unmutated seed did not end".to_owned()),
    }
}

/// Puts each unmutated seed through the pipeline, twice (the second time is the yardstick), each run given `budget`. Every way a run of a seed fails is a failure (the same words on the
/// second run as on the first are not another). Gives the time the slowest second run took, and whether a run did not end: that ends the control at once, as the thread of a run that does not
/// end cannot be stopped and each run started after it could hang for the whole budget again.
fn control(door: &Door, failures: &mut Vec<Failure>, budget: Duration) -> (Duration, bool) {
    let mut yardstick = Duration::ZERO;
    for round in 0..2 {
        for seed in &door.seeds {
            let started = Instant::now();
            let result = run_one(&door.pipeline, seed.extension, seed.bytes.clone(), usize::MAX - round, budget);
            if round == 1 {
                yardstick = yardstick.max(started.elapsed());
            }
            let Some(bad) = baseline_fault(&result) else { continue };
            if !failures.iter().any(|f| f.case == usize::MAX && f.seed == seed.name && f.what == bad) {
                failures.push(Failure {
                    case: usize::MAX,
                    seed: seed.name,
                    class: Class::BitFlips,
                    detail: "no mutation".to_owned(),
                    what: bad,
                    bytes: seed.bytes.clone(),
                });
            }
            if matches!(result, Err(Trouble::Timeout)) {
                return (yardstick, true);
            }
        }
    }
    (yardstick, false)
}

fn dump(config: &Config, name: &str, failure: &Failure, dumped: &mut std::collections::BTreeSet<String>) {
    let Some(folder) = &config.dump else { return };
    if !dumped.insert(failure.key()) {
        return;
    }
    let stem = format!("{name}-case{}-{}", failure.case, failure.class.name());
    let note = format!(
        "format: {name}\ncase: {}\nseed: {}\nstream: {}\nclass: {}\nwhat was done: {}\nwhat happened: {}\nreplay: DIACRAFT_DOOR_CASE={} DIACRAFT_DOOR_SEED={}\n",
        failure.case,
        failure.seed,
        config.seed,
        failure.class.name(),
        failure.detail,
        failure.what,
        failure.case,
        config.seed
    );
    let written = std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(folder.join(format!("{stem}.bin")), &failure.bytes))
        .and_then(|()| std::fs::write(folder.join(format!("{stem}.txt")), note));
    match written {
        Ok(()) => eprintln!("DIACRAFT_DOOR_DUMP: wrote {}", folder.join(&stem).display()),
        Err(e) => eprintln!("DIACRAFT_DOOR_DUMP: could not write {}: {e}", folder.display()),
    }
}

/// Writes the seeds to the dump folder, once (a file that is there stays), so that a mutant can be set beside what it was made from.
fn dump_seeds(config: &Config, door: &Door) {
    let Some(folder) = &config.dump else { return };
    if std::fs::create_dir_all(folder).is_err() {
        return;
    }
    for seed in &door.seeds {
        let file = folder.join(format!("seed-{}.{}", seed.name, seed.extension));
        if !file.exists() {
            // A seed that cannot be written is no failure of the sweep: the dump is a convenience.
            let _ = std::fs::write(&file, &seed.bytes);
        }
    }
}

/// The classes that fit one of `seeds` and of which `made` (by the class's name) says no mutant was made.
fn classes_never_made(seeds: &[Seed], made: impl Fn(&str) -> usize) -> Vec<&'static str> {
    Class::ALL.into_iter().filter(|c| seeds.iter().any(|s| c.applies(s))).map(Class::name).filter(|name| made(name) == 0).collect()
}

/// Fails unless the cases of the whole sweep (every part of it, whatever part `config` names) make a mutant of every class that fits one of the door's seeds: what
/// [`Report::assert_classes`] holds of a sweep that runs whole, for a sweep cut in parts, none of which holds every class. It makes the mutants and runs none.
#[track_caller]
pub fn assert_every_class_is_made(door: &Door, config: &Config) {
    if config.only.is_some() || config.cases < Class::ALL.len() * door.seeds.len().max(1) {
        return;
    }
    let mut made: BTreeMap<&'static str, usize> = BTreeMap::new();
    for case in 0..config.cases {
        if let Some((_, mutant)) = make_case(door, config, case) {
            *made.entry(mutant.class.name()).or_default() += 1;
        }
    }
    let missing = classes_never_made(&door.seeds, |name| made.get(name).copied().unwrap_or(0));
    assert!(
        missing.is_empty(),
        "door sweep `{}`: no mutant of the class(es) {missing:?} is made by any part of its {} cases",
        door.name,
        config.cases
    );
}

/// Runs the sweep. The seeds are put through the pipeline first, twice (they must pass both times: a sweep of mutants of a seed that does not work means nothing, so a seed that fails
/// a run, or does not end, fails the sweep and no mutant is made), then `config.cases` mutants.
///
/// A case that passes its budget ends the sweep, and so does a run of a seed that does not end: its thread cannot be stopped and would go on using
/// the machine.
pub fn sweep(door: &Door, config: &Config) -> Report {
    sweep_with(door, config, BUDGET_CEILING)
}

/// [`sweep`] with the time each run of an unmutated seed is given (a test of the control gives it a short one).
fn sweep_with(door: &Door, config: &Config, control_budget: Duration) -> Report {
    let started = Instant::now();
    let mut report = Report::new(door, config);
    let (yardstick, hung) = control(door, &mut report.failures, control_budget);
    report.yardstick = yardstick;
    report.timed_out = hung;
    dump_seeds(config, door);
    report.budget = budget_for(report.yardstick, 0);
    let mut dumped = std::collections::BTreeSet::new();
    // No mutant is made of a seed that fails its baseline (a mutant of a seed that does not work means nothing), and none when a run did not end (its thread is still using the machine).
    let cases: Vec<usize> = match (report.failures.is_empty(), config.only) {
        (false, _) => Vec::new(),
        (true, Some(only)) => vec![only].into_iter().filter(|case| config.holds(*case)).collect(),
        (true, None) => (0..config.cases).filter(|case| config.holds(*case)).collect(),
    };
    for case in cases {
        let Some((seed_index, mutant)) = make_case(door, config, case) else {
            report.skipped += 1;
            continue;
        };
        let Mutant { class, detail, bytes } = mutant;
        if config.only.is_some() {
            dump(
                config,
                door.name,
                &Failure {
                    case,
                    seed: door.seeds.get(seed_index).map_or("", |s| s.name),
                    class,
                    detail: detail.clone(),
                    what: "run alone".to_owned(),
                    bytes: bytes.clone(),
                },
                &mut dumped,
            );
        }
        report.made += 1;
        report.by_class.entry(class.name()).or_default().cases += 1;
        let (extension, seed_name) = door.seeds.get(seed_index).map_or(("bin", ""), |s| (s.extension, s.name));
        let budget = config.budget_secs.map_or_else(|| budget_for(report.yardstick, bytes.len()), Duration::from_secs);
        let began = Instant::now();
        let ran = run_one(&door.pipeline, extension, bytes.clone(), case, budget);
        report.note_time(began.elapsed(), case, class, &detail);
        let Some(what) = report.record(class, case, ran, budget) else { continue };
        let failure = Failure { case, seed: seed_name, class, detail, what, bytes };
        dump(config, door.name, &failure, &mut dumped);
        report.failures.push(failure);
        if report.timed_out {
            break;
        }
    }
    for failure in report.failures.iter().filter(|f| f.case == usize::MAX) {
        dump(config, door.name, failure, &mut dumped);
    }
    report.elapsed = started.elapsed();
    eprintln!("{}", report.summary());
    report
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/testkit/src/door/run/tests.rs"]
mod tests;
