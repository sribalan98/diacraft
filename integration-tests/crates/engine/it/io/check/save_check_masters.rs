//! The check after a save and the masters of the built-in stencils that hold fields, hidden texts and named groups: a copy of each, edited and saved in place, is saved with no difference counted.

use serde_json::json;

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::Dir;

/// Masters of the organization chart, which hold fields and named groups, of the UML classes, which hold hidden texts and named groups, and of the web media wireframes, which hold all three.
const MASTERS: [(&str, &str); 12] = [
    ("orgchart", "orgchart.executive"),
    ("orgchart", "orgchart.position"),
    ("orgchart", "orgchart.title-date"),
    ("uml-class", "uml-class.class"),
    ("uml-class", "uml-class.interface"),
    ("uml-class", "uml-class.enumeration"),
    ("wireframe-web-media", "wireframe-web-media.audio-player"),
    ("wireframe-web-media", "wireframe-web-media.carousel"),
    ("wireframe-web-media", "wireframe-web-media.map"),
    ("wireframe-web-media", "wireframe-web-media.video-player"),
    ("wireframe-web-media", "wireframe-web-media.image"),
    ("wireframe-web-media", "wireframe-web-media.charts"),
];

/// Each copy gets a text of two lines and is moved, a page is added, and the drawing is saved in place: the check of either save finds no difference.
#[test]
fn masters_with_fields_hidden_texts_and_named_groups_are_saved_edited_with_no_difference_counted() {
    for name in ["a.vsdx", "a.odg"] {
        let dir = Dir::new();
        let path = dir.path(name);
        let mut s = pinned();
        run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
        let ids: Vec<_> = MASTERS
            .iter()
            .zip(0..)
            .map(|(&(stencil, master), n): (_, u32)| {
                run(&mut s, "stencil.open", json!({ "id": stencil }));
                let (x, y) = (1.5 + f64::from(n % 4) * 2.0, 1.5 + f64::from(n / 4) * 2.5);
                run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": 1, "x": x, "y": y }))["id"].clone()
            })
            .collect();
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        assert_eq!(named(&saved), Vec::<String>::new(), "{name}: {}", saved["checked"]);

        let mut s = opened(&path);
        for id in &ids {
            run(&mut s, "shape.set_text", json!({ "id": id, "text": "line one\nline two" }));
            run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.25, "dy": 0.25 }));
        }
        run(&mut s, "page.add", json!({}));
        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"]["done"], true, "{name}, edited: {}", saved["checked"]);
        assert_eq!(named(&saved), Vec::<String>::new(), "{name}, edited: {}", saved["checked"]);
    }
}
