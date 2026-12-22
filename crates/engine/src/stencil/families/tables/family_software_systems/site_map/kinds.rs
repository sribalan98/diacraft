//! **The master of a page or link a site map finds** (the groups and the nodes' M3 purposes in
//!
//! * Our rule: [`site_map_master`] takes the kind of what a crawl found, as a word (`html`, `image`, `style sheet`, `mailto`), a media type (`text/css`,
//!   `image/png`; parameters after `;` are left out), a file extension (`.pdf`, `zip`) or an address (`mailto:a@b`, `https://host/a.png`, whose scheme or file extension decides), and
//!   gives the id of the Web Site Map master that stands for it: the node, or its hidden link form. Letter case and spaces round it are ignored. **What it does not know is a plain
//!   page**: an empty, unknown or overlong kind gives the HTML node, never an error.

/// The longest kind read, in bytes: past it the kind is a plain page.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
const MOST: usize = 2_048;

/// The node of a plain page, which an unknown kind gives.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
const PLAIN: &str = "html";

/// The nodes by the words, media types and file extensions that name them. A word is the node's own name or a common word for its kind.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
const NAMES: [(&str, &[&str]); 38] = [
    ("home", &["home", "home page", "homepage", "start page", "index"]),
    ("html", &["html", "page", "web page", "webpage", "hypertext", "text/html", "application/xhtml+xml", "htm", "xhtml", "shtml"]),
    ("website", &["website", "web site", "site", "external site", "domain"]),
    ("search", &["search", "search page", "query", "search form"]),
    ("image-map", &["image map", "image-map", "imagemap", "clickable image"]),
    ("style-sheet", &["style sheet", "style-sheet", "stylesheet", "css", "text/css", "xsl", "xslt", "text/xsl", "application/xslt+xml"]),
    (
        "script-client-side",
        &[
            "script (client-side)",
            "client script",
            "client-side script",
            "script",
            "js",
            "mjs",
            "text/javascript",
            "application/javascript",
            "application/ecmascript",
            "vbs",
        ],
    ),
    ("script-server-side", &["script (server-side)", "server script", "server-side script", "cgi", "php", "asp", "aspx", "jsp", "pl", "py", "rb"]),
    (
        "web-services",
        &["web services", "web service", "service", "api", "soap", "wsdl", "asmx", "svc", "application/soap+xml", "application/wsdl+xml"],
    ),
    ("xml", &["xml", "text/xml", "application/xml", "xsd", "dtd"]),
    ("rss", &["rss", "feed", "news feed", "atom", "application/rss+xml", "application/atom+xml"]),
    (
        "graphic-bitmap",
        &[
            "graphic (bitmap)",
            "graphic",
            "image",
            "picture",
            "photo",
            "bitmap",
            "png",
            "jpg",
            "jpeg",
            "gif",
            "bmp",
            "webp",
            "tif",
            "tiff",
            "ico",
            "avif",
            "image/png",
            "image/jpeg",
            "image/gif",
            "image/bmp",
            "image/webp",
            "image/tiff",
            "image/x-icon",
            "image/avif",
        ],
    ),
    ("graphic-vector", &["graphic (vector)", "vector", "vector graphic", "svg", "svgz", "emf", "wmf", "image/svg+xml"]),
    ("audio", &["audio", "sound", "music", "mp3", "wav", "ogg", "oga", "flac", "m4a", "aac", "mid", "midi"]),
    ("video", &["video", "movie", "film", "mp4", "webm", "mov", "avi", "mkv", "ogv", "m4v", "mpg", "mpeg"]),
    ("multimedia", &["multimedia", "media", "smil", "application/smil+xml"]),
    ("applet", &["applet", "embedded program", "class", "jar"]),
    ("plug-in", &["plug-in", "plugin", "plug in", "embed", "object"]),
    (
        "program",
        &[
            "program",
            "executable",
            "application",
            "app",
            "exe",
            "msi",
            "dmg",
            "pkg",
            "deb",
            "rpm",
            "appimage",
            "bat",
            "sh",
            "application/x-msdownload",
        ],
    ),
    (
        "archive",
        &[
            "archive",
            "compressed",
            "zip",
            "tar",
            "gz",
            "tgz",
            "bz2",
            "xz",
            "7z",
            "rar",
            "application/zip",
            "application/gzip",
            "application/x-tar",
            "application/x-7z-compressed",
        ],
    ),
    ("text", &["text", "plain text", "txt", "text/plain", "md", "log"]),
    ("document", &["document", "word processing", "doc", "docx", "odt", "rtf", "application/rtf", "application/vnd.oasis.opendocument.text"]),
    ("spreadsheet", &["spreadsheet", "xls", "xlsx", "ods", "csv", "text/csv", "application/vnd.oasis.opendocument.spreadsheet"]),
    ("presentation", &["presentation", "slides", "slide show", "ppt", "pptx", "odp", "application/vnd.oasis.opendocument.presentation"]),
    ("project", &["project", "project plan", "schedule", "mpp", "mpx"]),
    ("diagram", &["diagram", "drawing", "vsd", "vsdx", "vdx", "odg", "diacraft", "application/vnd.oasis.opendocument.graphics"]),
    ("publication", &["publication", "pdf", "pub", "ps", "eps", "epub", "application/pdf", "application/postscript", "application/epub+zip"]),
    ("database", &["database", "db", "mdb", "accdb", "sqlite", "odb", "sql"]),
    ("file", &["file", "file share", "share", "folder"]),
    ("generic", &["generic", "other", "binary", "application/octet-stream"]),
    ("ftp", &["ftp", "ftps", "sftp", "file transfer"]),
    ("mailto", &["mailto", "mail", "email", "e-mail", "mail address"]),
    ("newsgroup", &["newsgroup", "news", "nntp", "snews", "usenet"]),
    ("telnet", &["telnet", "terminal", "tn3270", "rlogin", "ssh"]),
    ("gold-circle", &["gold circle"]),
    ("purple-diamond", &["purple diamond"]),
    ("blue-triangle", &["blue triangle"]),
    ("green-square", &["green square"]),
];

