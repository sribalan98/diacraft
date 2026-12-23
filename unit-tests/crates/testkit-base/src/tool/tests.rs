use super::*;

#[test]
fn a_tool_that_is_here_lets_the_test_go_on_wherever_it_runs() {
    assert!(judge("a-tool", true, false));
    assert!(judge("a-tool", true, true));
}

#[test]
fn a_missing_tool_skips_the_test_outside_ci() {
    assert!(!judge("a-tool", false, false));
}

#[test]
#[should_panic(expected = "a-tool is not on this machine and CI is set")]
fn a_missing_tool_fails_the_test_in_ci() {
    judge("a-tool", false, true);
}

#[test]
fn only_a_program_the_machine_can_run_starts() {
    assert!(starts("cargo"), "the program that runs the tests");
    assert!(!starts("diacraft-no-such-program"));
}
