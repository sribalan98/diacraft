//! What the environment of a call gives the evaluator: the clock and the file.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_calc::{EvalOptions, FileInfo};
use diacraft_doc::Document;

/// What the environment of a call gives the evaluator: the clock and the file.
#[derive(Clone, Debug, Default)]
pub struct Env {
    /// Seconds since 1970 (UTC), or `None` where there is no clock.
    pub now: Option<i64>,
    /// The machine's offset from UTC in seconds (0: the build reads no zone).
    pub utc_offset: i32,
    /// The file the drawing is open from.
    pub file: Option<(String, String)>,
    /// Whether `file` is known: a call made with none (the hook of an edit) leaves alone a field that reads it.
    pub complete: bool,
}

impl Env {
    /// An environment that knows nothing of the clock or the file: what an edit's own refresh has.
    pub fn none() -> Env {
        Env::default()
    }

    /// The environment of a session: its clock and its file.
    pub fn new(now: Option<i64>, file: Option<(String, String)>) -> Env {
        Env { now, utc_offset: 0, file, complete: true }
    }

    pub(super) fn options(&self) -> EvalOptions {
        let clock = self.now.map_or_else(Default::default, |n| diacraft_calc::clock_at(n, self.utc_offset));
        let (name, directory) = self.file.clone().unzip();
        EvalOptions { clock, file: FileInfo { name, directory }, ..crate::measure::eval_options() }
    }

    /// The document the evaluator reads: a drawing with no creation or last edit date shows the time it is made at, and one never
    /// saved has the creation time for its last save.
    pub(super) fn document<'d>(&self, doc: &'d Document) -> Cow<'d, Document> {
        let Some(iso) = self.now.and_then(diacraft_calc::utc_iso) else { return Cow::Borrowed(doc) };
        if doc.props.created.is_some() && doc.props.modified.is_some() {
            return Cow::Borrowed(doc);
        }
        let mut copy = doc.clone();
        let props = Arc::make_mut(&mut copy.props);
        let made = Arc::clone(props.created.get_or_insert_with(|| Arc::from(iso.as_str())));
        props.modified.get_or_insert(made);
        Cow::Owned(copy)
    }
}
