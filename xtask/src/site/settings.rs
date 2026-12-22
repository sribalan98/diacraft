//! The publication settings of the website (`site/site.json`), and the parts of the pages that `cargo xtask site --write` makes from them.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::help::site_html::attribute;

/// The downloads a page can link, as `data-download` names them: a system, a CPU and a kind of file, and the web zip, which is one folder for every server. Each has a setting of its own
/// in `site.json`, the name of its file in the release (`.github/workflows/release.yml` makes them, and `cargo xtask site --release` refuses a draft that leaves one without a name).
pub(super) const DOWNLOADS: [&str; 17] = [
    "linux-x86_64-appimage",
    "linux-x86_64-deb",
    "linux-x86_64-rpm",
    "linux-x86_64-targz",
    "linux-arm64-appimage",
    "linux-arm64-deb",
    "linux-arm64-rpm",
    "linux-arm64-targz",
    "windows-x86_64-msi",
    "windows-x86_64-zip",
    "windows-arm64-msi",
    "windows-arm64-zip",
    "macos-arm64-dmg",
    "macos-arm64-zip",
    "macos-x86_64-dmg",
    "macos-x86_64-zip",
    "web-zip",
];

/// What a download link's `data-repo` says: the address is a file of a release (`<a data-repo="/releases/download" href="..." data-download="linux-x86_64-appimage" data-asset="...">`), which
/// `--write` makes from `site.json` and the workspace's version.
pub(super) const DOWNLOAD_SUFFIX: &str = "/releases/download";

const OFFICIAL_REPOSITORY_URL: &str = "https://github.com/intergrado/diacraft";
const GITHUB_REFERRER: &str = r#" referrerpolicy="strict-origin""#;

/// The start of a link to the web app. The app is a site of its own (`site.json`, `app_url`), so a page that links it is written `<a data-app="" href="...">` and `--write` gives the link the
/// setting's address and a slash: the app's start page is the root of its site.
const APP_LINK: &str = r#"<a data-app="" href=""#;

/// The most bytes of sitemap that are read.
const MAX_SITEMAP: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub(super) struct Settings {
    /// The origin of the pages (`https://diacraft.dev`), without a trailing slash.
    pub(super) domain: String,
    /// The origin of the web app (`https://diacraft.app`), without a trailing slash: the pages' links to the app, and the one other site they may name besides GitHub's. A build
    /// of the site for a preview names another (`--app-url`, [`app_override`]).
    pub(super) app_url: String,
    pub(super) repository: String,
    /// The release asset name (or pattern) of each of [`DOWNLOADS`].
    pub(super) assets: BTreeMap<String, String>,
    /// The version of `[workspace.package]` in the root `Cargo.toml`, `0.2.0`: the release these pages are made for. Its tag is `v0.2.0`, and each download link of a page is the address of that
    /// release's file ([`direct_address`]).
    pub(super) version: String,
    /// The files of the repository that hold the licences of the code (`LICENSE-MIT`), which the home page's structured data names: `Cargo.toml`'s `license` read by `seo::licence_files`. Empty
    /// where no manifest is read (the tests), and then the data names no licence.
    pub(super) licences: Vec<String>,
    /// The data of the feature comparison page (`compare.rs`), read from the repository's docs where the folder has that page: `--write` makes the page's regions from it, and the check says the page
    /// is stale when they differ. `None` where no repository is read (the tests).
    pub(super) comparison: Option<std::sync::Arc<super::compare::Comparison>>,
}

/// Where the `<lastmod>` dates of `sitemap.xml` come from when it is made.
pub(super) enum DateSource<'a> {
    /// The dates the sitemap in the folder has now, kept as they are: a check, and the copy of the pages that a build makes (the workflows' checkouts hold one commit, so they cannot compute dates:
    /// the sitemap committed in `site/` is what is deployed).
    Keep,
    /// The date of the last commit that touched each page, from the history of the repository whose root is given (`cargo xtask site --write`).
    Git(&'a Path),
}

