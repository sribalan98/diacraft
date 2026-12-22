//! The phases that read one theme part: its memory reserve and the reading of its entries.

use std::sync::Arc;

use diacraft_doc::Theme;
use diacraft_opc::xml::XmlLimits;
use diacraft_sheetxml::price;

use super::ThemeFound;
use crate::read::reader::Reader;
use crate::theme::read_theme;

impl Reader<'_> {
    /// Reserves the memory a theme part's readable entries take and gives the bounds of its parse; `None` when it does not fit.
    pub(super) fn reserve_theme(&mut self, target: &str, bytes: &[u8], size: u64) -> Option<(XmlLimits, u64)> {
        let kept = size.saturating_mul(3).saturating_add(4096);
        let Some(xml) = self.begin_small_part(bytes, kept) else {
            self.notes.warn("themes_over_budget", || format!("the memory is spent: the theme part {} is not read", target.escape_debug()));
            return None;
        };
        Some((xml, kept))
    }

    /// Reads the theme part `target` into `themes`, or gives its reserve back when the part is no theme of the document's relationships.
    pub(super) fn finish_theme(&mut self, target: &str, bytes: &[u8], found: ThemeFound, xml: &XmlLimits, kept: u64, themes: &mut Vec<Arc<Theme>>) {
        let read = read_theme(target, bytes, xml);
        if found != ThemeFound::Relationship && read.problem.is_some() {
            // Not a theme: a part nothing says is one, and it is not taken for one. It stays an unknown part, and its charge is given back.
            self.give_bytes(price::with_margin(kept));
            return;
        }
        if let Some(class) = read.problem {
            self.notes.warn("theme_unreadable", || {
                format!("nothing could be read from the theme part {} ({class}); its bytes are kept", target.escape_debug())
            });
        }
        if read.unread > 0 {
            self.notes.warn("theme_entry_unreadable", || {
                format!(
                    "{} entries of the theme part {} could not be read and are left unread; its bytes are kept",
                    read.unread,
                    target.escape_debug()
                )
            });
        }
        if read.capped > 0 {
            self.notes.warn("theme_list_capped", || {
                format!(
                    "{} lists of the theme part {} are longer than the reader keeps; the rest are left unread",
                    read.capped,
                    target.escape_debug()
                )
            });
        }
        if read.unknown_names > 0 {
            self.notes.warn("theme_name_unknown", || {
                format!(
                    "{} 3-D effect names of the theme part {} are not in the DrawingML schema; they are kept as they are",
                    read.unknown_names,
                    target.escape_debug()
                )
            });
        }
        if found != ThemeFound::Relationship {
            self.notes.warn("theme_without_relationship", || {
                let how = if found == ThemeFound::Place { "the place themes have" } else { "its content type" };
                format!("the document part has no relationship to a theme part: {} is read as a theme, found by {how}", target.escape_debug())
            });
        }
        themes.push(Arc::new(read.theme));
    }
}
