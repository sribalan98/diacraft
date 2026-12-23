//! The `group` entries and the items of the groups read from DiaCraft's document file, each loop charged as it reads.

use diacraft_container::xml::El;

use super::super::items;
use super::group_entry::{ATTR_WORDS, NO_WORDS};
use super::markers::read_markers;
use super::{GroupEntry, Groups, delta_of, kept_frame_of};
use crate::error::OdgError;
use crate::ext::body::Sc;
use crate::ext::payload::Glue;
use crate::read::Reader;

/// The most tokens of the glue of one entry that are looked at: a group has two ends.
const MOST_TOKENS: usize = 4;

pub(super) fn group_entries_list(r: &mut Reader<'_>, root: &El, sc: &Sc, groups: &mut Groups) -> Result<(), OdgError> {
    let mut repeated = false;
    for child in root.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "group") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        let (page, name) = (child.attr("page").unwrap_or_default(), child.attr("name").unwrap_or_default());
        // The name the group was given is one of a group whose own name the entry is found by: an entry found by a place has none, and no name is none.
        let given = child.attr("given").filter(|given| !given.is_empty() && child.attr("nth").is_none());
        r.take_bytes(page.len().saturating_add(name.len()).saturating_add(given.map_or(0, str::len)))?;
        let number = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1).max(1);
        // An entry with no `nth` is keyed by the name alone (the writer saw it unique); one with an `nth` that is no number is the first of its name, as it always was.
        let nth = child.attr("nth").map(|_| number("nth"));
        let (page_key, key) = ((page.to_owned(), number("page-nth")), (name.to_owned(), nth));
        let (cells, sections, gone) = delta_of(r, child, &csc)?;
        let markers = read_markers(r, root, child, &csc)?;
        let number_of = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32);
        // The frame the entry keeps: both attributes, each four numbers; anything else keeps none, and the group is the box of its members.
        let frame = kept_frame_of(r, child);
        let entry = GroupEntry {
            id: number_of("id"),
            given: given.map(std::sync::Arc::from),
            master: number_of("master"),
            master_shape: number_of("master-shape"),
            no_words: child.attr(ATTR_WORDS) == Some(NO_WORDS),
            cells,
            sections,
            gone,
            item: None,
            entry: true,
            frame,
            sides: child.attr(crate::write::elements::groups::ATTR_SIDES).and_then(crate::write::elements::groups::parse_sides),
            ends: child.attr(crate::write::elements::groups::ATTR_ENDS).and_then(crate::write::elements::groups::KeptEnds::parse),
            connects: glue_of_entry(r, child)?,
            markers,
        };
        match groups.pages.entry(page_key).or_default().entry(key) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(entry);
            }
            std::collections::hash_map::Entry::Occupied(_) => repeated = true,
        }
    }
    if repeated {
        r.warn_once("diacraft_group_repeated", || "DiaCraft's document file holds two entries for one group: the first is read".to_owned());
    }
    Ok(())
}

/// What an entry says the ends of its group are glued to ([`crate::write::elements::groups::ATTR_CONNECTS`]): at most one token for each end. A token that reads as none, or as a second one for an
/// end, is left out with the warning a shape's own data gives.
fn glue_of_entry(r: &mut Reader<'_>, child: &El) -> Result<Vec<Glue>, OdgError> {
    let mut out: Vec<Glue> = Vec::new();
    let said = child.attr(crate::write::elements::groups::ATTR_CONNECTS).unwrap_or_default();
    for token in said.split_ascii_whitespace().take(MOST_TOKENS) {
        r.take_items(1)?;
        match Glue::parse(token) {
            Some(glue) if !out.iter().any(|held| held.begin == glue.begin) => out.push(glue),
            _ => r.warn("diacraft_tier2_unreadable", || "a token of a shape's DiaCraft glue names none, or a second end, and is left out".to_owned()),
        }
    }
    Ok(out)
}

pub(super) fn group_items_list(r: &mut Reader<'_>, root: &El, sc: &Sc, groups: &mut Groups) -> Result<(), OdgError> {
    // The items of the groups: the VSDX data of a group, found by the same key as its entry; an item for a key with no entry makes an entry that holds nothing else.
    for child in root.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, items::ITEM) || child.attr("of") != Some("group") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        let (page, name) = (child.attr("page").unwrap_or_default(), child.attr("name").unwrap_or_default());
        r.take_bytes(page.len().saturating_add(name.len()))?;
        let number = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1).max(1);
        let nth = child.attr("nth").map(|_| number("nth"));
        let (page_key, key) = ((page.to_owned(), number("page-nth")), (name.to_owned(), nth));
        let Some(item) = items::read_group_item(r, child)? else { continue };
        let entry = groups.pages.entry(page_key).or_default().entry(key).or_insert_with(|| GroupEntry {
            id: None,
            given: None,
            master: None,
            master_shape: None,
            no_words: false,
            cells: diacraft_doc::Cells::new(),
            sections: Vec::new(),
            gone: Vec::new(),
            item: None,
            entry: false,
            frame: None,
            sides: None,
            ends: None,
            connects: Vec::new(),
            markers: Vec::new(),
        });
        if entry.item.is_none() {
            entry.item = Some(item);
        } else {
            r.report.carry.left_out = r.report.carry.left_out.saturating_add(1);
            r.warn_once("diacraft_item_ambiguous", || "DiaCraft's document file has two items for one group: the first is read".to_owned());
        }
    }
    Ok(())
}