impl Settings {
    /// The release asset name (or pattern) of a download, or `None` for a name that is not one of [`DOWNLOADS`].
    pub(super) fn asset(&self, download: &str) -> Option<&str> {
        self.assets.get(download).map(String::as_str)
    }

    /// The tag of the release these pages are made for: `v` and the version.
    pub(super) fn tag(&self) -> String {
        format!("v{}", self.version)
    }

    /// The file name of an asset pattern in the release these pages are made for: `{tag}` is the tag and `{version}` the version.
    pub(super) fn file_name(&self, pattern: &str) -> String {
        pattern.replace("{tag}", &self.tag()).replace("{version}", &self.version)
    }
}

/// `text` with every byte but a letter, a digit, `-`, `.`, `_` and `~` written as `%` and two hexadecimal digits: one segment of a URL's path.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The start of the address of every file of the release these pages are made for: `https://github.com/<owner>/<name>/releases/download/v<version>/`.
pub(super) fn download_folder(settings: &Settings) -> String {
    format!("https://github.com/{}/releases/download/{}/", settings.repository, percent_encode(&settings.tag()))
}

/// The address of a download for the release of the pages' own version: the file itself, so that a click starts the download, with no page of the release and no script
/// in between. An asset with no name yet (a draft of `site.json`; `--release` refuses it) goes to the page of the release.
pub(super) fn direct_address(settings: &Settings, asset: &str) -> String {
    if asset.is_empty() {
        return format!("https://github.com/{}/releases/tag/{}", settings.repository, percent_encode(&settings.tag()));
    }
    format!("{}{}", download_folder(settings), percent_encode(&settings.file_name(asset)))
}

/// An asset name or pattern: a filename, optionally using `{tag}` or `{version}`. Empty is the draft's value.
fn valid_asset(key: &str, asset: &str) -> Result<(), String> {
    let filename = asset.replace("{tag}", "tag").replace("{version}", "version");
    if matches!(filename.as_str(), "." | "..") || filename.contains(['/', '\\', '{', '}']) || filename.contains(char::is_control) {
        return Err(format!("site.json: {key} must be a filename, optionally using {{tag}} or {{version}}"));
    }
    Ok(())
}

/// The string a key of `site.json` holds.
fn string_field<'a>(json: &'a serde_json::Value, key: &str) -> Result<&'a str, String> {
    json.get(key).and_then(serde_json::Value::as_str).ok_or_else(|| format!("site.json: expected a string for {key}"))
}

/// A DNS host name: labels of letters, digits and hyphens, none empty, none over 63 bytes, none starting or ending with a hyphen, at most 253 bytes in all.
fn dns_host(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// The HTTPS origin a key of `site.json` holds, without a trailing slash: a scheme and a DNS host name, and nothing else.
fn https_origin(key: &str, raw: &str) -> Result<String, String> {
    let origin = raw.strip_suffix('/').unwrap_or(raw);
    let host = origin.strip_prefix("https://").ok_or_else(|| format!("{key} must be an HTTPS origin"))?;
    if !dns_host(host) {
        return Err(format!("{key} must contain only an HTTPS scheme and a DNS hostname"));
    }
    Ok(origin.to_owned())
}

/// The address of the app for a preview on this machine (`--app-url`, or `DIACRAFT_APP_URL`): an HTTPS origin like the setting, or `http://` with `localhost` or `127.0.0.1` and a port, and
/// nothing else, so that a preview never names a site that is not the person's own. A trailing slash is dropped.
pub(super) fn app_override(raw: &str) -> Result<String, String> {
    let origin = raw.strip_suffix('/').unwrap_or(raw);
    if let Some(local) = origin.strip_prefix("http://") {
        let (host, port) =
            local.split_once(':').ok_or_else(|| format!("`{raw}`: an http address of the app must be localhost or 127.0.0.1 with a port"))?;
        let port_ok = !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|n| n > 0);
        if !matches!(host, "localhost" | "127.0.0.1") || !port_ok {
            return Err(format!("`{raw}`: an http address of the app must be localhost or 127.0.0.1 with a port"));
        }
        return Ok(origin.to_owned());
    }
    https_origin("the app's address", origin).map_err(|e| format!("`{raw}`: {e}"))
}

