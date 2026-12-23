use super::images::{image, png, scene};
use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};

/// The kinds of element of a scene that become something of their own in a drawing.
const KINDS: [&str; 22] = [
    "rectangle",
    "rounded rectangle",
    "ellipse",
    "wedge",
    "diamond",
    "line",
    "filled outline",
    "stroke",
    "dot",
    "text",
    "long text",
    "link",
    "locked",
    "sticky note",
    "embeddable",
    "image",
    "unavailable image",
    "frame",
    "group",
    "bound arrow",
    "label",
    "arrow label",
];

/// One element of the kind, or the few that make one case of it (a connector and what it holds to), at a place of its own.
fn of_kind(kind: &str, i: usize) -> Vec<Value> {
    let (x, y) = ((i % 8) as f64 * 200., (i / 8) as f64 * 200.);
    let id = format!("e{i}");
    let mut e = rect(&id, x, y, 96., 96.);
    e["seed"] = json!(i + 1);
    let other = |kind: &str| {
        let mut o = rect(&format!("o{i}"), x, y, 48., 24.);
        o["type"] = json!(kind);
        o["seed"] = json!(i + 1);
        o
    };
    let path = json!([[0, 0], [48, 96], [96, 0]]);
    match kind {
        "rounded rectangle" => e["roundness"] = json!({"type": 3}),
        "ellipse" | "diamond" | "embeddable" => e["type"] = json!(kind),
        "wedge" => (e["type"], e["arc"]) = (json!("ellipse"), json!({"start": 0.3, "sweep": 5.0})),
        "line" => (e["type"], e["points"]) = (json!("line"), path),
        "filled outline" => {
            (e["type"], e["points"], e["backgroundColor"]) = (json!("line"), json!([[0, 0], [48, 96], [96, 0], [0, 0]]), json!("#a5d8ff"));
        }
        "stroke" => (e["type"], e["points"], e["pressures"]) = (json!("freedraw"), path, json!([0.5, 0.5, 0.5])),
        "dot" => (e["type"], e["points"]) = (json!("freedraw"), json!([[0, 0]])),
        "text" => (e["type"], e["text"]) = (json!("text"), json!("Some words\nof two lines")),
        "long text" => (e["type"], e["text"]) = (json!("text"), json!("a word ".repeat(400))),
        "link" => e["link"] = json!("https://example.org/a/path/long/enough/to/count"),
        "locked" => e["locked"] = json!(true),
        "sticky note" => e["type"] = json!("stickynote"),
        "image" => e = image(&id, "pic"),
        "unavailable image" => e = image(&id, "none"),
        "frame" => {
            e["type"] = json!("frame");
            let mut member = other("rectangle");
            member["frameId"] = json!(id);
            return vec![e, member];
        }
        "group" => {
            let mut member = other("rectangle");
            (e["groupIds"], member["groupIds"]) = (json!([format!("g{i}")]), json!([format!("g{i}")]));
            return vec![e, member];
        }
        "bound arrow" => {
            let mut arrow = other("arrow");
            (arrow["points"], arrow["startBinding"]) = (path, json!({"elementId": id, "fixedPoint": [0.5, 0.5], "mode": "inside"}));
            return vec![e, arrow];
        }
        "label" => {
            let mut label = other("text");
            (label["containerId"], label["text"]) = (json!(id), json!("Label"));
            e["boundElements"] = json!([{"id": format!("o{i}"), "type": "text"}]);
            return vec![e, label];
        }
        "arrow label" => {
            (e["type"], e["points"], e["boundElements"]) = (json!("arrow"), path, json!([{"id": format!("o{i}"), "type": "text"}]));
            let mut label = other("text");
            (label["containerId"], label["text"], label["labelPosition"]) = (json!(id), json!("Label"), json!(0.5));
            return vec![e, label];
        }
        _ => {}
    }
    vec![e]
}

/// What a page of `elements` is charged for its model, and what the drawing made from it holds.
fn price_and_held(elements: &[Value], background: &str) -> (u64, u64) {
    let mut bytes: Value = serde_json::from_slice(&scene(elements, &png(), "image/png")).unwrap();
    bytes["appState"] = json!({"viewBackgroundColor": background});
    let r = read(&serde_json::to_vec(&bytes).unwrap(), &Limits::default()).unwrap();
    (r.report.work.model_bytes, diacraft_sheetxml::model::held_bytes_of([&r.doc], u64::MAX))
}

/// What the reader is charged for each kind of element is never less than what the drawing holds of it: counted by the difference of two pages that differ only in how many there are.
#[test]
fn each_kind_of_element_is_priced_above_what_the_drawing_holds() {
    for kind in KINDS {
        let page = |count: usize| price_and_held(&(0..count).flat_map(|i| of_kind(kind, i)).collect::<Vec<_>>(), "#ffffff");
        let ((few_price, few_held), (more_price, more_held)) = (page(16), page(64));
        let (price, held) = (more_price - few_price, more_held - few_held);
        println!("{kind}: price {}, held {}", price / 48, held / 48);
        assert!(price >= held, "{kind}: price {} held {}", price / 48, held / 48);
    }
}

/// The page behind a drawing that is not white is priced above what it holds.
#[test]
fn a_background_is_priced_above_what_the_drawing_holds() {
    let elements = of_kind("rectangle", 0);
    let ((white_price, white_held), (price, held)) = (price_and_held(&elements, "#ffffff"), price_and_held(&elements, "#a5d8ff"));
    println!("background: price {}, held {}", price - white_price, held - white_held);
    assert!(price - white_price >= held - white_held);
}
#[test]
fn retained_price_covers_strings_maps_points_and_formulas() {
    for count in [1, 32, 256] {
        let mut elements = Vec::new();
        for i in 0..count {
            let mut e = rect(&format!("e{i}"), i as f64, 0., 96., 96.);
            e["type"] = json!(if i % 2 == 0 { "text" } else { "freedraw" });
            e["text"] = json!("λ\n\\\" é".repeat(128));
            e["points"] = json!([[0, 0], [48, 96], [96, 0]]);
            e["groupIds"] = json!(["shared"]);
            elements.push(e);
        }
        let bytes = encoded(&elements);
        let r = read(&bytes, &Limits::default()).unwrap();
        let actual = diacraft_sheetxml::model::held_bytes_of([&r.doc], u64::MAX);
        assert!(r.report.work.model_bytes >= actual, "price {} actual {actual}", r.report.work.model_bytes);
        assert!(r.report.work.peak_live_bytes >= r.report.work.model_bytes + bytes.len() as u64);
    }
}
#[test]
#[cfg(unix)]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn constrained_child_refuses_before_large_pixel_allocation() {
    const FLAG: &str = "DIACRAFT_SCENE_MEMORY_CHILD";
    if std::env::var_os(FLAG).is_some() {
        super::image_memory::huge_declared_pixels_refused_before_decode();
        return;
    }
    let executable = std::env::current_exe().unwrap();
    let result = std::process::Command::new("sh")
        .args([
            "-c",
            "ulimit -v 300000 && exec \"$1\" --exact memory::constrained_child_refuses_before_large_pixel_allocation --nocapture",
            "scene-memory",
        ])
        .arg(executable)
        .env(FLAG, "1")
        .output()
        .unwrap();
    let ran = String::from_utf8_lossy(&result.stdout).contains("1 passed");
    assert!(result.status.success() && ran, "{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
}
