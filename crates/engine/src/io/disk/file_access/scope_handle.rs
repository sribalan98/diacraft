//! This thread's scope, to carry to work it hands to another thread: the window's reading of a file, its export and its print run on threads of their own, and the roots of the request that started them are in force there ([`ScopeHandle::run`]).

use super::{SCOPE, Scope, current, is_automation, with_scope};

/// This thread's scope, to carry to work it hands to another thread: the window's reading of a file, its export and its print run on threads of their own, and the roots of
/// the request that started them are in force there ([`ScopeHandle::run`]).
#[derive(Clone, Debug, Default)]
pub struct ScopeHandle(Option<Scope>);

impl ScopeHandle {
    /// The scope of the calling thread.
    pub fn capture() -> ScopeHandle {
        ScopeHandle(SCOPE.with(|s| s.borrow().clone()))
    }

    /// The scope of the calling thread when it does a program's work; `None` when it does the person's.
    pub(crate) fn of_a_program() -> Option<ScopeHandle> {
        is_automation().then(ScopeHandle::capture)
    }

    /// Runs `f` in the captured scope.
    pub fn run<T>(self, f: impl FnOnce() -> T) -> T {
        with_scope(self.0, f)
    }

    /// Runs `f` as the work was first run, for work that is repeated later and on another thread (a stencil opened again in a drawing that is read): **in the captured scope
    /// when that is automation's, and as the person's otherwise**. Work that a request started stays a request's, under its roots, whatever the thread that repeats it is under,
    /// and work that the person started stays the person's even when it is repeated inside a request (a request that has a drawing read opens the person's stencils again).
    pub fn run_replay<T>(self, f: impl FnOnce() -> T) -> T {
        match self.0 {
            Some(Scope::Automation(_)) => with_scope(self.0, f),
            _ => with_scope(Some(Scope::Unconfined), f),
        }
    }

    /// Runs `f` in the captured scope **without ever loosening what the thread is under**: for a card that is answered in a frame after the one that raised it.
    /// A card a request raised is answered as the request's, by whoever answers it; a card the person raised and a request answers is answered as the frame that answers is.
    pub fn run_beneath<T>(self, f: impl FnOnce() -> T) -> T {
        let tighter = matches!(self.0, Some(Scope::Automation(Some(_))));
        if current().is_some() || (is_automation() && !tighter) { f() } else { with_scope(self.0, f) }
    }
}
