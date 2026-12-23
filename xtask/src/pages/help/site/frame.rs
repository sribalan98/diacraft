//! The parts of the template page that every page takes.

use super::read_page;
use crate::pages::help::site_html::{attribute, escape};
use std::path::Path;

/// The page whose frame every generated page takes.
const TEMPLATE_PAGE: &str = "site/browser.html";

/// The parts of the template page that every page takes.
pub(super) struct Frame {
    /// The lines of its head.
    pub(super) head: Vec<String>,
    /// From `<body>` to the masthead: the link that skips to the content.
    pub(super) opening: String,
    pub(super) masthead: String,
    pub(super) closing: String,
    pub(super) footer: String,
}

impl Frame {
    pub(super) fn read(root: &Path) -> Result<Frame, String> {
        let html = read_page(&root.join(TEMPLATE_PAGE))?.ok_or_else(|| format!("help: the template page {TEMPLATE_PAGE} is missing"))?;
        let head = region(&html, "<head>", "</head>")?;
        let head: Vec<String> = head.lines().map(str::to_owned).filter(|l| !matches!(l.trim(), "<head>" | "</head>")).collect();
        let masthead = region(&html, "<header class=\"mast mast-ruled\">", "</header>")?;
        let body = region(&html, "<body>", "<body>")?;
        let from = html.find(body).map_or(0, |at| at + body.len());
        let to = html.find(masthead).unwrap_or(from);
        Ok(Frame {
            head,
            opening: html.get(from..to).unwrap_or_default().to_owned(),
            masthead: masthead.to_owned(),
            closing: region(&html, "<section class=\"closing closing-slim\"", "</section>")?.to_owned(),
            footer: region(&html, "<footer class=\"mast\">", "</footer>")?.to_owned(),
        })
    }

    /// The head of a page: the template's, with the page's own title, description, social words and preloads, and no social card or data of the template's (the site's
    /// finishing makes the page's own).
    pub(super) fn head(&self, title: &str, description: &str, preloads: &str) -> String {
        let (title, description) = (escape(title), attribute(description));
        let title_attr = title.replace('"', "&quot;");
        let mut out = String::new();
        let mut in_data = false;
        let mut preloaded = false;
        for line in &self.head {
            let text = line.trim_start();
            if in_data {
                in_data = !text.starts_with("</script>");
                continue;
            }
            let new = if text.starts_with("<title>") {
                Some(format!("  <title>{title}</title>"))
            } else if text.starts_with("<meta name=\"description\"") {
                Some(format!("  <meta name=\"description\" content=\"{description}\" />"))
            } else if text.starts_with("<link rel=\"canonical\"") {
                Some("  <link rel=\"canonical\" href=\"\" />".to_owned())
            } else if text.starts_with("<meta property=\"og:title\"") {
                Some(format!("  <meta property=\"og:title\" content=\"{title_attr}\" />"))
            } else if text.starts_with("<meta property=\"og:description\"") {
                Some(format!("  <meta property=\"og:description\" content=\"{description}\" />"))
            } else if text.starts_with("<meta property=\"og:url\"") {
                Some("  <meta property=\"og:url\" content=\"\" />".to_owned())
            } else if text.starts_with("<meta name=\"twitter:") {
                continue;
            } else if text.starts_with("<script type=\"application/ld+json\"") {
                in_data = !text.contains("</script>");
                continue;
            } else if text.starts_with("<link rel=\"preload\"") || text.starts_with("<link rel=\"stylesheet\"") {
                if !preloaded {
                    out.push_str(preloads);
                    preloaded = true;
                }
                if text.starts_with("<link rel=\"preload\"") {
                    continue;
                }
                Some(line.clone())
            } else {
                Some(line.clone())
            };
            if let Some(new) = new {
                out.push_str(&new);
                out.push('\n');
            }
        }
        out
    }
}

/// The whole lines of `html` from the one that holds `open` to the one that holds the first `close` after it.
fn region<'a>(html: &'a str, open: &str, close: &str) -> Result<&'a str, String> {
    let missing = || format!("help: {TEMPLATE_PAGE} has no `{open}` … `{close}`");
    let at = html.find(open).ok_or_else(missing)?;
    let start = html.get(..at).and_then(|before| before.rfind('\n')).map_or(0, |n| n + 1);
    let end = at + html.get(at..).and_then(|rest| rest.find(close)).ok_or_else(missing)? + close.len();
    let end = html.get(end..).and_then(|rest| rest.find('\n')).map_or(html.len(), |n| end + n + 1);
    html.get(start..end).ok_or_else(missing)
}