/// The settings of `site.json` in `dir`, for the release of `version` (the workspace's, which the caller read from the root `Cargo.toml`).
pub(super) fn load(dir: &Path, version: &str) -> Result<Settings, String> {
    xtask::release::version::validate(version).map_err(|e| format!("Cargo.toml: {e}"))?;
    let path = dir.join("site.json");
    let data = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let json: serde_json::Value = serde_json::from_str(&data).map_err(|e| format!("site.json: {e}"))?;
    let field = |key: &str| string_field(&json, key);
    let domain = https_origin("domain", field("domain")?).map_err(|e| format!("site.json: {e}"))?;
    let app_url = https_origin("app_url", field("app_url")?).map_err(|e| format!("site.json: {e}"))?;
    if app_url.eq_ignore_ascii_case(&domain) {
        return Err("site.json: app_url and domain must be two different origins: the web app has a site of its own".into());
    }
    let repository = field("repository")?;
    let (owner, name) = repository.split_once('/').ok_or("site.json: repository must be owner/name")?;
    if owner.is_empty() || !owner.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') || !valid_filename(name) || name.contains('+') {
        return Err("site.json: repository must be a GitHub owner/name".into());
    }
    let given =
        json.get("assets").and_then(serde_json::Value::as_object).ok_or("site.json: expected an object for assets, a file name for each download")?;
    if let Some(unknown) = given.keys().find(|key| !DOWNLOADS.contains(&key.as_str())) {
        return Err(format!("site.json: assets names `{unknown}`, which is not one of the downloads"));
    }
    let mut assets = BTreeMap::new();
    for id in DOWNLOADS {
        let key = format!("assets.{id}");
        let asset = given
            .get(id)
            .ok_or_else(|| format!("site.json: assets has no file name for {id}"))?
            .as_str()
            .ok_or_else(|| format!("site.json: expected a string for {key}"))?;
        valid_asset(&key, asset)?;
        assets.insert(id.to_owned(), asset.to_owned());
    }
    Ok(Settings { domain, app_url, repository: repository.into(), assets, version: version.to_owned(), licences: Vec::new(), comparison: None })
}

fn valid_filename(s: &str) -> bool {
    !s.is_empty() && s != "." && s != ".." && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
}

pub(super) fn release(settings: &Settings) -> Result<(), String> {
    if settings.domain.to_ascii_lowercase().ends_with(".invalid") {
        return Err("site.json: set the public domain before release".into());
    }
    if settings.app_url.to_ascii_lowercase().ends_with(".invalid") {
        return Err("site.json: set the address of the web app (app_url) before release".into());
    }
    let (owner, repo) = settings.repository.split_once('/').ok_or("site.json: repository must be owner/name")?;
    if owner.eq_ignore_ascii_case("PUBLIC-OWNER") || repo.eq_ignore_ascii_case("PUBLIC-REPO") {
        return Err("site.json: set the public repository before release".into());
    }
    for id in DOWNLOADS {
        if settings.asset(id).is_none_or(str::is_empty) {
            return Err(format!("site.json: set the release asset filename of {id} before release"));
        }
    }
    Ok(())
}

/// The site's source uses fixed tag/attribute prefixes. Replace only the quoted value, leaving the rest of the page byte-for-byte intact.
fn set_value(html: &mut String, prefix: &str, value: &str) -> Result<(), String> {
    let (before, after) = html.split_once(prefix).ok_or_else(|| format!("missing {prefix}"))?;
    if after.contains(prefix) {
        return Err(format!("duplicate {prefix}"));
    }
    let (old, _) = after.split_once('"').filter(|(old, _)| !old.contains(['<', '>'])).ok_or_else(|| format!("unterminated {prefix}"))?;
    let start = before.len() + prefix.len();
    html.replace_range(start..start + old.len(), value);
    Ok(())
}

