//! The window settings a drawing holds: whether its drawing window shows the rulers, the grid, the guides and the connection points, and the page
//! breaks.
//!
//! They are the flags of a `Window` of the VSDX windows part (they are the window's and not a page's),
//! which the model keeps whole as a tree in [`crate::VsdxHeld::windows`]. A `Window` holds them as children (`<ShowGrid>1</ShowGrid>`), and
//! a reader also takes them as attributes; an element's prefix does not matter, as a part may bind its namespace however it likes. **The drawing
//! window** is the first `Window` whose `WindowType` is `Drawing` (in any case) or `1` (`visDrawing`), the window opens a
//! page from. No other window stands in for it. Nothing here fails, and every walk is of the part's own children: the tree is the one the reader
//! built, within its caps.

use std::sync::Arc;

use crate::parts::document::Document;
use crate::sheet::raw::{RawAttrs, RawElement, RawNode, local_name};

/// The children of a `Window`, in the order R27 lists them (the schema's sequence): a flag that is put in goes after the last of those before it.
const ORDER: [&str; 13] = [
    "StencilGroup",
    "StencilGroupPos",
    "ShowRulers",
    "ShowGrid",
    "ShowPageBreaks",
    "ShowGuides",
    "ShowConnectionPoints",
    "GlueSettings",
    "SnapSettings",
    "SnapExtensions",
    "SnapAngles",
    "DynamicGridEnabled",
    "TabSplitterPos",
];

/// The five flags, by the name of the child that holds each.
const RULERS: &str = "ShowRulers";
const GRID: &str = "ShowGrid";
const PAGE_BREAKS: &str = "ShowPageBreaks";
const GUIDES: &str = "ShowGuides";
const POINTS: &str = "ShowConnectionPoints";

/// The flags a drawing window holds, each `None` where it holds no value (no child and no attribute, or a value that is not `0`, `1`, `true` or `false`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowFlags {
    /// `ShowRulers`: the rulers show.
    pub rulers: Option<bool>,
    /// `ShowGrid`: the grid shows.
    pub grid: Option<bool>,
    /// `ShowPageBreaks`: the page breaks show (View, Show, Page Breaks). The engine reads it before DiaCraft's own data, which holds the box
    /// of a drawing that has no VSDX place for it (`diacraft_engine::view::page_breaks_held`).
    pub page_breaks: Option<bool>,
    /// `ShowGuides`: the guides show.
    pub guides: Option<bool>,
    /// `ShowConnectionPoints`: the connection points of the shapes show, whatever the tool.
    pub connection_points: Option<bool>,
}

