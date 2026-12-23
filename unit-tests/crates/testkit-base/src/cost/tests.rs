use super::*;

#[cfg(target_os = "linux")]
const SCENARIO: &str = "TESTKIT_BASE_SCENARIO";

#[cfg(target_os = "linux")]
#[test]
fn the_status_lines_of_this_process_are_read_and_a_missing_line_is_nothing() {
    for key in ["VmRSS", "VmRSS:", "VmPeak", "VmHWM:"] {
        assert!(status_kib(key).is_some_and(|kib| kib > 0), "{key}");
    }
    assert_eq!(status_kib("NoSuchLine"), None);
    // A line with no number.
    assert_eq!(status_kib("Name"), None);
    let peak = peak_rss_bytes();
    assert!(peak > 0 && peak.is_multiple_of(1024), "{peak}");
}

/// The child of the test below: says what it was given, or fails when told to.
#[test]
#[ignore = "run by the test below in a process of its own"]
fn child() {
    let Ok(scenario) = std::env::var("TESTKIT_BASE_SCENARIO") else { return };
    println!("\nRESULT {scenario}");
    assert_ne!(scenario, "fail");
}

#[cfg(target_os = "linux")]
#[test]
fn a_child_is_run_with_its_scenario_and_tells_whether_it_ended_well() {
    let (ended_well, stdout) = run_child("cost::tests::child", SCENARIO, "hello", 2_000_000);
    assert!(ended_well, "{stdout}");
    assert!(stdout.lines().any(|l| l == "RESULT hello"), "{stdout}");
    let (ended_well, stdout) = run_child("cost::tests::child", SCENARIO, "fail", 2_000_000);
    assert!(!ended_well, "{stdout}");
}

#[cfg(target_os = "linux")]
#[test]
#[should_panic(expected = "the child ran no test")]
fn a_child_named_by_a_test_that_is_not_there_fails_the_caller() {
    run_child("cost::tests::no_such_child", SCENARIO, "hello", 2_000_000);
}
