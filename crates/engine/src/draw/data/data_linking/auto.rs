//! Linking by matching values, as one edit of the drawing: Link Data (`data.autolink`) and the link of Quick Import (`data.import` with `quick_link`).

mod quick;

pub(crate) use quick::Quick;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_doc::data_sets::{Column, LinkRule, LinkTarget};

use super::{
    Decorated, Linked, Matched, Problem, compared, data_set, data_set_mut, graphics_after_link, guarded_note, kind_of, link, matching,
    page_candidates, require_shape_indexed, shape_side, value_of,
};

/// What a link by matching values did.
#[derive(Debug)]
pub(crate) struct Auto {
    pub matched: Matched,
    /// The shapes that were linked.
    pub linked: Vec<u32>,
    pub decorated: Decorated,
    /// Whether the pairs were not the ones the data set kept, so that it keeps them now.
    pub new_rules: bool,
}

impl Auto {
    /// Whether the drawing changed: a shape was linked, or the data set keeps other pairs.
    pub fn changed(&self) -> bool {
        self.new_rules || !self.linked.is_empty()
    }
}

/// Links the shapes of page `page` that match a row of data set `set_id` by every pair of `rules`, and gives them their data graphic: `matching`, `link` and `graphics_after_link` in
/// one edit. The pairs are kept with the data set. New `ID`s are above `above`.
pub(crate) fn autolink(
    doc: &mut Document,
    page: u32,
    set_id: u32,
    rules: &[LinkRule],
    shapes: Option<&[u32]>,
    replace: bool,
    above: u32,
) -> Result<Auto, Problem> {
    let matched = matching(doc, page, set_id, rules, shapes, replace, None)?;
    // Pairs not used before are kept with the data set, which changes the drawing even when no shape matches them.
    let new_rules = data_set(doc, set_id)?.link_rules() != rules;
    if new_rules {
        data_set_mut(doc, set_id)?.set_link_rules(rules.to_vec()).map_err(|e| Problem::bad(e.to_string()))?;
    }
    let (linked, left) = link(doc, page, set_id, &matched.pairs)?;
    let mut decorated = graphics_after_link(doc, page, set_id, &linked, above, Linked::ByHand)?;
    decorated.notes.extend(guarded_note(left));
    Ok(Auto { matched, linked, decorated, new_rules })
}

/// The first column of the data set, from the left, in which at least one value is the text of a shape that Link Data looks at (a project rule until the reference's own is
/// read). Both sides are compared as Link Data compares them.
fn column_to_link_by(doc: &Document, page: u32, set_id: u32) -> Result<Option<Column>, Problem> {
    let set = data_set(doc, set_id)?;
    let (shapes, _locked) = page_candidates(doc, page)?;
    let mut texts: HashSet<String> = HashSet::new();
    for id in shapes {
        let at = require_shape_indexed(doc, page, id)?;
        texts.extend(shape_side(doc, &at, id, &[], &LinkTarget::Text));
    }
    if texts.is_empty() {
        return Ok(None);
    }
    let has_a_text = |column: &&Column| set.rows().iter().any(|row| texts.contains(&compared(&value_of(&set, row, column).shown(kind_of(column)))));
    Ok(set.columns_in_window().into_iter().find(has_a_text).cloned())
}

/// Links the rows of the data set that was just added to the shapes of page `page` whose text is a value of the data, by the column [`column_to_link_by`] finds, and gives the shapes
/// their data graphic. A link that is refused leaves the drawing as it was, and says why, so that the import stands.
pub(crate) fn quick_link(doc: &mut Document, page: u32, set_id: u32, above: u32) -> Result<Quick, Problem> {
    let Some(column) = column_to_link_by(doc, page, set_id)? else { return Ok(Quick::NoColumn) };
    let rule = LinkRule { column: Arc::clone(&column.identity), target: LinkTarget::Text };
    let mut trial = doc.clone();
    match autolink(&mut trial, page, set_id, &[rule], None, true, above) {
        Ok(auto) => {
            *doc = trial;
            Ok(Quick::Linked { column: Arc::clone(&column.display_name), auto })
        }
        Err(refused) => Ok(Quick::Refused { column: Arc::clone(&column.display_name), words: refused.message }),
    }
}
