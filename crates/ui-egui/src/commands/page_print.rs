//! The window commands of pages and printing: page setup, the order and number of pages, and printing.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{bad, flag, number};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the page or print command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn page_print_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "page.select" | "window.pageSetup" | "print.set" | "print.start" | "window.headerFooter" => self.drawing_verdict(),
            // The key adds a foreground page at the end from the page on view, which may be a background page (the new page then has
            // no background), so it needs a page on view, or else a foreground page.
            "window.insertPage" => self.insert_page_enabled(),
            // Putting pages in order needs two pages, as `page.move` does, and the dialog puts the pages that are not backgrounds in order (a background has no place among
            // them), so it needs two of those.
            "window.reorderPages" => self.reorder_pages_verdict(),
            _ => return None,
        })
    }

    /// Whether `window.reorderPages` can run: the drawing has two pages that are not backgrounds.
    fn reorder_pages_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("page.move")?;
        let pages = self.session().document().map_or(0, |doc| doc.pages.iter().filter(|p| !p.background).count());
        if pages < 2 { Err("the drawing has one page that is not a background".to_owned()) } else { Ok(()) }
    }

    /// Runs the page or print command `id`; `None` for an id of another area.
    pub(super) fn page_print_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "print.set" => self.print_set(p)?,
            "print.start" => self.print_start(p)?,
            "window.headerFooter" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_print_header_footer();
                } else {
                    self.open_print_header_footer();
                }
            }
            "window.insertPage" => self.insert_page_at_end()?,
            "page.select" => self.select_page(number(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?)?,
            "window.pageSetup" => self.page_setup_command(p)?,
            "window.reorderPages" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.page_setup.reorder = None;
                } else {
                    self.open_reorder_pages();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
