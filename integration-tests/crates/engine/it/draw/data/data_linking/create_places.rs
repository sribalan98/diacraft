//! Where the shapes made from rows go on a page that grows under them (Auto Size): each stays a step right of and below the one before,
//! as the page was when the rows were dropped, and the page grows once for all of them.

use diacraft_doc::data_sets::ColumnType;
use diacraft_engine::Session;
use serde_json::json;

use super::{ids_of, import, number};
use crate::run;

/// Forty rows dropped on a portrait A4 page with Auto Size on run past its lower and right edges.
#[test]
fn rows_dropped_past_the_edge_of_a_growing_page_stay_one_step_apart() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.size", json!({"preset": "a4"}));
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    run(&mut s, "page.auto_size", json!({"on": true}));
    let rows = vec![["a"]; 40];
    let rows: Vec<&[&str]> = rows.iter().map(|r| &r[..]).collect();
    let set = import(&mut s, "many", &[("Key", ColumnType::String)], &rows);
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    let named: Vec<u32> = (1..=40).collect();
    let ids = ids_of(&run(&mut s, "data.create_shapes", json!({"set": set, "rows": named, "at": {"x": 2.0, "y": 6.0}})));
    let step = 0.03 * 297.0 / 25.4;
    for pair in ids.windows(2) {
        let right = number(&s, pair[1], "PinX") - number(&s, pair[0], "PinX");
        let down = number(&s, pair[0], "PinY") - number(&s, pair[1], "PinY");
        assert!((right - step).abs() < 1e-9 && (down - step).abs() < 1e-9, "shape {} is {right} right of and {down} below the one before", pair[1]);
    }
    let setup = run(&mut s, "page.setup", json!({}));
    let (width, height) = (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap());
    let last = ids[39];
    let bottom = number(&s, last, "PinY") - number(&s, last, "Height") / 2.0;
    let right = number(&s, last, "PinX") + number(&s, last, "Width") / 2.0;
    assert!(bottom >= 0.0 && right <= width, "the last shape ends at {right}, {bottom} on a page {width} wide");
    // One sheet more below and two more beside: a page that grew under each drop is many times this.
    assert!(height < 24.0 && width < 26.0, "the page is {width} by {height}");
}
