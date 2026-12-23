//! Data the web build keeps outside its WebAssembly module.
//!
//! The desktop programs carry their artwork and the licence list inside (`include_bytes!` in `branding.rs` and `licenses.rs`). The web build
//! does not: the module is what a person waits for, and the first frame needs none of it, so they are files of the site beside the app, which
//! the page fetches after the first frame or when they are first needed (`docs/web-app.md`, "Data outside the module"). The window sees all
//! this as an [`AssetHost`] (`DiacraftApp::with_asset_host`), the page's side of it, and the rest of the window is the same code: it asks for
//! an [`Asset`], and the answer is [`Fetch::Waiting`] (a placeholder or a short wait, and the window is woken when the answer has come),
//! [`Fetch::Ready`] or [`Fetch::Failed`] (said in words, and the window works without it). A window with no host (the desktop) takes the
//! asset from the program itself, and one it does not carry is a failure in words. The tests of this flow run on the desktop with a host of
//! their own.

mod bytes;
mod source;

pub use bytes::Bytes;

pub(crate) use source::Source;

use std::sync::Arc;

use diacraft_engine::proof::English;
use diacraft_i18n::CATALOG_ASSETS;
use egui::Context;

use crate::app::DiacraftApp;

/// The assets that are neither a dictionary nor a catalog.
const FILES: [Asset; 9] = [
    Asset::Splash,
    Asset::Cover,
    Asset::Licenses,
    Asset::EmptyStart,
    Asset::EmptySearch,
    Asset::EmptyQuickShapes,
    Asset::NoStencils,
    Asset::ImportedFile,
    Asset::Help,
];

/// The number of assets: the files, two for each English and one for each catalog.
const COUNT: usize = FILES.len() + 2 * English::ALL.len() + CATALOG_ASSETS.len();

/// One piece of data the web build fetches instead of carrying.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Asset {
    /// The splash picture (`branding.rs`): the cover at half its size, in at most 256 colours. The first thing the window shows, so it is asked for at the start.
    Splash,
    /// The cover (`branding.rs`), at its full size: the File view's Home page shows it, so it is asked for when the File view first does.
    Cover,
    /// The third-party licence list (`licenses.rs`), as text: asked for when its window first opens.
    Licenses,
    EmptyStart,
    EmptySearch,
    EmptyQuickShapes,
    NoStencils,
    ImportedFile,
    /// The help topics in English, packed in one file (`help.rs`): asked for when the Help pane first draws. The desktop programs carry the topics themselves.
    Help,
    /// One file of the Hunspell pair of an English (`proof/fetched_dictionaries.rs`): asked for when text in that English is edited. The desktop programs carry the Englishes.
    Dictionary(English, DictionaryFile),
    /// The interface catalog of the language at this place of [`CATALOG_ASSETS`] (`crates/ui-egui/src/window/i18n/fetched.rs`): asked for when the window shows that language. The desktop programs
    /// carry the catalogs.
    Catalog(u8),
}

/// Which file of a Hunspell pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DictionaryFile {
    /// The affix rules (`.aff`).
    Aff,
    /// The words (`.dic`).
    Dic,
}

/// Where the English dictionaries of a window with an [`AssetHost`] come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnglishDictionaries {
    /// The program carries them: nothing is fetched.
    #[default]
    InProgram,
    /// The program carries none and the host fetches them ([`Asset::Dictionary`]).
    Fetched,
    /// The program carries none and the host has none: English is not proofed.
    Unavailable,
}

/// Where an asset stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetch {
    /// Not here yet: the host is getting it and wakes the window (`Context::request_repaint`) when it has.
    Waiting,
    /// Here.
    Ready(Bytes),
    /// It could not be had: the reason, in words for the person, which [`Asset::words`] and the window put in a sentence.
    Failed(String),
}

/// The page's side of the window's assets. Every call returns at once; the answer that needs the network comes later, and the host wakes the window when it has it.
pub trait AssetHost: Send + Sync {
    /// Asks for `asset`: the first call starts getting it, and later calls (every frame the window needs it) change nothing. The host keeps `ctx` to wake the window.
    fn want(&self, ctx: &Context, asset: Asset);

