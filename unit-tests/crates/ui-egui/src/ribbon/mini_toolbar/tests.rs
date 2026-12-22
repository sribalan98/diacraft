//! The strip's own rules that need no window: where it stands, how its keys move, what its table holds.

use egui::{Rect, Vec2, pos2, vec2};

use super::ends_the_strip;
use super::keys::tab;
use super::place::{EDGE, GAP, Side, kept, place};
use super::strip::{BUTTON, layout};
use crate::ribbon::mini_strip::{self, Band};

const STRIP: Vec2 = vec2(270.0, 60.0);

fn window() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0))
}

/// A right click near the right edge puts the menu left of the pointer, and the strip's right edge stays [`EDGE`] inside the window, its bottom edge [`GAP`] above the menu.
#[test]
fn the_strip_stands_above_the_menu_and_inside_the_window() {
    let menu = Rect::from_min_size(pos2(800.0, 400.0), vec2(190.0, 300.0));
    let at = place(window(), menu, STRIP);
    assert_eq!(at.side, Side::Above);
    assert_eq!(at.strip.y + STRIP.y, menu.top() - GAP);
    assert!(at.strip.x + STRIP.x <= window().right() - EDGE, "{at:?}");
    assert_eq!(at.strip.x, window().right() - EDGE - STRIP.x);
    let strip = Rect::from_min_size(at.strip, STRIP);
    assert!(!strip.intersects(menu));
}

#[test]
fn the_strip_keeps_the_menus_left_edge_when_it_fits() {
    let menu = Rect::from_min_size(pos2(120.0, 400.0), vec2(190.0, 200.0));
    let at = place(window(), menu, STRIP);
    assert_eq!((at.strip.x, at.side), (120.0, Side::Above));
}

/// With too little room above the menu the strip goes below it at the same gap, and with too little room there too the menu moves down with the strip above it.
#[test]
fn the_strip_goes_below_the_menu_where_there_is_no_room_above_and_the_menu_moves_where_there_is_none_below() {
    let short = Rect::from_min_size(pos2(100.0, 20.0), vec2(190.0, 300.0));
    let below = place(window(), short, STRIP);
    assert_eq!(below.side, Side::Below);
    assert_eq!(below.strip.y, short.bottom() + GAP);
    assert!(!Rect::from_min_size(below.strip, STRIP).intersects(short));

    let tall = Rect::from_min_size(pos2(100.0, 20.0), vec2(190.0, 660.0));
    let moved = place(window(), tall, STRIP);
    assert_eq!(moved.side, Side::Moved);
    let top = moved.menu_top.expect("the menu is given a top");
    assert_eq!(moved.strip.y + STRIP.y + GAP, top);
    assert!(!Rect::from_min_size(moved.strip, STRIP).intersects(Rect::from_min_size(pos2(100.0, top), tall.size())));
    // A strip that moved the menu keeps it moved, however the menu's size changes.
    let again = kept(window(), 100.0, top, STRIP);
    assert_eq!((again.strip, again.menu_top, again.side), (moved.strip, Some(top), Side::Moved));
}

#[test]
fn a_menu_or_window_that_is_not_a_plain_rectangle_leaves_the_strip_in_the_corner() {
    let menu = Rect::from_min_size(pos2(f32::NAN, 400.0), vec2(190.0, 200.0));
    assert_eq!(place(window(), menu, STRIP).strip, window().min);
    let ok = Rect::from_min_size(pos2(100.0, 400.0), vec2(190.0, 200.0));
    assert_eq!(place(window(), ok, vec2(f32::INFINITY, 60.0)).strip, window().min);
    assert_eq!(kept(window(), f32::NAN, 90.0, STRIP).strip, window().min);
    // A strip wider than the window stands at its left edge.
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 700.0));
    assert_eq!(place(narrow, ok, STRIP).strip.x, 0.0);
}

