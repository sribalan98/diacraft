use diacraft_doc::{RawAttrs, RawElement, RawNode, Rel, VsdxHeld};

use super::*;

fn windows(flags: &[(&str, &str)]) -> Arc<RawElement> {
    let children = flags
        .iter()
        .map(|(name, value)| {
            RawNode::Element(RawElement { name: Arc::from(*name), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(*value))] })
        })
        .collect();
    let window = RawElement { name: Arc::from("Window"), attrs: RawAttrs::from_pairs([("ID", "0"), ("WindowType", "Drawing")]), children };
    Arc::new(RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: vec![RawNode::Element(window)] })
}

fn holding(part: Arc<RawElement>) -> Document {
    let mut doc = Document::new_blank();
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(part), ..VsdxHeld::default() }));
    doc
}

#[test]
fn no_part_shows_a_new_drawings_settings_and_a_part_shows_its_own() {
    assert_eq!(view_settings(&Document::new_blank()), NEW_DRAWING);
    assert_eq!(view_settings(&holding(windows(&[]))), NO_VALUE, "a part whose window holds no value");
    let all = holding(windows(&[("ShowRulers", "0"), ("ShowGrid", "1"), ("ShowGuides", "0"), ("ShowConnectionPoints", "1")]));
    assert_eq!(view_settings(&all), ViewSettings { rulers: false, grid: true, guides: false, connection_points: true });
}

#[test]
fn a_new_drawings_part_shows_what_no_part_shows() {
    let doc = Document::new_blank();
    let made = holding(Arc::new(diacraft_vsdx::new_windows_part(&doc)));
    assert_eq!(view_settings(&made), NEW_DRAWING);
}

#[test]
fn a_value_shown_already_changes_nothing_and_another_is_written() {
    let mut doc = Document::new_blank();
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(true), rulers: Some(true), ..WindowFlags::default() }), Ok(false));
    assert!(doc.vsdx.is_none(), "no part is made for what a new drawing shows");
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(false), ..WindowFlags::default() }), Ok(true));
    assert_eq!(view_settings(&doc), ViewSettings { grid: false, ..NEW_DRAWING });
    assert!(doc.vsdx.as_deref().unwrap().holds_windows_alone(), "the part alone: nothing of a package");
    // A part whose window holds no value shows the grid off: off writes nothing, on writes the flag.
    let mut doc = holding(windows(&[]));
    let before = doc.clone();
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(false), ..WindowFlags::default() }), Ok(false));
    assert_eq!(doc, before);
    assert_eq!(set(&mut doc, &WindowFlags { guides: Some(false), connection_points: Some(true), ..WindowFlags::default() }), Ok(true));
    assert_eq!(view_settings(&doc), ViewSettings { rulers: false, grid: false, guides: false, connection_points: true });
}

