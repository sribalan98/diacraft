//! The bounds of the help crate: every size a text may reach, the same for every path the text arrives by.

// ---- the caps. Only this file sets them; a later change comes with a counted test that shows why.

/// The most bytes of one topic's file (header and body): past it the checker refuses the topic and the app shows "This topic cannot be shown".
pub const MAX_TOPIC_BYTES: usize = 256 * 1024;
/// The most topics a bundle holds: the rest are ignored.
pub const MAX_TOPICS: usize = 1_000;
/// The most bytes of one language's topics together (the web's rule for a file): past it a bundle is refused.
pub const MAX_BUNDLE_BYTES: usize = 4 * 1024 * 1024;
/// The most bytes of one line of a topic: past it the topic is refused.
pub const MAX_LINE_BYTES: usize = 16 * 1024;
/// The most bytes of a topic's header: past it the topic is refused.
pub const MAX_HEADER_BYTES: usize = 8 * 1024;
/// The most blocks of a topic: the rest are dropped, and the topic says it is cut short.
pub const MAX_BLOCKS: usize = 4_000;
/// The most spans (emphasis, code and links, nested ones counted) in one run of text: the rest of the run is dropped.
pub const MAX_SPANS: usize = 512;
/// The most levels of a list.
pub const MAX_LIST_DEPTH: usize = 2;
/// The most columns of a table.
pub const MAX_TABLE_COLUMNS: usize = 6;
/// The most rows of a table, the header row counted.
pub const MAX_TABLE_ROWS: usize = 60;
/// The most bytes of a link's target: a longer link is shown as its text.
pub const MAX_TARGET_BYTES: usize = 512;
/// The most characters of a query that are read.
pub const MAX_QUERY_CHARS: usize = 255;
/// The most words of a query that are read.
pub const MAX_QUERY_WORDS: usize = 16;
/// The most candidates a ranking scores: the rest are not looked at.
pub const MAX_SCORED: usize = 2_000;
/// The most command rows of the search list.
pub const MAX_COMMAND_ROWS: usize = 5;
/// The most recent-drawing rows of the search list.
pub const MAX_DRAWING_ROWS: usize = 5;
/// The help row of the search list: one.
pub const HELP_ROWS: usize = 1;
/// The most topics a search of the help returns.
pub const MAX_TOPIC_RESULTS: usize = 50;
/// The most words a topic index holds for one language: the rest are not indexed.
pub const MAX_INDEX_WORDS: usize = 400_000;
/// The most places a history holds: the oldest is dropped.
pub const MAX_HISTORY: usize = 64;
/// The most rows of the tips table and of the help map each: the rest are skipped.
pub const MAX_TIPS_ROWS: usize = 5_000;
/// The most rows of the help map.
pub const MAX_MAP_ROWS: usize = 5_000;
/// The most characters of a tip's description.
pub const MAX_DESCRIPTION_CHARS: usize = 400;
/// The most keywords of a tip.
pub const MAX_KEYWORDS: usize = 32;
/// The most `aliases` of one topic: the rest are dropped.
pub const MAX_ALIASES: usize = 32;
/// The most bytes of a help catalog's file (a catalog is refused whole past it).
pub const MAX_CATALOG_BYTES: usize = 2 * 1024 * 1024;
/// The most rows of a help catalog: the rest are skipped.
pub const MAX_CATALOG_ROWS: usize = 20_000;
/// The most bytes of one row of a table or a catalog: the row is skipped.
pub const MAX_ROW_BYTES: usize = 16 * 1024;
/// The most bytes of the body of a feedback address, percent-encoded: it is cut at a character.
pub const MAX_FEEDBACK_BODY_BYTES: usize = 1_500;
/// How long the pointer rests on a control before its tip shows, in milliseconds.
pub const TIP_REST_MS: u64 = 600;
/// How long a tip stays, in milliseconds.
pub const TIP_SHOWN_MS: u64 = 30_000;
/// The most bytes the help code and its tables may add to the web module (measured by the site's web build, which compares it with this).
pub const WEB_BUDGET_BYTES: usize = 256 * 1024;
