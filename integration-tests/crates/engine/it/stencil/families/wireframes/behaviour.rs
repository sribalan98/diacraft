//! What the wireframe masters do: a state chosen from the menu redraws the control in one undo step, a master configured on drop declares the rows
//! its drop asks for and a program's drop asks for nothing, a change of its rows redraws it (the number of tabs, the month of a calendar), and a group of named
//! parts keeps its parts' names and words through `.diacraft`, VSDX and `.odg`.

use diacraft_doc::{CellAddr, Document, Owner, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::actions::{Dialog, drop_dialog};
use diacraft_engine::draw::shown_text_view;
use serde_json::json;

use super::{blank, drop, page, run};
use crate::support::native_common::Dir;

fn shape(doc: &Document, page: u32, id: u32) -> &Shape {
    doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at)).unwrap()
}

/// The name of a member of the group `id`: its own, or the one of the master's member it stands for.
pub(crate) fn member_name(doc: &Document, group: &Shape, member: &Shape) -> String {
    if let Some(name) = member.name.as_deref() {
        return name.to_owned();
    }
    let master = group.master.and_then(|m| doc.master(m));
    let from = member.master_shape.and_then(|own| {
        master.and_then(|m| {
            m.shapes.iter().flat_map(|top| top.children.iter()).find(|c| c.id == own).map(|c| c.name.as_deref().unwrap_or("").to_owned())
        })
    });
    from.unwrap_or_default()
}

/// The member of the group `id` named `name`.
fn member(doc: &Document, page: u32, id: u32, name: &str) -> u32 {
    let group = shape(doc, page, id);
    group.children.iter().find(|m| member_name(doc, group, m) == name).unwrap_or_else(|| panic!("no member {name}")).id
}

/// A cell of a shape (a member too), worked out: its value's text.
fn value(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> String {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    res.resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.and_then(|c| c.value.clone())).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// What the shape shows: its characters with its fields' texts where they stand.
pub(crate) fn text_of(doc: &Document, page: u32, id: u32) -> String {
    let view = shown_text_view(doc, page, id).unwrap();
    let chars: Vec<char> = view.chars.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    for field in &view.fields {
        out.extend(chars.get(at..field.at).unwrap_or_default());
        out.push_str(&field.text);
        at = field.at;
    }
    out.extend(chars.get(at..).unwrap_or_default());
    out
}

#[test]
fn a_state_chosen_from_the_menu_writes_the_cell_redraws_the_control_ticks_the_row_and_is_one_undo_step() {
    let mut s = blank("metric");
    let id = drop(&mut s, "wireframe-web-controls", "wireframe-web-controls.button", 3.0, 3.0);
    let p = page(&s);
    let face = member(s.document().unwrap(), p, id, "Face");
    let fill = CellAddr::direct("FillForegnd");
    let before_fill = value(s.document().unwrap(), p, face, &fill);
    let steps = undo_len(&s);
    let answer = run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "State2" }));
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(undo_len(&s), steps + 1, "one undo step");
    let doc = s.document().unwrap();
    assert_eq!(value(doc, p, id, &user("State")).parse::<f64>().ok(), Some(1.0), "the state cell");
    assert_ne!(value(doc, p, face, &fill), before_fill, "the face is redrawn in the disabled tint");
    let ticked = |row: &str| value(doc, p, id, &CellAddr::in_row("Actions", None, RowKey::name(row), "Checked"));
    assert!(matches!(ticked("State2").as_str(), "1" | "TRUE"), "Disabled is ticked: {}", ticked("State2"));
    assert!(matches!(ticked("State1").as_str(), "0" | "FALSE"), "Active is not: {}", ticked("State1"));
    // The same choice again changes nothing and records nothing.
    let again = run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "State2" }));
    assert_eq!(again["changed"], false, "{again}");
    assert_eq!(undo_len(&s), steps + 1);
    // One undo takes the state back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(value(s.document().unwrap(), p, face, &fill), before_fill);
}

