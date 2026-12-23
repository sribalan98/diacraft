//! The phases of reading a style: its properties walk, its default tab stop, its held values, its cost and its remainder.

use diacraft_container::xml::El;
use diacraft_doc::{RawAttrs, RawElement};

use super::super::{Collect, Family, File, OdfStyle, P, StyleSet, Tab};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::kept::odfdoc::Container;
use crate::read::values::names::{Attrs, Names, Ns};

/// What reading one style builds.
pub(super) struct StyleBuild<'t> {
    pub(super) style: OdfStyle,
    pub(super) collect: Collect<'t>,
    pub(super) tabs: Option<Vec<Tab>>,
    pub(super) is_sheet: bool,
    pub(super) automatic: bool,
    pub(super) graphic_el: Option<&'t El>,
    pub(super) paragraph_el: Option<&'t El>,
    pub(super) text_el: Option<&'t El>,
    pub(super) container: Container,
}

/// The properties walk: each properties element read, its tab stops and the children that no cell reads collected.
pub(super) fn read_properties<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, build: &mut StyleBuild<'t>) -> Result<(), OdgError> {
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let collecting = build.is_sheet || build.automatic;
        match names.element(child) {
            (Ns::Style, "graphic-properties") => {
                build.graphic_el.get_or_insert(child);
                build.style.props[0] =
                    super::props_of(r, names, child, super::GRAPHIC, Some(&mut build.style.dia), collecting.then_some(&mut build.collect));
                build.style.mirror = build.style.mirror.or_else(|| names.attrs(child).peek(Ns::Style, "mirror").map(super::mirrors_said));
                build.style.secondary =
                    build.style.secondary.take().or_else(|| names.attrs(child).peek(Ns::Draw, "secondary-fill-color").map(Box::from));
                if collecting {
                    build.collect.children.extend(child.elements().map(|inner| (child, inner)));
                }
            }
            (Ns::Style, "paragraph-properties") => {
                build.paragraph_el.get_or_insert(child);
                build.style.props[1] = super::props_of(r, names, child, super::PARAGRAPH, None, collecting.then_some(&mut build.collect));
                for inner in child.elements() {
                    r.saw_element();
                    let inner_mark = names.enter(inner);
                    if names.is(inner, Ns::Style, "tab-stops") {
                        // The last list written is the style's; it is shared below, once the style is read, so a list written over
                        // is let go and not kept in the reader's table.
                        build.tabs = Some(super::tabs_of(r, names, inner)?);
                        // What the tab cells (a position and an alignment) do not say of them (a leader, a character, a stop that does not read) stays with an automatic
                        // paragraph style, as the element; a style sheet's and a graphic style's are held whole as a held value (`held.rs`).
                        if build.automatic && build.style.family != Family::Graphic && !super::tab_stops_exact(r, names, inner) {
                            build.collect.children.push((child, inner));
                        }
                    } else {
                        r.keep("style_element");
                        if collecting {
                            build.collect.children.push((child, inner));
                        }
                    }
                    names.leave(inner_mark);
                }
            }
            (Ns::Style, "text-properties") => {
                build.text_el.get_or_insert(child);
                build.style.props[2] = super::props_of(r, names, child, super::TEXT, None, collecting.then_some(&mut build.collect));
                if collecting {
                    build.collect.children.extend(child.elements().map(|inner| (child, inner)));
                }
                if build.is_sheet {
                    build.style.spelled = super::spelled_style_group(names, child);
                }
            }
            _ => {
                r.keep("style_element");
                if collecting {
                    build.collect.other.push(child);
                }
            }
        }
        names.leave(mark);
    }
    Ok(())
}

/// A default tab distance is read into `DefaultTabStop`, which no copy written from the model writes: the open names it. A default style is kept whole,
/// and comes back with it.
pub(super) fn default_tab_stop(r: &mut Reader, build: &StyleBuild<'_>, default: bool) {
    if !default && build.style.props[1].iter().any(|(p, _)| *p == P::TabStopDistance) {
        r.not_kept("style_property", 1);
    }
}

/// The values an automatic graphic or paragraph style's own properties give the text that the cells only approximate have no paragraph or run to be held with (a paragraph
/// style's paragraph properties are held for each paragraph, `held::text_templates`): they stay with the style, as written.
pub(super) fn keep_text_values<'t>(names: &mut Names<'t>, build: &mut StyleBuild<'t>) {
    if build.automatic {
        super::keep_text_values(names, build.style.family, (build.paragraph_el, build.text_el), &mut build.collect);
    }
    // An automatic **graphic** style's paragraph and text properties are the formatting of a text no run or paragraph style states: the cells read them, and the style
    // keeps each attribute the cells read too, so that a writer says it again in the style the shape names.
    if build.automatic && build.style.family == Family::Graphic {
        super::keep_graphic_text(names, (build.paragraph_el, build.text_el), &mut build.collect);
    }
}

