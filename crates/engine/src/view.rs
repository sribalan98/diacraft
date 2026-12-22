//! The window settings a drawing holds: the View tab's Ruler, Grid, Guides and Page Breaks, and its Visual Aids' Connection Points (`docs/commands/app.md`).
//!
//! They live in the model as the VSDX windows part holds them, the flags of the drawing `Window` in [`diacraft_doc::VsdxHeld::windows`]
//! ([`WindowFlags`]), so every save writes them: a VSDX file's windows part (`vsdx`'s `sync_windows`), a `.diacraft` file's model, an `.odg` file's
//! DiaCraft document file (`odg`'s `ext::docfile`; no item of `settings.xml` is read for them). `window.settings.set` writes
//! them (`cmd/app/window.rs`), and the window shows what [`view_settings`] reads. Turning one makes the drawing unsaved and is no undo step
//! (`crate::Session::edit_view`); undo and redo leave them, the AutoConnect box, the Snap & Glue options and the Page Breaks box alone
//! (`carry_settings`, `HeldSettings`).

use std::sync::Arc;

use diacraft_doc::data_sets::WindowState;
use diacraft_doc::{Document, PAGE_BREAKS_CHILD, RawAttrs, RawElement, SnapWords, VsdxHeld, WindowFlags};

/// What a drawing that holds no windows part shows: what a new drawing shows (the new drawing).
pub const NEW_DRAWING: ViewSettings = ViewSettings { rulers: true, grid: true, guides: true, connection_points: false };

/// What a drawing that holds a windows part shows of a flag its drawing window holds no value for.
pub const NO_VALUE: ViewSettings = ViewSettings { rulers: false, grid: false, guides: true, connection_points: false };

/// The words a save of a flat OpenDocument drawing (`.fodg`) adds when the drawing's window settings were set: a flat file has no document file of DiaCraft's, which is where an
/// `.odg` keeps them, so the file opens again as a new drawing shows.
pub(crate) const NOT_IN_A_FLAT_FILE: &str = "the window's settings (grid, rulers, guides, connection points, and page breaks the window holds) are not kept in a flat drawing (.fodg): it opens again with the grid, the rulers and the guides on and the connection points off";

/// The words of a drawing whose file holds a windows part DiaCraft does not read (not XML, or another root): it is kept as the bytes it is, and the settings have no place.
pub(crate) const HELD_AS_BYTES: &str =
    "this drawing's file holds a windows part that DiaCraft does not read (it is kept as it is), so the window's settings cannot be kept in it";

/// The child of the extension data that holds the AutoConnect box, and its attribute: `on` is `0` or `1`.
const AUTOCONNECT_CHILD: &str = "autoconnect";

/// The words of a drawing whose extension data is of a version this build does not change: the AutoConnect box has no place in it.
pub(crate) const AUTOCONNECT_NOT_KEPT: &str =
    "this drawing holds extension data of a version this build does not change (it is kept as it is), so the AutoConnect box cannot be kept in it";

/// The words of a drawing whose extension data is of a version this build does not change: the Page Breaks box has no place in it.
pub(crate) const PAGE_BREAKS_NOT_KEPT: &str =
    "this drawing holds extension data of a version this build does not change (it is kept as it is), so the Page Breaks box cannot be kept in it";

/// What the four View settings show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewSettings {
    /// The rulers (View, Show, Ruler).
    pub rulers: bool,
    /// The grid (View, Show, Grid).
    pub grid: bool,
    /// The guides (View, Show, Guides).
    pub guides: bool,
    /// The connection points of the shapes in view, whatever the tool (View, Visual Aids, Connection Points). Off, they are marked only while the Connector tool is on or a
    /// connector's end is dragged.
    pub connection_points: bool,
}

