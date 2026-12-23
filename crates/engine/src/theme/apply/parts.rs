//! The drawing's theme parts: finding one by its numbers and adding one under the next neutral name.

use std::sync::Arc;

use diacraft_doc::{Document, SchemeId, Theme};
use diacraft_vsdx::{MAX_THEME_BYTES, MAX_THEMES, read_theme_part};

use super::super::catalogue::{CatalogueTheme, by_scheme};
use super::super::color_sets::ColorSet;
use super::super::composite::ensure_composite;
use super::Selection;
use crate::draw::Problem;

/// A theme part's id of one of its five components.
type ComponentId = fn(&Theme) -> &Option<SchemeId>;

/// Whether the drawing holds `number` as the component `id` of some part.
fn holds(doc: &Document, id: ComponentId, number: u32) -> bool {
    doc.themes.iter().any(|t| id(t).as_ref().is_some_and(|i| i.scheme_enum == number))
}

/// Whether the drawing holds `number` as a theme and as each of its four schemes: what a page whose five cells all hold it reads.
fn holds_whole(doc: &Document, number: u32) -> bool {
    let components: [ComponentId; 5] =
        [|t| &t.theme_scheme_id, |t| &t.color_scheme_id, |t| &t.font_scheme_id, |t| &t.effect_scheme_id, |t| &t.connector_scheme_id];
    components.into_iter().all(|id| holds(doc, id, number))
}

/// The part of the drawing a theme of the catalogue is: its part joins the drawing's themes when the drawing does not hold the theme's number as a theme and as each of its
/// four schemes. A copy a page's colours, effects or connectors were kept in (`composite.rs`) carries the theme's number and another scheme's, so a drawing that holds only such a copy
/// is given the theme's own part again. `true` if it was added.
pub(super) fn ensure_part(doc: &mut Document, theme: &CatalogueTheme) -> Result<bool, Problem> {
    if holds_whole(doc, theme.scheme()) {
        return Ok(false);
    }
    add_theme_part(doc, &theme.bytes)
}

/// Gives the drawing what a page that selects `now` reads the colours of `set` from. `true` if a part was added.
///
/// * A page with no theme takes the set whole, with every number of its cells the set's, so it needs the set's own part: a copy of a theme with the set's colours carries the set's number
///   as its colour scheme alone. A part the drawing holds under the number as all five is used as it is, whoever made it.
/// * A page with a theme takes a copy of its theme's part with the set's colour scheme (`composite.rs`), or a part the drawing holds with the same numbers. A page that holds the set
///   already is given nothing, whichever form the drawing keeps it in: neither a save nor the same set again converts the older form.
/// * A drawing that holds no part of the page's theme has none to copy: the set's own part answers the page's colour number.
pub(super) fn ensure_colour_part(doc: &mut Document, set: &ColorSet, now: Selection) -> Result<bool, Problem> {
    let number = set.scheme();
    if !now.is_themed() {
        return if holds_whole(doc, number) { Ok(false) } else { add_theme_part(doc, &set.theme.bytes) };
    }
    let target = Selection { colours: number, variation_colours: 0, ..now };
    let held = holds(doc, |t| &t.color_scheme_id, number);
    if target == now && held {
        return Ok(false);
    }
    if by_scheme(now.theme).is_none() && !holds(doc, |t| &t.theme_scheme_id, now.theme) {
        return if held { Ok(false) } else { add_theme_part(doc, &set.theme.bytes) };
    }
    ensure_composite(doc, now, target, None)
}

/// Adds the part `bytes` to the drawing's themes, under the next neutral name, within the caps a reader keeps.
pub(in crate::theme) fn add_theme_part(doc: &mut Document, bytes: &[u8]) -> Result<bool, Problem> {
    if doc.themes.len() >= MAX_THEMES {
        return Err(Problem::failed(format!("a drawing holds at most {MAX_THEMES} themes")));
    }
    let held = doc.themes.iter().fold(0_u64, |sum, t| sum.saturating_add(t.bytes.len() as u64));
    if held.saturating_add(bytes.len() as u64) > MAX_THEME_BYTES {
        return Err(Problem::failed(format!("the drawing's themes would pass {MAX_THEME_BYTES} bytes")));
    }
    // The least number no theme part is named with. **The name is neutral**, `theme<n>.xml`, and is no package's path: a VSDX save names a part it adds itself (`vsdx::write::themes`:
    // "whatever name the model gave it"), so its package is the same whatever this name is, and the document file of an `.odg` writes the name as it is, where the folder of a VSDX
    // package would name the product in a file that is not its format. A theme read from a file keeps the name the file gave it.
    let taken: Vec<String> = doc.themes.iter().map(|t| t.part.to_ascii_lowercase()).collect();
    let part = (1..)
        .map(|n: u32| format!("theme{n}.xml"))
        .find(|name| !taken.contains(name))
        .ok_or_else(|| Problem::failed("no theme part name is left"))?;
    doc.themes.push(Arc::new(read_theme_part(&part, bytes)));
    Ok(true)
}