/// The table: thirteen controls, the top band, Styles between the bands, the bottom band, with the names the reference shows.
#[test]
fn the_table_holds_the_thirteen_controls_of_the_shape_strip_in_reading_order() {
    assert_eq!(
        mini_strip::shape_strip().iter().map(|place| place.ctl.label).collect::<Vec<_>>(),
        [
            "Drawing Tools",
            "Increase Font Size",
            "Decrease Font Size",
            "Bold",
            "Italic",
            "Format Painter",
            "Change Shape",
            "Styles",
            "Connector",
            "Align Text",
            "Align",
            "Bring to Front",
            "Send to Back",
        ]
    );
    let bands: Vec<Band> = mini_strip::shape_strip().iter().map(|place| place.band).collect();
    assert_eq!(bands.iter().filter(|b| **b == Band::Top).count(), 7);
    assert_eq!(bands.iter().filter(|b| **b == Band::Bottom).count(), 5);
    assert_eq!(bands.iter().filter(|b| **b == Band::Tall).count(), 1);
}

/// Align Text's rows are the ribbon's seven text buttons with a divider after the third.
#[test]
fn align_text_holds_the_ribbons_seven_text_buttons_and_a_divider() {
    let align =
        mini_strip::shape_strip().iter().find(|place| place.ctl.label == "Align Text").map(|place| place.ctl).expect("Align Text is in the strip");
    let rows: Vec<&str> = align.items.iter().map(|row| if row.label.is_empty() { "-" } else { row.id }).collect();
    assert_eq!(rows, ["TextAlignTop", "TextAlignMiddle", "TextAlignBottom", "-", "AlignLeft", "AlignCenter", "AlignRight", "AlignJustify"]);
    assert!(align.items.iter().filter(|row| !row.label.is_empty()).all(|row| row.command == Some("format.text")));
}