    /// Where `asset` stands. An asset nobody has asked for is [`Fetch::Waiting`].
    fn state(&self, asset: Asset) -> Fetch;

    /// Where the English dictionaries of the window come from. A host of a program that carries them says nothing.
    fn english_dictionaries(&self) -> EnglishDictionaries {
        EnglishDictionaries::InProgram
    }

    /// The window has taken what it needs from `asset` (a picture decoded into a texture, a list broken into rows): the host may let the bytes go. A later [`AssetHost::want`] gets it again.
    fn release(&self, asset: Asset) {
        let _ = asset;
    }
}

impl Asset {
    /// Every asset.
    pub const ALL: [Asset; COUNT] = every_asset();

    /// The asset of the interface catalog of the offered language `code`.
    pub fn catalog(code: &str) -> Option<Asset> {
        let at = CATALOG_ASSETS.iter().position(|(offered, _)| *offered == code)?;
        u8::try_from(at).ok().map(Asset::Catalog)
    }

    /// The name the manifest of the web build gives it (`manifest.json` at the app's root, "assets").
    pub fn key(self) -> &'static str {
        match self {
            Asset::Splash => "splash",
            Asset::Cover => "cover",
            Asset::Licenses => "licenses",
            Asset::EmptyStart => "empty-start",
            Asset::EmptySearch => "empty-search",
            Asset::EmptyQuickShapes => "empty-quick-shapes",
            Asset::NoStencils => "no-stencils",
            Asset::ImportedFile => "imported-file",
            Asset::Help => "help-en",
            Asset::Dictionary(english, file) => dictionary_key(english, file),
            Asset::Catalog(at) => CATALOG_ASSETS.get(usize::from(at)).map_or("catalog", |(_, key)| *key),
        }
    }

    /// The most bytes the window takes for it: a host holds the asset to this as it reads, and refuses one that says it is more. The files are far below it (the cover is the largest, at 2.4 MB);
    /// the limit is for a response that is not the file (an error page, or a stream that does not end).
    pub const fn limit(self) -> usize {
        match self {
            Asset::Splash => 1 << 20,
            Asset::Cover => 8 << 20,
            Asset::Licenses => 2 << 20,
            Asset::EmptyStart | Asset::EmptySearch | Asset::EmptyQuickShapes | Asset::NoStencils | Asset::ImportedFile => 64 << 10,
            // The cap of a language's topics together (`diacraft_help::MAX_BUNDLE_BYTES`).
            Asset::Help => 4 << 20,
            // An affix file is some kilobytes, a word list some hundred: the limits keep a response that is not the file from filling the page.
            Asset::Dictionary(_, DictionaryFile::Aff) => 64 << 10,
            Asset::Dictionary(_, DictionaryFile::Dic) => 4 << 20,
            Asset::Catalog(_) => 512 << 10,
        }
    }

    /// What it is called in the words the window says when it could not be had.
    pub const fn words(self) -> &'static str {
        match self {
            Asset::Splash => "the splash picture",
            Asset::Cover => "the cover picture",
            Asset::Licenses => "the list of third-party licences",
            Asset::EmptyStart | Asset::EmptySearch | Asset::EmptyQuickShapes | Asset::NoStencils | Asset::ImportedFile => "the illustration",
            Asset::Help => "the help",
            Asset::Dictionary(..) => "the English dictionary",
            Asset::Catalog(_) => "the translation",
        }
    }
}

impl DiacraftApp {
    /// Gives the window the page's side of its assets ([`AssetHost`]). With one, the window gets its artwork and the licence list from the host and not from the program: the web build
    /// carries none of them.
    pub fn with_asset_host(mut self, host: Arc<dyn AssetHost>) -> DiacraftApp {
        self.assets = Source(Some(host));
        self.offer_fetched_dictionaries();
        self
    }

    /// Whether the window has a host for its assets.
    pub fn has_asset_host(&self) -> bool {
        self.assets.0.is_some()
    }

