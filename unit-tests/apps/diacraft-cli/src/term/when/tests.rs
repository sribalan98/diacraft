use super::super::colours;
use super::When;

/// The environment of a test: `pairs` are set, anything else is not.
fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| pairs.iter().find(|pair| pair.0 == name).map(|pair| pair.1.to_owned())
}

#[test]
fn the_flag_decides_before_the_environment_does() {
    let hostile = env(&[("NO_COLOR", "1"), ("CLICOLOR", "0"), ("TERM", "dumb")]);
    assert!(colours(When::Always, &hostile, false), "--color always colours a pipe, whatever the variables say");
    let forcing = env(&[("CLICOLOR_FORCE", "1"), ("TERM", "xterm")]);
    assert!(!colours(When::Never, &forcing, true), "--color never does not colour a terminal, whatever the variables say");
}

#[test]
fn a_pipe_is_plain_and_a_terminal_is_coloured_when_nothing_says_otherwise() {
    assert!(!colours(When::Auto, &env(&[("TERM", "xterm-256color")]), false));
    assert!(colours(When::Auto, &env(&[("TERM", "xterm-256color")]), true));
    assert!(!colours(When::Auto, &env(&[]), false));
}

#[test]
fn no_color_wins_over_everything_but_the_flag_and_an_empty_one_is_not_set() {
    for terminal in [false, true] {
        assert!(!colours(When::Auto, &env(&[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1"), ("TERM", "xterm")]), terminal), "terminal {terminal}");
    }
    assert!(!colours(When::Auto, &env(&[("NO_COLOR", "anything"), ("TERM", "xterm")]), true));
    assert!(colours(When::Auto, &env(&[("NO_COLOR", ""), ("TERM", "xterm")]), true), "NO_COLOR set to nothing is not set");
    assert!(colours(When::Auto, &env(&[("NO_COLOR", ""), ("CLICOLOR_FORCE", "1")]), false));
}

#[test]
fn clicolor_force_colours_a_pipe_unless_it_is_nothing_or_0() {
    assert!(colours(When::Auto, &env(&[("CLICOLOR_FORCE", "1")]), false));
    assert!(colours(When::Auto, &env(&[("CLICOLOR_FORCE", "yes"), ("TERM", "dumb")]), false), "it forces past a dumb terminal too");
    assert!(!colours(When::Auto, &env(&[("CLICOLOR_FORCE", "0")]), false));
    assert!(!colours(When::Auto, &env(&[("CLICOLOR_FORCE", "")]), false));
    // CLICOLOR_FORCE=0 says nothing: the terminal's own rules go on.
    assert!(colours(When::Auto, &env(&[("CLICOLOR_FORCE", "0"), ("TERM", "xterm")]), true));
}

#[test]
fn clicolor_0_and_a_dumb_terminal_are_plain() {
    assert!(!colours(When::Auto, &env(&[("CLICOLOR", "0"), ("TERM", "xterm")]), true));
    assert!(colours(When::Auto, &env(&[("CLICOLOR", "1"), ("TERM", "xterm")]), true), "any CLICOLOR but 0 is no objection");
    assert!(!colours(When::Auto, &env(&[("TERM", "dumb")]), true));
    // CLICOLOR_FORCE comes before CLICOLOR: the force wins.
    assert!(colours(When::Auto, &env(&[("CLICOLOR", "0"), ("CLICOLOR_FORCE", "1")]), false));
}

#[test]
fn a_terminal_that_names_no_term_is_plain_except_on_windows() {
    assert_eq!(colours(When::Auto, &env(&[]), true), cfg!(windows));
    assert_eq!(colours(When::Auto, &env(&[("TERM", "")]), true), cfg!(windows), "an empty TERM names none");
}

#[test]
fn the_choices_are_the_three_words_in_lower_case() {
    assert_eq!(When::WORDS, ["auto", "always", "never"]);
    for (word, when) in [("auto", When::Auto), ("always", When::Always), ("never", When::Never)] {
        assert_eq!(When::of(word), Some(when));
    }
    for word in ["", "Always", "ALWAYS", "yes", "no", "true", "1", " auto", "auto "] {
        assert_eq!(When::of(word), None, "{word:?}");
    }
    assert_eq!(When::default(), When::Auto);
}
