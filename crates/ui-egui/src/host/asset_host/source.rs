//! Where the window gets its assets from: its host, or, with none, the program.

use std::sync::Arc;

use egui::Context;

use super::{Asset, AssetHost, EnglishDictionaries, Fetch, embedded};

/// Where the window gets its assets from: its host, or, with none, the program. A copy of the window's own, so that a window can ask for an asset while it holds another part of itself.
#[derive(Clone, Default)]
pub(crate) struct Source(pub(super) Option<Arc<dyn AssetHost>>);

impl Source {
    /// Where `asset` stands: asked of the host when there is one (and asked again every frame the window needs the asset, which costs the host a look at a table), else the program's own
    /// copy where the program carries one.
    pub(crate) fn get(&self, ctx: &Context, asset: Asset) -> Fetch {
        match &self.0 {
            Some(host) => {
                host.want(ctx, asset);
                host.state(asset)
            }
            None => embedded(asset),
        }
    }

    /// Where the English dictionaries come from.
    pub(crate) fn english_dictionaries(&self) -> EnglishDictionaries {
        self.0.as_ref().map_or(EnglishDictionaries::InProgram, |host| host.english_dictionaries())
    }

    /// Where `asset` stands **without asking for it**: the host's answer as it is (an asset nobody has asked for is waiting, and stays so), else the program's own copy. For a window that
    /// would use an asset it has, and that is no reason to fetch it (the splash on a dense screen and the cover, which the web build fetches when the File view first shows it).
    pub(crate) fn peek(&self, asset: Asset) -> Fetch {
        match &self.0 {
            Some(host) => host.state(asset),
            None => embedded(asset),
        }
    }

    /// The window has what it needs from `asset`: the host may let the bytes go.
    pub(crate) fn taken(&self, asset: Asset) {
        if let Some(host) = &self.0 {
            host.release(asset);
        }
    }
}
