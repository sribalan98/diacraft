//! The check after a deploy: `cargo xtask deploy-check <BASE_URL> [<BASE_URL>]` asks each deployed site what it sends, and holds that to what
//! `_headers` says.
//!
//! The pages and the web app are two sites with no file in common, so each address is checked alone. docs/website.md, "The check after a deploy",
//! says what is asked for, what fails and what warns.

mod curl;
mod report;
mod response;
use std::collections::BTreeSet;

use serde_json::Value;

use xtask::generators::stencils::IndexFile;

use super::{app, cache, links, stencil_dir};
use curl::Curl;
pub(super) use report::Report;
pub(super) use response::Response;
pub(super) const USAGE: &str = "usage: cargo xtask deploy-check <BASE_URL> [<BASE_URL>]   (the pages, then the app; each https://host, or http://host:port for a server of your own; no path)";
/// The most sites one run checks: the pages and the app.
const MAX_SITES: usize = 2;

/// The most files the check looks at, the most text it reads of one, and the most output it takes from one `curl`.
const MAX_URLS: usize = 200;
const MAX_BODY: u64 = 2 * 1024 * 1024;
/// A file that comes back as is, and is smaller, is not worth warning of.
const COMPRESS_FROM: u64 = 1024;

/// A stencil file that no release has: its name has the shape of one, and its digits are none's.
pub(super) const MISSING_FILE: &str = "/stencils/no-such-stencil.0000000000000000.diacraft-stencil";

/// How a path of the site is fetched: `if_none_match` is an `ETag` to send, and `body` says whether the text is wanted (decoded) or only the head and the size (as sent, with the
/// compressed forms asked for).
pub(super) trait Fetch {
    fn get(&self, path: &str, if_none_match: Option<&str>, body: bool) -> Result<Response, String>;

    /// The address of the site itself, `https://host` (or `http://host:port`), with no slash at the end: a redirect to it is a redirect within the site. A fetcher that does not know it says
    /// so, and then only a path is taken for the site's own.
    fn origin(&self) -> Option<&str> {
        None
    }
}

// ----------------------------------------------------------------------------------------------------------------------------- what to say

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Level {
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Finding {
    pub(super) level: Level,
    pub(super) text: String,
}

/// One URL: what it was sent with, what the second request got, and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    pub(super) path: String,
    pub(super) status: u16,
    pub(super) cache_control: Option<String>,
    pub(super) encoding: Option<String>,
    pub(super) etag: Option<String>,
    pub(super) size: u64,
    /// The status of the request that carried the `ETag`, when there was one.
    pub(super) conditional: Option<u16>,
    /// The path a 308 of Pages sent this page to (`/privacy.html` to `/privacy`), which is probed as a file of its own.
    pub(super) redirect: Option<String>,
    pub(super) findings: Vec<Finding>,
}

// ------------------------------------------------------------------------------------------------------------------------------------ curl

// ------------------------------------------------------------------------------------------------------------------------ what to fetch

/// A reference of a page as a path of the site, or nothing for what is not a file of it: an empty one, a fragment, `data:` and the other schemes, one with a space or a backslash.
/// An address with a host (`https://host/a.png`, `//host/a.png`) is the same path on the site being checked: the page names its canonical domain, and the deploy answers at another.
pub(super) fn resolve_ref(page: &str, reference: &str) -> Option<String> {
    if reference.is_empty() || reference.len() > 2048 || reference.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') {
        return None;
    }
    let reference = reference.split(['#', '?']).next().unwrap_or("");
    let (absolute, path) = if let Some(rest) =
        reference.strip_prefix("https://").or_else(|| reference.strip_prefix("http://")).or_else(|| reference.strip_prefix("//"))
    {
        (true, rest.find('/').and_then(|at| rest.get(at..))?)
    } else if reference.split('/').next().is_some_and(|first| first.contains(':')) {
        return None;
    } else {
        (false, reference)
    };
    if path.is_empty() {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    if !absolute && !path.starts_with('/') {
        let dir = page.rfind('/').and_then(|at| page.get(..=at)).unwrap_or("/");
        segments.extend(dir.split('/').filter(|s| !s.is_empty()));
    }
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            part => segments.push(part),
        }
    }
    let mut resolved = format!("/{}", segments.join("/"));
    if path.ends_with('/') && !segments.is_empty() {
        resolved.push('/');
    }
    Some(resolved)
}

