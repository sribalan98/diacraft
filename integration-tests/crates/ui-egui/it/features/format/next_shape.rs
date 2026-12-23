//! Formatting with nothing selected from the window: the Font, Paragraph and Shape Styles
//! controls are live in a drawing with nothing selected, show the next shape's formatting, and a press sets what the next shapes drawn take, each press one undo step named after the
//! control. The pointer is given to egui as a person's would be, and what is checked is the document.

use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use diacraft_ui_egui::format::{Mix, Pressed};
use diacraft_ui_egui::ribbon::spec::Press;
use egui::Modifiers;
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window, shape_ids};
use crate::support::{Rest, Window, click, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The controls of the live list.
const LIVE: [&str; 22] = [
    "Font",
    "FontSize",
    "FontSizeIncrease",
    "FontSizeDecrease",
    "Bold",
    "Italic",
    "Underline",
    "Strikethrough",
    "ChangeCaseDialogClassic",
    "FontColorGallery",
    "TextAlignTop",
    "TextAlignMiddle",
    "TextAlignBottom",
    "Bullets",
    "AlignLeft",
    "AlignCenter",
    "AlignRight",
    "AlignJustify",
    "IndentDecreaseWord",
    "IndentIncreaseWord",
    "FillColorGallery",
    "LineColorGallery",
];

fn enabled(w: &Window, control: &str) -> bool {
    w.state().element(&format!("ribbon.Home.{control}")).unwrap_or_else(|| panic!("{control} is not drawn")).enabled
}

fn look(w: &Window, id: u32) -> ShapeLook {
    let doc = w.state().session().document().unwrap();
    look_of(doc, doc.pages.get(0).unwrap().id, &[id]).unwrap().remove(0)
}

/// A click on the control called `name` in the last frame's list, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// With a drawing open and nothing selected, the Font, Paragraph and Shape Styles controls are live, and they show the next shape: the Font Size box 12 points in a new drawing.
#[test]
fn with_nothing_selected_the_font_paragraph_and_shape_styles_controls_are_live_and_show_the_next_shape() {
    let w = edit_window(WIDE);
    assert!(w.state().selection().is_empty());
    for control in LIVE {
        assert!(enabled(&w, control), "{control} is live with nothing selected");
    }
    // What still waits for a shape: Rotate Text, Quick Styles and Effects.
    for control in ["TextRotate90Degrees", "ShapeStylesGallery", "ShapeEffectsMenu"] {
        assert!(!enabled(&w, control), "{control} waits for a shape");
    }
    assert_eq!(w.state().size_mix(), Mix::One(12_000), "the Font Size box shows the next shape's 12 points");
    assert_eq!(w.state().press_state(Press::Bold), Pressed::Off);
    assert_eq!(w.state().ui_panics(), 0);
}

/// F388 and F390 in the window: Bold clicked, the fill Red and 18 points with nothing selected, three undo steps named Bold, Fill Color and Font Size; the rectangle drawn after is red, and
/// its text bold and 18 points.
#[test]
fn bold_red_and_18_pt_with_nothing_selected_are_what_the_rectangle_drawn_after_takes() {
    let mut w = edit_window(WIDE);
    let steps = w.state().session().history().unwrap().undo_len();
    hit(&mut w, "ribbon.Home.Bold");
    assert_eq!(next_undo(&w).as_deref(), Some("Bold"));
    assert_eq!(w.state().press_state(Press::Bold), Pressed::On, "Bold shows what the next shape has");
    run_command(&mut w, "format.shape", json!({"fill": "#FF0000"}));
    assert_eq!(next_undo(&w).as_deref(), Some("Fill Color"));
    run_command(&mut w, "format.text", json!({"size": 18}));
    assert_eq!(next_undo(&w).as_deref(), Some("Font Size"));
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 3);
    assert_eq!(w.state().size_mix(), Mix::One(18_000));
    let next = w.state_mut().execute("document.next_formatting", &json!({})).unwrap();
    assert_eq!(next["formatting"]["fill"], "#ff0000", "{next}");
    assert_eq!(w.state().fill_mix(), Mix::Nothing, "the Fill bar shows the selection only");
    assert!(shape_ids(&w).is_empty(), "no shape exists yet");
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (2.0, 2.0), (5.0, 4.0), Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1);
    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "A"}));
    let got = look(&w, ids[0]);
    assert_eq!((got.fill, got.bold, got.size), (Some(Rgb(255, 0, 0)), true, 18.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Undo takes a press back and the controls show the next shape as it was; a second press of Bold turns it off for the next shapes; Increase Font Size steps from the next shape's size and
/// names its step after itself.
#[test]
fn undo_and_a_second_press_go_back_and_the_size_steps_from_the_next_shape() {
    let mut w = edit_window(WIDE);
    hit(&mut w, "ribbon.Home.Bold");
    assert_eq!(w.state().press_state(Press::Bold), Pressed::On);
    hit(&mut w, "ribbon.Home.Bold");
    assert_eq!(w.state().press_state(Press::Bold), Pressed::Off, "the second press turns it off");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(w.state().press_state(Press::Bold), Pressed::On);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(w.state().press_state(Press::Bold), Pressed::Off, "undo restores the next shape");
    hit(&mut w, "ribbon.Home.FontSizeIncrease");
    assert_eq!(w.state().size_mix(), Mix::One(14_000), "the size after 12 in the list");
    assert_eq!(next_undo(&w).as_deref(), Some("Increase Font Size"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A shape already on the page is not changed by a press with nothing selected, and a shape selected is still what the controls format.
#[test]
fn a_shape_on_the_page_is_unchanged_and_a_selection_is_formatted_as_before() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (2.0, 2.0), (5.0, 4.0), Modifiers::NONE);
    let first = shape_ids(&w)[0];
    run_command(&mut w, "tool.pointer", json!({}));
    let was = look(&w, first);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(w.state().selection().is_empty());
    run_command(&mut w, "format.shape", json!({"fill": "#00FF00"}));
    assert_eq!(look(&w, first), was, "the shape drawn before is as it was");
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    run_command(&mut w, "format.text", json!({"bold": true}));
    let now = look(&w, first);
    assert!(now.bold && now.fill == was.fill, "the selected shape takes Bold, and not the next shape's fill");
    assert_eq!(w.state().ui_panics(), 0);
}
