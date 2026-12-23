use egui::Rect;

use crate::ribbon::mini_strip;
use crate::ribbon::mini_toolbar::keys::{Way, step};
use crate::ribbon::mini_toolbar::strip::layout;

/// Left and Right stay in a band (Styles is in both), and Up and Down cross to the nearest control of the other band.
#[test]
fn the_arrow_keys_move_between_neighbours() {
    let lay = layout(mini_strip::shape_strip());
    let rects: Vec<Rect> = lay.cells.iter().map(|c| c.rect).collect();
    let at = |name: &str| mini_strip::shape_strip().iter().position(|p| p.ctl.label == name).expect("in the strip");
    let moves = [
        ("Bold", Way::Right, Some("Italic")),
        ("Bold", Way::Left, Some("Decrease Font Size")),
        ("Drawing Tools", Way::Left, None),
        ("Change Shape", Way::Right, Some("Styles")),
        ("Send to Back", Way::Right, Some("Styles")),
        ("Styles", Way::Left, Some("Change Shape")),
        ("Drawing Tools", Way::Down, Some("Connector")),
        ("Connector", Way::Up, Some("Drawing Tools")),
        ("Styles", Way::Down, None),
    ];
    for (from, way, to) in moves {
        assert_eq!(step(&rects, at(from), way), to.map(at), "{from} {way:?}");
    }
    assert_eq!(step(&rects, 99, Way::Down), None);
}
