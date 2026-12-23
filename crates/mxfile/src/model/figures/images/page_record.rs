//! What a page's `background` and `backgroundImage` say, kept until the last page is read, and the colour it names.

use super::Back;
use crate::error::DrawioError;
use crate::html::{self, Link};
use crate::model::{Builder, contents, passes::cost};
use crate::read::file::PageSettings;
use crate::report::{Reading, page_case, warn};
use crate::style::{Colour, Spec, colour};

/// What a page's `background` and `backgroundImage` say, kept until the last page is read. `source_id` is the file's id of the page, by which links name it.
///
/// # Errors
/// The record would not fit in the memory of the model.
pub(in crate::model) fn page(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    page: u32,
    source_id: &str,
    settings: &PageSettings,
) -> Result<(), DrawioError> {
    if source_id.len() <= contents::data::MAX_PAGE_ID && !b.pictures.pages.contains_key(source_id) {
        b.tally.charge(cost::text_bytes(source_id.len()).saturating_add(64))?;
        b.pictures.pages.insert(source_id.to_owned(), page);
    }
    let link = match settings.background_image_src.as_deref() {
        None => None,
        Some(src) => match html::link_of(src) {
            Some(Link::Page(id)) => Some(id),
            _ => {
                let label = &b.label;
                reading.note_lazy(warn::PAGE_PICTURE_DROPPED, || page_case(label, "backgroundImage"));
                None
            }
        },
    };
    let colour = settings.background.as_deref().and_then(|text| page_colour(b, reading, text));
    if link.is_some() || colour.is_some() {
        b.tally.charge(cost::text_bytes(link.as_ref().map_or(0, String::len)).saturating_add(std::mem::size_of::<Back>()))?;
        b.pictures.backs.push(Back { page, link, colour, scale: settings.page_scale });
    }
    Ok(())
}

/// The colour a page's `background` names, or `None` for white, none and the keyword for the usual colour. A value that is no colour is not read, and said.
fn page_colour(b: &Builder, reading: &mut Reading<'_>, written: &str) -> Option<Colour> {
    if written == "none" {
        return None;
    }
    match colour::parse(written) {
        Some(Spec::Colour(c)) => (c != Colour::WHITE && c.a != 0).then_some(c),
        Some(Spec::Default) => None,
        _ => {
            let label = &b.label;
            reading.note_lazy(crate::read::cells::warn::ATTRIBUTE_UNREADABLE, || page_case(label, "background"));
            None
        }
    }
}