/// A part that holds no drawing window (a stencil's window alone, or none) shows a new drawing's settings, and a flag set in it puts a new drawing's drawing window in
/// after the stencil's, so that only the flag set changes what the drawing shows. A drawing with no page, which has no such window to take, gets a window with every flag.
#[test]
fn a_part_with_no_drawing_window_shows_a_new_drawings_and_is_given_its_window_when_a_flag_is_set() {
    let stencil = RawElement {
        name: Arc::from("Windows"),
        attrs: RawAttrs::new(),
        children: vec![RawNode::Element(RawElement {
            name: Arc::from("Window"),
            attrs: RawAttrs::from_pairs([("ID", "0"), ("WindowType", "Stencil")]),
            children: vec![RawNode::Element(RawElement {
                name: Arc::from("ShowRulers"),
                attrs: RawAttrs::new(),
                children: vec![RawNode::Text(Arc::from("0"))],
            })],
        })],
    };
    let mut doc = holding(Arc::new(stencil.clone()));
    assert_eq!(view_settings(&doc), NEW_DRAWING, "a stencil's flag is not the drawing's");
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(true), rulers: Some(true), ..WindowFlags::default() }), Ok(false), "shown already");
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(false), ..WindowFlags::default() }), Ok(true));
    assert_eq!(view_settings(&doc), ViewSettings { grid: false, ..NEW_DRAWING });
    let part = windows_part(&doc).unwrap();
    let windows: Vec<&RawElement> = part
        .children
        .iter()
        .filter_map(|n| match n {
            RawNode::Element(e) => Some(e),
            _ => None,
        })
        .collect();
    assert_eq!(windows.len(), 2, "{part:?}");
    assert_eq!(windows[0].attrs.get("WindowType"), Some("Stencil"));
    let made = windows[1];
    assert_eq!((made.attrs.get("ID"), made.attrs.get("WindowType"), made.attrs.get("ContainerType")), (Some("1"), Some("Drawing"), Some("Page")));
    assert_eq!(made.attrs.get("Page"), doc.pages.iter().next().map(|p| p.id.to_string()).as_deref(), "the first page's, as a new drawing's");
    // A drawing with no page: every flag as it is shown, the one set over them.
    let mut bare = Document::empty();
    bare.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::new(RawElement { children: Vec::new(), ..stencil })), ..VsdxHeld::default() }));
    assert!(bare.pages.is_empty());
    assert_eq!(set(&mut bare, &WindowFlags { rulers: Some(false), ..WindowFlags::default() }), Ok(true));
    assert_eq!(view_settings(&bare), ViewSettings { rulers: false, ..NEW_DRAWING });
    assert_eq!(
        bare.window_flags(),
        Some(WindowFlags { rulers: Some(false), grid: Some(true), page_breaks: None, guides: Some(true), connection_points: Some(false) })
    );
}

#[test]
fn a_part_held_as_bytes_is_refused_in_words() {
    let mut doc = Document::new_blank();
    let rel = Rel {
        source: Arc::from("/visio/document.xml"),
        id: Arc::from("rId2"),
        kind: Arc::from("http://schemas.microsoft.com/visio/2010/relationships/windows"),
        target: Arc::from("windows.xml"),
        external: false,
    };
    doc.vsdx = Some(Arc::new(VsdxHeld { rels: vec![rel], ..VsdxHeld::default() }));
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(false), ..WindowFlags::default() }), Err(HELD_AS_BYTES));
    assert!(HELD_AS_BYTES.contains("windows part") && HELD_AS_BYTES.contains("cannot be kept"));
    // What the drawing shows already is no change, and no refusal.
    assert_eq!(set(&mut doc, &WindowFlags { grid: Some(true), ..WindowFlags::default() }), Ok(false));
}
#[test]
fn a_target_that_holds_the_part_already_is_the_very_target() {
    let part = windows(&[("ShowGrid", "0")]);
    let target = Arc::new(holding(Arc::clone(&part)));
    assert!(Arc::ptr_eq(&carry_windows_part(Arc::clone(&target), Some(part)), &target), "the same part");
    let equal = windows(&[("ShowGrid", "0")]);
    assert!(
        Arc::ptr_eq(&carry_windows_part(Arc::clone(&target), Some(equal)), &target),
        "an equal part is the part: an undo back to the saved drawing is that drawing"
    );
    let none = Arc::new(Document::new_blank());
    assert!(Arc::ptr_eq(&carry_windows_part(Arc::clone(&none), None), &none), "no part on either side");
}

