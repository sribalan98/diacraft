//! The kinds of picture a data address may be (S-R37).

use super::svg_root;
use crate::read::sniff::PNG_SIGNATURE;

/// The kinds of picture a data address may be (S-R37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Webp,
    Svg,
}

impl Kind {
    pub(super) fn of_mime(mime: &str) -> Option<Kind> {
        match mime.to_ascii_lowercase().as_str() {
            "image/png" => Some(Kind::Png),
            "image/jpeg" | "image/jpg" => Some(Kind::Jpeg),
            "image/gif" => Some(Kind::Gif),
            "image/bmp" => Some(Kind::Bmp),
            "image/webp" => Some(Kind::Webp),
            "image/svg+xml" => Some(Kind::Svg),
            _ => None,
        }
    }

    pub(super) fn content_type(self) -> &'static str {
        match self {
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Gif => "image/gif",
            Kind::Bmp => "image/bmp",
            Kind::Webp => "image/webp",
            Kind::Svg => "image/svg+xml",
        }
    }

    pub(super) fn extension(self) -> &'static str {
        match self {
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Gif => "gif",
            Kind::Bmp => "bmp",
            Kind::Webp => "webp",
            Kind::Svg => "svg",
        }
    }

    /// Whether the first bytes are this kind's (S-R37: a picture that is not what its type says is dropped).
    pub(super) fn is(self, b: &[u8]) -> bool {
        match self {
            Kind::Png => b.starts_with(&PNG_SIGNATURE),
            Kind::Jpeg => b.starts_with(&[0xFF, 0xD8]),
            Kind::Gif => b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a"),
            Kind::Bmp => b.starts_with(b"BM"),
            Kind::Webp => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
            Kind::Svg => svg_root(b).is_some(),
        }
    }
}
