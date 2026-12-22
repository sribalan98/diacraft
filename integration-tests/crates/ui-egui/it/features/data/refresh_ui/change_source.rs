//! In the browser Change Data Source keeps the file its Data Selector chose until OK or Cancel. The page of
//! the test stands in for the browser: the file it gives is held in the engine's memory, as the browser's is. All values are invented.

use std::sync::Arc;

use base64::Engine as _;
use diacraft_engine::memfs;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use super::{COSTS, SIZE, click_on, refresh};
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, Window, fast_window, run_command};

/// A window with a file host on a drawing whose data set `costs.csv` came from the browser, the set's id, and Configure Refresh open on it.
fn configuring(page: &Arc<Page>) -> (Window, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let bytes = base64::engine::general_purpose::STANDARD.encode(COSTS);
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": "costs.csv", "bytes": bytes, "key": ["ID"]})).unwrap();
    let set = u32::try_from(answer["set"].as_u64().unwrap()).unwrap();
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()).with_file_host(page.clone()), SIZE);
    w.rest();
    run_command(&mut w, "window.configureRefresh", json!({"set": set}));
    (w, set)
}

/// Change Data Source with the file the page gives next: through the warning and the Data Selector to its Finish.
fn change_to(w: &mut Window, page: &Page, name: &str, text: &str) {
    page.will_pick(name, text.as_bytes().to_vec());
    click_on(w, "configure.change_source");
    click_on(w, "change_source.ok");
    click_on(w, "data.selector.browse");
    click_on(w, "data.selector.finish");
    assert!(w.state().window_state()["dataSelector"].is_null(), "the Data Selector closes");
}

fn source_path(w: &mut Window) -> serde_json::Value {
    w.state_mut().execute("data.sets", &json!({})).unwrap()["sets"][0]["source"]["path"].clone()
}

#[test]
fn the_file_change_data_source_chose_is_held_for_ok_and_let_go_after_it() {
    let _memory = Memory::on();
    let page = Page::new();
    let (mut w, _) = configuring(&page);
    change_to(&mut w, &page, "other.csv", "ID,Name,Cost\n1,Ann,99\n");
    assert!(memfs::bytes_held() > 0, "the file stays for OK");
    assert_eq!(refresh(&w)["configure"]["location"], json!("other.csv"), "the browser's file is known by its name");
    assert_eq!(source_path(&mut w), json!("costs.csv"), "the source changes at OK");
    click_on(&mut w, "configure.ok");
    assert!(refresh(&w)["configure"].is_null(), "{}", refresh(&w));
    assert_eq!(source_path(&mut w), json!("other.csv"));
    assert_eq!(memfs::bytes_held(), 0, "OK lets the file go");
}

#[test]
fn cancel_lets_the_file_change_data_source_chose_go() {
    let _memory = Memory::on();
    let page = Page::new();
    let (mut w, _) = configuring(&page);
    change_to(&mut w, &page, "other.csv", "ID,Name,Cost\n1,Ann,99\n");
    assert!(memfs::bytes_held() > 0);
    click_on(&mut w, "configure.cancel");
    assert_eq!(source_path(&mut w), json!("costs.csv"));
    assert_eq!(memfs::bytes_held(), 0, "Cancel lets the file go");
}

#[test]
fn a_second_choice_lets_the_first_file_go() {
    let _memory = Memory::on();
    let page = Page::new();
    let (mut w, _) = configuring(&page);
    let long = "ID,Name,Cost\n1,Ann,99\n2,Bo,5\n3,Cy,6\n";
    let short = "ID,Name,Cost\n1,Ann,1\n";
    change_to(&mut w, &page, "long.csv", long);
    assert_eq!(memfs::bytes_held(), u64::try_from(long.len()).unwrap());
    change_to(&mut w, &page, "short.csv", short);
    assert_eq!(memfs::bytes_held(), u64::try_from(short.len()).unwrap(), "the first file went when the second was chosen");
    click_on(&mut w, "configure.ok");
    assert_eq!(source_path(&mut w), json!("short.csv"));
    assert_eq!(memfs::bytes_held(), 0);
}
