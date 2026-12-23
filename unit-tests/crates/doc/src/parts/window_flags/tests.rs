use super::*;
use crate::parts::package::VsdxHeld;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn text(t: &str) -> RawNode {
    RawNode::Text(Arc::from(t))
}

fn flag_element(name: &str, value: &str) -> RawNode {
    RawNode::Element(element(name, &[], vec![text(value)]))
}

fn window(attrs: &[(&str, &str)], flags: &[(&str, &str)]) -> RawNode {
    RawNode::Element(element("Window", attrs, flags.iter().map(|(name, value)| flag_element(name, value)).collect()))
}

fn names(window: &RawElement) -> Vec<String> {
    window
        .children
        .iter()
        .filter_map(|n| match n {
            RawNode::Element(e) => Some(e.name.to_string()),
            _ => None,
        })
        .collect()
}

fn first_window(root: &RawElement) -> &RawElement {
    windows(root).next().unwrap()
}

#[test]
fn the_flags_of_the_drawing_window_are_read() {
    let root = element(
        "Windows",
        &[("ClientWidth", "1")],
        vec![window(&[("ID", "0"), ("WindowType", "Drawing")], &[("ShowRulers", "1"), ("ShowGrid", "0")])],
    );
    assert_eq!(
        WindowFlags::of(&root),
        WindowFlags { rulers: Some(true), grid: Some(false), page_breaks: None, guides: None, connection_points: None }
    );
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowGuides", "0")])]);
    assert_eq!(WindowFlags::of(&root).guides, Some(false));
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing"), ("ShowGuides", "1")], &[])]);
    assert_eq!(WindowFlags::of(&root).guides, Some(true), "as an attribute too");
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowConnectionPoints", "1")])]);
    assert_eq!(WindowFlags::of(&root).connection_points, Some(true));
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowGrid", " true\n")])]);
    assert_eq!(WindowFlags::of(&root).grid, Some(true), "blanks around the value do not matter");
}

/// `ShowPageBreaks` is the fifth flag. It is read as a child or an attribute, set where the window holds it, and one the window lacks goes in at its
/// place in the order, after `ShowGrid` and before `ShowGuides`; nothing else of the part changes.
#[test]
fn show_page_breaks_is_read_and_written_as_the_four_are() {
    let drawing = [("ID", "0"), ("WindowType", "Drawing")];
    let child = element("Windows", &[], vec![window(&drawing, &[("ShowGrid", "1"), ("ShowPageBreaks", "1"), ("ShowGuides", "0")])]);
    assert_eq!(WindowFlags::of(&child).page_breaks, Some(true));
    let attribute = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "Drawing"), ("ShowPageBreaks", "0")], &[])]);
    assert_eq!(WindowFlags::of(&attribute).page_breaks, Some(false), "as an attribute too");
    let off = WindowFlags { page_breaks: Some(false), ..WindowFlags::default() };
    // In place: the child's text, the attribute's value.
    let out = off.written(&child).unwrap();
    assert_eq!(names(first_window(&out)), ["ShowGrid", "ShowPageBreaks", "ShowGuides"]);
    assert_eq!(WindowFlags::of(&out), WindowFlags { grid: Some(true), page_breaks: Some(false), guides: Some(false), ..WindowFlags::default() });
    let on = WindowFlags { page_breaks: Some(true), ..WindowFlags::default() };
    let out = on.written(&attribute).unwrap();
    assert_eq!(first_window(&out).attrs.get("ShowPageBreaks"), Some("1"));
    assert!(first_window(&out).children.is_empty(), "no child is added beside the attribute");
    // A value the window holds already writes nothing.
    assert_eq!(on.written(&child), None);
    // A missing one goes between the grid and the guides, whatever else the window holds.
    let lacking = element(
        "Windows",
        &[],
        vec![window(&drawing, &[("StencilGroup", "x"), ("ShowRulers", "1"), ("ShowGrid", "0"), ("ShowGuides", "1"), ("SnapSettings", "65847")])],
    );
    let out = on.written(&lacking).unwrap();
    assert_eq!(names(first_window(&out)), ["StencilGroup", "ShowRulers", "ShowGrid", "ShowPageBreaks", "ShowGuides", "SnapSettings"]);
    let mut back = first_window(&out).clone();
    back.children.retain(|n| !matches!(n, RawNode::Element(e) if &*e.name == "ShowPageBreaks"));
    assert_eq!(&back, first_window(&lacking), "nothing else of the window changed");
    let lacking_all = element("Windows", &[], vec![window(&drawing, &[("ShowRulers", "1"), ("ShowGrid", "1")])]);
    assert_eq!(names(first_window(&on.written(&lacking_all).unwrap())), ["ShowRulers", "ShowGrid", "ShowPageBreaks"]);
    assert!(!on.is_empty() && on.over(&WindowFlags::default()) == on);
    assert_eq!(WindowFlags::default().over(&on).page_breaks, Some(true));
}

