//! What the passes that make shapes follow a page's theme did on this thread, counted so a test holds their cost without a clock.

thread_local! {
    static FOLLOW_WORK: std::cell::Cell<FollowWork> = const { std::cell::Cell::new(FollowWork { page_walks: 0, shapes_planned: 0, master_walks: 0 }) };
}

/// What the passes that make shapes follow the page's theme did since [`reset_follow_work`], on this thread: the walks of a whole page they made to find a shape by its `ID`, and the shapes
/// they planned an edit for. **A pass for a set of shapes the caller has the places of makes no walk of the page** (`follow_page_theme_refs`); a pass for one shape by its `ID`
/// (`follow_page_theme`, for a shape that a command has just put on the page) makes one. **A walk of the drawing for the other shapes of the masters** (`master_walks`) is
/// made only when a master's shape is still to follow the style: a shape dropped from a master the theme reaches already makes none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowWork {
    pub page_walks: u64,
    pub shapes_planned: u64,
    pub master_walks: u64,
}

/// What the theme-following passes did on this thread since the last [`reset_follow_work`].
pub fn follow_work() -> FollowWork {
    FOLLOW_WORK.with(std::cell::Cell::get)
}

/// Starts the count of [`follow_work`] again.
pub fn reset_follow_work() {
    FOLLOW_WORK.with(|c| c.set(FollowWork::default()));
}

pub(super) fn note_follow(walks: u64, planned: usize) {
    FOLLOW_WORK.with(|c| {
        let was = c.get();
        c.set(FollowWork {
            page_walks: was.page_walks.saturating_add(walks),
            shapes_planned: was.shapes_planned.saturating_add(u64::try_from(planned).unwrap_or(u64::MAX)),
            master_walks: was.master_walks,
        });
    });
}

pub(super) fn note_master_walk() {
    FOLLOW_WORK.with(|c| {
        let was = c.get();
        c.set(FollowWork { master_walks: was.master_walks.saturating_add(1), ..was });
    });
}
