use std::path::{Path, PathBuf};

use super::*;

/// A scratch folder under `TMPDIR`, made at a name nothing else holds and removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(prefix: &str) -> Dir {
        Dir::new_under(&std::env::temp_dir(), prefix)
    }

    fn new_under(base: &Path, prefix: &str) -> Dir {
        for attempt in 0..64 {
            let dir = base.join(format!("{prefix}-{}-{attempt}", std::process::id()));
            match make_private_folder(&dir) {
                Ok(()) => return Dir(dir),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot make a scratch folder: {error}"),
            }
        }
        panic!("cannot make a scratch folder: every name tried was taken");
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        // The folder is litter at worst: a failure here has nobody to be told to.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
fn make_private_folder(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(dir)
}

#[cfg(not(unix))]
fn make_private_folder(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir(dir)
}

#[test]
fn the_selector_gives_up_on_an_adapter_whose_test_hangs_and_remembers_it() {
    use std::sync::mpsc::channel;

    fn ready() -> ProbeReply {
        // The healthy probe's answer is already queued when its deadline starts.
        let (reply, ready) = channel();
        reply.send(Ok(Ok(()))).unwrap();
        ready
    }

    let dir = Dir::new("diacraft-gpu-hang");
    let store = crate::marker::Store::new(Some(dir.path().to_owned()), "0.2.4");
    store.reset();
    let marker = dir.path().join(format!("{}{}{}", marker::MARKER_PREFIX, std::process::id(), marker::MARKER_SUFFIX));
    let setup = Setup {
        label: "usual",
        power: PowerPreference::HighPerformance,
        named: None,
        rules: Rules::USUAL.with_dx12_first(true),
        memory: Arc::new(Memory::new(store, Vec::new())),
        device: Arc::new(|_| panic!("the fixture does not use a driver")),
        fault: None,
        give_up: Duration::from_millis(400),
    };
    // Two back ends of the same synthetic GPU. Only the one that hangs may be remembered.
    let hung = Candidate { name: "Test adapter".to_owned(), backend: Backend::Dx12, device_type: DeviceType::IntegratedGpu, presents: true };
    let fallback = Candidate { backend: Backend::Vulkan, ..hung.clone() };
    let candidates = [fallback.clone(), hung.clone()];
    let begun = std::time::Instant::now();
    let (tried, picked) = std::thread::scope(|scope| {
        let (release, blocked) = channel::<()>();
        let (reply, pending) = channel();
        let worker = scope.spawn(move || {
            let _ = blocked.recv(); // No answer until the test releases the worker.
            let _ = reply.send(Ok(Ok(()))); // The selector can already have stopped listening.
        });
        let (done, result) = channel();
        let (setup, candidates) = (&setup, &candidates);
        let selector = scope.spawn(move || {
            let mut tried = Vec::new();
            let mut pending = Some(pending);
            let picked = select_candidate(setup, candidates, |index, _| {
                tried.push(index);
                assert!(marker.is_file(), "the selector records each probe before starting it");
                Ok(if index == 1 { pending.take().unwrap() } else { ready() })
            });
            done.send((tried, picked)).unwrap();
        });
        // Even a selector that waits for the blocked probe is released and joined before the test fails.
        let outcome = result.recv_timeout(Duration::from_secs(30));
        drop(release);
        worker.join().unwrap();
        selector.join().unwrap();
        outcome.unwrap()
    });
    assert!(begun.elapsed() >= setup.give_up);
    let picked = picked.unwrap();
    assert_eq!(tried, [1, 0]);
    assert_eq!(picked.chosen, 0);
    assert!(matches!(picked.passed_over.as_slice(), [(1, why)] if why.contains("a driver call is blocked")), "{picked:?}");
    assert_eq!(setup.memory.left_out(), [hung.key()]);
    assert_eq!(setup.memory.excluded(), [hung.key()]);
    let next = select_candidate(&setup, &candidates, |index, _| {
        assert_eq!(index, 0, "a later try must skip the blocked back end");
        Ok(ready())
    });
    assert_eq!(next, Ok(Pick { chosen: 0, passed_over: Vec::new(), none_passed: false }));
    assert_eq!(setup.memory.fail_chosen(), Some(fallback.key()), "the selected back end was recorded");
    let files: Vec<_> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(files, [std::ffi::OsStr::new(marker::LEFT_OUT_FILE)], "both probe markers were cleared");
    assert_eq!(
        crate::marker::Store::new(Some(dir.path().to_owned()), "0.2.4").open(),
        [hung.key()],
        "the next start reads the excluded back end from disk"
    );
}

#[test]
fn a_scratch_folder_never_takes_or_removes_a_folder_it_did_not_make() {
    let base = Dir::new("diacraft-gpu-hang-test-base");
    let prefix = "diacraft-gpu-hang-test";
    let stale = base.path().join(format!("{prefix}-{}-0", std::process::id()));
    make_private_folder(&stale).unwrap();
    std::fs::write(stale.join("keep"), b"x").unwrap();
    // The first attempt is the name that is already there: the folder made is the next one, and the stale folder stays.
    let made = Dir::new_under(base.path(), prefix);
    assert_ne!(made.path(), stale, "a folder that was there is never used");
    let made_path = made.path().to_owned();
    // A test that fails before its last line leaves no folder behind: the old explicit removal was never reached.
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _held = made;
        panic!("the assertion fails before the cleanup");
    }));
    assert!(failed.is_err());
    assert!(!made_path.exists(), "a folder the test made is gone even when the test fails");
    assert_eq!(std::fs::read(stale.join("keep")).unwrap(), b"x".to_vec(), "the folder the test did not make is left alone");
    assert!(stale.is_dir());
}