/// The drawing window is found among others: no other window stands in for it. A part whose windows are a stencil's, or are marked as no type, holds no
/// settings (read the first window as the drawing's).
#[test]
fn the_drawing_window_is_found_among_others_and_no_other_window_stands_in_for_it() {
    let root = element(
        "Windows",
        &[],
        vec![
            window(&[("ID", "1"), ("WindowType", "Stencil")], &[("ShowGrid", "0")]),
            window(&[("ID", "0"), ("WindowType", "drawing")], &[("ShowGrid", "1")]),
        ],
    );
    assert_eq!(WindowFlags::of(&root).grid, Some(true));
    assert_eq!(WindowFlags::held_by(&root).and_then(|f| f.grid), Some(true));
    let stencil = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "Stencil")], &[("ShowGrid", "1"), ("ShowRulers", "0")])]);
    assert_eq!(WindowFlags::held_by(&stencil), None, "a stencil's window is no drawing window");
    assert_eq!(WindowFlags::of(&stencil), WindowFlags::default());
    let unmarked = element("Windows", &[], vec![window(&[("ID", "0")], &[("ShowGrid", "1"), ("ShowRulers", "0")])]);
    assert_eq!(WindowFlags::held_by(&unmarked), None, "nor is a window marked as no type");
}

/// As amended: a window whose `WindowType` is the number 1, which Learn's enumeration of window types gives a drawing window
/// (`visDrawing`), is a drawing window as the word is; the numbers of the other types (2 a stencil, 3 a sheet) and any other text are not. Flags are read from it and written into it,
/// and no second drawing window is made beside it.
#[test]
fn a_window_of_type_one_is_a_drawing_window_as_the_word_is() {
    let one = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "1")], &[("ShowGrid", "1"), ("ShowRulers", "0")])]);
    assert_eq!(WindowFlags::held_by(&one).map(|f| (f.grid, f.rulers)), Some((Some(true), Some(false))), "its flags are the drawing's");
    let bare = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "1")], &[])]);
    assert_eq!(WindowFlags::held_by(&bare), Some(WindowFlags::default()), "a window of type 1 with no flag holds settings, each with no value");
    // It stands first when a stencil's window comes before it, and the word's window after it is not the one read.
    let both = element(
        "Windows",
        &[],
        vec![
            window(&[("ID", "2"), ("WindowType", "Stencil")], &[("ShowGrid", "0")]),
            window(&[("ID", "0"), ("WindowType", "1")], &[("ShowGrid", "1")]),
            window(&[("ID", "1"), ("WindowType", "Drawing")], &[("ShowGrid", "0")]),
        ],
    );
    assert_eq!(WindowFlags::of(&both).grid, Some(true), "the first drawing window, whichever way it is marked");
    for other in ["2", "3", "0", "11", "-1", "1.0", "one", ""] {
        let root = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", other)], &[("ShowGrid", "1")])]);
        assert_eq!(WindowFlags::held_by(&root), None, "WindowType {other:?} is no drawing window");
    }
    // A flag is written into it, and the part gains no window.
    let written = WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&one).unwrap();
    assert_eq!(windows(&written).count(), 1, "no second drawing window");
    assert_eq!(WindowFlags::of(&written).grid, Some(false));
    assert_eq!(first_window(&written).attrs.get("WindowType"), Some("1"), "the window keeps its type");
    // What it holds already writes nothing.
    assert_eq!(WindowFlags { grid: Some(true), ..WindowFlags::default() }.written(&one), None);
}

#[test]
fn a_prefix_does_not_matter_and_another_root_is_not_the_part() {
    let prefixed =
        element("v:Windows", &[], vec![RawNode::Element(element("v:Window", &[("WindowType", "Drawing")], vec![flag_element("v:ShowGrid", "1")]))]);
    assert_eq!(WindowFlags::of(&prefixed).grid, Some(true));
    let other = element("Settings", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowGrid", "1")])]);
    assert_eq!(WindowFlags::of(&other), WindowFlags::default());
    assert_eq!(WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&other), None, "another root is not written into");
}

