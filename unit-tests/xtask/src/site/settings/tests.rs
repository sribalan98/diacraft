use super::{DOWNLOADS, Settings, app_override, apply, direct_address, download_folder, load, release};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en"><head>
<title>Drawing</title><meta name="description" content="A drawing." />
<link rel="canonical" href="old" /><meta property="og:url" content="old" />
<meta property="og:title" content="Drawing" /><meta property="og:description" content="A drawing." />
<meta property="og:image" content="old" />
</head><body>
<a data-repo="" href="old" class="link">Source</a><a data-repo="/issues" href="old">Issues</a>
<a data-app="" href="old" class="btn">Open DiaCraft in your browser</a><div class="frame-address" data-app-host="">old</div>
<a data-repo="/releases/download" href="old" data-download="linux-x86_64-appimage" data-asset="" class="button">Linux</a>
<a data-repo="/releases/download" href="old" data-download="windows-arm64-msi" data-asset="stale" class="button">Windows</a>
<a data-repo="/releases/download" href="old" data-download="macos-arm64-dmg" data-asset="" class="button">macOS</a>
</body></html>"#;

/// The version of the workspace the settings are for.
const VERSION: &str = "0.2.0";

struct Site(PathBuf);

impl Site {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("diacraft-site-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// The `assets` of a `site.json`: each download's setting is `asset(id)`.
fn assets_json(asset: impl Fn(&str) -> String) -> String {
    let entries: Vec<String> = DOWNLOADS.iter().map(|id| format!(r#""{id}":"{}""#, asset(id))).collect();
    format!(r#""assets":{{{}}}"#, entries.join(","))
}

/// Every download has a setting of its own, `<id>-{tag}`.
fn configured() -> Settings {
    Settings {
        domain: "https://drawing.example".into(),
        app_url: "https://app.example".into(),
        repository: "owner/drawing".into(),
        assets: DOWNLOADS.iter().map(|id| ((*id).to_owned(), format!("{id}-{{tag}}.bin"))).collect(),
        version: VERSION.into(),
        licences: Vec::new(),
        comparison: None,
    }
}

#[test]
fn official_repository_page_links_send_only_the_origin() {
    let mut settings = configured();
    settings.repository = "intergrado/diacraft".into();
    settings.assets.insert("linux-x86_64-appimage".into(), String::new());
    let url = "https://drawing.example/";
    let source = PAGE.replace("</body>", r#"<a data-repo="/blob/HEAD/README.md" href="old">Readme</a></body>"#);
    let page = super::render_page(source, &settings, "index.html", url).unwrap();
    for suffix in ["", "/issues", "/blob/HEAD/README.md"] {
        let expected = format!(r#"href="https://github.com/intergrado/diacraft{suffix}" referrerpolicy="strict-origin""#);
        assert!(page.contains(&expected), "{expected}");
    }
    assert_eq!(page.matches(r#"referrerpolicy="strict-origin""#).count(), 3);
    assert!(page.contains(r#"href="https://github.com/intergrado/diacraft/releases/tag/v0.2.0" data-download="linux-x86_64-appimage""#));
    assert!(page.contains(
        r#"href="https://github.com/intergrado/diacraft/releases/download/v0.2.0/windows-arm64-msi-v0.2.0.bin" data-download="windows-arm64-msi""#
    ));
    assert_eq!(super::render_page(page.clone(), &settings, "index.html", url).unwrap(), page);

    settings.repository = "owner/drawing".into();
    let other = super::render_page(page.clone(), &settings, "index.html", url).unwrap();
    assert!(other.contains(r#"<a data-repo="/issues" href="https://github.com/owner/drawing/issues">Issues</a>"#));
    assert!(!other.contains("referrerpolicy="));
    settings.repository = "intergrado/diacraft".into();
    assert_eq!(super::render_page(other, &settings, "index.html", url).unwrap(), page);
}

/// A download that came with a later release (`xtask::release::version::DOWNLOAD_SINCE`: the `.rpm`, with 0.2.4) is the file of the release only in the pages made for that release or a later one:
/// a page made for an older release links the page of that release, as a draft does, so that no link names a file the release never had. `data-asset` keeps the name, which
/// `download.js` looks for in a newer release.
#[test]
fn a_page_made_for_a_release_before_a_download_links_the_page_of_the_release_and_not_a_file_it_never_had() {
    let site = Site::new("since");
    let page = r#"<!DOCTYPE html>
<html lang="en"><head>
<title>Drawing</title><meta name="description" content="A drawing." />
<link rel="canonical" href="old" /><meta property="og:url" content="old" />
<meta property="og:title" content="Drawing" /><meta property="og:description" content="A drawing." />
<meta property="og:image" content="old" />
</head><body>
<a data-repo="/releases/download" href="old" data-download="linux-x86_64-deb" data-asset="">deb</a>
<a data-repo="/releases/download" href="old" data-download="linux-x86_64-rpm" data-asset="">rpm</a>
<a data-repo="/releases/download" href="old" data-download="linux-arm64-rpm" data-asset="">rpm</a>
</body></html>"#;
    for (version, has_rpm) in [("0.2.3", false), ("0.2.4-rc.1", true), ("0.2.4", true)] {
        fs::write(site.0.join("index.html"), page).unwrap();
        let settings = Settings { version: version.into(), ..configured() };
        apply(&site.0, &settings, true).unwrap();
        let home = fs::read_to_string(site.0.join("index.html")).unwrap();
        // Every other download is the file of the release, whatever the version.
        let deb = format!(
            r#"href="https://github.com/owner/drawing/releases/download/v{version}/linux-x86_64-deb-v{version}.bin" data-download="linux-x86_64-deb""#
        );
        assert!(home.contains(&deb), "{version}: {home}");
        for id in ["linux-x86_64-rpm", "linux-arm64-rpm"] {
            let href = if has_rpm {
                format!("https://github.com/owner/drawing/releases/download/v{version}/{id}-v{version}.bin")
            } else {
                format!("https://github.com/owner/drawing/releases/tag/v{version}")
            };
            let wanted = format!(r#"href="{href}" data-download="{id}" data-asset="{id}-{{tag}}.bin""#);
            assert!(home.contains(&wanted), "{version} {id}: {home}");
        }
    }
}

#[test]
fn config_accepts_draft_and_rejects_malformed_values() {
    let site = Site::new("config");
    let config = |domain: &str, repo: &str, asset: &str| {
        // A draft has a draft address for the app too; a site that is set has a real one.
        let app = if domain.ends_with(".invalid") { "https://app.invalid" } else { "https://app.example" };
        let input = format!(r#"{{"domain":"{domain}","app_url":"{app}","repository":"{repo}",{}}}"#, assets_json(|_| asset.to_owned()));
        fs::write(site.0.join("site.json"), input).unwrap();
        load(&site.0, VERSION)
    };
    let draft = config("https://diacraft.invalid", "PUBLIC-OWNER/PUBLIC-REPO", "").unwrap();
    assert!(release(&draft).is_err());
    assert!(config("https://host.example/path", "owner/drawing", "").is_err());
    assert!(config("https://host.example", "../drawing", "").is_err());
    assert!(config("https://host.example", "owner/drawing", "a/b.zip").is_err());
    assert!(config("https://host.example", "owner/drawing", "linux-{unknown}.zip").is_err());
    assert!(release(&config("https://host.example", "owner/drawing", "linux-{version}.zip").unwrap()).is_ok());
}

#[test]
fn each_download_has_its_own_asset_setting() {
    let site = Site::new("downloads");
    let load_assets = |assets: &str| {
        fs::write(
            site.0.join("site.json"),
            format!(r#"{{"domain":"https://host.example","app_url":"https://app.example","repository":"owner/drawing",{assets}}}"#),
        )
        .unwrap();
        load(&site.0, VERSION)
    };
    assert_eq!(
        DOWNLOADS.len(),
        17,
        "three systems: eight Linux files (the .rpm beside the .deb), four Windows files, four macOS files (Apple silicon and Intel, no universal build), and the web zip"
    );
    let loaded = load_assets(&assets_json(|id| format!("x-{id}.{{tag}}"))).unwrap();
    for id in DOWNLOADS {
        assert_eq!(loaded.asset(id), Some(format!("x-{id}.{{tag}}").as_str()), "{id}");
    }
    assert_eq!(loaded.asset("other-x86_64-tgz"), None);
    // A download that has no setting, one that is not a download, a setting that is not a name, and no `assets` at all.
    for missing in DOWNLOADS {
        let without: BTreeMap<&str, String> = DOWNLOADS.iter().filter(|id| **id != missing).map(|id| (*id, "a".to_owned())).collect();
        let entries: Vec<String> = without.iter().map(|(id, asset)| format!(r#""{id}":"{asset}""#)).collect();
        let error = load_assets(&format!(r#""assets":{{{}}}"#, entries.join(","))).unwrap_err();
        assert!(error.contains(missing), "{error}");
    }
    let extra = assets_json(|_| "a".into()).replace(r#""assets":{"#, r#""assets":{"other-x86_64-tgz":"a","#);
    assert!(load_assets(&extra).unwrap_err().contains("other-x86_64-tgz"));
    let bad = assets_json(|id| if id == "windows-arm64-msi" { "w/{tag}.msi".into() } else { "a".into() });
    assert!(load_assets(&bad).unwrap_err().contains("windows-arm64-msi"));
    let not_text = assets_json(|_| "a".into()).replace(r#""macos-arm64-dmg":"a""#, r#""macos-arm64-dmg":7"#);
    assert!(load_assets(&not_text).unwrap_err().contains("macos-arm64-dmg"));
    assert!(load_assets(r#""linux_asset":"a""#).unwrap_err().contains("assets"));
}

#[test]
fn release_requires_each_setting() {
    for draft in [
        Settings { domain: "https://diacraft.invalid".into(), ..configured() },
        Settings { app_url: "https://app.invalid".into(), ..configured() },
        Settings { repository: "PUBLIC-OWNER/drawing".into(), ..configured() },
        Settings { repository: "owner/PUBLIC-REPO".into(), ..configured() },
    ] {
        assert!(release(&draft).is_err());
    }
    assert!(release(&configured()).is_ok());
    for id in DOWNLOADS {
        let mut settings = configured();
        settings.assets.insert((*id).to_owned(), String::new());
        let error = release(&settings).unwrap_err();
        assert!(error.contains(id), "{error}");
    }
}

#[test]
fn a_download_link_for_an_unknown_download_or_another_page_is_refused() {
    let site = Site::new("cards");
    for bad in [
        r#"<a data-repo="/releases/download" href="old" data-download="other-x86_64-tgz" data-asset="">x</a>"#,
        r#"<a data-repo="/releases/download" href="old" data-download="linux" data-asset="">x</a>"#,
        r#"<a data-repo="/issues" href="old" data-download="linux-x86_64-appimage" data-asset="">x</a>"#,
        // The page of the latest release was the link before direct downloads: a click on it opened a page and not a download.
        r#"<a data-repo="/releases/latest" href="old" data-download="linux-x86_64-appimage" data-asset="">x</a>"#,
    ] {
        let page = PAGE.replace(
            r#"<a data-repo="/releases/download" href="old" data-download="linux-x86_64-appimage" data-asset="" class="button">Linux</a>"#,
            bad,
        );
        fs::write(site.0.join("index.html"), page).unwrap();
        let error = apply(&site.0, &configured(), true).unwrap_err();
        assert!(error.contains("download links must be marked") && error.contains("name one of the downloads"), "{error}");
    }
}

#[test]
fn write_and_check_pages_repository_and_crawlers() {
    let site = Site::new("write");
    fs::create_dir(site.0.join("guides")).unwrap();
    for file in ["index.html", "404.html", "guides/start.html"] {
        fs::write(site.0.join(file), PAGE).unwrap();
    }
    let settings = configured();
    assert!(apply(&site.0, &settings, false).is_err());
    assert_eq!(fs::read_to_string(site.0.join("index.html")).unwrap(), PAGE);
    apply(&site.0, &settings, true).unwrap();
    apply(&site.0, &settings, false).unwrap();
    let home = fs::read_to_string(site.0.join("index.html")).unwrap();
    assert!(home.contains(r#"rel="canonical" href="https://drawing.example/""#));
    let page = fs::read_to_string(site.0.join("guides/start.html")).unwrap();
    for expected in [
        r#"rel="canonical" href="https://drawing.example/guides/start""#,
        r#"property="og:url" content="https://drawing.example/guides/start""#,
        r#"property="og:image" content="https://drawing.example/assets/social.jpg""#,
        r#"data-repo="" href="https://github.com/owner/drawing" class="link""#,
        r#"data-repo="/issues" href="https://github.com/owner/drawing/issues""#,
        // Each download is the file of the release of the version, as an address: the click starts the download.
        r#"href="https://github.com/owner/drawing/releases/download/v0.2.0/linux-x86_64-appimage-v0.2.0.bin" data-download="linux-x86_64-appimage" data-asset="linux-x86_64-appimage-{tag}.bin" class="button""#,
        r#"href="https://github.com/owner/drawing/releases/download/v0.2.0/windows-arm64-msi-v0.2.0.bin" data-download="windows-arm64-msi" data-asset="windows-arm64-msi-{tag}.bin" class="button""#,
        r#"href="https://github.com/owner/drawing/releases/download/v0.2.0/macos-arm64-dmg-v0.2.0.bin" data-download="macos-arm64-dmg" data-asset="macos-arm64-dmg-{tag}.bin" class="button""#,
    ] {
        assert!(page.contains(expected), "{expected}");
    }
    let sitemap = fs::read_to_string(site.0.join("sitemap.xml")).unwrap();
    assert!(sitemap.contains("<loc>https://drawing.example/guides/start</loc>"));
    assert!(!sitemap.contains("404"));
    assert!(fs::read_to_string(site.0.join("robots.txt")).unwrap().contains("Sitemap: https://drawing.example/sitemap.xml"));
    let mut changed = configured();
    changed.assets.insert("linux-x86_64-appimage".into(), "a & b.AppImage".into());
    apply(&site.0, &changed, true).unwrap();
    let home = fs::read_to_string(site.0.join("index.html")).unwrap();
    assert!(home.contains(r#"data-asset="a &amp; b.AppImage""#));
    // The name in the address is escaped as a path segment is: no ampersand or space is left in it.
    assert!(
        home.contains(
            r#"href="https://github.com/owner/drawing/releases/download/v0.2.0/a%20%26%20b.AppImage" data-download="linux-x86_64-appimage""#
        ),
        "{home}"
    );
    fs::write(site.0.join("guides/start.html"), PAGE.replace(r#"rel="canonical""#, r#"rel="other""#)).unwrap();
    assert!(apply(&site.0, &settings, true).is_err());
}

#[test]
fn the_apps_address_is_a_setting_of_its_own_and_not_the_pages() {
    let site = Site::new("app-url");
    let json = |extra: &str| format!(r#"{{"domain":"https://host.example",{extra}"repository":"owner/drawing",{}}}"#, assets_json(|_| "a".into()));
    let load_with = |extra: &str| {
        fs::write(site.0.join("site.json"), json(extra)).unwrap();
        load(&site.0, VERSION)
    };
    let loaded = load_with(r#""app_url":"https://app.example/","#).unwrap();
    assert_eq!((loaded.domain.as_str(), loaded.app_url.as_str()), ("https://host.example", "https://app.example"), "a trailing slash is dropped");
    assert!(load_with("").unwrap_err().contains("app_url"), "the setting is required");
    for bad in ["http://app.example", "app.example", "https://app.example/app", "https://app.example:8100", "https://-a.example", "https://"] {
        let error = load_with(&format!(r#""app_url":"{bad}","#)).unwrap_err();
        assert!(error.contains("app_url"), "{bad}: {error}");
    }
    // Two sites: the same origin for both would put the app in the pages' project.
    let error = load_with(r#""app_url":"https://host.example","#).unwrap_err();
    assert!(error.contains("two different origins"), "{error}");
    let error = load_with(r#""app_url":"https://HOST.example/","#).unwrap_err();
    assert!(error.contains("two different origins"), "{error}");
}

#[test]
fn a_preview_may_name_the_app_on_this_machine_and_nothing_else_that_is_not_https() {
    assert_eq!(app_override("http://127.0.0.1:8100/").unwrap(), "http://127.0.0.1:8100");
    assert_eq!(app_override("http://localhost:3000").unwrap(), "http://localhost:3000");
    assert_eq!(app_override("https://preview.example/").unwrap(), "https://preview.example");
    for bad in [
        "http://app.example:80",
        "http://127.0.0.1",
        "http://127.0.0.1:",
        "http://127.0.0.1:0",
        "http://127.0.0.1:65536",
        "http://127.0.0.1:80/app",
        "http://127.0.0.1:8100@evil.example",
        "http://localhost.evil.example:80",
        "ftp://x.example",
        "",
        "/",
    ] {
        let error = app_override(bad).unwrap_err();
        assert!(error.contains(&format!("`{bad}`")), "{bad:?}: {error}");
    }
}

#[test]
fn a_link_marked_data_app_takes_the_apps_address_and_the_address_bar_its_host() {
    let site = Site::new("data-app");
    fs::write(site.0.join("index.html"), PAGE).unwrap();
    apply(&site.0, &configured(), true).unwrap();
    let home = fs::read_to_string(site.0.join("index.html")).unwrap();
    assert!(home.contains(r#"<a data-app="" href="https://app.example/" class="btn">Open DiaCraft in your browser</a>"#), "{home}");
    assert!(home.contains(r#"<div class="frame-address" data-app-host="">app.example</div>"#), "{home}");
    apply(&site.0, &configured(), false).unwrap();
    // The setting moves, and so does everything that follows it: the check says the page is stale, and `--write` makes it current. A preview on this machine has a port in its host.
    let moved = Settings { app_url: "http://127.0.0.1:8100".into(), ..configured() };
    assert!(apply(&site.0, &moved, false).unwrap_err().contains("stale"));
    apply(&site.0, &moved, true).unwrap();
    let home = fs::read_to_string(site.0.join("index.html")).unwrap();
    assert!(home.contains(r#"<a data-app="" href="http://127.0.0.1:8100/" class="btn">"#), "{home}");
    assert!(home.contains(r#"data-app-host="">127.0.0.1:8100</div>"#), "{home}");
    // A link that names the app and is not marked would keep the old address: refused, with the way to write it.
    fs::write(site.0.join("index.html"), PAGE.replace(r#"<a data-app="" href="old" class="btn">"#, r#"<a href="https://app.example/" class="btn">"#))
        .unwrap();
    let error = apply(&site.0, &configured(), true).unwrap_err();
    assert!(error.contains("data-app") && error.contains("app_url"), "{error}");
    // Malformed marks are errors, and not a panic.
    for bad in [r#"<a data-app="" href="old"#, r#"<div data-app-host="">old"#] {
        fs::write(site.0.join("index.html"), format!("{}{bad}", PAGE)).unwrap();
        assert!(apply(&site.0, &configured(), true).is_err(), "{bad}");
    }
    fs::write(site.0.join("index.html"), PAGE.replace(r#">old</div>"#, r#"><b>old</b></div>"#)).unwrap();
    assert!(apply(&site.0, &configured(), true).unwrap_err().contains("only text"));
}
#[test]
fn a_download_link_is_the_file_of_the_release_of_the_workspace_version_and_not_a_page() {
    let settings = configured();
    assert_eq!(
        direct_address(&settings, "diacraft-{version}-linux-x86_64.AppImage"),
        "https://github.com/owner/drawing/releases/download/v0.2.0/diacraft-0.2.0-linux-x86_64.AppImage"
    );
    // `{version}` is the tag without its `v`, and a name with no pattern is the name.
    assert_eq!(direct_address(&settings, "drawing-{version}.zip"), "https://github.com/owner/drawing/releases/download/v0.2.0/drawing-0.2.0.zip");
    assert_eq!(direct_address(&settings, "plain.zip"), "https://github.com/owner/drawing/releases/download/v0.2.0/plain.zip");
    // A pre-release has its suffix in the tag, which is a file name's character too.
    let pre = Settings { version: "0.3.0-rc.1".into(), ..settings.clone() };
    assert_eq!(
        direct_address(&pre, "diacraft-{version}-macos-arm64.dmg"),
        "https://github.com/owner/drawing/releases/download/v0.3.0-rc.1/diacraft-0.3.0-rc.1-macos-arm64.dmg"
    );
    // Every byte that is not a letter, a digit or one of `-._~` is a percent escape, so that the address is one segment and nothing in it is markup.
    assert_eq!(
        direct_address(&settings, "a & b/c?d#e\"<f>\u{e9}.zip"),
        "https://github.com/owner/drawing/releases/download/v0.2.0/a%20%26%20b%2Fc%3Fd%23e%22%3Cf%3E%C3%A9.zip"
    );
    // A draft that has no name for a file yet links the page of the release.
    assert_eq!(direct_address(&settings, ""), "https://github.com/owner/drawing/releases/tag/v0.2.0");
    assert_eq!(download_folder(&settings), "https://github.com/owner/drawing/releases/download/v0.2.0/");
}

#[test]
fn the_links_follow_the_version_and_a_version_that_moved_makes_the_pages_stale() {
    let site = Site::new("version");
    fs::write(site.0.join("index.html"), PAGE).unwrap();
    apply(&site.0, &configured(), true).unwrap();
    apply(&site.0, &configured(), false).unwrap();
    let moved = Settings { version: "0.2.1".into(), ..configured() };
    // `cargo xtask version set` moves the version; the check says what is left to do, and `--write` does it.
    assert!(apply(&site.0, &moved, false).unwrap_err().contains("stale"));
    apply(&site.0, &moved, true).unwrap();
    let home = fs::read_to_string(site.0.join("index.html")).unwrap();
    assert!(home.contains("/releases/download/v0.2.1/linux-x86_64-appimage-v0.2.1.bin"), "{home}");
    assert!(!home.contains("v0.2.0"), "{home}");
    apply(&site.0, &moved, false).unwrap();
}

#[test]
fn the_version_the_settings_are_for_is_a_version() {
    let site = Site::new("version-load");
    fs::write(
        site.0.join("site.json"),
        format!(
            r#"{{"domain":"https://host.example","app_url":"https://app.example","repository":"owner/drawing",{}}}"#,
            assets_json(|_| "a".into())
        ),
    )
    .unwrap();
    assert_eq!(load(&site.0, "0.2.0").unwrap().tag(), "v0.2.0");
    assert_eq!(load(&site.0, "1.0.0-rc.2").unwrap().file_name("d-{tag}-{version}"), "d-v1.0.0-rc.2-1.0.0-rc.2");
    for bad in ["", "v0.2.0", "0.2", "0.2.0+build", "0.2.0/../x", "0.2.0 ", "latest"] {
        let error = load(&site.0, bad).unwrap_err();
        assert!(error.contains("Cargo.toml"), "{bad:?}: {error}");
    }
}
