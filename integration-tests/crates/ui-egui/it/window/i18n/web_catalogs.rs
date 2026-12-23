//! The interface catalog of a window whose program carries none (the web build): fetched when the window shows a
//! language, English shown until it has come, and a catalog that cannot be had said once.
//!
//! The catalogs of a test are those of a build with none for German ([`Catalogs::from_owned`] with an empty text), installed for the whole process (nextest runs each
//! test in its own).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use diacraft_i18n::Catalogs;
use diacraft_ui_egui::{Asset, AssetHost, Bytes, DiacraftApp, Fetch};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::support::{Rest, Window, window};

#[derive(Default)]
struct Catalog {
    answers: Mutex<HashMap<Asset, Fetch>>,
    wanted: Mutex<Vec<Asset>>,
}

impl AssetHost for Catalog {
    fn want(&self, _ctx: &Context, asset: Asset) {
        self.wanted.lock().unwrap().push(asset);
    }

    fn state(&self, asset: Asset) -> Fetch {
        self.answers.lock().unwrap().get(&asset).cloned().unwrap_or(Fetch::Waiting)
    }
}

fn german_window(host: &Arc<Catalog>) -> Window {
    diacraft_i18n::install(Catalogs::from_owned("de", ""));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = DiacraftApp::new(session, None).with_asset_host(host.clone()).with_language_override("de");
    window(app, [1280.0, 800.0])
}

fn german() -> Asset {
    Asset::catalog("de").expect("German is offered")
}

fn says(w: &Window, words: &str) -> bool {
    w.query_all_by_label(words).next().is_some()
}

#[test]
fn english_shows_until_the_catalog_has_come_and_its_words_after() {
    let host = Arc::new(Catalog::default());
    let mut w = german_window(&host);
    w.rest();
    assert!(host.wanted.lock().unwrap().contains(&german()), "the window asks for the catalog of the language it shows");
    assert!(says(&w, "Home"), "English until the catalog is here");
    let text = "ribbon\tHome\tStartseite-Test\n";
    host.answers.lock().unwrap().insert(german(), Fetch::Ready(Bytes::Shared(Arc::from(text.as_bytes()))));
    w.step();
    w.rest();
    assert!(says(&w, "Startseite-Test"), "the tab is in the fetched words");
    assert!(!says(&w, "Home"));
    let asked = host.wanted.lock().unwrap().len();
    w.step();
    w.rest();
    assert_eq!(host.wanted.lock().unwrap().len(), asked, "it is not asked for again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_catalog_that_cannot_be_had_leaves_english_and_says_so_once() {
    let host = Arc::new(Catalog::default());
    let mut w = german_window(&host);
    host.answers.lock().unwrap().insert(german(), Fetch::Failed("the translation could not be fetched (the server answered 404)".to_owned()));
    w.step();
    w.rest();
    assert!(says(&w, "Home"));
    assert!(says(
        &w,
        "The translation could not be loaded (the translation could not be fetched (the server answered 404)). DiaCraft shows English."
    ));
    let asked = host.wanted.lock().unwrap().len();
    w.step();
    w.rest();
    assert_eq!(host.wanted.lock().unwrap().len(), asked, "a failed catalog is not asked for again");
    assert_eq!(w.state().ui_panics(), 0);
}
