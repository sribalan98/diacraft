use super::*;

const GOOD: &str = r#"{"version":1,"assets":{
        "splash":{"file":"assets/diacraft-splash-0123456789abcdef.png","bytes":210952,"sha256":"0000000000000000000000000000000000000000000000000000000000000001"},
        "cover":{"file":"assets/diacraft-cover-0123456789abcdef.png","bytes":2403101,"sha256":"00000000000000000000000000000000000000000000000000000000000000ff"},
        "licenses":{"file":"assets/third-party-licenses-web-0123456789abcdef.txt","bytes":225292,"sha256":"ABCDEFabcdef0123456789abcdef0123456789abcdef0123456789abcdef0123"}}}"#;

fn entry(table: &Table, asset: Asset) -> &Result<Entry, String> {
    &table.iter().find(|(a, _)| *a == asset).expect("every asset has an answer").1
}

#[test]
fn a_manifest_gives_every_asset_its_file_size_and_digest() {
    let table = parse(GOOD);
    let splash = entry(&table, Asset::Splash).as_ref().expect("an entry");
    assert_eq!(splash.file, "assets/diacraft-splash-0123456789abcdef.png");
    assert_eq!(splash.bytes, 210_952);
    assert_eq!(splash.sha256[31], 1);
    assert!(splash.sha256[..31].iter().all(|b| *b == 0));
    assert_eq!(entry(&table, Asset::Cover).as_ref().map(|e| e.bytes), Ok(2_403_101));
    let licences = entry(&table, Asset::Licenses).as_ref().expect("an entry");
    assert_eq!(licences.sha256[0], 0xab, "either case of hexadecimal");
}

#[test]
fn what_is_not_a_manifest_fails_every_asset_in_words() {
    for text in ["", "not json", "[]", "{}", r#"{"assets":[]}"#, r#"{"assets":null}"#] {
        let table = parse(text);
        for (asset, answer) in &table {
            let why = answer.as_ref().expect_err("no entry from a text that is no manifest");
            assert!(why.contains("manifest"), "{asset:?}: {why}");
        }
    }
    let long = format!("{{\"assets\":{{}},\"pad\":\"{}\"}}", "x".repeat(MAX_MANIFEST_BYTES));
    assert!(parse(&long).iter().all(|(_, e)| e.as_ref().is_err_and(|w| w.contains("longer than"))));
}

#[test]
fn an_asset_the_manifest_leaves_out_fails_alone() {
    let text =
        r#"{"assets":{"splash":{"file":"assets/s-0.png","bytes":5,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}}}"#;
    let table = parse(text);
    assert!(entry(&table, Asset::Splash).is_ok());
    for asset in [Asset::Cover, Asset::Licenses] {
        let why = entry(&table, asset).as_ref().expect_err("left out");
        assert!(why.contains("has no file for") && why.contains(asset.words()), "{why}");
    }
}

#[test]
fn a_catalog_is_read_from_the_manifest_by_its_key() {
    let text = format!(r#"{{"assets":{{"catalog-da":{{"file":"assets/catalog-da-0.tsv","bytes":5,"sha256":"{}"}}}}}}"#, "0".repeat(64));
    let catalog = Asset::catalog("da").expect("Danish is offered");
    assert_eq!(entry(&parse(&text), catalog).as_ref().map(|e| e.file.as_str()), Ok("assets/catalog-da-0.tsv"));
}

#[test]
fn a_name_that_is_not_a_plain_file_of_the_assets_folder_is_refused() {
    for file in [
        "",
        "assets/",
        "assets",
        "/assets/a.png",
        "assets/../app.js",
        "assets/a/b.png",
        "assets/.hidden",
        "assets/a b.png",
        "assets/a?x=1.png",
        "assets/a#b.png",
        "assets\\a.png",
        "https://example.com/assets/a.png",
        "//example.com/assets/a.png",
        "assets/a..png",
        "other/a.png",
        "parts/a.wasm",
    ] {
        assert!(!is_asset_file(file), "{file:?}");
        let text = format!(r#"{{"assets":{{"splash":{{"file":{file:?},"bytes":5,"sha256":"{}"}}}}}}"#, "0".repeat(64));
        assert!(entry(&parse(&text), Asset::Splash).is_err(), "{file:?}");
    }
    assert!(is_asset_file("assets/diacraft-cover-0123456789abcdef.png"));
    assert!(!is_asset_file(&format!("assets/{}", "a".repeat(129))));
}

#[test]
fn a_size_is_positive_and_within_the_limit_of_that_asset() {
    let with = |bytes: &str| format!(r#"{{"assets":{{"splash":{{"file":"assets/s.png","bytes":{bytes},"sha256":"{}"}}}}}}"#, "0".repeat(64));
    assert!(entry(&parse(&with("1")), Asset::Splash).is_ok());
    assert!(entry(&parse(&with(&Asset::Splash.limit().to_string())), Asset::Splash).is_ok());
    for bad in ["0", "-1", &(Asset::Splash.limit() + 1).to_string(), "1.5", "\"5\"", "null", "18446744073709551615", "1e3"] {
        assert!(entry(&parse(&with(bad)), Asset::Splash).is_err(), "{bad}");
    }
}

#[test]
fn a_digest_is_sixty_four_hexadecimal_digits_and_nothing_else() {
    assert_eq!(hex32(&"ab".repeat(32)), Some([0xab; 32]));
    assert_eq!(hex32(&"AB".repeat(32)), Some([0xab; 32]));
    for bad in [
        "",
        &"a".repeat(63),
        &"a".repeat(65),
        &"g".repeat(64),
        &format!("{}é", "a".repeat(62)),
        &format!("+{}", "a".repeat(63)),
        &format!(" {}", "a".repeat(63)),
    ] {
        assert_eq!(hex32(bad), None, "{bad:?}");
    }
}

#[test]
fn the_words_for_a_damaged_download_name_the_asset_and_the_difference() {
    assert_eq!(wrong_length(Asset::Cover, 10, 12), "the cover picture came longer than the manifest says (12 bytes, not 10)");
    assert!(wrong_length(Asset::Splash, 10, 3).contains("shorter"));
    assert!(wrong_digest(Asset::Licenses).contains("the list of third-party licences") && wrong_digest(Asset::Licenses).contains("damaged"));
}
