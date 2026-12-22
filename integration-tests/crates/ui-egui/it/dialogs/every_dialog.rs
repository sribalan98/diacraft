//! Every dialog of the window, when a program puts another drawing in the place of the one it was opened on. The list is the registry of the window's dialogs ([`DIALOGS`]), which
//! `help::help_map` holds every modal to, so a dialog that has no row here fails the test.

use std::sync::Arc;

use diacraft_ui_egui::{DIALOGS, FileHost, Pane, SavePicker};
use egui::{Key, Modifiers};
use serde_json::json;

use crate::dialogs::garden::garden_panel::window_with_repeat_card;
use crate::edit::clipboard::clipboard_shapes::{Shared, blank, key_event, paste, released, send, settle, window as clipboard_window};
use crate::edit::text::editing::{at, drag_tile_to, edit_window, edit_window_with, key};
use crate::edit::text::text_edit::labelled_window;
use crate::features::org::org_families::{right_click, with_chart};
use crate::files::drawio_save_ui::{open_with_the_dialog, save_as, window_with, with_macros};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::files::{fixture, questions, web_page_export};
use crate::help::help_map::open;
use crate::host::clipboard_external::{png, saved_drawing};
use crate::host::file_host::{Memory, Page};
use crate::host::stencil_fetch::{Fake, file, in_the_browser};
use crate::host::stencil_polish::{finish, setup_stencils, setup_window, setup_with_a_table};
use crate::stencils::stencil_wait::frames;
use crate::support::{Rest, TempDir, Window, press, run_command};

/// The dialogs that hold no shape, page, layer or master and whose OK writes nothing into a drawing: they may stay over a new one. With each, its OK or Close button, where it has a
/// named one. The question about unsaved changes is among them: it asks about whatever drawing is in the window when it is answered.
const MAY_STAY: [(&str, Option<&str>); 5] = [
    ("card_unsaved", Some("prompt.save")),
    ("custom_dictionaries", None),
    ("licenses_window", Some("licenses.close")),
    ("options", Some("options.ok")),
    ("splash", None),
];