pub(super) fn render_page(mut source: String, settings: &Settings, name: &str, url: &str) -> Result<String, String> {
    // The regions of the feature comparison page are made from the data first (`compare.rs`), so that the rest of the page is made from what it says.
    if name == super::compare::PAGE
        && let Some(comparison) = &settings.comparison
    {
        source = super::compare::render(&source, comparison, settings)?;
    }
    set_value(&mut source, r#"<link rel="canonical" href=""#, url)?;
    set_value(&mut source, r#"<meta property="og:url" content=""#, url)?;
    set_value(&mut source, r#"<meta property="og:image" content=""#, &format!("{}/assets/social.jpg", settings.domain))?;

    let mut output = String::with_capacity(source.len());
    let mut rest = source.as_str();
    const LINK: &str = r#"<a data-repo=""#;
    while let Some((before, link)) = rest.split_once(LINK) {
        let (suffix, attrs) = link.split_once(r#"" href=""#).ok_or("expected href immediately after data-repo")?;
        if !(suffix.is_empty() || suffix.strip_prefix('/').is_some_and(|p| p.split('/').all(valid_filename))) {
            return Err(format!("invalid data-repo suffix {suffix:?}"));
        }
        let (old_href, after_href) = attrs.split_once('"').filter(|(v, _)| !v.contains(['<', '>'])).ok_or("unterminated repository href")?;
        let (extra, tail) = after_href.split_once('>').ok_or("unterminated repository link")?;
        let mut extra = extra.to_owned();
        let mut href = format!("https://github.com/{}{suffix}", settings.repository);
        if let Some((_, after)) = extra.split_once(r#" data-download=""#) {
            let download = after.split_once('"').map_or("", |(name, _)| name);
            let asset = settings.asset(download).filter(|_| suffix == DOWNLOAD_SUFFIX);
            let Some(asset) = asset else {
                return Err(format!(
                    "download links must be marked `data-repo=\"{DOWNLOAD_SUFFIX}\"` and name one of the downloads (found {download:?} and {suffix:?})"
                ));
            };
            // The link is the file of the release the pages are made for; the percent signs and the letters of the address need no escape in the attribute. A file that
            // came with a later release than the pages' own (the `.rpm`, with 0.2.4) is no file of this one: the link is the page of the release, as a draft's is, and `data-asset`
            // names the file for `download.js`, which links it once a release that has it is out.
            href = if xtask::release::version::release_has(&settings.version, download) {
                direct_address(settings, asset)
            } else {
                direct_address(settings, "")
            };
            let asset = attribute(asset);
            set_value(&mut extra, r#" data-asset=""#, &asset)?;
        } else if suffix.is_empty() || suffix == "/issues" || suffix.starts_with("/issues/") || suffix.starts_with("/blob/") {
            // The renderer owns the policy it put immediately after an official page's href.
            let had_policy = old_href.strip_prefix(OFFICIAL_REPOSITORY_URL) == Some(suffix) && extra.starts_with(GITHUB_REFERRER);
            let needs_policy = href.strip_prefix(OFFICIAL_REPOSITORY_URL) == Some(suffix);
            match (had_policy, needs_policy) {
                (false, true) => extra.insert_str(0, GITHUB_REFERRER),
                (true, false) => extra.replace_range(..GITHUB_REFERRER.len(), ""),
                _ => {}
            }
        }
        write!(output, r#"{before}{LINK}{suffix}" href="{href}"{extra}>"#).map_err(|e| e.to_string())?;
        rest = tail;
    }
    output.push_str(rest);
    let output = app_links(&output, settings)?;
    let output = app_host(&output, settings)?;
    // The social cards and the structured data come last: they are made from what the page says by now.
    super::seo::render(&output, settings, name, url)
}

/// `source` with the `href` of every `<a data-app="" href="...">` made the address of the app, and the check that no other link names the app: one that did would keep the old address
/// when the setting moves.
fn app_links(source: &str, settings: &Settings) -> Result<String, String> {
    let target = format!("{}/", settings.app_url);
    let mut output = String::with_capacity(source.len());
    let mut rest = source;
    while let Some((before, after)) = rest.split_once(APP_LINK) {
        let (_, tail) = after.split_once('"').filter(|(old, _)| !old.contains(['<', '>'])).ok_or("unterminated app href")?;
        output.push_str(before);
        output.push_str(APP_LINK);
        output.push_str(&target);
        output.push('"');
        rest = tail;
    }
    output.push_str(rest);
    let named = format!("href=\"{}", settings.app_url);
    for piece in output.split("<a ").skip(1) {
        let tag = piece.split('>').next().unwrap_or("");
        if tag.contains(&named) && !tag.starts_with(r#"data-app="" href=""#) {
            return Err(format!(
                "a link to the app ({}) must be written `<a data-app=\"\" href=...>`, so that it follows `app_url` of site.json",
                settings.app_url
            ));
        }
    }
    Ok(output)
}

/// The text of an element marked `data-app-host=""` (the address shown in the picture of a browser window) is the app's host, and its port when it has one.
fn app_host(source: &str, settings: &Settings) -> Result<String, String> {
    const MARK: &str = r#" data-app-host="">"#;
    let host = settings.app_url.split_once("://").map_or(settings.app_url.as_str(), |(_, host)| host);
    let mut output = String::with_capacity(source.len());
    let mut rest = source;
    while let Some((before, after)) = rest.split_once(MARK) {
        let (_, tail) = after.split_once('<').ok_or("unterminated data-app-host element")?;
        if !tail.starts_with('/') {
            return Err("data-app-host marks an element that holds only text".into());
        }
        output.push_str(before);
        output.push_str(MARK);
        output.push_str(host);
        output.push('<');
        rest = tail;
    }
    output.push_str(rest);
    Ok(output)
}

/// The path of the address `loc` (`https://diacraft.dev/guides/agents` is `/guides/agents`).
fn loc_path(loc: &str) -> &str {
    let rest = loc.split_once("://").map_or(loc, |(_, rest)| rest);
    rest.find('/').and_then(|at| rest.get(at..)).unwrap_or("/")
}

/// The text between `open` and `close` in `text`, if both are there.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let len = text.get(start..)?.find(close)?;
    text.get(start..start + len)
}

/// The dates in the sitemap of `dir`, by the path of the address they are for. A date that is not `YYYY-MM-DD`, or that is not a day, is an error. No sitemap is no dates.
fn kept_dates(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let path = dir.join("sitemap.xml");
    let meta = match fs::metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    if meta.len() > MAX_SITEMAP {
        return Err(format!("{}: over {MAX_SITEMAP} bytes", path.display()));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut dates = BTreeMap::new();
    for entry in text.split("<url>").skip(1) {
        let Some(date) = between(entry, "<lastmod>", "</lastmod>") else { continue };
        if !super::seo::valid_date(date) {
            return Err(format!("{}: `{date}` is not a date (YYYY-MM-DD) for a <lastmod>", path.display()));
        }
        let loc = between(entry, "<loc>", "</loc>").ok_or_else(|| format!("{}: a <lastmod> in a <url> with no <loc>", path.display()))?;
        dates.insert(loc_path(loc).to_owned(), date.to_owned());
    }
    Ok(dates)
}

/// The dates of the last commits that touched the page files of `pages` (names from `dir`), by the path of the page's address. Where the history cannot give them it says why, and the sitemap has none.
fn git_page_dates(dir: &Path, root: &Path, pages: &[(String, String)]) -> BTreeMap<String, String> {
    let Ok(relative) = dir.strip_prefix(root) else { return BTreeMap::new() };
    let Some(relative) = relative.to_str().map(|r| r.replace(std::path::MAIN_SEPARATOR, "/")) else { return BTreeMap::new() };
    let files: Vec<String> = pages.iter().map(|(name, _)| if relative.is_empty() { name.clone() } else { format!("{relative}/{name}") }).collect();
    match super::seo::git_dates(root, &files) {
        super::seo::Dates::Found(found) => {
            pages.iter().zip(&files).filter_map(|((_, route), file)| found.get(file).map(|date| (route.clone(), date.clone()))).collect()
        }
        super::seo::Dates::Unavailable(why) => {
            println!("site: sitemap.xml has no <lastmod>: {why}");
            BTreeMap::new()
        }
    }
}

/// The path of the address of the page file `name` (`guides/agents.html` is `/guides/agents`, and an `index` is its folder).
fn route(name: &str) -> Option<String> {
    let stem = name.strip_suffix(".html")?;
    let route = format!("/{stem}");
    Some(route.strip_suffix("index").filter(|prefix| prefix.ends_with('/')).unwrap_or(&route).to_owned())
}

/// `source`, the page `name` of the site, as `--write` keeps it: its canonical address, social tags, structured data and links. The pages made from the help tree
/// (`cargo xtask help --write`) are made by this very code, so that `--write` finds nothing to change in them.
pub(super) fn finish_page(source: &str, settings: &Settings, name: &str) -> Result<String, String> {
    let route = route(name).ok_or_else(|| format!("{name}: expected a page filename"))?;
    render_page(source.to_owned(), settings, name, &format!("{}{route}", settings.domain))
}

pub(super) fn apply(dir: &Path, settings: &Settings, write: bool) -> Result<(), String> {
    apply_with(dir, settings, write, &DateSource::Keep)
}

/// [`apply`], with the source of the sitemap's dates given.
pub(super) fn apply_with(dir: &Path, settings: &Settings, write: bool, dates: &DateSource<'_>) -> Result<(), String> {
    // (the address, the file name, the path of the address) of each public page.
    let mut public_pages: Vec<(String, String, String)> = Vec::new();
    let mut outputs = Vec::new();
    for name in super::inventory(dir)? {
        let Some(stem) = name.strip_suffix(".html") else { continue };
        if !stem.split('/').all(valid_filename) {
            return Err(format!("{name}: expected a URL-safe page filename"));
        }
        let path = dir.join(&name);
        let route = route(&name).ok_or_else(|| format!("{name}: expected a page filename"))?;
        let url = format!("{}{route}", settings.domain);
        let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        // A redirect page of a merged help topic is whole as `help --write` made it, and no page to read: it is not in the sitemap.
        if xtask::pages::help::site::is_redirect(&source) {
            continue;
        }
        let page = render_page(source, settings, &name, &url).map_err(|e| format!("{}: {e}", path.display()))?;
        outputs.push((path, page));
        if name != "404.html" {
            public_pages.push((url, name, route));
        }
    }
    let dates = match dates {
        DateSource::Keep => kept_dates(dir)?,
        DateSource::Git(root) => {
            let pages: Vec<(String, String)> = public_pages.iter().map(|(_, name, route)| (name.clone(), route.clone())).collect();
            git_page_dates(dir, root, &pages)
        }
    };
    let mut sitemap = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    public_pages.sort_unstable();
    for (url, _, route) in public_pages {
        let lastmod = dates.get(&route).map(|date| format!("<lastmod>{date}</lastmod>")).unwrap_or_default();
        writeln!(sitemap, "  <url><loc>{url}</loc>{lastmod}</url>").map_err(|e| e.to_string())?;
    }
    sitemap.push_str("</urlset>\n");
    outputs.push((dir.join("sitemap.xml"), sitemap));
    outputs.push((dir.join("robots.txt"), format!("User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n", settings.domain)));
    for (path, generated) in outputs {
        match fs::read_to_string(&path) {
            Ok(actual) if actual == generated => continue,
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{}: {e}", path.display())),
            _ => {}
        }
        if !write {
            return Err(format!("{}: generated values are stale; run cargo xtask site --write", path.display()));
        }
        fs::write(&path, generated).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/settings/tests.rs"]
mod tests;