/// What a drawing holds of **the settings that are no undo step**: its windows part, the
/// AutoConnect box and the Snap & Glue settings. Undo and redo give the document they go to what the drawing holds now ([`carry_settings`]), so a step of the history, which is a whole
/// document, never takes a setting back.
#[derive(Clone, Debug)]
pub(crate) struct HeldSettings {
    /// The windows part (the grid, the rulers, the guides and the connection points).
    windows: Option<Arc<RawElement>>,
    /// The attributes of the `autoconnect` child of DiaCraft's data: `on="0"` for a box turned off.
    autoconnect: Option<RawAttrs>,
    /// The attributes of the `page_breaks` child of DiaCraft's data: `on="1"` for a box turned on.
    page_breaks: Option<RawAttrs>,
    /// The attributes of the `snap` child of DiaCraft's data: the Snap and Glue switches and the snap strengths that are not the defaults.
    snap_part: Option<RawAttrs>,
    /// The attributes of the `quick_shapes` child of DiaCraft's data: the Quick Shapes the drawing set (`stencil/catalogue/quick.rs`).
    quick: Option<RawAttrs>,
    /// Show Markup (`comments.show_tags`): whether the comments' markers show on the page.
    show_tags: Option<bool>,
    /// The words of `DocumentSettings` that hold the options of Snap & Glue (`SnapSettings`, `GlueSettings`, `SnapExtensions` and `DynamicGridEnabled`).
    words: SnapWords,
    /// The time of the last save the drawing records (`modified`): a save is no step of the history, so no undo takes its time back.
    modified: Option<Arc<str>>,
    /// The ids of the data sets, and the External Data window's state beside them (tab order, tab in front, sorts).
    data_window: (Vec<u32>, WindowState),
}

impl HeldSettings {
    /// What `doc` holds.
    pub(crate) fn of(doc: &Document) -> HeldSettings {
        HeldSettings {
            windows: windows_part(doc).cloned(),
            autoconnect: doc.diacraft_child(AUTOCONNECT_CHILD).map(|child| child.attrs.clone()),
            page_breaks: doc.diacraft_child(PAGE_BREAKS_CHILD).map(|child| child.attrs.clone()),
            snap_part: doc.diacraft_child(crate::snap::settings::PART_CHILD).map(|child| child.attrs.clone()),
            quick: crate::stencil::quick::held_attrs(doc),
            show_tags: doc.comments.show_tags,
            words: doc.snap_words(),
            modified: doc.props.modified.clone(),
            data_window: (data_set_ids(doc), doc.data_sets.window().clone()),
        }
    }
}

/// What `doc` shows: [`NEW_DRAWING`] for a drawing with no drawing window, else each flag its drawing window holds, and
/// [`NO_VALUE`]'s where it holds none.
pub fn view_settings(doc: &Document) -> ViewSettings {
    shown_by(doc.window_flags())
}

/// What a drawing whose windows part holds the flags `flags` of its drawing window shows, `None` being a drawing that holds no settings (no windows part, or a part with no drawing
/// window): [`NEW_DRAWING`] for none, and each flag that is held, [`NO_VALUE`]'s where it is not.
pub(crate) fn shown_by(flags: Option<WindowFlags>) -> ViewSettings {
    match flags {
        None => NEW_DRAWING,
        Some(flags) => ViewSettings {
            rulers: flags.rulers.unwrap_or(NO_VALUE.rulers),
            grid: flags.grid.unwrap_or(NO_VALUE.grid),
            guides: flags.guides.unwrap_or(NO_VALUE.guides),
            connection_points: flags.connection_points.unwrap_or(NO_VALUE.connection_points),
        },
    }
}

/// The windows part `doc` holds: the settings' place in the model.
pub(crate) fn windows_part(doc: &Document) -> Option<&Arc<RawElement>> {
    doc.vsdx.as_deref().and_then(|held| held.windows.as_ref())
}

/// `target` (a document the history goes back to or on to) with the windows part `windows` (the one the drawing holds now): **undo and redo leave the window settings alone**, because
/// a setting turned is no step of the history and the steps hold the documents as they were. `target` itself when it holds that part already, by pointer or by value (so that an undo
/// back to the saved drawing is the saved drawing, and is clean when the settings are the saved ones); another document, sharing all but the part, when it does not. That one
/// is another allocation than the saved one, so the drawing is unsaved: its settings are not the ones the file holds.
pub(crate) fn carry_windows_part(target: Arc<Document>, windows: Option<Arc<RawElement>>) -> Arc<Document> {
    let same = match (windows_part(&target), windows.as_ref()) {
        (Some(have), Some(want)) => Arc::ptr_eq(have, want) || have == want,
        (None, None) => true,
        _ => false,
    };
    if same {
        return target;
    }
    let mut doc = Document::clone(&target);
    match windows {
        Some(part) => Arc::make_mut(doc.vsdx.get_or_insert_with(Default::default)).windows = Some(part),
        None => {
            if let Some(held) = doc.vsdx.as_mut() {
                Arc::make_mut(held).windows = None;
            }
            // A document that held the part alone holds nothing now: it is the drawing that came from no VSDX file again.
            if doc.vsdx.as_deref().is_some_and(|held| *held == VsdxHeld::default()) {
                doc.vsdx = None;
            }
        }
    }
    Arc::new(doc)
}