/// The node of a media type's family when no type of it is listed.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
const FAMILIES: [(&str, &str); 4] = [("image/", "graphic-bitmap"), ("audio/", "audio"), ("video/", "video"), ("text/", "text")];

/// The node a name stands for, if it is one of [`NAMES`] (or a node's id, with hyphens or spaces).
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
fn named(word: &str) -> Option<&'static str> {
    let spaced = word.replace(['-', '_'], " ");
    NAMES
        .iter()
        .find(|(stem, names)| *stem == word || stem.replace('-', " ") == spaced || names.iter().any(|n| *n == word || n.replace('-', " ") == spaced))
        .map(|(stem, _)| *stem)
}

/// The node of an address's path: its file's extension, else a plain page.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
fn of_path(path: &str) -> &'static str {
    let path = path.split(['?', '#']).next().unwrap_or("");
    let last = path.rsplit('/').next().unwrap_or("");
    match last.rsplit_once('.') {
        Some((name, ext)) if !name.is_empty() && !ext.is_empty() => named(ext).unwrap_or(PLAIN),
        _ => PLAIN,
    }
}

/// The node of `kind`.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
fn node_of(kind: &str) -> &'static str {
    let kind = kind.trim();
    if kind.is_empty() || kind.len() > MOST {
        return PLAIN;
    }
    let kind = kind.to_ascii_lowercase();
    // A media type with parameters: `text/html; charset=utf-8`.
    let kind = kind.split(';').next().unwrap_or("").trim();
    if let Some(stem) = named(kind) {
        return stem;
    }
    if let Some(ext) = kind.strip_prefix('.') {
        return named(ext).unwrap_or(PLAIN);
    }
    // An address: its scheme, then for a web or file address its path's extension.
    if let Some((scheme, rest)) = kind.split_once(':')
        && !scheme.is_empty()
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return match scheme {
            "http" | "https" => {
                // The query and fragment come off before the host, so a `?next=/a.png` names no file.
                let rest = rest.trim_start_matches('/');
                let rest = rest.split(['?', '#']).next().unwrap_or("");
                of_path(rest.split_once('/').map_or("", |(_, path)| path))
            }
            "file" => match of_path(rest) {
                PLAIN => "file",
                stem => stem,
            },
            other => named(other).unwrap_or(PLAIN),
        };
    }
    if kind.contains('/') {
        return FAMILIES.iter().find(|(prefix, _)| kind.starts_with(prefix)).map_or(PLAIN, |(_, stem)| *stem);
    }
    PLAIN
}

