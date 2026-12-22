//! The formats of a drawing, made safe to compute with: every number finite and inside bounds, every name cut short.
//!
//! A drawing is hostile, and so are the numbers in its cells: NaN, infinity, 1E300. Nothing after this module divides or multiplies
//! a value from a drawing without it having come through here. A bad number reads as its default and the layout says so with a
//! [`Note::BadNumber`](crate::Note::BadNumber), since a drawing that holds one is damaged, and no file does (the census's values
//! are all finite).

mod block_style;
mod para_style;
mod run_style;
mod sanitizer;

pub(crate) use block_style::BlockStyle;
pub(crate) use para_style::{Align, ParaStyle, TabAlign};
pub(crate) use run_style::{Decor, RunStyle, short};
pub(crate) use sanitizer::Sanitizer;

/// Does a face name say that no face is named: empty, or the number 0?
pub(crate) fn no_name(name: &str) -> bool {
    let n = name.trim();
    n.is_empty() || n == "0"
}

/// Is a culture name Japanese or Korean? Its primary language subtag says so, in any case, with `-` or `_` after it (`ja-JP`, `ko_KR`, `JA`, `jpn`, `kor`).
/// An empty name, `x-none` and every other language say no. In vertical text such a run is underlined on the right of its column (`vertical.rs`,
pub(crate) fn japanese_or_korean(lang: &str) -> bool {
    let primary = lang.split(['-', '_']).next().unwrap_or_default();
    ["ja", "jpn", "ko", "kor"].iter().any(|tag| primary.eq_ignore_ascii_case(tag))
}