fn data_set_ids(doc: &Document) -> Vec<u32> {
    doc.data_sets.iter().map(|set| set.id()).collect()
}

/// The External Data window's state to give `target`: the one the drawing holds now, when the step of the history brings back no data set and takes none away, and `target` holds another.
/// A step that does (an import or a Remove, undone or redone) leaves the window as the step made it, so that the tab it opened or closed is as it was.
fn data_window_for<'a>(target: &Document, held: &'a HeldSettings) -> Option<&'a WindowState> {
    let (ids, window) = &held.data_window;
    (data_set_ids(target) == *ids && target.data_sets.window() != window).then_some(window)
}

/// `doc` holding `at` as the time of its last save, and `doc` itself when it holds it already or there is none to give.
pub(crate) fn with_modified(doc: Arc<Document>, at: Option<&Arc<str>>) -> Arc<Document> {
    match at {
        Some(at) if doc.props.modified.as_ref() != Some(at) => {
            let mut copy = Document::clone(&doc);
            Arc::make_mut(&mut copy.props).modified = Some(Arc::clone(at));
            Arc::new(copy)
        }
        _ => doc,
    }
}

/// Makes the child of DiaCraft's data called `name` hold the attributes `attrs` in `doc` (`None` takes it out). It is the child as the settings write it: attributes and nothing in it.
fn put_child(doc: &mut Document, name: &str, attrs: Option<&RawAttrs>) {
    // `false` is data of a version this build does not change, which holds none of these children to begin with: there is nothing to carry into it.
    let _ = match attrs {
        Some(attrs) => {
            let pairs: Vec<(&str, &str)> = attrs.iter().collect();
            doc.set_diacraft_child(name, Some(&pairs))
        }
        None => doc.set_diacraft_child(name, None),
    };
}

/// `target` (a document the history goes back to or on to) holding the settings `held` (what the drawing holds now): **undo and redo leave the settings that are no undo step alone**.
/// The windows part is [`carry_windows_part`]'s. The AutoConnect box, the Snap & Glue switches and strengths, and the words of `DocumentSettings` are compared by what they say (the
/// attributes of the child and the text of the words, not the prefix of a name), and `target` itself is the document when it holds them as `held` does already, so that an undo back to
/// the saved drawing is that drawing and is clean when the settings are the saved ones. Another document, sharing all but them, when it does not: it is another allocation than the
/// saved one, so the drawing is unsaved, its settings not being the ones the file holds.
pub(crate) fn carry_settings(target: Arc<Document>, held: &HeldSettings) -> Arc<Document> {
    let target = with_modified(target, held.modified.as_ref());
    let target = carry_windows_part(target, held.windows.clone());
    let child = |doc: &Document, name: &str| doc.diacraft_child(name).map(|child| child.attrs.clone());
    let same = child(&target, AUTOCONNECT_CHILD) == held.autoconnect
        && child(&target, PAGE_BREAKS_CHILD) == held.page_breaks
        && child(&target, crate::snap::settings::PART_CHILD) == held.snap_part
        && child(&target, crate::stencil::quick::CHILD) == held.quick
        && target.snap_words() == held.words
        && target.comments.show_tags == held.show_tags;
    let data_window = data_window_for(&target, held);
    if same && data_window.is_none() {
        return target;
    }
    let mut doc = Document::clone(&target);
    if let Some(window) = data_window {
        Arc::make_mut(&mut doc.data_sets).set_window(window.clone());
    }
    put_child(&mut doc, AUTOCONNECT_CHILD, held.autoconnect.as_ref());
    put_child(&mut doc, PAGE_BREAKS_CHILD, held.page_breaks.as_ref());
    put_child(&mut doc, crate::snap::settings::PART_CHILD, held.snap_part.as_ref());
    put_child(&mut doc, crate::stencil::quick::CHILD, held.quick.as_ref());
    doc.comments.show_tags = held.show_tags;
    doc.set_snap_words(&held.words);
    Arc::new(doc)
}

/// Whether `doc` came from a VSDX file whose windows part the reader kept as bytes: the package's document has a relationship to a windows part, and the model holds no tree of it.
fn windows_held_as_bytes(doc: &Document) -> bool {
    doc.vsdx.as_deref().is_some_and(|held| held.windows.is_none() && held.rels.iter().any(|r| r.kind.ends_with("/windows")))
}