/// What a page loads: the `href` of a stylesheet, icon, manifest or preload, the `src` of a script, picture or source, the pictures of a `srcset`, and the share picture of the
/// metadata. Not what it links to (`<a>`, the canonical address, an alternate), not a `data:` address or a fragment, and no address of another site except the share picture's.
pub(super) fn html_refs(html: &str) -> Vec<String> {
    let mut refs: Vec<String> = Vec::new();
    for piece in html.split('<').skip(1) {
        let tag = piece.split('>').next().unwrap_or("");
        let name = tag.split(|c: char| c.is_ascii_whitespace() || c == '/').next().unwrap_or("").to_ascii_lowercase();
        let mut found: Vec<&str> = Vec::new();
        match name.as_str() {
            "link" => {
                let rel = app::attribute(tag, "rel").unwrap_or("").to_ascii_lowercase();
                if ["stylesheet", "icon", "manifest", "preload"].iter().any(|kind| rel.contains(kind))
                    && let Some(href) = app::attribute(tag, "href")
                {
                    found.push(href);
                }
            }
            "script" => found.extend(app::attribute(tag, "src")),
            "img" | "source" => {
                found.extend(app::attribute(tag, "src"));
                if let Some(srcset) = app::attribute(tag, "srcset") {
                    found.extend(srcset.split(',').filter_map(|candidate| candidate.split_whitespace().next()));
                }
            }
            "meta" => {
                let key = app::attribute(tag, "property").or_else(|| app::attribute(tag, "name")).unwrap_or("").to_ascii_lowercase();
                if matches!(key.as_str(), "og:image" | "twitter:image") {
                    refs.extend(app::attribute(tag, "content").map(str::to_owned));
                }
            }
            _ => {}
        }
        for reference in found {
            let external = reference.starts_with("http://") || reference.starts_with("https://") || reference.starts_with("//");
            if !external && !reference.starts_with("data:") && !reference.starts_with('#') {
                refs.push(reference.to_owned());
            }
        }
    }
    refs
}

/// The pages a page links to (`<a href>`): the other pages of the site, which have pictures of their own. Only an address of the site itself that is a page (a folder, or `.html`).
pub(super) fn html_links(html: &str) -> Vec<String> {
    let mut links = Vec::new();
    for piece in html.split('<').skip(1) {
        let tag = piece.split('>').next().unwrap_or("");
        let name = tag.split(|c: char| c.is_ascii_whitespace() || c == '/').next().unwrap_or("");
        if !name.eq_ignore_ascii_case("a") {
            continue;
        }
        if let Some(href) = app::attribute(tag, "href")
            && !href.starts_with("http://")
            && !href.starts_with("https://")
            && !href.starts_with("//")
        {
            links.push(href.to_owned());
        }
    }
    links
}

/// The files a JSON manifest names: an icon's `src` (a web app manifest), the `glue` and the `file` of each part and asset (the module's own).
fn json_refs(value: &Value, depth: usize, refs: &mut Vec<String>) {
    if depth > 16 {
        return;
    }
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                match value {
                    Value::String(text) if matches!(key.as_str(), "src" | "glue" | "file") => refs.push(text.clone()),
                    other => json_refs(other, depth + 1, refs),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| json_refs(item, depth + 1, refs)),
        _ => {}
    }
}

/// A path that is a page: a folder or an `.html` file.
fn is_page(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with('/') || lower.ends_with(".html")
}

