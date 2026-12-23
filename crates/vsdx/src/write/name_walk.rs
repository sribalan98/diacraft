//! A walk up the numbers of the names `{dir}{stem}{n}{ext}`, kept between the calls of [`Plan::next_name`](crate::write::plan::Plan::next_name) so that a part made after another does not start from the first number again.

/// A walk up the numbers of the names `{dir}{stem}{n}{ext}`, kept between the calls of [`Plan::next_name`](crate::write::plan::Plan::next_name) so that a part made after another does
/// not start from the first number again.
pub(super) struct NameWalk {
    pub(super) dir: String,
    pub(super) stem: &'static str,
    pub(super) ext: &'static str,
    pub(super) n: u32,
}

impl NameWalk {
    pub(super) fn new(dir: &str, stem: &'static str, ext: &'static str) -> NameWalk {
        NameWalk { dir: dir.to_owned(), stem, ext, n: 0 }
    }
}