#[test]
fn a_target_with_another_part_is_given_the_part_and_nothing_else_changes() {
    let (old, new) = (windows(&[("ShowGrid", "1")]), windows(&[("ShowGrid", "0")]));
    let target = Arc::new(holding(old));
    let carried = carry_windows_part(Arc::clone(&target), Some(Arc::clone(&new)));
    assert!(!Arc::ptr_eq(&carried, &target));
    assert!(Arc::ptr_eq(windows_part(&carried).unwrap(), &new));
    assert!(!view_settings(&carried).grid);
    let mut back = Document::clone(&carried);
    back.vsdx = target.vsdx.clone();
    assert_eq!(&back, &*target, "only the windows part differs");
    // A target that came from no VSDX file holds the part alone.
    let blank = carry_windows_part(Arc::new(Document::new_blank()), Some(new));
    assert!(blank.vsdx.as_deref().unwrap().holds_windows_alone());
    // The rows of a package are kept when the part is put in.
    let mut held = VsdxHeld::default();
    held.rels.push(Rel {
        source: Arc::from("/visio/document.xml"),
        id: Arc::from("rId2"),
        kind: Arc::from("http://example.test/relationship"),
        target: Arc::from("x.xml"),
        external: false,
    });
    let mut package = Document::new_blank();
    package.vsdx = Some(Arc::new(held));
    let carried = carry_windows_part(Arc::new(package), Some(windows(&[])));
    assert_eq!(carried.vsdx.as_deref().unwrap().rels.len(), 1);
    assert!(!carried.vsdx.as_deref().unwrap().holds_windows_alone());
}

/// A drawing that holds the AutoConnect box turned off, a Snap switch turned off, a strength and the words of `DocumentSettings`.
fn holding_settings() -> Document {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("autoconnect", Some(&[("on", "0")])));
    assert!(doc.set_diacraft_child("snap", Some(&[("snap", "0"), ("glue", "0"), ("strength_grid", "20")])));
    doc.set_snap_words(&SnapWords {
        glue: Some(Arc::from("9")),
        snap: Some(Arc::from("65845")),
        extensions: Some(Arc::from("34")),
        dynamic_grid: Some(Arc::from("0")),
        angles: vec![Arc::from("30")],
    });
    doc
}

#[test]
fn a_target_that_holds_the_settings_already_is_the_very_target() {
    let target = Arc::new(holding_settings());
    let held = HeldSettings::of(&target);
    assert!(Arc::ptr_eq(&carry_settings(Arc::clone(&target), &held), &target), "the same settings");
    // A document of its own that says the same (another prefix on its children, another allocation) is the same too: an undo back to the saved drawing is that drawing.
    let mut other = holding_settings();
    let mut data = other.diacraft.as_deref().cloned().unwrap();
    for child in &mut data.children {
        if let RawNode::Element(el) = child {
            let local = el.name.rsplit_once(':').map_or(&*el.name, |(_, local)| local).to_owned();
            el.name = Arc::from(format!("y:{local}"));
        }
    }
    other.diacraft = Some(Arc::new(data));
    let other = Arc::new(other);
    assert!(Arc::ptr_eq(&carry_settings(Arc::clone(&other), &held), &other), "settings are compared by what they say");
    let none = Arc::new(Document::new_blank());
    assert!(Arc::ptr_eq(&carry_settings(Arc::clone(&none), &HeldSettings::of(&none)), &none), "no settings on either side");
}

#[test]
fn a_target_with_other_settings_is_given_them_and_nothing_else_changes() {
    let held = HeldSettings::of(&holding_settings());
    let plain = Arc::new(Document::new_blank());
    let carried = carry_settings(Arc::clone(&plain), &held);
    assert!(!Arc::ptr_eq(&carried, &plain));
    assert_eq!(carried.diacraft_child("autoconnect").and_then(|c| c.attrs.get("on")), Some("0"));
    assert_eq!(carried.diacraft_child("snap").and_then(|c| c.attrs.get("strength_grid")), Some("20"));
    assert_eq!(carried.snap_words(), holding_settings().snap_words());
    // The settings go the other way too: a target that holds them is given none, and holds no data of DiaCraft's and no words when nothing else is held.
    let target = Arc::new(holding_settings());
    let carried = carry_settings(Arc::clone(&target), &HeldSettings::of(&plain));
    assert!(carried.diacraft.is_none(), "every child is taken out, and the data with them");
    assert_eq!(carried.snap_words(), SnapWords::default());
    let mut back = Document::clone(&carried);
    back.diacraft = target.diacraft.clone();
    back.passthrough = target.passthrough.clone();
    assert_eq!(&back, &*target, "only the settings differ");
    // A child of the data that is not a setting stays where it is.
    let mut other = holding_settings();
    assert!(other.set_diacraft_child("elsewhere", Some(&[("k", "v")])));
    let carried = carry_settings(Arc::new(other), &HeldSettings::of(&plain));
    assert!(
        carried.diacraft_child("elsewhere").is_some() && carried.diacraft_child("snap").is_none() && carried.diacraft_child("autoconnect").is_none()
    );
}