impl WindowFlags {
    /// The flags as `(name of the child, value)`, in the order.
    fn named(&self) -> [(&'static str, Option<bool>); 5] {
        [(RULERS, self.rulers), (GRID, self.grid), (PAGE_BREAKS, self.page_breaks), (GUIDES, self.guides), (POINTS, self.connection_points)]
    }

    /// The flags of the drawing window of the windows part `root`: `None` for a root that is not `Windows` and for a part that **holds no drawing
    /// window**, which holds no settings; a flag the drawing window holds no value for is `None`. An empty `Windows`, or one whose windows are all of
    /// another type (a stencil's, which holds no flag), is read as no part is, so the drawing shows what a new drawing shows:
    /// the first window, a stencil's among them, is never read as the drawing window.
    pub fn held_by(root: &RawElement) -> Option<WindowFlags> {
        if local_name(&root.name) != "Windows" {
            return None;
        }
        drawing_window(root).map(flags_of)
    }

    /// [`WindowFlags::held_by`], with no flag where the part holds no settings.
    pub fn of(root: &RawElement) -> WindowFlags {
        WindowFlags::held_by(root).unwrap_or_default()
    }

    /// Whether every flag is `None`: a value that sets nothing.
    pub fn is_empty(&self) -> bool {
        self.named().iter().all(|(_, v)| v.is_none())
    }

    /// These flags over `under`: each one this holds, and `under`'s where this holds none.
    pub fn over(&self, under: &WindowFlags) -> WindowFlags {
        WindowFlags {
            rulers: self.rulers.or(under.rulers),
            grid: self.grid.or(under.grid),
            page_breaks: self.page_breaks.or(under.page_breaks),
            guides: self.guides.or(under.guides),
            connection_points: self.connection_points.or(under.connection_points),
        }
    }

    /// The windows part `root` with each flag this holds set in its drawing window, or `None` when that changes nothing (every flag set holds the value already, or this
    /// sets none, or `root` is no `Windows`). A flag this holds `None` for is left as the part has it. A part with no drawing window gains one, holding the flags this sets
    /// and no other (such a part held no settings; a caller that wants the others to read as a new drawing's puts its window in first, [`with_drawing_window`]).
    /// A flag that holds the value already is not touched (`true` and `1` are one value), one the window holds as a child or as an attribute is
    /// changed where it is, and one it lacks goes in as a child at its place in the order of the children.
    pub fn written(&self, root: &RawElement) -> Option<RawElement> {
        if local_name(&root.name) != "Windows" || self.is_empty() {
            return None;
        }
        let mut out = root.clone();
        let at = out.children.iter().position(|n| matches!(n, RawNode::Element(e) if local_name(&e.name) == "Window" && is_drawing(e)));
        let changed = match at {
            Some(at) => match out.children.get_mut(at) {
                Some(RawNode::Element(window)) => self.set_in(window),
                _ => false,
            },
            None => {
                // No window is a drawing window: one is made, holding these.
                let prefix = prefix_of(&root.name);
                let id = next_id(root);
                let mut window = RawElement {
                    name: Arc::from(format!("{prefix}Window")),
                    attrs: RawAttrs::from_pairs([("ID", id.as_str()), ("WindowType", "Drawing")]),
                    children: Vec::new(),
                };
                self.set_in(&mut window);
                out.children.push(RawNode::Element(window));
                true
            }
        };
        changed.then_some(out)
    }

    /// Sets each flag this holds in `window`: → whether anything changed.
    fn set_in(&self, window: &mut RawElement) -> bool {
        let mut changed = false;
        for (name, value) in self.named() {
            let Some(value) = value else { continue };
            changed |= set_flag(window, name, value);
        }
        changed
    }
}

impl Document {
    /// The flags of the drawing window of the windows part this document holds: `None` when it holds **no settings**: no windows part as a tree (a document
    /// that came from no VSDX file and whose window settings nothing set, or one whose file's part is held as bytes), or a part with no drawing window; a flag the
    /// drawing window holds no value for is `None`.
    pub fn window_flags(&self) -> Option<WindowFlags> {
        let windows = self.vsdx.as_ref()?.windows.as_deref()?;
        WindowFlags::held_by(windows)
    }
}

/// The windows part `root` with the drawing window of the part `from` put in after its last window (a part with no drawing window holds no
/// settings, and one is made when a setting is set): the window as `from` has it, with the `ID` `next_id` gives for `root` and the names of it and of its child elements in
/// `root`'s prefix. `None` when `root` is no `Windows` or holds a drawing window already, or `from` holds none.
pub fn with_drawing_window(root: &RawElement, from: &RawElement) -> Option<RawElement> {
    if local_name(&root.name) != "Windows" || drawing_window(root).is_some() {
        return None;
    }
    let window = drawing_window(from)?;
    let prefix = prefix_of(&root.name);
    let id = next_id(root);
    let mut attrs: Vec<(&str, &str)> = vec![("ID", id.as_str())];
    attrs.extend(window.attrs.iter().filter(|(name, _)| *name != "ID"));
    let children = window
        .children
        .iter()
        .map(|node| match node {
            RawNode::Element(el) => RawNode::Element(RawElement { name: Arc::from(format!("{prefix}{}", local_name(&el.name))), ..el.clone() }),
            other => other.clone(),
        })
        .collect();
    let made = RawElement { name: Arc::from(format!("{prefix}Window")), attrs: RawAttrs::from_pairs(attrs), children };
    let mut out = root.clone();
    let at = out
        .children
        .iter()
        .rposition(|n| matches!(n, RawNode::Element(e) if local_name(&e.name) == "Window"))
        .map_or(out.children.len(), |last| last + 1);
    out.children.insert(at.min(out.children.len()), RawNode::Element(made));
    Some(out)
}

/// The prefix of a name with its colon (`v:` of `v:Window`), or nothing.
fn prefix_of(name: &str) -> &str {
    name.rsplit_once(':').map_or("", |(prefix, _)| name.get(..prefix.len() + 1).unwrap_or(""))
}

/// The `Window` children of `root`, in order.
fn windows(root: &RawElement) -> impl Iterator<Item = &RawElement> {
    root.children.iter().filter_map(|node| match node {
        RawNode::Element(el) if local_name(&el.name) == "Window" => Some(el),
        _ => None,
    })
}

/// Whether a window is marked as a drawing window: by the word `Drawing` (in any case), or by the number 1, which is `visDrawing` in Learn's enumeration of window types
/// (the numbers 2 and 3 are a stencil's and a sheet's, and are no drawing window).
fn is_drawing(window: &RawElement) -> bool {
    window.attrs.get("WindowType").is_some_and(|t| t.eq_ignore_ascii_case("Drawing") || t.trim() == "1")
}

/// The first window marked as a drawing window.
fn drawing_window(root: &RawElement) -> Option<&RawElement> {
    windows(root).find(|w| is_drawing(w))
}

/// The first child element of `parent` called `name` (by local name).
fn child<'a>(parent: &'a RawElement, name: &str) -> Option<&'a RawElement> {
    parent.children.iter().find_map(|node| match node {
        RawNode::Element(el) if local_name(&el.name) == name => Some(el),
        _ => None,
    })
}