/// The strip's Connector has no arrow, Bring to Front and Send to Back are split buttons that run `arrange.order` with the ribbon's two rows in their menus.
#[test]
fn connector_has_no_arrow_and_the_order_buttons_are_split() {
    use crate::ribbon::spec::Kind;
    let find = |id: &str| mini_strip::shape_strip().iter().map(|place| place.ctl).find(|ctl| ctl.id == id).expect("in the strip");
    let connector = find("ConnectorTool");
    assert_eq!((connector.kind, connector.items.len(), connector.command), (Kind::Button, 0, Some("tool.connector")));
    let front = find(mini_strip::BRING_TO_FRONT);
    assert_eq!((front.kind, front.command, front.args), (Kind::Split, Some("arrange.order"), r#"{"to":"front"}"#));
    assert_eq!(front.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Bring to Front", "Bring Forward"]);
    let back = find(mini_strip::SEND_TO_BACK);
    assert_eq!((back.kind, back.args), (Kind::Split, r#"{"to":"back"}"#));
    assert_eq!(back.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Send to Back", "Send Backward"]);
}

/// Two bands of buttons 24 high with 2 between them, Styles at the right as tall as both, and no two controls meet.
#[test]
fn the_layout_has_two_bands_and_styles_as_tall_as_both() {
    let table = mini_strip::shape_strip();
    let lay = layout(table);
    assert_eq!(lay.cells.len(), 13);
    assert_eq!(lay.size.y, 2.0 * BUTTON + 2.0);
    for cell in &lay.cells {
        if cell.tall {
            assert_eq!((cell.rect.top(), cell.rect.height()), (0.0, lay.size.y));
            assert_eq!(cell.rect.right(), lay.size.x);
        } else {
            assert_eq!(cell.rect.height(), BUTTON);
            assert!(cell.rect.top() == 0.0 || cell.rect.top() == BUTTON + 2.0);
        }
    }
    for (n, a) in lay.cells.iter().enumerate() {
        for b in &lay.cells[n + 1..] {
            assert!(!a.rect.intersects(b.rect), "{:?} meets {:?}", table[a.at].ctl.label, table[b.at].ctl.label);
        }
    }
    let band_gap = |top: bool| {
        let row: Vec<&Rect> = lay.cells.iter().filter(|c| !c.tall && (c.rect.top() == 0.0) == top).map(|c| &c.rect).collect();
        row.windows(2).all(|pair| pair[1].left() - pair[0].right() == 2.0)
    };
    assert!(band_gap(true) && band_gap(false));
}

/// Tab runs through the strip in reading order and past its ends.
#[test]
fn tab_runs_in_reading_order_and_past_the_ends() {
    assert_eq!((tab(13, None, false), tab(13, None, true)), (Some(0), Some(12)));
    assert_eq!((tab(13, Some(3), false), tab(13, Some(3), true)), (Some(4), Some(2)));
    assert_eq!((tab(13, Some(12), false), tab(13, Some(0), true), tab(0, None, false)), (None, None, None));
}

/// A drawing tool, Connector, Format Painter, a style and a master of Change Shape end the strip's job; Bold, a size, Align and the order buttons do not.
#[test]
fn the_choices_that_end_the_strips_job_are_the_ones_that_start_a_mode_or_give_a_style() {
    for id in ["tool.rectangle", "tool.connector", "tool.pencil", "format.painter", "format.quickStyle", "format.removeTheme", "arrange.changeShape"]
    {
        assert!(ends_the_strip(id), "{id}");
    }
    for id in ["format.toggle", "format.size", "format.text", "arrange.align", "arrange.order", "format.allowThemes", "clipboard.cut"] {
        assert!(!ends_the_strip(id), "{id}");
    }
}

/// The left parts of the text strip's colour buttons start at red, yellow and blue, and give what was picked last from their own palette.
#[test]
fn the_colour_buttons_start_at_red_yellow_and_blue_and_keep_the_last_pick() {
    let mut picks = super::text::Picks::default();
    assert_eq!([picks.value("color"), picks.value("fill"), picks.value("line")], [Some("#ff0000"), Some("#ffff00"), Some("#0000ff")]);
    assert_eq!(picks.value("stop_color"), None);
    picks.pick("fill", "theme:accent2".to_owned());
    picks.pick("fill", "none".to_owned());
    assert_eq!([picks.value("color"), picks.value("fill"), picks.value("line")], [Some("#ff0000"), Some("none"), Some("#0000ff")]);
}

/// The table: the fifteen controls of the text strip, six in the top band and nine in the bottom, the three colour controls split buttons with their palettes, and the two order buttons
/// running `arrange.order` as the ribbon menu's rows do.
#[test]
fn the_text_strip_holds_fifteen_controls_in_two_bands() {
    use crate::ribbon::spec::Kind;
    let table = mini_strip::text_strip();
    assert_eq!(
        table.iter().map(|place| place.ctl.label).collect::<Vec<_>>(),
        [
            "Font",
            "Font Size",
            "Increase Font Size",
            "Decrease Font Size",
            "Bring Forward",
            "Send Backward",
            "Bold",
            "Italic",
            "Align Left",
            "Center",
            "Align Right",
            "Font Color",
            "Fill",
            "Line",
            "Format Painter",
        ]
    );
    assert_eq!(table.iter().filter(|place| place.band == Band::Top).count(), 6);
    assert_eq!(table.iter().filter(|place| place.band == Band::Bottom).count(), 9);
    for id in ["FontColorGallery", "FillColorGallery", "LineColorGallery"] {
        let ctl = table.iter().map(|place| place.ctl).find(|ctl| ctl.id == id).expect("in the strip");
        assert!(ctl.kind == Kind::Split && ctl.palette.is_some(), "{id}");
    }
    let order: Vec<(&str, &str)> =
        table.iter().map(|place| place.ctl).filter(|ctl| ctl.command == Some("arrange.order")).map(|ctl| (ctl.id, ctl.args)).collect();
    assert_eq!(order, [(mini_strip::BRING_FORWARD, r#"{"to":"forward"}"#), (mini_strip::SEND_BACKWARD, r#"{"to":"backward"}"#)]);
    let lay = layout(table);
    assert_eq!(lay.size.y, 2.0 * BUTTON + 2.0);
    for (n, a) in lay.cells.iter().enumerate() {
        for b in &lay.cells[n + 1..] {
            assert!(!a.rect.intersects(b.rect), "{:?} meets {:?}", table[a.at].ctl.label, table[b.at].ctl.label);
        }
    }
}