#[test]
fn the_windows_part_is_carried_with_the_rest() {
    let (old, new) = (windows(&[("ShowGrid", "1")]), windows(&[("ShowGrid", "0")]));
    let mut now = holding_settings();
    now.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::clone(&new)), ..VsdxHeld::default() }));
    let target = Arc::new(holding(old));
    let carried = carry_settings(target, &HeldSettings::of(&now));
    assert!(Arc::ptr_eq(windows_part(&carried).unwrap(), &new), "the part");
    assert_eq!(carried.diacraft_child("autoconnect").and_then(|c| c.attrs.get("on")), Some("0"), "and the box");
}

#[test]
fn a_drawing_with_no_part_takes_the_part_away_and_holds_nothing_when_nothing_else_is_held() {
    let alone = Arc::new(holding(windows(&[("ShowGrid", "0")])));
    let carried = carry_windows_part(alone, None);
    assert!(carried.vsdx.is_none(), "a part alone, taken away, leaves the drawing that came from no VSDX file");
    assert_eq!(view_settings(&carried), NEW_DRAWING);
    let mut held = VsdxHeld { windows: Some(windows(&[])), ..VsdxHeld::default() };
    held.props_rest.push((Arc::from("Company"), diacraft_doc::Kept::default()));
    let mut package = Document::new_blank();
    package.vsdx = Some(Arc::new(held));
    let carried = carry_windows_part(Arc::new(package), None);
    assert!(carried.vsdx.as_deref().is_some_and(|held| held.windows.is_none() && held.props_rest.len() == 1), "what else the package holds stays");
}

// ---- the Page Breaks box ----

/// A drawing read from a VSDX package: it holds a row of the package's own (so not a windows part alone), and the windows part `part` if any.
fn from_a_package(part: Option<Arc<RawElement>>) -> Document {
    let rel = Rel {
        source: Arc::from("/visio/document.xml"),
        id: Arc::from("rId1"),
        kind: Arc::from("http://example.test/relationship"),
        target: Arc::from("x.xml"),
        external: false,
    };
    let mut doc = Document::new_blank();
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: part, rels: vec![rel], ..VsdxHeld::default() }));
    doc
}

fn breaks_in_window(doc: &Document) -> Option<bool> {
    doc.window_flags().and_then(|f| f.page_breaks)
}