#[test]
fn an_empty_part_and_odd_values_give_nothing_and_a_document_says_whether_it_holds_a_part() {
    assert_eq!(WindowFlags::of(&element("Windows", &[], Vec::new())), WindowFlags::default());
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowGrid", "maybe")])]);
    assert_eq!(WindowFlags::of(&root), WindowFlags::default());
    let root = element("Windows", &[], vec![text("text, no window"), RawNode::Comment(Arc::from("a comment"))]);
    assert_eq!(WindowFlags::of(&root), WindowFlags::default());
    assert_eq!(WindowFlags::held_by(&root), None, "a part with no window holds no settings");
    assert_eq!(Document::empty().window_flags(), None, "a drawing from no VSDX file");
    let mut held_nothing = Document::empty();
    held_nothing.vsdx = Some(Arc::new(VsdxHeld::default()));
    assert_eq!(held_nothing.window_flags(), None, "a VSDX file whose windows part is not held as a tree");
    let holding = |part: RawElement| {
        let mut doc = Document::empty();
        doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::new(part)), ..VsdxHeld::default() }));
        doc
    };
    assert_eq!(holding(element("Windows", &[], Vec::new())).window_flags(), None, "a part with no window holds no settings");
    let stencil = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "Stencil")], &[])]);
    assert_eq!(holding(stencil).window_flags(), None, "nor does one with a stencil's window alone");
    let blank = element("Windows", &[], vec![window(&[("ID", "0"), ("WindowType", "Drawing")], &[])]);
    assert_eq!(
        holding(blank).window_flags(),
        Some(WindowFlags::default()),
        "a drawing window that holds no value holds settings, each with no value"
    );
}

/// A flag the window holds is changed where it is, and everything else stays: the other children, the blanks between them, the attributes, the other windows.
#[test]
fn a_flag_is_changed_where_it_is_and_nothing_else_changes() {
    let drawing = RawNode::Element(element(
        "Window",
        &[("ID", "0"), ("WindowType", "Drawing"), ("ShowGuides", "1")],
        vec![text("\n  "), RawNode::Element(element("ShowGrid", &[("x", "y")], vec![text("1")])), text("\n  "), flag_element("SnapSettings", "295")],
    ));
    let root = element("Windows", &[("ClientWidth", "800")], vec![window(&[("ID", "1"), ("WindowType", "Stencil")], &[]), drawing]);
    let wanted = WindowFlags { grid: Some(false), guides: Some(false), ..WindowFlags::default() };
    let out = wanted.written(&root).unwrap();
    assert_eq!(WindowFlags::of(&out), WindowFlags { grid: Some(false), guides: Some(false), ..WindowFlags::default() });
    let RawNode::Element(w) = &out.children[1] else { panic!() };
    assert_eq!(w.attrs.get("ShowGuides"), Some("0"), "the attribute is changed where it is");
    assert_eq!(w.attrs.iter().map(|(n, _)| n).collect::<Vec<_>>(), ["ID", "WindowType", "ShowGuides"]);
    let RawNode::Element(grid) = &w.children[1] else { panic!() };
    assert_eq!((grid.attrs.get("x"), &grid.children[..]), (Some("y"), &[text("0")][..]), "the child keeps its attributes");
    assert_eq!(w.children[0], text("\n  "));
    assert_eq!(w.children[2], text("\n  "));
    assert_eq!(out.children[0], root.children[0], "the stencil window is not touched");
    assert_eq!(out.attrs, root.attrs);
}

#[test]
fn a_value_that_is_there_already_changes_nothing() {
    let root = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("ShowGrid", "true"), ("ShowRulers", "0")])]);
    assert_eq!(WindowFlags { grid: Some(true), rulers: Some(false), ..WindowFlags::default() }.written(&root), None);
    assert_eq!(WindowFlags::default().written(&root), None, "setting nothing changes nothing");
    assert!(WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&root).is_some());
}

/// A flag the window lacks goes in as a child at its place in the order, in the window's prefix.
#[test]
fn a_missing_flag_goes_in_at_its_place() {
    let root = element(
        "v:Windows",
        &[],
        vec![RawNode::Element(element(
            "v:Window",
            &[("WindowType", "Drawing")],
            vec![
                flag_element("v:StencilGroup", "1"),
                flag_element("v:ShowGrid", "1"),
                flag_element("v:GlueSettings", "9"),
                flag_element("v:Other", "x"),
            ],
        ))],
    );
    let all = WindowFlags { rulers: Some(true), grid: Some(true), page_breaks: None, guides: Some(false), connection_points: Some(true) };
    let out = all.written(&root).unwrap();
    assert_eq!(
        names(first_window(&out)),
        ["v:StencilGroup", "v:ShowRulers", "v:ShowGrid", "v:ShowGuides", "v:ShowConnectionPoints", "v:GlueSettings", "v:Other"]
    );
    assert_eq!(WindowFlags::of(&out), all);
    // A window with no child of the list: last. One with only later children: before the first of them.
    let bare = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("Unknown", "1")])]);
    assert_eq!(names(first_window(&WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&bare).unwrap())), ["Unknown", "ShowGrid"]);
    let later = element("Windows", &[], vec![window(&[("WindowType", "Drawing")], &[("SnapSettings", "1"), ("TabSplitterPos", "0.5")])]);
    assert_eq!(
        names(first_window(&WindowFlags { rulers: Some(false), ..WindowFlags::default() }.written(&later).unwrap())),
        ["ShowRulers", "SnapSettings", "TabSplitterPos"]
    );
}