/// What is `shown`, as the four flags of a window (the Page Breaks box is not one of the four: it is left as the window holds it, [`set_page_breaks`]).
pub(crate) fn every_flag(shown: ViewSettings) -> WindowFlags {
    WindowFlags {
        rulers: Some(shown.rulers),
        grid: Some(shown.grid),
        page_breaks: None,
        guides: Some(shown.guides),
        connection_points: Some(shown.connection_points),
    }
}

/// The flags of `wanted` that differ from what is `shown`: each one `wanted` holds and `shown` does not show, and none for a flag `wanted` leaves out or holds as it is shown.
/// The four View flags only: the Page Breaks box is set by [`set_page_breaks`].
pub(crate) fn change_from(wanted: &WindowFlags, shown: ViewSettings) -> WindowFlags {
    let differs = |want: Option<bool>, now: bool| want.filter(|v| *v != now);
    WindowFlags {
        rulers: differs(wanted.rulers, shown.rulers),
        grid: differs(wanted.grid, shown.grid),
        page_breaks: None,
        guides: differs(wanted.guides, shown.guides),
        connection_points: differs(wanted.connection_points, shown.connection_points),
    }
}

/// Sets in `doc` each flag `wanted` holds that differs from what `doc` shows: → whether `doc` changed. A drawing with no windows part is given
/// a new drawing's ([`diacraft_vsdx::new_windows_part`], which shows [`NEW_DRAWING`]) before the flags are set in it, and **a part that holds no drawing window** (which holds no
/// settings and shows [`NEW_DRAWING`] too) is given that part's drawing window, after its own windows ([`diacraft_doc::with_drawing_window`]), so that what the drawing
/// shows changes only where a flag was set. `Err` (in words) for a drawing whose file's windows part is held as bytes, which has no place for them.
pub(crate) fn set(doc: &mut Document, wanted: &WindowFlags) -> Result<bool, &'static str> {
    let shown = view_settings(doc);
    let change = change_from(wanted, shown);
    if change.is_empty() {
        return Ok(false);
    }
    if windows_held_as_bytes(doc) {
        return Err(HELD_AS_BYTES);
    }
    put_in_window(doc, change, shown)
}

/// Writes the flags `change` holds into the drawing window of `doc`'s windows part, which [`set`] and [`set_page_breaks`] share: a drawing with no part is given a new drawing's
/// first, and a part with no drawing window that part's drawing window; a drawing with no page, which has no such window to take, gets a window holding every flag as it is
/// `shown`, with `change` over them. → `Ok(true)`; `Err` (in words) for a part that is no `Windows` the flags can be written into.
fn put_in_window(doc: &mut Document, mut change: WindowFlags, shown: ViewSettings) -> Result<bool, &'static str> {
    let mut current = match doc.vsdx.as_deref().and_then(|held| held.windows.clone()) {
        Some(windows) => windows,
        None => Arc::new(diacraft_vsdx::new_windows_part(doc)),
    };
    if WindowFlags::held_by(&current).is_none() {
        if let Some(made) = diacraft_doc::with_drawing_window(&current, &diacraft_vsdx::new_windows_part(doc)) {
            current = Arc::new(made);
        }
        // A drawing with no page has no new drawing's window to take: the window made holds every flag as it is shown, the ones set over them.
        if WindowFlags::held_by(&current).is_none() {
            change = change.over(&every_flag(shown));
        }
    }
    let made = change.written(&current).ok_or(HELD_AS_BYTES)?;
    let held = Arc::make_mut(doc.vsdx.get_or_insert_with(Default::default));
    held.windows = Some(Arc::new(made));
    Ok(true)
}

/// What `doc` holds for the AutoConnect box (View, Visual Aids, AutoConnect): `Some(false)` when it was turned off, `Some(true)` when the data says on, `None` when it
/// holds nothing.
pub(crate) fn autoconnect_held(doc: &Document) -> Option<bool> {
    let child = doc.diacraft_child(AUTOCONNECT_CHILD)?;
    match child.attrs.get("on")?.trim() {
        "0" | "false" => Some(false),
        "1" | "true" => Some(true),
        _ => None,
    }
}

/// Whether AutoConnect is on for `doc` (ours): **on for a drawing that holds nothing**. The specification reads the box as the file's own
/// switch under the program-wide "Enable AutoConnect", which "is on by default"; no specification says where a file keeps the box or what a
/// file that does not say has, so a drawing that says nothing has it on, and only an off is written.
pub fn autoconnect_on(doc: &Document) -> bool {
    autoconnect_held(doc).unwrap_or(true)
}