/// A drawing from a VSDX file keeps the box in its drawing window's `ShowPageBreaks` (read, set in place, put in at its place), never in DiaCraft's data; a drawing with no
/// VSDX place keeps it in DiaCraft's data as before; the window's value is read before the data's.
#[test]
fn the_page_breaks_box_is_the_vsdx_windows_where_there_is_one_and_diacrafts_data_elsewhere() {
    // A VSDX file whose window says the page breaks show.
    let mut doc = from_a_package(Some(windows(&[("ShowGrid", "1"), ("ShowPageBreaks", "1")])));
    assert!(page_breaks_on(&doc) && page_breaks_held(&doc) == Some(true), "the file's own value is read");
    assert_eq!(set_page_breaks(&mut doc, true), Ok(false), "shown already: nothing is written");
    assert_eq!(set_page_breaks(&mut doc, false), Ok(true));
    assert_eq!(breaks_in_window(&doc), Some(false), "set where the window holds it");
    assert!(doc.diacraft.is_none(), "and nothing in DiaCraft's data");
    // A VSDX file whose window holds no value: the flag goes in, and the grid is left as it was.
    let mut doc = from_a_package(Some(windows(&[("ShowGrid", "0")])));
    assert!(!page_breaks_on(&doc));
    assert_eq!(set_page_breaks(&mut doc, true), Ok(true));
    assert_eq!(breaks_in_window(&doc), Some(true));
    assert_eq!(view_settings(&doc), ViewSettings { grid: false, ..NO_VALUE });
    assert!(doc.diacraft.is_none());
    // A VSDX file with no windows part is given one, as a turned grid gives one.
    let mut doc = from_a_package(None);
    assert_eq!(set_page_breaks(&mut doc, true), Ok(true));
    assert_eq!(breaks_in_window(&doc), Some(true));
    assert_eq!(view_settings(&doc), NEW_DRAWING, "the other settings show what they showed");
    // A file saved by the build that kept the box in DiaCraft's data: read from there, and moved into the window at the first turn.
    let mut doc = from_a_package(Some(windows(&[("ShowGrid", "1")])));
    assert!(doc.set_diacraft_child(PAGE_BREAKS_CHILD, Some(&[("on", "1")])));
    assert!(page_breaks_on(&doc), "the data is read where the window holds no value");
    assert_eq!(set_page_breaks(&mut doc, false), Ok(true));
    assert_eq!((breaks_in_window(&doc), doc.page_breaks_in_data()), (Some(false), None), "one place: the window");
    // The window's value is read before the data's.
    assert!(doc.set_diacraft_child(PAGE_BREAKS_CHILD, Some(&[("on", "1")])));
    assert!(!page_breaks_on(&doc), "the window says off");
    // A new drawing, and one whose grid was turned (its windows part alone): DiaCraft's data, as before.
    let mut doc = Document::new_blank();
    assert_eq!(set_page_breaks(&mut doc, true), Ok(true));
    assert_eq!((doc.vsdx.is_none(), doc.page_breaks_in_data()), (true, Some(true)), "no windows part is made for it");
    assert!(set(&mut doc, &WindowFlags { grid: Some(false), ..WindowFlags::default() }).unwrap());
    assert!(page_breaks_on(&doc), "a part made for the grid keeps the box on");
    assert_eq!(set_page_breaks(&mut doc, false), Ok(true));
    assert!(!page_breaks_on(&doc));
    // A part alone whose window holds the box (a VSDX drawing saved as `.odg` and read again): the window is the one to change.
    let mut doc = holding(windows(&[("ShowPageBreaks", "1")]));
    assert_eq!(set_page_breaks(&mut doc, false), Ok(true));
    assert_eq!((breaks_in_window(&doc), doc.page_breaks_in_data()), (Some(false), None));
    // A file whose windows part is held as bytes has no window for it: DiaCraft's data.
    let mut doc = from_a_package(None);
    let held = Arc::make_mut(doc.vsdx.as_mut().unwrap());
    held.rels[0].kind = Arc::from("http://schemas.microsoft.com/visio/2010/relationships/windows");
    assert_eq!(set_page_breaks(&mut doc, true), Ok(true));
    assert_eq!((doc.vsdx.as_deref().unwrap().windows.is_none(), doc.page_breaks_in_data()), (true, Some(true)));
}

/// Undo and redo carry the box in the window as they carry the other settings: a document the history goes to is given the part the drawing holds now.
#[test]
fn the_box_in_the_window_is_carried_across_an_undo() {
    let mut now = from_a_package(Some(windows(&[])));
    let target = Arc::new(now.clone());
    assert_eq!(set_page_breaks(&mut now, true), Ok(true));
    let carried = carry_settings(Arc::clone(&target), &HeldSettings::of(&now));
    assert!(page_breaks_on(&carried) && !page_breaks_on(&target));
}
