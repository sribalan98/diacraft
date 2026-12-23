use super::*;

const FILE: &str = "/invented/costs.csv";

/// What a program with no roots does.
fn as_a_program<T>(work: impl FnOnce() -> T) -> T {
    crate::file_access::confine_automation(None, work)
}

fn is_the_persons(memory: &FileMemory, path: &str) -> bool {
    matches!(memory.trusted.get(path), Some(Yes::Person))
}

#[test]
fn a_set_is_due_after_its_minutes_and_never_when_it_has_none() {
    assert!(!is_due(0, None, 1_000));
    assert!(is_due(1, None, 1_000));
    assert!(!is_due(1, Some(1_000), 1_059));
    assert!(is_due(1, Some(1_000), 1_060));
    // A clock set back does not make it due.
    assert!(!is_due(1, Some(1_000), 0));
    assert!(!is_due(u32::MAX, Some(0), 1_000));
    assert!(!is_due(u32::MAX, Some(i64::MAX), i64::MIN));
}

#[test]
fn a_time_is_read_as_the_seconds_it_was_written_from() {
    assert_eq!(seconds_of("1970-01-01T00:00:00"), Some(0));
    assert_eq!(seconds_of("1970-01-02T00:00:01"), Some(86_401));
    assert_eq!(seconds_of("soon"), None);
    assert_eq!(seconds_of(""), None);
}

#[test]
fn the_session_forgets_its_tries_when_it_has_too_many_of_them() {
    let mut memory = FileMemory::default();
    for set in 0..u32::try_from(MAX_TRIES).unwrap() {
        memory.note_try(1, set, 5);
    }
    assert_eq!(memory.last_try(1, 0), Some(5));
    memory.note_try(2, 1, 9);
    assert_eq!(memory.last_try(1, 0), None);
    assert_eq!(memory.last_try(2, 1), Some(9));
}

#[test]
fn the_yes_of_the_person_takes_the_place_of_a_programs_and_no_program_changes_it() {
    let mut memory = FileMemory::default();
    as_a_program(|| memory.trust(FILE));
    assert!(memory.trusts(FILE) && !is_the_persons(&memory, FILE));
    memory.trust(FILE);
    assert!(is_the_persons(&memory, FILE));
    as_a_program(|| memory.trust(FILE));
    assert!(is_the_persons(&memory, FILE));
}

#[test]
fn a_program_that_could_not_read_the_file_leaves_no_yes_and_the_person_does() {
    let mut memory = FileMemory::default();
    let failed = |memory: &mut FileMemory| memory.read(FILE, true, || Err::<(), _>("no such file".to_owned()));
    assert_eq!(as_a_program(|| failed(&mut memory)), Some(Err("no such file".to_owned())));
    assert!(!memory.trusts(FILE));
    assert_eq!(as_a_program(|| memory.read(FILE, true, || Ok(1))), Some(Ok(1)));
    assert!(memory.trusts(FILE) && !is_the_persons(&memory, FILE));
    assert_eq!(failed(&mut memory), Some(Err("no such file".to_owned())));
    assert!(is_the_persons(&memory, FILE));
}

#[test]
fn a_file_nobody_said_yes_to_is_not_read() {
    let mut memory = FileMemory::default();
    let mut reads = 0;
    let mut read = || {
        reads += 1;
        Ok(())
    };
    assert_eq!(memory.read(FILE, false, &mut read), None);
    assert_eq!(memory.read_trusted(FILE, &mut read), None);
    memory.trust(FILE);
    assert_eq!(memory.read(FILE, false, &mut read), Some(Ok(())));
    assert_eq!(memory.read_trusted(FILE, &mut read), Some(Ok(())));
    assert_eq!(reads, 2);
}

#[test]
fn a_session_with_too_many_files_takes_no_more_and_still_takes_the_persons_yes_for_one_it_has() {
    let mut memory = FileMemory::default();
    for at in 0..MAX_TRUSTED_FILES {
        as_a_program(|| memory.trust(&format!("/invented/{at}.csv")));
    }
    memory.trust(FILE);
    assert!(!memory.trusts(FILE));
    memory.trust("/invented/0.csv");
    assert!(is_the_persons(&memory, "/invented/0.csv"));
    assert_eq!(memory.trusted.len(), MAX_TRUSTED_FILES);
}