/// Sets the AutoConnect box of `doc`: off is written into the drawing's extension data (a namespaced extension, which every format carries: no specification gives the
/// box a place in a VSDX or OpenDocument file), on takes the data out again, so a drawing whose box is on holds nothing of it. -> whether `doc` changed; `Err` (in
/// words) for a drawing whose extension data is of a version this build does not change.
pub(crate) fn set_autoconnect(doc: &mut Document, on: bool) -> Result<bool, &'static str> {
    if autoconnect_on(doc) == on {
        return Ok(false);
    }
    let kept = if on { doc.set_diacraft_child(AUTOCONNECT_CHILD, None) } else { doc.set_diacraft_child(AUTOCONNECT_CHILD, Some(&[("on", "0")])) };
    if kept { Ok(true) } else { Err(AUTOCONNECT_NOT_KEPT) }
}

/// What `doc` holds for the Page Breaks box (View, Show, Page Breaks): **the drawing window's `ShowPageBreaks`** where it holds one (a VSDX file's own value, or
/// one DiaCraft wrote there), else what DiaCraft's own data says ([`diacraft_doc::PAGE_BREAKS_CHILD`], where the box is kept in every format, and where a drawing
/// with no VSDX place for it keeps it still), else `None`.
pub fn page_breaks_held(doc: &Document) -> Option<bool> {
    doc.window_flags().and_then(|flags| flags.page_breaks).or_else(|| doc.page_breaks_in_data())
}

/// Whether the Page Breaks box of `doc` goes into its drawing window: **the drawing came from a VSDX file** (its model holds the package's own rows, not a
/// windows part alone), whose window is the box's place in that format, or **its drawing window holds a value for the box already** (a part a VSDX
/// file gave a drawing saved since as another format, or one a new drawing's VSDX save wrote), which is read first and so is the one to change. Not for a drawing whose
/// file's windows part is held as bytes, which has no place for it. Every other drawing (a new one, an `.odg`, a flat `.fodg`, a `.diacraft` of no VSDX file) keeps the
/// box in DiaCraft's own data: a flat drawing keeps that data and not a windows part.
fn page_breaks_in_window(doc: &Document) -> bool {
    let Some(held) = doc.vsdx.as_deref() else { return false };
    !windows_held_as_bytes(doc) && (!held.holds_windows_alone() || doc.window_flags().is_some_and(|flags| flags.page_breaks.is_some()))
}

/// Whether `doc` shows its page breaks (ours): **off for a drawing that holds nothing**. The specification states no default for the desktop application
/// (the published images vary) and the page breaks of a page that is one sheet are none, so a drawing that says nothing has them off, and only an on is written.
pub fn page_breaks_on(doc: &Document) -> bool {
    page_breaks_held(doc).unwrap_or(false)
}

/// Sets the Page Breaks box of `doc`. **Where the drawing has a VSDX place for it** ([`page_breaks_in_window`]) it is the drawing window's `ShowPageBreaks`, set
/// where the window holds it or put in at its place in the order (a part or a drawing window made as [`set`] makes them), and DiaCraft's own child of it is taken out, so that
/// the box has one place and a VSDX file's DiaCraft data holds nothing the format can say; a file whose settings were not turned keeps its windows part byte for byte. **Elsewhere**
/// it is written into DiaCraft's own extension data, a namespaced one that every format carries, as the AutoConnect box is: on is written, off takes the data out again, so a
/// drawing whose box is off holds nothing of it. -> whether `doc` changed; `Err` (in words) for a drawing whose extension data is of a version this build does not change and that
/// has no window to hold the box.
pub(crate) fn set_page_breaks(doc: &mut Document, on: bool) -> Result<bool, &'static str> {
    if page_breaks_on(doc) == on {
        return Ok(false);
    }
    if page_breaks_in_window(doc) {
        let change = WindowFlags { page_breaks: Some(on), ..WindowFlags::default() };
        // A part that is no `Windows` takes nothing (and nothing of `doc` changed): the box goes into DiaCraft's data below.
        let shown = view_settings(doc);
        if put_in_window(doc, change, shown).is_ok() {
            // `false`: data of a version this build does not change, kept as it is; the window's value is the one read.
            let _ = doc.set_diacraft_child(PAGE_BREAKS_CHILD, None);
            return Ok(true);
        }
    }
    let kept = if on { doc.set_diacraft_child(PAGE_BREAKS_CHILD, Some(&[("on", "1")])) } else { doc.set_diacraft_child(PAGE_BREAKS_CHILD, None) };
    if kept { Ok(true) } else { Err(PAGE_BREAKS_NOT_KEPT) }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/view/tests.rs"]
mod tests;