/// One item, one for each property and tab stop, and the bytes of its names and values; then the stops are shared with an equal list of an earlier style, once charged (`Reader::shared_tabs`).
pub(super) fn charge_style<'t>(r: &mut Reader, build: &mut StyleBuild<'t>) -> Result<(), OdgError> {
    let cost = 1
        + build.style.props.iter().map(Vec::len).sum::<usize>()
        + build.tabs.as_ref().map_or(0, Vec::len)
        + build.style.spelled.len().saturating_mul(2);
    let bytes = build.style.name.len()
        + build.style.display.as_ref().map_or(0, String::len)
        + build.style.parent.as_ref().map_or(0, String::len)
        + build.style.props.iter().flatten().map(|(_, v)| v.text.len()).sum::<usize>()
        + build.style.dia.tier2.iter().map(|(k, v)| k.len() + v.len()).sum::<usize>()
        + build.style.secondary.as_ref().map_or(0, |s| s.len())
        + build.style.spelled.iter().map(|s| s.name.len() + s.value.len()).sum::<usize>();
    r.take_items(cost)?;
    r.take_bytes(bytes)?;
    // The stops are shared with an equal list of an earlier style, once charged (`Reader::shared_tabs`).
    build.style.tabs = build.tabs.take().map(|stops| r.shared_tabs(stops));
    Ok(())
}

/// The held values a shape's own automatic style gives: its templates, and the `.odg` data of an automatic or common style.
pub(super) fn templates_and_rest<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    attrs: &Attrs<'t>,
    set: &mut StyleSet,
    build: &mut StyleBuild<'t>,
) -> Result<(), OdgError> {
    // The values a shape's own automatic style gives: made here once, for every shape that names the style.
    let elements = (build.graphic_el, build.paragraph_el, build.text_el);
    super::make_templates(r, names, &mut build.style, elements, (build.is_sheet, build.automatic))?;
    if build.is_sheet {
        let word = if build.style.family == Family::Graphic { "graphic" } else { "paragraph" };
        let collect = std::mem::take(&mut build.collect);
        build.style.odf = Some(super::odf_style(r, attrs, word, collect)?);
    } else if build.automatic {
        let word = match build.style.family {
            Family::Graphic => "graphic",
            Family::Paragraph => "paragraph",
            Family::Text => "text",
        };
        let collect = std::mem::take(&mut build.collect);
        if let Some(element) = super::remainder_style(r, names, el, attrs, word, collect)? {
            if build.style.file == File::Content {
                hold_the_names(r, set, word, (build.style.family, &build.style.name), &element)?;
            }
            build.style.remainder_at = Some(set.doc.push_style(build.container, word, &build.style.name, element));
        }
    } else {
        set.doc.keep_style(r, names, build.container, el)?;
    }
    Ok(())
}

/// **An automatic style of `styles.xml` that holds nothing besides its names is held by them when a style of `content.xml` of the same family and name holds something** (`element`): what a style
/// holds is found by its name, and a master page's shape must not find the page's. One that nothing names is held whole already, and one that holds something has its own. Charged before it is made.
fn hold_the_names(r: &mut Reader, set: &mut StyleSet, word: &str, (family, name): (Family, &str), element: &RawElement) -> Result<(), OdgError> {
    let other = set.auto_styles.get(&(family, name.to_owned())).copied().and_then(|at| set.list.get_mut(at));
    let Some(other) = other.filter(|style| style.named.get() && style.remainder_at.is_none()) else { return Ok(()) };
    let is_name = |key: &str| matches!(key.rsplit(':').next(), Some("name" | "family"));
    let named: Vec<(&str, &str)> = element.attrs.iter().filter(|(key, _)| is_name(key)).collect();
    r.take_items(5usize.saturating_add(named.len().saturating_mul(2)))?;
    r.take_bytes(named.iter().fold(element.name.len(), |sum, (key, value)| sum.saturating_add(key.len() + value.len())))?;
    let names = RawElement { name: std::sync::Arc::clone(&element.name), attrs: RawAttrs::from_pairs(named), children: Vec::new() };
    other.remainder_at = Some(set.doc.push_style(Container::AutoStyles, word, name, names));
    Ok(())
}

/// The style is put in the set's list and its family map, with the repeat's name warning and the automatic repeat held as unused.
pub(super) fn record_style(
    r: &mut Reader,
    set: &mut StyleSet,
    style: OdfStyle,
    (default, common, automatic): (bool, bool, bool),
) -> Result<(), OdgError> {
    let family = style.family;
    let file = style.file;
    let at = set.list.len();
    let key = (family, style.name.clone());
    let map = if default {
        set.defaults.entry(family).or_insert(at);
        None
    } else if common {
        Some(&mut set.common)
    } else {
        Some(match file {
            File::Styles => &mut set.auto_styles,
            File::Content => &mut set.auto_content,
        })
    };
    if let Some(map) = map {
        // No two styles of one family share a name in a container; a second is kept and the first is the one found.
        match map.entry(key) {
            std::collections::hash_map::Entry::Occupied(_) => {
                // An automatic style that repeats a name is found by no reference: it is held whole once the part is read.
                if automatic {
                    r.take_items(1)?;
                    set.repeats.entry((file, family, style.name.clone())).or_default().push(at);
                }
                // One warning for each name that a container holds twice, naming it.
                if r.first_repeated(&style.name) {
                    r.warn("style_name_repeated", || {
                        format!(
                            "two styles of one family have the name \"{}\"; the first is used",
                            crate::report::shown_plain(&style.name).escape_debug()
                        )
                    });
                }
            }
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(at);
            }
        }
    }
    set.list.push(style);
    Ok(())
}