/// What a text file says to fetch next, by its kind: a page its files and its links to other pages (each as `(reference, is a link to a page)`), a style its `url()`s, a manifest its icons
/// or its parts.
fn discover(path: &str, text: &str) -> Vec<(String, bool)> {
    let lower = path.to_ascii_lowercase();
    let mut refs: Vec<(String, bool)> = Vec::new();
    if is_page(path) {
        refs.extend(html_refs(text).into_iter().map(|r| (r, false)));
        refs.extend(html_links(text).into_iter().map(|r| (r, true)));
    } else if lower.ends_with(".css") {
        refs.extend(links::css(text).unwrap_or_default().into_iter().map(|r| (r, false)));
    } else if (lower.ends_with(".json") || lower.ends_with(".webmanifest"))
        && let Ok(value) = serde_json::from_str::<Value>(text)
    {
        let mut named = Vec::new();
        json_refs(&value, 0, &mut named);
        refs.extend(named.into_iter().map(|r| (r, false)));
    }
    refs
}

/// The kinds of file whose answers carry the references to the next.
fn has_references(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    ["/", ".html", ".css", ".json", ".webmanifest"].iter().any(|end| lower.ends_with(end))
}

/// Whether a file of this kind is worth compressing, and so worth a warning when it comes back as it is.
fn compressible(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with('/')
        || [".wasm", ".js", ".mjs", ".css", ".html", ".json", ".webmanifest", ".txt", ".svg", ".xml"].iter().any(|end| lower.ends_with(end))
}

/// What is wrong with a response to a request for `path`; `conditional` is the status of the request that carried its `ETag`. A file that must be
/// asked about on every visit and says nothing about it (no `Cache-Control`, or one that does not say to ask again) is a warning.
fn judge(path: &str, response: &Response, conditional: Option<u16>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut say = |level: Level, text: String| findings.push(Finding { level, text });
    if response.status != 200 {
        say(Level::Fail, format!("answered {}, and a file of the site is answered 200", response.status));
        return findings;
    }
    let value = response.header("cache-control");
    let shown = value.unwrap_or("no Cache-Control");
    let cache = value.map(cache::cache_control).unwrap_or_default();
    if cache::name_hash(path).is_some() {
        if !cache.lasts_a_year() {
            say(
                Level::Fail,
                format!(
                    "`{shown}`: a file named by its hash is never asked about again, so it must be `immutable` for a year (max-age={})",
                    cache::YEAR
                ),
            );
        }
    } else if cache.long_lived() {
        say(Level::Fail, format!("`{shown}`: this file is not named by a hash of its bytes, and a copy kept would hide the next release"));
    } else if value.is_none() {
        say(Level::Warn, "no Cache-Control: a browser would guess how long to keep it".to_owned());
    } else if cache.max_age != Some(0) && !cache.no_cache && !cache.no_store {
        say(Level::Warn, format!("`{shown}` does not say to ask again (max-age=0, must-revalidate, or no-cache)"));
    }
    if response.header("content-encoding").is_none() && compressible(path) && response.size >= COMPRESS_FROM {
        let what = if path.to_ascii_lowercase().ends_with(".wasm") { "a .wasm part" } else { "a text file" };
        say(Level::Warn, format!("{what} came back uncompressed ({} bytes) to a request for br and gzip", response.size));
    }
    if response.header("etag").is_none() {
        say(Level::Warn, "no ETag: a request cannot be answered 304".to_owned());
    } else if let Some(status) = conditional.filter(|status| *status != 304) {
        say(Level::Warn, format!("answered {status} to a request with its own ETag, and not 304"));
    }
    findings
}

/// The addresses without the extension that Pages sends the page at `path` to: `/x.html` to `/x`, `/index.html` to `/`, and `/dir/index.html` to `/dir/` (or `/dir`). Nothing for a path that is
/// not a page with an extension.
fn extensionless(path: &str) -> Vec<String> {
    let Some(stem) = path.strip_suffix(".html").filter(|stem| !stem.is_empty() && !stem.ends_with('/')) else { return Vec::new() };
    match stem.strip_suffix("/index") {
        Some("") => vec!["/".to_owned()],
        Some(folder) => vec![format!("{folder}/"), folder.to_owned()],
        None => vec![stem.to_owned()],
    }
}