/// A part with no drawing window gains one, holding the flags set and no other (the part held no settings, and no other window stands in, so none is copied).
#[test]
fn a_part_with_no_drawing_window_gains_one() {
    let empty = element("Windows", &[("ClientWidth", "1")], Vec::new());
    let out = WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&empty).unwrap();
    let made = first_window(&out);
    assert_eq!((made.attrs.get("ID"), made.attrs.get("WindowType")), (Some("0"), Some("Drawing")));
    assert_eq!(WindowFlags::of(&out), WindowFlags { grid: Some(false), ..WindowFlags::default() });
    let stencils =
        element("Windows", &[], vec![window(&[("ID", "3"), ("WindowType", "Stencil")], &[("ShowRulers", "1")]), window(&[("ID", "7")], &[])]);
    let out = WindowFlags { grid: Some(true), ..WindowFlags::default() }.written(&stencils).unwrap();
    assert_eq!(out.children.len(), 3, "the stencil windows stay");
    assert_eq!(
        WindowFlags::held_by(&out),
        Some(WindowFlags { grid: Some(true), ..WindowFlags::default() }),
        "the stencil's flag is not the drawing's"
    );
    let RawNode::Element(made) = &out.children[2] else { panic!() };
    assert_eq!(made.attrs.get("ID"), Some("8"));
    // A flag a stencil's window holds is no value of the drawing's: setting it makes the window.
    assert!(WindowFlags { rulers: Some(true), ..WindowFlags::default() }.written(&stencils).is_some());
}

/// The drawing window of another part (a new drawing's) is put after the last window of a part that holds none, with an `ID` of its own and in
/// the part's prefix, and nothing else of the part changes; a part that holds one already, another root and a part to take from that holds none give nothing.
#[test]
fn the_drawing_window_of_another_part_is_put_into_one_that_holds_none() {
    let new = element(
        "Windows",
        &[("xmlns", "urn:x")],
        vec![RawNode::Element(element(
            "Window",
            &[("ID", "0"), ("WindowType", "Drawing"), ("ContainerType", "Page"), ("Page", "1")],
            vec![flag_element("ShowRulers", "1"), flag_element("ShowGrid", "1")],
        ))],
    );
    let stencil = element(
        "v:Windows",
        &[("ClientWidth", "1680")],
        vec![text("\r\n  "), RawNode::Element(element("v:Window", &[("ID", "0"), ("WindowType", "Stencil")], Vec::new())), text("\r\n")],
    );
    let out = with_drawing_window(&stencil, &new).unwrap();
    assert_eq!(out.attrs, stencil.attrs);
    assert_eq!(
        (&out.children[0], &out.children[1], &out.children[3]),
        (&stencil.children[0], &stencil.children[1], &stencil.children[2]),
        "the rest stays where it was"
    );
    let RawNode::Element(made) = &out.children[2] else { panic!("{out:?}") };
    assert_eq!(&*made.name, "v:Window");
    assert_eq!(
        made.attrs.iter().collect::<Vec<_>>(),
        [("ID", "1"), ("WindowType", "Drawing"), ("ContainerType", "Page"), ("Page", "1")],
        "the next ID"
    );
    assert_eq!(names(made), ["v:ShowRulers", "v:ShowGrid"]);
    assert_eq!(WindowFlags::held_by(&out), Some(WindowFlags { rulers: Some(true), grid: Some(true), ..WindowFlags::default() }));
    // An empty part takes it as its one child.
    let empty = element("Windows", &[], Vec::new());
    let out = with_drawing_window(&empty, &new).unwrap();
    assert_eq!((out.children.len(), first_window(&out).attrs.get("ID")), (1, Some("0")));
    // Nothing to do.
    assert_eq!(with_drawing_window(&new, &new), None, "a part that holds a drawing window already");
    assert_eq!(with_drawing_window(&element("Settings", &[], Vec::new()), &new), None, "another root");
    assert_eq!(with_drawing_window(&empty, &stencil), None, "a part to take from that holds none");
}

#[test]
fn a_new_window_id_never_wraps() {
    let full = element("Windows", &[], vec![window(&[("ID", "4294967295")], &[]), window(&[("ID", "0")], &[])]);
    assert_eq!(next_id(&full), "1");
    let odd = element("Windows", &[], vec![window(&[("ID", "x")], &[])]);
    assert_eq!(next_id(&odd), "0");
}

#[test]
fn the_prefix_of_a_name() {
    assert_eq!(prefix_of("v:Window"), "v:");
    assert_eq!(prefix_of("Window"), "");
    assert_eq!(prefix_of("a:b:Window"), "a:b:");
}
