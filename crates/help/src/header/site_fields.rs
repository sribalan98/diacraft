//! The fields of a topic's header that only the website reads.

use super::default_path;

/// The fields of a topic's header that only the website reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteFields {
    /// `site: yes|no`: whether the topic is a page of the website (default yes).
    pub publish: bool,
    /// `path`: where the page is, `help/<id>` when absent.
    pub path: Option<String>,
    /// `description`: the page's description, 140 to 160 characters, required when published.
    pub description: Option<String>,
    /// `seo_title`: the page's title for search, at most 60 characters.
    pub seo_title: Option<String>,
    /// `picture`: the name of the page's social picture.
    pub picture: Option<String>,
    /// `h1`: the page's heading where it differs from the title, at most 80 characters, with at most `*emphasis*` in it.
    pub h1: Option<String>,
}

impl SiteFields {
    /// Where the page is: `path`, or `help/<id>`, and `help/index` for the help home (`home`).
    pub fn path_or_default(&self, id: &str) -> String {
        self.path.clone().unwrap_or_else(|| default_path(id))
    }

    /// The page's address on the website, after the host's `/`: where the page is, and an `index` page at its folder (`help/`, `guides/`).
    pub fn address(&self, id: &str) -> String {
        let mut path = self.path_or_default(id);
        if path.ends_with("/index") {
            path.truncate(path.len() - "index".len());
        }
        path
    }
}
