//! What a task command does.

// ---- what the commands change ------------------------------------------------------------------------------------------------------

/// What a task command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Link,
    Unlink,
    Outdent,
    Indent,
    New,
    Delete,
    ScrollToTask,
    ScrollToStart,
    ScrollToFinish,
    ScrollLeft,
    ScrollRight,
}

impl Action {
    const ALL: [(&'static str, Action); 11] = [
        ("link", Action::Link),
        ("unlink", Action::Unlink),
        ("outdent", Action::Outdent),
        ("indent", Action::Indent),
        ("new", Action::New),
        ("delete", Action::Delete),
        ("scroll_to_task", Action::ScrollToTask),
        ("scroll_to_start", Action::ScrollToStart),
        ("scroll_to_finish", Action::ScrollToFinish),
        ("scroll_left", Action::ScrollLeft),
        ("scroll_right", Action::ScrollRight),
    ];

    pub(crate) fn of_word(word: &str) -> Option<Action> {
        Action::ALL.iter().find(|(w, _)| *w == word).map(|(_, a)| *a)
    }
}
