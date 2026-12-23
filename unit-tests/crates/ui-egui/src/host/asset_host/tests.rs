use super::*;

impl Asset {
    /// The asset the manifest names `key`, if it names one.
    fn from_key(key: &str) -> Option<Asset> {
        Asset::ALL.into_iter().find(|asset| asset.key() == key)
    }
}

#[test]
fn the_keys_name_the_assets_and_only_them() {
    for asset in Asset::ALL {
        assert_eq!(Asset::from_key(asset.key()), Some(asset));
    }
    assert_eq!(Asset::from_key("hack"), None);
    assert_eq!(Asset::from_key(""), None);
    assert_eq!(Asset::from_key("Splash"), None, "the manifest's keys are exact");
    let keys: Vec<_> = Asset::ALL.iter().map(|a| a.key()).collect();
    let mut wanted = vec![
        "splash",
        "cover",
        "licenses",
        "empty-start",
        "empty-search",
        "empty-quick-shapes",
        "no-stencils",
        "imported-file",
        "help-en",
        "dict-en-us-aff",
        "dict-en-us-dic",
        "dict-en-gb-aff",
        "dict-en-gb-dic",
        "dict-en-ca-aff",
        "dict-en-ca-dic",
        "dict-en-au-aff",
        "dict-en-au-dic",
    ];
    wanted.extend(CATALOG_ASSETS.iter().map(|(_, key)| *key));
    assert_eq!(keys, wanted);
    let mut once = keys.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), keys.len(), "no two assets share a key");
}

#[test]
fn a_catalog_asset_is_found_by_the_code_of_its_language() {
    for (code, _) in CATALOG_ASSETS {
        let asset = Asset::catalog(code).expect("an offered language has a catalog asset");
        assert_eq!(asset.catalog_code(), Some(*code));
    }
    assert_eq!(Asset::catalog("tlh"), None);
    assert_eq!(Asset::Help.catalog_code(), None);
}

#[test]
fn each_limit_is_above_its_file_and_a_picture_limit_is_not_a_text_limit() {
    // The files of the repository, as a build puts them in the site.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (asset, file) in [
        (Asset::Splash, "assets/branding/diacraft-splash.png"),
        (Asset::Cover, "assets/branding/diacraft-cover.png"),
        (Asset::Licenses, "THIRD-PARTY-LICENSES-WEB.txt"),
    ] {
        let size = std::fs::metadata(root.join(file)).expect("the file is in the repository").len();
        assert!(size < asset.limit() as u64, "{file} is {size} bytes, over the {} bytes of its limit", asset.limit());
        assert!(size * 2 > asset.limit() as u64 / 8, "{file}: a limit more than sixteen times the file is no limit");
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_window_with_no_host_has_every_file_from_the_program_and_fetches_no_dictionary_or_catalog() {
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ctx = Context::default();
    for asset in Asset::ALL {
        match app.asset_source().get(&ctx, asset) {
            Fetch::Ready(bytes) => assert!(!bytes.as_slice().is_empty(), "{asset:?}"),
            Fetch::Failed(words) if matches!(asset, Asset::Dictionary(..) | Asset::Catalog(_)) => {
                assert!(words.contains("does not fetch"), "{asset:?}: {words}");
            }
            other => panic!("{asset:?}: {other:?}"),
        }
    }
    assert!(!app.has_asset_host());
}
