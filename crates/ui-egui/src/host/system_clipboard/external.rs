//! Which of the formats another program offers a paste takes, by the names the system lists, best first.
//!
//! Our rule. *Order*: SVG; EMF, under a registered or MIME name, else Windows' metafile handle (`CF_ENHMETAFILE`, read as the EMF it holds);
//! WMF, under a registered or MIME name (the old Windows metafile handle, `CF_METAFILEPICT`, is not read); PNG; a device-independent bitmap (Windows' `CF_DIB` or `CF_DIBV5`, whichever the program put there: the one listed first, since the system lists the
//! formats it makes of the other after it); a BMP; TIFF; JPEG; GIF (below every picture that is drawn, since a GIF shows as a placeholder); HTML; rich text; plain text; and a list of files. Only the format taken is read. **A list of
//! files that holds a picture is tried before the plain text and the pictures**, and a list that holds none keeps
//! the place above (`offer.rs`).

use diacraft_clipboard::{CustomFormat, Format, PNG_WINDOWS_NAME, TEXT_MIME_NAMES};
use diacraft_engine::external::Kind;

use super::offer::Platform;

/// A format to read, and what its bytes are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Candidate {
    pub format: Format,
    pub kind: Kind,
}

/// A format of the name `listed` on `platform`: the names of the other systems are placeholders no program offers.
fn named(listed: &str, platform: Platform) -> Option<Format> {
    let at = |own: Platform, other: &'static str| if platform == own { listed } else { other };
    let windows = at(Platform::Windows, "DiaCraft Read");
    let mac = at(Platform::Mac, "app.diacraft.read");
    let mime = at(Platform::Unix, "application/x-diacraft-read");
    CustomFormat::new(windows, mac, mime).ok().map(Format::Custom)
}

/// The clipboard's own format for a listed name that stands for one.
fn standard(kind: Kind, name: &str, platform: Platform) -> Option<Format> {
    match name {
        _ if kind == Kind::DropFiles => Some(Format::FileList),
        "public.file-url" | "text/uri-list" => Some(Format::FileList),
        "image/png" if platform == Platform::Unix => Some(Format::Png),
        "public.png" => Some(Format::Png),
        // The metafile handle, read as the EMF it holds.
        "CF_ENHMETAFILE" if platform == Platform::Windows => Some(Format::Emf),
        // Windows registers names without regard to case.
        _ if platform == Platform::Windows && name.eq_ignore_ascii_case(PNG_WINDOWS_NAME) => Some(Format::Png),
        _ => None,
    }
}

/// The first of `listed` that `wanted` names: Windows registers names without regard to case, and a MIME type is the same with parameters after it.
fn find<'a>(listed: &'a [String], platform: Platform, wanted: &str) -> Option<&'a str> {
    listed.iter().map(String::as_str).find(|name| match platform {
        Platform::Windows => name.eq_ignore_ascii_case(wanted),
        Platform::Mac => *name == wanted,
        Platform::Unix => name.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case(wanted),
    })
}

/// The kinds a system offers under names of its own, each in the order to look for them.
fn names(platform: Platform) -> &'static [(Kind, &'static [&'static str])] {
    match platform {
        Platform::Windows => &[
            (Kind::Svg, &["image/svg+xml"]),
            (Kind::Emf, &["image/x-emf", "image/emf", "CF_ENHMETAFILE"]),
            (Kind::Wmf, &["image/x-wmf", "image/wmf"]),
            (Kind::Png, &["PNG", "image/png"]),
            (Kind::Dib, &["CF_DIB", "CF_DIBV5"]),
            (Kind::Bmp, &["image/bmp"]),
            (Kind::Tiff, &["image/tiff"]),
            (Kind::Jpeg, &["JFIF", "image/jpeg"]),
            (Kind::Gif, &["image/gif"]),
            (Kind::CfHtml, &["HTML Format"]),
            (Kind::Rtf, &["Rich Text Format"]),
            (Kind::Text, &["CF_UNICODETEXT", "CF_TEXT"]),
            (Kind::DropFiles, &["CF_HDROP"]),
        ],
        Platform::Mac => &[
            (Kind::Svg, &["public.svg-image"]),
            (Kind::Png, &["public.png"]),
            (Kind::Bmp, &["com.microsoft.bmp"]), // brand-ok: the type name macOS defines for a bitmap file
            (Kind::Tiff, &["public.tiff"]),
            (Kind::Jpeg, &["public.jpeg"]),
            (Kind::Html, &["public.html"]),
            (Kind::Rtf, &["public.rtf"]),
            (Kind::Text, &["public.utf8-plain-text"]),
            (Kind::UriList, &["public.file-url"]),
        ],
        Platform::Unix => &[
            (Kind::Svg, &["image/svg+xml"]),
            (Kind::Emf, &["image/x-emf", "image/emf"]),
            (Kind::Wmf, &["image/x-wmf", "image/wmf"]),
            (Kind::Png, &["image/png"]),
            (Kind::Bmp, &["image/bmp", "image/x-bmp", "image/x-ms-bmp"]),
            (Kind::Tiff, &["image/tiff"]),
            (Kind::Jpeg, &["image/jpeg"]),
            (Kind::Gif, &["image/gif"]),
            (Kind::Html, &["text/html"]),
            (Kind::Rtf, &["text/rtf", "application/rtf", "text/richtext"]),
            (Kind::Text, &TEXT_MIME_NAMES),
            (Kind::UriList, &["text/uri-list", "x-special/gnome-copied-files"]),
        ],
    }
}

/// The formats to try, best first, of the names the clipboard lists.
pub(super) fn candidates(listed: &[String], platform: Platform) -> Vec<Candidate> {
    let mut out = Vec::new();
    for (kind, wanted) in names(platform) {
        let candidate = if *kind == Kind::Dib {
            // Whichever the program put there: the one listed first.
            listed.iter().find_map(|name| match name.as_str() {
                "CF_DIB" => Some(Format::Dib),
                "CF_DIBV5" => Some(Format::DibV5),
                _ => None,
            })
        } else if *kind == Kind::Text {
            let offered = listed.iter().any(|name| match platform {
                Platform::Unix => wanted.contains(&name.as_str()),
                _ => wanted.iter().any(|w| name.eq_ignore_ascii_case(w)),
            });
            offered.then_some(Format::Text)
        } else {
            wanted.iter().find_map(|w| find(listed, platform, w)).and_then(|name| standard(*kind, name, platform).or_else(|| named(name, platform)))
        };
        if let Some(format) = candidate {
            out.push(Candidate { format, kind: *kind });
        }
    }
    out
}

/// What there is on a Windows clipboard that this build reads no bytes of, in words, for when nothing else is taken: the old metafile handle
/// (`CF_METAFILEPICT`, listed by its number), when no enhanced one (`CF_ENHMETAFILE`), which is read, is listed beside it. The system makes each of the two
/// from the other and lists both, so this is said only of a clipboard that holds the old one alone.
pub(super) fn unread(listed: &[String], platform: Platform) -> Option<String> {
    let old = |n: &String| matches!(n.as_str(), "format 3" | "CF_METAFILEPICT");
    let metafile = platform == Platform::Windows && listed.iter().any(old) && !listed.iter().any(|n| n == "CF_ENHMETAFILE");
    metafile.then(|| "a Windows metafile there cannot be read by this build".to_owned())
}