    /// Where the window gets its assets from, as a copy.
    pub(crate) fn asset_source(&self) -> Source {
        self.assets.clone()
    }
}

const fn every_asset() -> [Asset; COUNT] {
    let mut all = [Asset::Splash; COUNT];
    let mut at = 0;
    while at < FILES.len() {
        all[at] = FILES[at];
        at += 1;
    }
    let mut english = 0;
    while english < English::ALL.len() {
        all[at] = Asset::Dictionary(English::ALL[english], DictionaryFile::Aff);
        all[at + 1] = Asset::Dictionary(English::ALL[english], DictionaryFile::Dic);
        at += 2;
        english += 1;
    }
    let mut catalog = 0;
    while catalog < CATALOG_ASSETS.len() {
        all[at] = Asset::Catalog(catalog as u8);
        at += 1;
        catalog += 1;
    }
    all
}

const fn dictionary_key(english: English, file: DictionaryFile) -> &'static str {
    match (english, file) {
        (English::UnitedStates, DictionaryFile::Aff) => "dict-en-us-aff",
        (English::UnitedStates, DictionaryFile::Dic) => "dict-en-us-dic",
        (English::Britain, DictionaryFile::Aff) => "dict-en-gb-aff",
        (English::Britain, DictionaryFile::Dic) => "dict-en-gb-dic",
        (English::Canada, DictionaryFile::Aff) => "dict-en-ca-aff",
        (English::Canada, DictionaryFile::Dic) => "dict-en-ca-dic",
        (English::Australia, DictionaryFile::Aff) => "dict-en-au-aff",
        (English::Australia, DictionaryFile::Dic) => "dict-en-au-dic",
    }
}

/// What the program carries of `asset`. **The desktop programs carry all of them. The web build carries none** (`cfg(target_arch = "wasm32")`): a window with no host there says so.
#[cfg(not(target_arch = "wasm32"))]
fn embedded(asset: Asset) -> Fetch {
    match asset {
        Asset::Splash => Fetch::Ready(Bytes::Static(crate::window::branding::SPLASH)),
        Asset::Cover => Fetch::Ready(Bytes::Static(crate::window::branding::COVER)),
        Asset::Licenses => Fetch::Ready(Bytes::Static(crate::window::licenses::TEXT.as_bytes())),
        Asset::EmptyStart => {
            Fetch::Ready(Bytes::Static(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/illustrations/empty-start.png"))))
        }
        Asset::EmptySearch => {
            Fetch::Ready(Bytes::Static(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/illustrations/empty-search.png"))))
        }
        Asset::EmptyQuickShapes => {
            Fetch::Ready(Bytes::Static(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/illustrations/empty-quick-shapes.png"))))
        }
        Asset::NoStencils => {
            Fetch::Ready(Bytes::Static(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/illustrations/no-stencils.png"))))
        }
        Asset::ImportedFile => {
            Fetch::Ready(Bytes::Static(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/illustrations/imported-file.png"))))
        }
        // The desktop's pane reads the topics as the program embedded them; the packed file is made here for what asks for it as the browser would.
        Asset::Help => {
            static PACKED: std::sync::OnceLock<Arc<[u8]>> = std::sync::OnceLock::new();
            let packed = PACKED.get_or_init(|| {
                let topics: Vec<(&str, &str)> =
                    diacraft_help::embedded_topics().iter().map(|(file, text)| (file.strip_suffix(".md").unwrap_or(file), *text)).collect();
                Arc::from(diacraft_help::catalog::pack(&topics).into_bytes())
            });
            Fetch::Ready(Bytes::Shared(packed.clone()))
        }
        // The desktop programs read their Englishes and catalogs where they carry them, and never ask for them as assets.
        Asset::Dictionary(..) | Asset::Catalog(_) => Fetch::Failed(format!("this build does not fetch {}", asset.words())),
    }
}

#[cfg(target_arch = "wasm32")]
fn embedded(asset: Asset) -> Fetch {
    Fetch::Failed(format!("this build does not carry {} and has no way to fetch it", asset.words()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/asset_host/tests.rs"]
mod tests;