/// The path of a `Location` that is the site's own: a path (not `//host`), or an address that starts with the site's own `origin`. A query, a fragment or anything that is not a plain address is
/// not taken.
fn own_path(fetch: &dyn Fetch, location: &str) -> Option<String> {
    if location.is_empty() || location.chars().any(|c| c.is_control() || c.is_whitespace()) || location.contains(['?', '#']) {
        return None;
    }
    if location.starts_with('/') {
        return (!location.starts_with("//")).then(|| location.to_owned());
    }
    let rest = location.strip_prefix(fetch.origin()?)?;
    if rest.is_empty() { Some("/".to_owned()) } else { rest.starts_with('/').then(|| rest.to_owned()) }
}

/// Where the 308 of `response` sends the page at `path`, if that is where Pages sends a page: its own address without the extension. The other case says what was wrong.
fn pages_redirect(fetch: &dyn Fetch, path: &str, response: &Response) -> Result<String, String> {
    let location = response.header("location");
    let wanted = extensionless(path);
    let went = location.and_then(|location| own_path(fetch, location));
    match went {
        Some(went) if wanted.contains(&went) => Ok(went),
        _ => Err(format!(
            "answered 308 {}, and a page with its extension is sent to its own address without it ({})",
            location.map_or("with no Location".to_owned(), |location| format!("to `{location}`")),
            if wanted.is_empty() {
                "this path is not a page".to_owned()
            } else {
                wanted.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(" or ")
            }
        )),
    }
}

/// The text of a response, as far as it is text (what `curl` gave is already at most [`MAX_BODY`] and a head).
fn text_of(response: &Response) -> String {
    String::from_utf8_lossy(&response.body).into_owned()
}

/// The stencil file the check asks the app's site for: the smallest of `files` (by name, of two of one size), so that its bytes are within what the check reads of a file; none when every
/// file is larger.
pub(super) fn chosen_stencil(files: &[IndexFile]) -> Option<&IndexFile> {
    files.iter().filter(|file| file.bytes <= MAX_BODY).min_by(|a, b| (a.bytes, &a.name).cmp(&(b.bytes, &b.name)))
}

/// Looks at a site: [`check_with`], and no stencil file.
#[cfg(test)]
pub(super) fn check(fetch: &dyn Fetch) -> Result<Report, String> {
    check_with(fetch, None)
}

