//! Offline help for an app, bounded and never networked: what the app needs to show its help, and what its checker needs to hold it to the rules.
//!
//! [`md`] reads Help Markdown and its [`header`] with one parser for the check in CI and for the pane, so what passes the check is what
//! the pane draws ([`parse`] has an example). [`catalog`] reads and applies translations, [`fold`] folds text for matching, [`rank`] and
//! [`index`] rank commands and topics against a query, and [`tables`] reads the tips, the map and the sections of a help tree. [`url`],
//! [`chord`] and [`nav`] handle links, keys and history, [`host`] holds the values of the app that uses the crate, and [`Bundle`] is a
//! help tree read for use.
//!
//! Nothing here panics, opens a file or a connection, or runs without bound: every size is a named constant (`limits.rs`) on every path a
//! text arrives by, and work is linear in the bytes read. The crate names no app and has no TOML, serde or logging.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod catalog;
pub mod chord;
pub mod fold;
pub mod header;
pub mod host;
pub mod index;
pub mod md;
pub mod nav;
pub mod rank;
pub mod tables;
pub mod url;

mod block;
mod bundle;
mod code;
mod embedded;
mod inline;
mod limits;
mod problem;

pub use bundle::{Bundle, Parts, from_parts};
pub use code::Code;
pub use embedded::{embedded, embedded_topics};
pub use header::{Alias, Header, KeyLines, SiteFields};
pub use limits::{
    HELP_ROWS, MAX_ALIASES, MAX_BLOCKS, MAX_BUNDLE_BYTES, MAX_CATALOG_BYTES, MAX_CATALOG_ROWS, MAX_COMMAND_ROWS, MAX_DESCRIPTION_CHARS,
    MAX_DRAWING_ROWS, MAX_FEEDBACK_BODY_BYTES, MAX_HEADER_BYTES, MAX_HISTORY, MAX_INDEX_WORDS, MAX_KEYWORDS, MAX_LINE_BYTES, MAX_LIST_DEPTH,
    MAX_MAP_ROWS, MAX_QUERY_CHARS, MAX_QUERY_WORDS, MAX_ROW_BYTES, MAX_SCORED, MAX_SPANS, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS, MAX_TARGET_BYTES,
    MAX_TIPS_ROWS, MAX_TOPIC_BYTES, MAX_TOPIC_RESULTS, MAX_TOPICS, TIP_REST_MS, TIP_SHOWN_MS, WEB_BUDGET_BYTES,
};
pub use md::{Block, CodeLang, Doc, Item, List, Parsed, Span, Target, Text, Topic, parse};
pub use problem::{MAX_PROBLEMS, Problem};

pub(crate) use problem::report;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/help/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/help/src/lib/kani_proofs.rs"]
mod kani_proofs;