const ROWS: &[(&str, Opened)] = &[
    ("add_shape_data_set", Opened::AsInTheHelpTest),
    ("array_shapes", Opened::AsInTheHelpTest),
    ("ask_shape_data", Opened::AsInTheHelpTest),
    ("assign_layer", Opened::AsInTheHelpTest),
    ("behavior", Opened::AsInTheHelpTest),
    ("callout_fields", Opened::AsInTheHelpTest),
    ("card_apply_new_graphic", Opened::AsInTheHelpTest),
    ("card_bin", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_bin_copy", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_bin_permanent", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_break_master", Opened::AsInTheHelpTest),
    ("card_changed", Opened::SetUp(the_file_changed_on_the_disk)),
    ("card_clear_recent", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_data_set_name", Opened::AsInTheHelpTest),
    ("card_delete_data_graphic", Opened::AsInTheHelpTest),
    ("rename_data_graphic", Opened::AsInTheHelpTest),
    ("card_delete_data_set", Opened::AsInTheHelpTest),
    ("card_shape_data_protected", Opened::AsInTheHelpTest),
    ("card_loading_stencils", Opened::SetUp(the_setup_waits_for_its_stencils)),
    ("card_macros", Opened::SetUp(a_save_would_leave_the_macros_out)),
    ("card_name", Opened::SetUp(the_page_asks_for_a_file_name)),
    ("card_opening", Opened::Not(NotOpened::OnlyByAChooserOrAFile)),
    ("card_paste_drawing", Opened::SetUp(a_pasted_list_holds_a_drawing)),
    ("card_replace", Opened::SetUp(a_save_would_replace_a_file)),
    ("card_replace_link", Opened::AsInTheHelpTest),
    ("card_refresh_trust", Opened::AsInTheHelpTest),
    ("card_change_source", Opened::AsInTheHelpTest),
    ("card_refresh_error", Opened::AsInTheHelpTest),
    ("card_unsaved", Opened::SetUp(closing_the_drawing_asks_about_it)),
    ("colors", Opened::AsInTheHelpTest),
    ("column_settings", Opened::AsInTheHelpTest),
    ("compare", Opened::AsInTheHelpTest),
    ("configure_refresh", Opened::AsInTheHelpTest),
    ("custom_dictionaries", Opened::AsInTheHelpTest),
    ("custom_properties", Opened::AsInTheHelpTest),
    ("data_graphic_edit", Opened::AsInTheHelpTest),
    ("data_graphic_field", Opened::AsInTheHelpTest),
    ("data_graphic_item", Opened::AsInTheHelpTest),
    ("data_selector", Opened::AsInTheHelpTest),
    ("define_shape_data", Opened::AsInTheHelpTest),
    ("distribute", Opened::AsInTheHelpTest),
    ("field", Opened::AsInTheHelpTest),
    ("find", Opened::AsInTheHelpTest),
    ("fit_curve", Opened::AsInTheHelpTest),
    ("hyperlink_target", Opened::AsInTheHelpTest),
    ("hyperlinks", Opened::AsInTheHelpTest),
    ("language", Opened::AsInTheHelpTest),
    ("layer_properties", Opened::AsInTheHelpTest),
    ("licenses_window", Opened::AsInTheHelpTest),
    ("link_data", Opened::AsInTheHelpTest),
    ("move_shapes", Opened::AsInTheHelpTest),
    ("new_layer", Opened::AsInTheHelpTest),
    ("offset", Opened::AsInTheHelpTest),
    ("options", Opened::AsInTheHelpTest),
    ("org_arrange", Opened::SetUp(a_position_asks_how_its_reports_sit)),
    ("page", Opened::AsInTheHelpTest),
    ("page_setup", Opened::AsInTheHelpTest),
    ("paste_special", Opened::SetUp(paste_special_lists_the_clipboard)),
    ("print_header_footer", Opened::AsInTheHelpTest),
    ("protection", Opened::AsInTheHelpTest),
    ("quick_import", Opened::AsInTheHelpTest),
    ("recovery", Opened::Not(NotOpened::AboutNoDrawing)),
    ("refresh_data", Opened::AsInTheHelpTest),
    ("relayout", Opened::AsInTheHelpTest),
    ("reorder_pages", Opened::AsInTheHelpTest),
    ("repeat_plants", Opened::SetUp(a_plant_is_repeated)),
    ("reports", Opened::AsInTheHelpTest),
    ("routing_spacing", Opened::SetUp(page_setup_opens_its_spacing)),
    ("ruler_grid", Opened::AsInTheHelpTest),
    ("schedule", Opened::SetUp(a_calendar_is_dropped)),
    ("screen_tip", Opened::AsInTheHelpTest),
    ("select_by_type", Opened::AsInTheHelpTest),
    ("select_matching_row", Opened::AsInTheHelpTest),
    ("sheet_formula_card", Opened::SetUp(the_sheet_edits_a_formula)),
    ("sheet_insert_section", Opened::SetUp(the_sheet_offers_sections)),
    ("snap_glue", Opened::AsInTheHelpTest),
    ("source_properties", Opened::AsInTheHelpTest),
    ("spacing", Opened::AsInTheHelpTest),
    ("spelling", Opened::AsInTheHelpTest),
    ("splash", Opened::AsInTheHelpTest),
    ("symbol", Opened::AsInTheHelpTest),
    ("template_setup", Opened::SetUp(a_template_asks_its_questions)),
    ("text", Opened::AsInTheHelpTest),
    ("theme_colours", Opened::AsInTheHelpTest),
    ("types_and_units", Opened::AsInTheHelpTest),
    ("web_page", Opened::SetUp(an_export_asks_about_the_web_page)),
    ("zoom", Opened::AsInTheHelpTest),
];

/// How a row of [`ROWS`] comes to have its dialog on the screen.
enum Opened {
    /// The way the help test opens it (`help::help_map`), by its command.
    AsInTheHelpTest,
    /// A way of its own: a selection, a second dialog, or a state of the window. It runs `check` with the window that shows the dialog.
    SetUp(SetUp),
    /// Not opened here, and why.
    Not(NotOpened),
}

/// Why a dialog is not opened here.
enum NotOpened {
    /// It is about the person, the program or a file on the disk: it holds no shape, page, layer or master, and writes no drawing.
    AboutNoDrawing,
    /// Only a file chooser or a file being read puts it on the screen.
    OnlyByAChooserOrAFile,
}

/// Builds the window that shows a dialog and runs `check` with it, then looks at what else must hold.
type SetUp = fn(&mut dyn FnMut(&mut Window));

fn the_file_changed_on_the_disk(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-changed");
    let (mut w, path) = labelled_window(&dir, |app| app);
    run_command(&mut w, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0}));
    std::fs::write(&path, b"changed by something else since the drawing was opened").unwrap();
    key(&mut w, Key::S, ctrl());
    w.rest();
    check(&mut w);
}