/// A flag's value: `1` and `true` are on, `0` and `false` off, blanks around them aside; anything else is no value.
pub(crate) fn value_of(text: &str) -> Option<bool> {
    match text.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/// The flag `name` of `window`: a child, or, where there is none, an attribute.
fn flag(window: &RawElement, name: &str) -> Option<bool> {
    match child(window, name) {
        Some(el) => value_of(&el.text()),
        None => value_of(window.attrs.get(name)?),
    }
}

fn flags_of(window: &RawElement) -> WindowFlags {
    WindowFlags {
        rulers: flag(window, RULERS),
        grid: flag(window, GRID),
        page_breaks: flag(window, PAGE_BREAKS),
        guides: flag(window, GUIDES),
        connection_points: flag(window, POINTS),
    }
}

/// The text a flag is written as.
fn written_value(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// Sets the flag `name` of `window` to `on`: → whether it changed. A child is given the value as its text (its attributes stay); with no child, an attribute of that name is
/// given it; with neither, a child goes in at its place in [`ORDER`], in the window's prefix.
fn set_flag(window: &mut RawElement, name: &str, on: bool) -> bool {
    if flag(window, name) == Some(on) {
        return false;
    }
    let value = written_value(on);
    if let Some(RawNode::Element(el)) = window.children.iter_mut().find(|n| matches!(n, RawNode::Element(e) if local_name(&e.name) == name)) {
        let first = el.children.iter().position(|node| matches!(node, RawNode::Text(_))).unwrap_or(0);
        el.children.retain(|node| !matches!(node, RawNode::Text(_)));
        el.children.insert(first.min(el.children.len()), RawNode::Text(Arc::from(value)));
        return true;
    }
    if window.attrs.get(name).is_some() {
        window.attrs = RawAttrs::from_pairs(window.attrs.iter().map(|(n, v)| (n, if n == name { value } else { v })));
        return true;
    }
    let rank = ORDER.iter().position(|n| *n == name).unwrap_or(ORDER.len());
    let rank_of = |node: &RawNode| match node {
        RawNode::Element(e) => ORDER.iter().position(|n| *n == local_name(&e.name)),
        _ => None,
    };
    let at = place_among(window.children.iter().map(rank_of), rank);
    let made = RawElement {
        name: Arc::from(format!("{}{name}", prefix_of(&window.name))),
        attrs: RawAttrs::new(),
        children: vec![RawNode::Text(Arc::from(value))],
    };
    window.children.insert(at.min(window.children.len()), RawNode::Element(made));
    true
}

/// The place a child of the rank `rank` in [`ORDER`] goes among children of the ranks `ranks` (`None` for a child [`ORDER`] does not list): after the last child that comes before
/// it in the order; else before the first that comes after it; else last.
pub(crate) fn place_among<I>(ranks: I, rank: usize) -> usize
where
    I: DoubleEndedIterator<Item = Option<usize>> + ExactSizeIterator + Clone,
{
    let len = ranks.len();
    match ranks.clone().rposition(|r| r.is_some_and(|r| r < rank)) {
        Some(before) => before + 1,
        None => ranks.clone().position(|r| r.is_some_and(|r| r > rank)).unwrap_or(len),
    }
}

/// An `ID` for a window made in `root`: one more than the highest whole-number `ID` of its windows, or 0 when they have none (an `ID` past `u32::MAX` takes the next free one
/// below it, never wrapping).
fn next_id(root: &RawElement) -> String {
    let ids: Vec<u32> = windows(root).filter_map(|w| w.attrs.get("ID")?.trim().parse::<u32>().ok()).collect();
    next_free(ids).to_string()
}

/// The number [`next_id`] gives for windows of the whole-number `ID`s `ids`: one more than the highest, 0 for none, and the least that is not one of them when the highest is
/// `u32::MAX`.
pub(crate) fn next_free(mut ids: Vec<u32>) -> u32 {
    let Some(&most) = ids.iter().max() else { return 0 };
    if let Some(next) = most.checked_add(1) {
        return next;
    }
    // The highest is taken: the least that is not, found in the ids sorted (one pass, however many windows a part holds).
    ids.sort_unstable();
    ids.dedup();
    let mut want = 0u32;
    for id in ids {
        if id != want {
            break;
        }
        match want.checked_add(1) {
            Some(next) => want = next,
            None => break,
        }
    }
    want
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/window_flags/tests.rs"]
mod tests;
