//! What [`export_html`](crate::export_html) is asked.

use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_render::export::{MAX_EXPORT_BYTES, TextMode};

/// The longest a web page may take in all, whatever its pages: ten minutes. It matches the print's own time bound.
pub const MAX_EXPORT_TIME: Duration = Duration::from_secs(600);

/// What [`export_html`](crate::export_html) is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct HtmlOptions {
    /// The `<title>` of the file and its heading.
    pub title: String,
    /// The language the drawing states (`en`, `pt-BR`), for the `lang` of the `<html>` element: written only when it is a tag of letters, digits and hyphens.
    pub lang: Option<String>,
    /// CSS pixels to a paper inch: 96 is CSS's own.
    pub px_per_inch: f64,
    /// The colour of every page's paper; `None` leaves the pages transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// Whether each page has its "Shape data" table (when it has rows).
    pub details: bool,
    /// The most bytes of the file: past it the export fails ([`ExportError::TooLarge`](crate::ExportError::TooLarge)). At most [`MAX_EXPORT_BYTES`].
    pub max_bytes: usize,
    /// The most time the whole export may take, read before each page is drawn: past it the export fails ([`ExportError::TooLarge`](crate::ExportError::TooLarge)). The default is
    /// `MAX_EXPORT_TIME`.
    pub max_time: Duration,
}

impl Default for HtmlOptions {
    fn default() -> HtmlOptions {
        HtmlOptions {
            title: String::new(),
            lang: None,
            px_per_inch: 96.0,
            paper: Some(Rgba::WHITE),
            text: TextMode::AsText,
            details: true,
            max_bytes: MAX_EXPORT_BYTES,
            max_time: MAX_EXPORT_TIME,
        }
    }
}