/// The Save dialog of this window answers nothing, so that the question's Save writes no file.
fn closing_the_drawing_asks_about_it(check: &mut dyn FnMut(&mut Window)) {
    let cancelled: SavePicker = Arc::new(|_| None);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_save_picker(cancelled));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::N, ctrl());
    check(&mut w);
}

fn a_save_would_replace_a_file(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-replace");
    std::fs::write(dir.file("plan.vsdx"), b"a file that is already here").unwrap();
    let target = dir.file("plan");
    let (mut w, _) = labelled_window(&dir, |app| app.with_save_picker(questions::save_picker(target)));
    key(&mut w, Key::S, ctrl_shift());
    w.rest();
    check(&mut w);
}

fn a_save_would_leave_the_macros_out(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-macros");
    let source = fixture::write(dir.path(), "in.vsdm", &with_macros());
    let mut w = window_with(vec![source], vec![Some(dir.file("out.drawio"))], &Default::default());
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    check(&mut w);
}

fn the_page_asks_for_a_file_name(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    let host: Arc<dyn FileHost> = Arc::new(Page::default());
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl_shift());
    check(&mut w);
}

/// The setup's Finish waits for the stencils it needs; they arrive after the drawing was replaced, and nothing of the chart is put into it.
fn the_setup_waits_for_its_stencils(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        setup_with_a_table(&mut w, &page);
        finish(&mut w);
        let needed = setup_stencils(&w);
        check(&mut w);
        for id in &needed {
            host.answer(id, file(id));
        }
        frames(&mut w, 6);
        w.rest();
        assert_eq!((undo_steps(&w), w.state().is_dirty()), (0, false), "the chart of the old drawing's setup was put into the new one");
    });
}

fn a_template_asks_its_questions(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        run_command(&mut w, "window.templateDetail", json!({"template": "organization_chart_wizard"}));
        press(&mut w, "backstage.detail.create");
        w.rest();
        check(&mut w);
    });
}

fn a_pasted_list_holds_a_drawing(check: &mut dyn FnMut(&mut Window)) {
    let path = saved_drawing("every-dialog");
    let desk = Shared::default();
    let mut w = clipboard_window(blank(), 1, &desk, false);
    let uri = format!("file://{}\n", path.display()).into_bytes();
    desk.lock().unwrap().other_program_puts(&[("text/uri-list", &uri)]);
    paste(&mut w);
    check(&mut w);
    std::fs::remove_file(&path).unwrap();
}

fn paste_special_lists_the_clipboard(check: &mut dyn FnMut(&mut Window)) {
    let desk = Shared::default();
    let mut w = clipboard_window(blank(), 1, &desk, false);
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[("image/png", &picture)]);
    let chord = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
    send(&mut w, key_event(Key::V, chord, false));
    send(&mut w, released(Key::V, chord));
    settle(&mut w);
    check(&mut w);
}

fn a_position_asks_how_its_reports_sit(check: &mut dyn FnMut(&mut Window)) {
    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, boss).unwrap();
    let on_boss = at(&w, corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    right_click(&mut w, on_boss);
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    check(&mut w);
}

fn a_plant_is_repeated(check: &mut dyn FnMut(&mut Window)) {
    let (mut w, _) = window_with_repeat_card("2 IN");
    check(&mut w);
}

fn page_setup_opens_its_spacing(check: &mut dyn FnMut(&mut Window)) {
    let mut w = open("page_setup", Some("layout-and-routing")).expect("Page Setup opens");
    press(&mut w, "pagesetup.routing.spacing");
    w.rest();
    check(&mut w);
}

fn a_calendar_is_dropped(check: &mut dyn FnMut(&mut Window)) {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "calendar"})).unwrap();
    assert!(w.state_mut().show_stencil("calendar"));
    w.rest();
    drag_tile_to(&mut w, "Month", 5.5, 4.5);
    check(&mut w);
}

/// A window whose sheet of a rectangle is open, with the cell `Width` selected.
fn sheet_of_a_rectangle() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": 1, "page": 1}));
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Width"}));
    w
}

