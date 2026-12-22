use super::*;

fn on() {
    use_on_this_thread(true);
    clear();
}

/// How the entry under `path` is read.
fn keep_of(path: &Path) -> Option<Keep> {
    STORE.with(|store| store.borrow().files.get(path).map(|e| e.keep))
}

#[test]
fn a_thread_starts_on_the_disk_and_a_test_turns_memory_on_for_its_own_thread() {
    assert!(!active() || cfg!(target_arch = "wasm32"));
    use_on_this_thread(true);
    assert!(active());
    use_on_this_thread(false);
    assert!(!active() || cfg!(target_arch = "wasm32"));
}

#[test]
fn a_file_read_once_is_moved_out_and_is_gone() {
    on();
    let path = Path::new("/web/1/a.vsdx");
    put(path, vec![7; 10], Keep::Once).unwrap();
    assert_eq!((len(path), keep_of(path), bytes_held()), (Some(10), Some(Keep::Once), 10));
    let (bytes, stamp) = read(path, 100).unwrap();
    assert_eq!(bytes, vec![7; 10]);
    assert_eq!(stamp, FileStamp::sized(10));
    assert!(!contains(path), "the read took it");
    assert_eq!(bytes_held(), 0);
    assert_eq!(read(path, 100).unwrap_err(), FileError::NotFound);
    use_on_this_thread(false);
}

#[test]
fn a_held_file_is_copied_and_stays_until_it_is_removed() {
    on();
    let path = Path::new("/web/2/shapes.vssx");
    put(path, vec![1, 2, 3], Keep::Held).unwrap();
    assert_eq!(read(path, 100).unwrap().0, vec![1, 2, 3]);
    assert_eq!(read(path, 100).unwrap().0, vec![1, 2, 3], "again");
    assert!(contains(path));
    remove(path);
    assert!(!contains(path) && bytes_held() == 0);
    use_on_this_thread(false);
}

#[test]
fn a_file_past_the_cap_is_refused_and_stays() {
    on();
    let path = Path::new("/web/3/big.vsdx");
    put(path, vec![0; 50], Keep::Once).unwrap();
    assert_eq!(read(path, 49).unwrap_err(), FileError::TooLarge { limit: 49 });
    assert!(contains(path), "a refusal takes nothing");
    assert!(read(path, 50).is_ok());
    use_on_this_thread(false);
}

#[test]
fn a_put_past_the_entries_or_the_bytes_is_refused_and_changes_nothing() {
    on();
    for n in 0..MAX_ENTRIES {
        put(Path::new(&format!("/web/{n}/f")), vec![0; 1], Keep::Once).unwrap();
    }
    assert_eq!(put(Path::new("/web/new"), vec![0], Keep::Once), Err(PutError::TooMany));
    // A name that is there is replaced, not added.
    put(Path::new("/web/0/f"), vec![0; 5], Keep::Once).unwrap();
    assert_eq!(entries(), MAX_ENTRIES);
    assert_eq!(len(Path::new("/web/0/f")), Some(5));
    clear();
    assert_eq!(put_copy(Path::new("/x"), &vec![0u8; usize::try_from(MAX_BYTES).unwrap() + 1], Keep::Once), Err(PutError::NoRoom));
    assert_eq!(entries(), 0);
    use_on_this_thread(false);
}

/// What the store's hold says it holds now (the process's total also holds other threads' drawings, so a test reads the store's own share).
fn held_by_the_store() -> Option<u64> {
    STORE.with(|store| store.borrow().hold.as_ref().map(Hold::bytes))
}

#[test]
fn what_the_store_holds_is_counted_in_the_memory_the_process_holds() {
    on();
    put(Path::new("/web/9/a"), vec![0; 4096], Keep::Held).unwrap();
    assert_eq!(held_by_the_store(), Some(4096));
    assert!(crate::memory::held() >= 4096, "the process's total has it");
    put(Path::new("/web/9/a"), vec![0; 1000], Keep::Held).unwrap();
    assert_eq!(held_by_the_store(), Some(1000), "a replaced entry is counted once");
    put(Path::new("/web/9/b"), vec![0; 24], Keep::Once).unwrap();
    assert_eq!(held_by_the_store(), Some(1024));
    let _ = read(Path::new("/web/9/b"), 100).unwrap();
    assert_eq!(held_by_the_store(), Some(1000), "a file moved out is the reader's to count");
    clear();
    assert_eq!(held_by_the_store(), Some(0));
    use_on_this_thread(false);
}

#[test]
fn a_file_is_admitted_by_the_rule_of_a_read() {
    on();
    assert_eq!(admit(1), Ok(()));
    let cap = crate::file::package_file_cap(&diacraft_vsdx::Limits::default());
    assert_eq!(admit(cap + 1), Err(crate::OpenProblem::FileTooLarge), "past the cap of a package file");
    // A size that is all of the budget is too big alone, unless it is past the cap of a package file, which is said first.
    let budget = diacraft_vsdx::MAX_MEMORY;
    let at_budget = if budget > cap { crate::OpenProblem::FileTooLarge } else { crate::OpenProblem::TooBig };
    assert_eq!(admit(budget), Err(at_budget));
    use_on_this_thread(false);
}