/// Looks at a site: finds its files from its start page, `/`, and asks for each; on the app's site also for the registry's proof of the domain, for
/// `stencil`, a file of the stencil index, and for a file that no release has. A link to another site is not followed: that is the other site's
/// check.
pub(super) fn check_with(fetch: &dyn Fetch, stencil: Option<&IndexFile>) -> Result<Report, String> {
    let home = fetch.get("/", None, true).map_err(|e| format!("the start page `/`: {e}"))?;
    if home.status != 200 {
        return Err(format!("the start page `/` answered {}: nothing can be found without it", home.status));
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<(String, Option<String>)> = vec![("/".to_owned(), Some(text_of(&home)))];
    seen.insert("/".to_owned());
    while let Some((path, known)) = queue.pop() {
        let text = match known {
            Some(text) => Some(text),
            // A kind of file with references in it: its text, when it is there. A file that is not is reported when it is probed.
            None if has_references(&path) => read_text(fetch, &path),
            None => None,
        };
        for (reference, link) in text.map(|text| discover(&path, &text)).unwrap_or_default() {
            let Some(next) = resolve_ref(&path, &reference) else { continue };
            // A link is followed to a page of the site (its pictures are the site's too) and to nothing else: not to a download.
            if link && !is_page(&next) {
                continue;
            }
            if seen.insert(next.clone()) {
                if seen.len() > MAX_URLS {
                    return Err(format!(
                        "more than {MAX_URLS} files to look at: the check follows the files of a few pages and manifests, and no more"
                    ));
                }
                queue.push((next, None));
            }
        }
    }
    // Each file once. A page that Pages sends on is followed once, and its target is probed right after it, as a file of its own that is not sent on again.
    let mut entries = Vec::new();
    let mut probed: BTreeSet<String> = BTreeSet::new();
    for path in seen {
        if !probed.insert(path.clone()) {
            continue;
        }
        let (entry, target) = probe(fetch, &path, true);
        entries.push(entry);
        if let Some(target) = target
            && probed.insert(target.clone())
        {
            entries.push(probe(fetch, &target, false).0);
        }
    }
    // The app's site holds the registry's proof of the domain and the stencil files at paths nothing links.
    if text_of(&home).contains("id=\"diacraft_canvas\"") {
        entries.push(registry_proof(fetch));
        if let Some(stencil) = stencil {
            entries.push(stencil_file(fetch, stencil));
        }
        entries.push(missing_file(fetch));
    }
    Ok(Report { entries })
}

/// A path of the app's site that has no file, which must answer 404.
fn missing_file(fetch: &dyn Fetch) -> Entry {
    let mut entry = Entry {
        path: MISSING_FILE.to_owned(),
        status: 0,
        cache_control: None,
        encoding: None,
        etag: None,
        size: 0,
        conditional: None,
        redirect: None,
        findings: Vec::new(),
    };
    let failure = match fetch.get(MISSING_FILE, None, false) {
        Ok(response) => {
            entry.status = response.status;
            entry.size = response.size;
            (response.status != 404).then(|| {
                format!(
                    "a path with no file answered {} and not 404: is the app's `404.html` missing from the deploy? (Cloudflare Pages then sends the app's page for it)",
                    response.status
                )
            })
        }
        Err(e) => Some(format!("the request failed: {e}")),
    };
    entry.findings.extend(failure.map(|text| Finding { level: Level::Fail, text }));
    entry
}

/// One stencil file of the app's site: probed as any file is (a status that is not 200, or a cache header that does not keep it for a year, is a failure), and its bytes held to the index's size
/// and SHA-256. Nothing links the file: the page fetches it when a person first opens the stencil.
fn stencil_file(fetch: &dyn Fetch, stencil: &IndexFile) -> Entry {
    let path = format!("/{}/{}", stencil_dir::DIR, stencil.name);
    let (mut entry, _) = probe(fetch, &path, false);
    if entry.status != 200 {
        return entry;
    }
    let mut fail = |text: String| entry.findings.push(Finding { level: Level::Fail, text });
    match fetch.get(&path, None, true) {
        Ok(response) if response.status == 200 => {
            let digest = xtask::sha256(&response.body);
            if response.body.len() as u64 != stencil.bytes || digest != stencil.sha256 {
                fail(format!(
                    "its bytes ({} bytes, SHA-256 {}) are not the file of {} the stencil index names ({} bytes, SHA-256 {}): is it the app's page, which answers every path that has no file, or a file of another release?",
                    response.body.len(),
                    digest.get(..16).unwrap_or(&digest),
                    stencil.title,
                    stencil.bytes,
                    stencil.sha256.get(..16).unwrap_or(&stencil.sha256)
                ));
            }
        }
        Ok(response) => fail(format!("the request for its bytes answered {}", response.status)),
        Err(e) => fail(format!("the request for its bytes failed: {e}")),
    }
    entry
}

/// The registry's proof of the domain, asked for as the registry asks: a plain request, no redirect followed. It is probed as any file is (a status that is not 200 is a failure), and its type and body are
/// held to what the registry reads. Nothing links the file, and a deploy might leave out a name that starts with a dot, so the check asks for it by name.
fn registry_proof(fetch: &dyn Fetch) -> Entry {
    let path = format!("/{}", app::REGISTRY_AUTH_PATH);
    let (mut entry, _) = probe(fetch, &path, false);
    if entry.status == 200 {
        match fetch.get(&path, None, true) {
            Ok(response) => {
                let kind = response.header("content-type").unwrap_or("");
                if !kind.to_ascii_lowercase().starts_with("text/plain") {
                    entry.findings.push(Finding {
                        level: Level::Fail,
                        text: format!(
                            "the content type is `{}`, and the registry asks for text/plain",
                            if kind.is_empty() { "not given" } else { kind }
                        ),
                    });
                }
                if let Err(why) = app::registry_record(&text_of(&response)) {
                    entry.findings.push(Finding {
                        level: Level::Fail,
                        text: format!(
                            "the body is not a record the registry reads (is it the app's page, which answers every path that has no file?): {why}"
                        ),
                    });
                }
            }
            Err(e) => entry.findings.push(Finding { level: Level::Fail, text: format!("the request for the body failed: {e}") }),
        }
    }
    entry
}

/// The text of a file that has references in it, when it is there: a page that Pages sends on (its address with the extension) is read at the address it is sent to.
fn read_text(fetch: &dyn Fetch, path: &str) -> Option<String> {
    let response = fetch.get(path, None, true).ok()?;
    match response.status {
        200 => Some(text_of(&response)),
        308 => {
            let target = pages_redirect(fetch, path, &response).ok()?;
            fetch.get(&target, None, true).ok().filter(|r| r.status == 200).map(|r| text_of(&r))
        }
        _ => None,
    }
}

/// One file: asked for as a browser asks, and again with its `ETag`. With `follow`, a page that Pages sends to its address without the extension is not a failure: the entry says where, and the
/// path it is sent to comes back, to be probed as a file of its own (without `follow`, so that a redirect of a redirect is an answer that is not 200).
fn probe(fetch: &dyn Fetch, path: &str, follow: bool) -> (Entry, Option<String>) {
    let mut entry = Entry {
        path: path.to_owned(),
        status: 0,
        cache_control: None,
        encoding: None,
        etag: None,
        size: 0,
        conditional: None,
        redirect: None,
        findings: Vec::new(),
    };
    let response = match fetch.get(path, None, false) {
        Ok(response) => response,
        Err(e) => {
            entry.findings.push(Finding { level: Level::Fail, text: format!("the request failed: {e}") });
            return (entry, None);
        }
    };
    entry.status = response.status;
    if follow && response.status == 308 && path.ends_with(".html") {
        entry.size = response.size;
        return match pages_redirect(fetch, path, &response) {
            Ok(target) => {
                entry.redirect = Some(target.clone());
                (entry, Some(target))
            }
            Err(why) => {
                entry.findings.push(Finding { level: Level::Fail, text: why });
                (entry, None)
            }
        };
    }
    entry.cache_control = response.header("cache-control").map(str::to_owned);
    entry.encoding = response.header("content-encoding").map(str::to_owned);
    entry.etag = response.header("etag").map(str::to_owned);
    entry.size = response.size;
    if response.status == 200
        && let Some(etag) = &entry.etag
    {
        match fetch.get(path, Some(etag), false) {
            Ok(second) => entry.conditional = Some(second.status),
            Err(e) => entry.findings.push(Finding { level: Level::Warn, text: format!("the request with the ETag failed: {e}") }),
        }
    }
    entry.findings.extend(judge(path, &response, entry.conditional));
    (entry, None)
}

/// `cargo xtask deploy-check <BASE_URL> [<BASE_URL>]`: each site given is checked on its own, in the order given, and the run fails if any of them
/// has a failure.
///
/// It is a command and not a script, so that it shares [`cache::name_hash`] with the offline check: one rule says which names `_headers` keeps for a
/// year. It runs `curl`, and so needs no HTTP or TLS library.
pub(super) fn run(args: &[&str]) -> Result<(), String> {
    if args.is_empty() || args.len() > MAX_SITES {
        return Err(USAGE.into());
    }
    let sites = args.iter().map(|base| Curl::new(base)).collect::<Result<Vec<_>, _>>()?;
    if let [first, second] = sites.as_slice()
        && first.base == second.base
    {
        return Err(format!("both addresses are {}: the pages and the app are two sites, each at an address of its own\n{USAGE}", first.base));
    }
    // One stencil file of this tree's index, which the app's site must serve as the index names it.
    let files = xtask::generators::stencils::index_files(&xtask::root().join(xtask::generators::stencils::INDEX))?;
    let stencil = chosen_stencil(&files);
    let mut failures = 0;
    for (n, curl) in sites.iter().enumerate() {
        let which = if sites.len() > 1 { format!("site {} of {}: ", n + 1, sites.len()) } else { String::new() };
        println!("deploy-check: {which}{} (every request asks for br and gzip, and the second of each carries the ETag)", curl.base);
        let report = check_with(curl, stencil)?;
        for line in report.lines() {
            println!("{line}");
        }
        failures += report.failures();
    }
    match failures {
        0 => Ok(()),
        failures => Err(format!("deploy-check: {failures} files failed, above")),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/live/tests.rs"]
mod tests;