fn the_sheet_edits_a_formula(check: &mut dyn FnMut(&mut Window)) {
    let mut w = sheet_of_a_rectangle();
    run_command(&mut w, "window.sheetEditFormula", json!({}));
    check(&mut w);
}

fn the_sheet_offers_sections(check: &mut dyn FnMut(&mut Window)) {
    let mut w = sheet_of_a_rectangle();
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    check(&mut w);
}

fn an_export_asks_about_the_web_page(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-webpage");
    let mut w = web_page_export::window_with(dir.file("plan.html"), None);
    web_page_export::start_export(&mut w);
    check(&mut w);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Replaces the drawing of the window that shows the dialog `id`, and says in `left` what is wrong afterwards: the dialog is still there, or, where it may stay, its OK wrote into the
/// new drawing.
fn replace_under(id: &str, w: &mut Window, left: &mut Vec<String>) {
    let button = format!("dialog.help.{id}");
    assert!(w.state().element(&button).is_some(), "`{id}` did not open");
    w.state_mut().execute("file.new", &json!({})).unwrap_or_else(|e| panic!("`{id}`: file.new failed: {e}"));
    frames(w, 6);
    if let Some((_, ok)) = MAY_STAY.iter().find(|(may, _)| *may == id) {
        w.rest();
        match ok {
            Some(name) if w.state().element(name).is_some() => press(w, name),
            _ => key(w, Key::Enter, Modifiers::NONE),
        }
        w.rest();
        if (undo_steps(w), w.state().is_dirty()) != (0, false) {
            left.push(format!("`{id}` wrote into the new drawing"));
        }
    } else if w.state().element(&button).is_some() {
        left.push(format!("`{id}` is still on the screen"));
    } else {
        w.rest();
    }
}

#[test]
fn a_new_drawing_closes_every_dialog_that_was_about_the_one_before_it() {
    let mut listed: Vec<&str> = ROWS.iter().map(|(id, _)| *id).collect();
    let mut registry: Vec<&str> = DIALOGS.iter().map(|d| d.id).collect();
    listed.sort_unstable();
    registry.sort_unstable();
    assert_eq!(listed, registry, "a dialog of the registry has no row here, or a row names none: say how it opens, or why it is not opened");
    let mut left = Vec::new();
    for (id, opened) in ROWS {
        match opened {
            Opened::AsInTheHelpTest => {
                let tab = DIALOGS.iter().find(|d| d.id == *id).and_then(|d| d.tabs.first().copied());
                let mut w = open(id, tab).unwrap_or_else(|| panic!("the help test has no way to open `{id}`"));
                replace_under(id, &mut w, &mut left);
            }
            Opened::SetUp(set_up) => set_up(&mut |w| replace_under(id, w, &mut left)),
            Opened::Not(NotOpened::AboutNoDrawing | NotOpened::OnlyByAChooserOrAFile) => {}
        }
    }
    assert!(left.is_empty(), "a new drawing left these:\n{}", left.join("\n"));
}

/// What is on the screen and is no dialog: the box a comment is typed in, the box of a tab whose page is renamed and the pane of a comparison.
#[test]
fn a_new_drawing_closes_the_boxes_and_the_pane_that_are_no_dialog() {
    let mut left = Vec::new();

    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.newComment", json!({}));
    assert!(w.state().element("comments.compose").is_some(), "the box to write a comment is open");
    run_command(&mut w, "file.new", json!({}));
    if w.state().element("comments.compose").is_some() {
        left.push("the box a comment is written in");
    }

    let mut w = edit_window([1280.0, 900.0]);
    let tab = w.state().element("page-tab.1").expect("the page's tab").rect.center();
    right_click(&mut w, tab);
    press(&mut w, "page-menu.Rename");
    w.rest();
    assert!(w.state().element("page-tab.rename").is_some(), "the name is in a box over the tab");
    run_command(&mut w, "file.new", json!({}));
    if w.state().element("page-tab.rename").is_some() {
        left.push("the box of a tab's name");
    }

    let other = saved_drawing("every-compare");
    let mut w = edit_window([1400.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.compareDrawings", json!({"other": other}));
    assert!(w.state().pane_open(Pane::Compare), "the comparison's pane is open");
    run_command(&mut w, "file.new", json!({}));
    if w.state().pane_open(Pane::Compare) {
        left.push("the pane of a comparison");
    }
    std::fs::remove_file(&other).unwrap();

    assert!(left.is_empty(), "a new drawing left these: {left:?}");
}
