//! Public issue #19 in the window: a drawing whose file lists its background page first opens on its first foreground page, the tabs and "Page N of M" number the
//! foreground pages first and the background page after them, and `document.inspect` lists the pages in that same order. The model keeps the file's order.
//!
//! The fixture is our own, built in code from the structure the issue describes. No file of the issue is used.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, fast_window_with};

/// A box of `fill` with the words `label`, [1, 3] x [1, 2] in paper inches.
fn boxed(id: u32, fill: &str, label: &str) -> String {
    shape(
        id,
        &format!(
            r##"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/>
<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{fill}"/><Cell N="LinePattern" V="1"/>
<Section N="Character"><Row IX="0"><Cell N="Size" V="0.25"/></Row></Section>
<Section N="Geometry" IX="0">
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row>
<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
</Section>
<Text><cp IX="0"/>{label}</Text>"##
        ),
    )
}

/// The pages index lists the background page `Frame` first, then `Main` and `Second`, which both show it: 4 by 3 inch pages.
fn background_then_two() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Frame").attrs(r#" Background="1""#).sheet(sheet).shapes(&boxed(1, "#9DC3E6", "Frame")))
        .page(PageSpec::new(2, "Main").attrs(r#" BackPage="1""#).sheet(sheet).shapes(&boxed(1, "#F4B183", "Main")))
        .page(PageSpec::new(3, "Second").attrs(r#" BackPage="1""#).sheet(sheet).shapes(&boxed(1, "#A9D18E", "Second")))
        .build()
}

/// A session with the fixture open.
fn opened(dir: &TempDir) -> Session {
    let path = dir.path().join("issue19.vsdx");
    std::fs::write(&path, background_then_two()).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    session
}

fn shown_page(w: &Window) -> u64 {
    w.state().window_state()["page"].as_u64().unwrap()
}

#[test]
fn the_tabs_the_status_bar_and_document_inspect_number_the_foreground_pages_first() {
    let dir = TempDir::new("page-numbers");
    let mut w = fast_window(DiacraftApp::new(opened(&dir), None), [1280.0, 720.0]);
    w.rest();
    let names: Vec<String> = w.state().session().document().unwrap().pages.iter().map(|p| p.name.to_string()).collect();
    assert_eq!(names, ["Frame", "Main", "Second"], "the model keeps the file's order");
    // The window opens on page 1, the first foreground page.
    assert_eq!(shown_page(&w), 2);
    w.get_by_label("Page 1 of 3");
    // `document.inspect` lists the pages in the order the tabs number them.
    let inspected = w.state_mut().execute("document.inspect", &json!({})).unwrap();
    let listed: Vec<(u64, bool)> =
        inspected["pages"].as_array().unwrap().iter().map(|p| (p["id"].as_u64().unwrap(), p["background"].as_bool().unwrap())).collect();
    assert_eq!(listed, [(2, false), (3, false), (1, true)], "{inspected}");
    // The tabs (`page-tab.<page id>`), left to right, are the pages of that list, and the N-th tab is page N of 3 in the status bar.
    let mut tabs = elements_named(&w, "page-tab.");
    tabs.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
    let tabs: Vec<String> = tabs.into_iter().map(|(name, ..)| name).collect();
    assert_eq!(tabs, ["page-tab.2", "page-tab.3", "page-tab.1"]);
    for (n, (id, _)) in listed.iter().enumerate() {
        let tab = w.state().element(&format!("page-tab.{id}")).unwrap_or_else(|| panic!("no tab for page {id}")).rect.center();
        click(&mut w, tab);
        w.rest();
        assert_eq!(shown_page(&w), *id, "tab {}", n + 1);
        w.get_by_label(&format!("Page {} of 3", n + 1));
    }
}

/// A picture of the window on page 1 of the fixture, written to the folder `PAGEORDER_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes a picture of the window to PAGEORDER_DUMP, for a person to look at"]
fn a_look_at_the_page_tabs() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let out = std::path::PathBuf::from(std::env::var_os("PAGEORDER_DUMP").expect("PAGEORDER_DUMP names the folder to write to"));
    let dir = TempDir::new("page-numbers-look");
    let textures = Textures::default();
    let app = DiacraftApp::new(opened(&dir), None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, [1280.0, 720.0], textures.clone());
    w.rest();
    save_png(&out.join("page-1-of-3.png"), paint(&w, &textures));
    // The background page `Frame`, whose `ID` is 1, is page 3.
    let tab = w.state().element("page-tab.1").unwrap().rect.center();
    click(&mut w, tab);
    w.rest();
    save_png(&out.join("page-3-of-3.png"), paint(&w, &textures));
}
