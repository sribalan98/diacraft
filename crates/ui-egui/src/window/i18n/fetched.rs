//! The interface catalog of a window whose program carries none (the web build): asked for when the window shows its language, and English is shown until it is here.
//!
//! The files are the site's, fetched like its other assets. A catalog that cannot be had is said once on the status bar, and the window stays in English.

use diacraft_i18n::{has_rows, provide};
use egui::Context;

use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, Fetch};

impl DiacraftApp {
    /// Before a frame: the catalog of the language the window shows is asked for, and put in place when it is here.
    pub(crate) fn advance_catalog(&mut self, ctx: &Context) {
        let code = self.display_language_code();
        self.fetch_catalog(ctx, code);
    }

    /// Asks the window's host for the catalog of `code` and puts it in place when it has come. A window with no host has none to fetch: the program carries its catalogs.
    pub(crate) fn fetch_catalog(&mut self, ctx: &Context, code: &'static str) {
        if has_rows(code) || !self.has_asset_host() || self.ui.language.unfetched.contains(&code) {
            return;
        }
        let Some(asset) = Asset::catalog(code) else { return };
        let taken = match self.assets.get(ctx, asset) {
            Fetch::Waiting => return,
            Fetch::Failed(words) => Err(words),
            Fetch::Ready(bytes) => {
                std::str::from_utf8(bytes.as_slice()).map_err(|_| "it is not UTF-8 text".to_owned()).and_then(|text| provide(code, text))
            }
        };
        self.assets.taken(asset);
        if let Err(words) = taken {
            log::warn!("the translation of `{code}` could not be had: {words}");
            self.ui.language.unfetched.push(code);
            self.set_notice(&format!("The translation could not be loaded ({words}). DiaCraft shows English."));
            return;
        }
        self.ui.language.seen = None;
        self.resolve_language();
        ctx.request_repaint();
    }
}