#[test]
fn the_dialog_button_takes_its_type_from_the_menu_and_its_glyph_follows() {
    let mut s = blank("metric");
    let id = drop(&mut s, "ui-dialogs", "ui-dialogs.dialog-button", 3.0, 3.0);
    let p = page(&s);
    // A drop by program asks for nothing and the Type is Close.
    assert_eq!(value(s.document().unwrap(), p, id, &CellAddr::in_row("Property", None, RowKey::name("Type"), "Value")), "Close");
    run(&mut s, "shape.run_action", json!({ "id": id, "page": p, "row": "Row_3" }));
    let doc = s.document().unwrap();
    assert_eq!(value(doc, p, id, &CellAddr::in_row("Property", None, RowKey::name("Type"), "Value")), "Maximize");
    let hidden = |name: &str| {
        let m = member(doc, p, id, name);
        value(doc, p, m, &CellAddr::direct("HideText"))
    };
    assert!(matches!(hidden("Maximize").as_str(), "0" | "FALSE"), "the maximize glyph shows");
    assert!(matches!(hidden("Close").as_str(), "1" | "TRUE"), "the close glyph is hidden");
}

#[test]
fn a_master_configured_on_drop_declares_its_rows_and_a_drop_by_program_asks_for_nothing() {
    for (stencil, master, rows) in [
        ("wireframe-web-controls", "wireframe-web-controls.date-picker", vec!["Month", "Year", "BeginWeekOn", "Date"]),
        ("wireframe-mobile-controls", "wireframe-mobile-controls.time-picker", vec!["Format1"]),
        ("wireframe-web-controls", "wireframe-web-controls.progress-bar", vec!["UserStyle", "ProgressPP"]),
        ("wireframe-web-navigation", "wireframe-web-navigation.tab-bar", vec!["TabCount", "CurrentTab"]),
        ("wireframe-mobile-cards-and-containers", "wireframe-mobile-cards-and-containers.grid", vec!["RowsCount", "ColumnsCount"]),
        ("ui-controls", "ui-controls.calendar", vec!["Month", "Year", "BeginWeekOn", "Language"]),
        ("ui-dialogs", "ui-dialogs.resize-grabber", vec!["Type"]),
    ] {
        let mut s = blank("metric");
        let p = page(&s);
        let answer = run(&mut s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": 3.0, "y": 3.0, "page": p }));
        assert!(answer.get("opens").is_none() && answer.get("dialog").is_none(), "{master}: a program's drop opens nothing: {answer}");
        let id = super::id_of(&answer);
        match drop_dialog(s.document().unwrap(), p, id) {
            Some(Dialog::ShapeData(asked)) => assert_eq!(asked, rows.as_slice(), "{master}"),
            other => panic!("{master}: {other:?}"),
        }
    }
    // The Hyperlink control opens DiaCraft's hyperlink editor on a hand drop.
    let mut s = blank("metric");
    let id = drop(&mut s, "ui-controls", "ui-controls.hyperlink", 3.0, 3.0);
    assert!(matches!(drop_dialog(s.document().unwrap(), page(&s), id), Some(Dialog::Own("hyperlinks"))));
}

#[test]
fn changing_the_date_pickers_rows_redraws_its_date() {
    let mut s = blank("metric");
    let id = drop(&mut s, "wireframe-web-controls", "wireframe-web-controls.date-picker", 3.0, 3.0);
    let p = page(&s);
    let date = member(s.document().unwrap(), p, id, "Date");
    assert_eq!(text_of(s.document().unwrap(), p, date), "November 28, 2026");
    run(
        &mut s,
        "shapedata.set",
        json!({ "id": id, "page": p, "values": [{ "row": "Month", "value": "12-December" }, { "row": "Date", "value": "3" }] }),
    );
    assert_eq!(text_of(s.document().unwrap(), p, date), "December 3, 2026");
}

/// The calendar's column `c` (0 to 6): its day name and its six dates.
fn column(doc: &Document, page: u32, id: u32, c: usize) -> Vec<String> {
    let group = shape(doc, page, id);
    let names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    let m = group.children.iter().find(|m| member_name(doc, group, m) == names[c]).unwrap().id;
    text_of(doc, page, m).split('\n').map(str::to_owned).collect()
}

#[test]
fn ct_v2_a_calendar_of_november_2026_beginning_on_monday_in_english() {
    let mut s = blank("metric");
    let id = drop(&mut s, "ui-controls", "ui-controls.calendar", 4.0, 4.0);
    let p = page(&s);
    run(
        &mut s,
        "shapedata.set",
        json!({ "id": id, "page": p, "values": [{ "row": "Month", "value": "11-November" }, { "row": "Year", "value": "2026" }, { "row": "BeginWeekOn", "value": "Monday" }, { "row": "Language", "value": "English" }] }),
    );
    let doc = s.document().unwrap();
    let monday = column(doc, p, id, 0);
    assert_eq!(monday[0], "Mo");
    // The first of November 2026 is a Sunday: the first week holds it alone, in the last column.
    assert_eq!(monday[1], "");
    assert_eq!(monday[2], "2");
    let sunday = column(doc, p, id, 6);
    assert_eq!(sunday[0], "Su");
    assert_eq!(sunday[1], "1");
    // November has thirty days: Monday the 30th starts the sixth row.
    assert_eq!(monday[6], "30");
    let header = member(doc, p, id, "Header");
    assert_eq!(text_of(doc, p, header), "November 2026");
    // Another language and another first day of the week redraw the names and the grid.
    run(
        &mut s,
        "shapedata.set",
        json!({ "id": id, "page": p, "values": [{ "row": "Language", "value": "Deutsch" }, { "row": "BeginWeekOn", "value": "Sunday" }, { "row": "Month", "value": "02-February" }, { "row": "Year", "value": "2028" }] }),
    );
    let doc = s.document().unwrap();
    assert_eq!(column(doc, p, id, 0)[0], "So");
    assert_eq!(text_of(doc, p, member(doc, p, id, "Header")), "Februar 2028");
    // The 1st of February 2028 is a Tuesday; 2028 is a leap year, so the 29th is there.
    let tuesday = column(doc, p, id, 2);
    assert_eq!(tuesday[1], "1");
    let all: Vec<String> = (0..7).flat_map(|c| column(doc, p, id, c).into_iter().skip(1)).collect();
    assert!(all.iter().any(|d| d == "29") && !all.iter().any(|d| d == "30"), "{all:?}");
}

#[test]
fn changing_the_count_of_tabs_redraws_the_tab_bar_in_one_step() {
    let mut s = blank("metric");
    let id = drop(&mut s, "wireframe-web-navigation", "wireframe-web-navigation.tab-bar", 4.0, 4.0);
    let p = page(&s);
    let shown = |s: &Session| {
        let doc = s.document().unwrap();
        let group = shape(doc, p, id);
        group
            .children
            .iter()
            .filter(|m| member_name(doc, group, m).starts_with("Item "))
            .filter(|m| value(doc, p, m.id, &CellAddr::direct("HideText")) != "1" && value(doc, p, m.id, &CellAddr::direct("HideText")) != "TRUE")
            .count()
    };
    assert_eq!(shown(&s), 5, "five tabs on drop (the Number of Tabs)");
    let steps = undo_len(&s);
    run(&mut s, "shapedata.set", json!({ "id": id, "page": p, "values": [{ "row": "TabCount", "value": "7" }] }));
    assert_eq!(shown(&s), 7);
    assert_eq!(undo_len(&s), steps + 1);
}

/// The names and words of the group's members, in order.
fn parts(doc: &Document, page: u32, id: u32) -> Vec<(String, String)> {
    let group = shape(doc, page, id);
    group.children.iter().map(|m| (member_name(doc, group, m), text_of(doc, page, m.id))).collect()
}

#[test]
fn a_group_of_named_parts_keeps_its_parts_names_and_words_through_diacraft_vsdx_and_odg() {
    for (stencil, master) in [
        ("wireframe-web-containers", "wireframe-web-containers.alert-box"),
        ("wireframe-mobile-cards-and-containers", "wireframe-mobile-cards-and-containers.email-list-item"),
        ("ui-dialogs", "ui-dialogs.dialog-form"),
    ] {
        let mut s = blank("metric");
        let id = drop(&mut s, stencil, master, 4.0, 4.0);
        let p = page(&s);
        let want = parts(s.document().unwrap(), p, id);
        assert!(want.iter().filter(|(_, w)| !w.is_empty()).count() >= 1 && want.iter().all(|(n, _)| !n.is_empty()), "{master}: {want:?}");
        let dir = Dir::new();
        for ext in ["diacraft", "vsdx", "odg"] {
            let path = dir.path(&format!("parts.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            let doc = back.document().unwrap();
            let bp = doc.pages.iter().find(|pg| !pg.background).unwrap();
            let group = bp.shapes.iter().find(|sh| !sh.children.is_empty()).unwrap_or_else(|| panic!("{master}.{ext}: the group came back"));
            let got = parts(doc, bp.id, group.id);
            assert_eq!(got, want, "{master}.{ext}");
        }
    }
}

/// The members of the list `id` in its order, as its `Relationships` cell names them under code 2.
fn list_members(s: &mut Session, page: u32, id: u32) -> Vec<u32> {
    let doc = s.document().unwrap();
    let formula = shape(doc, page, id).sheet.cell("Relationships").and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default();
    let Some(at) = formula.find("DEPENDSON(2,") else { return Vec::new() };
    let rest = &formula[at + "DEPENDSON(2,".len()..];
    let end =
        rest.find(')').map_or(rest.len(), |close| rest[..close].rfind("SheetRef(").map_or(close, |_| rest.find("))").map_or(rest.len(), |e| e + 1)));
    rest[..end].split("Sheet.").skip(1).filter_map(|t| t.split('!').next()?.parse().ok()).collect()
}

#[test]
fn dl_v2_tb_v2_ct_v3_a_dropped_bar_or_list_holds_its_items() {
    for (stencil, master, item, count, words) in [
        ("ui-dialogs", "ui-dialogs.tab-bar", "Upper tab item", 3, Some("Text")),
        ("ui-dialogs", "ui-dialogs.status-bar", "Status bar item", 1, Some("Text")),
        ("ui-toolbars", "ui-toolbars.drop-down-menu", "Menu item", 3, None),
        ("ui-toolbars", "ui-toolbars.menu-bar", "Menu bar item", 3, Some("Menu")),
        ("ui-controls", "ui-controls.list-box", "List box item", 3, Some("Text")),
        ("ui-controls", "ui-controls.tree-control", "Tree control item", 3, Some("Text")),
    ] {
        let mut s = blank("metric");
        let id = drop(&mut s, stencil, master, 4.0, 4.0);
        let p = page(&s);
        let members = list_members(&mut s, p, id);
        assert_eq!(members.len(), count, "{master}: {members:?}");
        let doc = s.document().unwrap();
        for m in &members {
            let item_shape = shape(doc, p, *m);
            let name = item_shape.master.and_then(|k| doc.master(k)).and_then(|k| k.name.clone()).unwrap_or_default();
            assert_eq!(&*name, item, "{master}");
            if let Some(words) = words {
                let holder = super::holder(doc, p, *m);
                assert_eq!(text_of(doc, p, holder), words, "{master}");
            }
        }
        // The drop with its items is one undo step.
        let steps = undo_len(&s);
        run(&mut s, "edit.undo", json!({}));
        assert!(undo_len(&s) < steps);
        assert!(
            s.document().unwrap().pages.iter().all(|pg| pg.shapes.is_empty() || pg.background),
            "{master}: one undo takes the list and its items"
        );
    }
}

#[test]
fn an_accordion_marks_its_first_button_current() {
    let mut s = blank("metric");
    let page = page(&s);
    let id = drop(&mut s, "wireframe-mobile-navigation", "wireframe-mobile-navigation.accordion-2", 2.0, 2.0);
    let doc = s.document().unwrap();
    let first = member(doc, page, id, "Item 1");
    let second = member(doc, page, id, "Item 2");
    let fill = |s: &mut Session, id: u32| run(s, "sheet.evaluate", json!({"id": id, "page": page, "formula": "FillForegnd"}))["value"].clone();
    let current = run(&mut s, "sheet.evaluate", json!({"id": first, "page": page, "formula": "RGB(200,203,212)"}))["value"].clone();
    let plain = run(&mut s, "sheet.evaluate", json!({"id": second, "page": page, "formula": "RGB(240,241,245)"}))["value"].clone();
    assert_eq!(fill(&mut s, first), current, "the first accordion button is current");
    assert_eq!(fill(&mut s, second), plain, "the second is not");
}