/// **The id of the Web Site Map master for a page or link of `kind`**: the node (`web-site-map.html`) or, with `links`, its hidden link form
/// (`web-site-map.html-links`). An unknown kind gives the plain page's.
#[cfg_attr(not(test), expect(dead_code, reason = "the site map wizard's, which is not built: the family's tests read it"))]
pub(crate) fn site_map_master(kind: &str, links: bool) -> &'static str {
    let stem = node_of(kind);
    let id = |node: &'static str, link: &'static str| if links { link } else { node };
    match stem {
        "home" => id("web-site-map.home", "web-site-map.home-links"),
        "website" => id("web-site-map.website", "web-site-map.website-links"),
        "search" => id("web-site-map.search", "web-site-map.search-links"),
        "image-map" => id("web-site-map.image-map", "web-site-map.image-map-links"),
        "style-sheet" => id("web-site-map.style-sheet", "web-site-map.style-sheet-links"),
        "script-client-side" => id("web-site-map.script-client-side", "web-site-map.script-client-side-links"),
        "script-server-side" => id("web-site-map.script-server-side", "web-site-map.script-server-side-links"),
        "web-services" => id("web-site-map.web-services", "web-site-map.web-services-links"),
        "xml" => id("web-site-map.xml", "web-site-map.xml-links"),
        "rss" => id("web-site-map.rss", "web-site-map.rss-links"),
        "graphic-bitmap" => id("web-site-map.graphic-bitmap", "web-site-map.graphic-bitmap-links"),
        "graphic-vector" => id("web-site-map.graphic-vector", "web-site-map.graphic-vector-links"),
        "audio" => id("web-site-map.audio", "web-site-map.audio-links"),
        "video" => id("web-site-map.video", "web-site-map.video-links"),
        "multimedia" => id("web-site-map.multimedia", "web-site-map.multimedia-links"),
        "applet" => id("web-site-map.applet", "web-site-map.applet-links"),
        "plug-in" => id("web-site-map.plug-in", "web-site-map.plug-in-links"),
        "program" => id("web-site-map.program", "web-site-map.program-links"),
        "archive" => id("web-site-map.archive", "web-site-map.archive-links"),
        "text" => id("web-site-map.text", "web-site-map.text-links"),
        "document" => id("web-site-map.document", "web-site-map.document-links"),
        "spreadsheet" => id("web-site-map.spreadsheet", "web-site-map.spreadsheet-links"),
        "presentation" => id("web-site-map.presentation", "web-site-map.presentation-links"),
        "project" => id("web-site-map.project", "web-site-map.project-links"),
        "diagram" => id("web-site-map.diagram", "web-site-map.diagram-links"),
        "publication" => id("web-site-map.publication", "web-site-map.publication-links"),
        "database" => id("web-site-map.database", "web-site-map.database-links"),
        "file" => id("web-site-map.file", "web-site-map.file-links"),
        "generic" => id("web-site-map.generic", "web-site-map.generic-links"),
        "ftp" => id("web-site-map.ftp", "web-site-map.ftp-links"),
        "mailto" => id("web-site-map.mailto", "web-site-map.mailto-links"),
        "newsgroup" => id("web-site-map.newsgroup", "web-site-map.newsgroup-links"),
        "telnet" => id("web-site-map.telnet", "web-site-map.telnet-links"),
        "gold-circle" => id("web-site-map.gold-circle", "web-site-map.gold-circle-links"),
        "purple-diamond" => id("web-site-map.purple-diamond", "web-site-map.purple-diamond-links"),
        "blue-triangle" => id("web-site-map.blue-triangle", "web-site-map.blue-triangle-links"),
        "green-square" => id("web-site-map.green-square", "web-site-map.green-square-links"),
        _ => id("web-site-map.html", "web-site-map.html-links"),
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_systems/site_map/kinds/tests.rs"]
pub(in crate::stencil::families::tables::family_software_systems) mod tests;
