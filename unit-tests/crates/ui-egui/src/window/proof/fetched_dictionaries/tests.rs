use std::sync::Arc;

use diacraft_engine::doc::lang;
use diacraft_engine::{Session, proof::English};
use egui::Context;

use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, AssetHost, EnglishDictionaries, Fetch};

/// A host of a build made without the language data.
struct NoData;

/// A host that fetches the Englishes.
struct Fetching;

impl AssetHost for NoData {
    fn want(&self, _ctx: &Context, _asset: Asset) {
        panic!("nothing is to be fetched");
    }

    fn state(&self, _asset: Asset) -> Fetch {
        Fetch::Waiting
    }

    fn english_dictionaries(&self) -> EnglishDictionaries {
        EnglishDictionaries::Unavailable
    }
}

impl AssetHost for Fetching {
    fn want(&self, _ctx: &Context, _asset: Asset) {}

    fn state(&self, _asset: Asset) -> Fetch {
        Fetch::Waiting
    }

    fn english_dictionaries(&self) -> EnglishDictionaries {
        EnglishDictionaries::Fetched
    }
}

fn tags(texts: &[&str]) -> Vec<lang::Tag> {
    texts.iter().map(|text| lang::parse(text).unwrap()).collect()
}

#[test]
fn a_build_without_the_data_says_english_proofing_is_not_available_in_it() {
    let app = DiacraftApp::new(Session::new(), None).with_asset_host(Arc::new(NoData));
    let said = app.dictionary_note(&tags(&["de-DE", "en-GB"]));
    assert_eq!(said.as_deref(), Some("English proofing is not available in this build."));
    assert_eq!(app.dictionary_note(&tags(&["de-DE"])), None, "the words are about English");
    assert!(app.session.wanted_dictionaries().is_empty(), "and no English is promised");
}

#[test]
fn a_window_with_no_host_says_nothing() {
    let app = DiacraftApp::new(Session::new(), None);
    assert_eq!(app.dictionary_note(&tags(&["en-US"])), None);
    assert!(English::of(&tags(&["en-US"])[0]).is_some());
}

#[test]
fn an_english_that_could_not_be_had_is_named_with_the_words_for_why() {
    let mut app = DiacraftApp::new(Session::new(), None).with_asset_host(Arc::new(Fetching));
    let why = "the English dictionary could not be fetched (the server answered 404)";
    app.ui.proof.fetched.failed.push((English::Britain, why.to_owned()));
    let said = app.dictionary_note(&tags(&["de-DE", "en-GB"]));
    assert_eq!(said.as_deref(), Some(format!("English proofing is not available: {why}.").as_str()));
    assert_eq!(app.dictionary_note(&tags(&["en-US"])), None, "another English has a dictionary of its own");
    assert_eq!(app.dictionary_note(&tags(&["de-DE"])), None);
}
