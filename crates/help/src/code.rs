//! What a rule of the help format says is wrong.

use std::fmt;

/// What a rule of the help format says is wrong. A [`Problem`](crate::Problem) carries one, with the line it was found on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Code {
    // sizes
    /// The topic is larger than [`MAX_TOPIC_BYTES`](crate::MAX_TOPIC_BYTES).
    TopicTooLarge,
    /// A line is longer than [`MAX_LINE_BYTES`](crate::MAX_LINE_BYTES).
    LineTooLong,
    /// The header is larger than [`MAX_HEADER_BYTES`](crate::MAX_HEADER_BYTES).
    HeaderTooLarge,
    /// More than [`MAX_BLOCKS`](crate::MAX_BLOCKS) blocks.
    TooManyBlocks,
    /// More than [`MAX_SPANS`](crate::MAX_SPANS) spans in a run of text.
    TooManySpans,
    /// More than [`MAX_TOPICS`](crate::MAX_TOPICS) topics, or the topics hold more than [`MAX_BUNDLE_BYTES`](crate::MAX_BUNDLE_BYTES).
    BundleTooLarge,
    /// Two topics with one id.
    TopicDuplicate,
    /// More than [`MAX_ALIASES`](crate::MAX_ALIASES) aliases.
    TooManyAliases,
    /// An alias that is the id of a topic.
    AliasTaken,
    /// An alias that a topic lists already.
    AliasRepeated,
    // header
    /// The file has no header.
    NoHeader,
    /// The header's closing line is missing.
    HeaderNotClosed,
    /// A header line is not `key: value`.
    HeaderLine,
    /// A header key the format does not have.
    HeaderUnknownKey,
    /// A header key written twice.
    HeaderDuplicateKey,
    /// A header key that is required is missing.
    HeaderMissing,
    /// A header value that is not valid for its key.
    HeaderValue,
    /// A header value that is too long or too short.
    HeaderLength,
    // blocks
    /// HTML in a topic.
    Html,
    /// A setext heading (a line underlined with `=` or `-`).
    Setext,
    /// A thematic break (a line of dashes, stars or underscores).
    ThematicBreak,
    /// An indented line outside a list.
    IndentedLine,
    /// A control character in the text.
    ControlCharacter,
    /// A heading of a level other than two or three.
    HeadingLevel,
    /// A heading with no text.
    HeadingEmpty,
    /// An anchor that is not `{#word-word}` at the end of the heading.
    AnchorSyntax,
    /// Two headings with one anchor.
    AnchorDuplicate,
    /// A heading with no ASCII letter or digit to make an anchor from.
    AnchorEmpty,
    /// A list nested more than [`MAX_LIST_DEPTH`](crate::MAX_LIST_DEPTH) levels.
    ListTooDeep,
    /// A list line indented other than by two spaces a level.
    ListIndent,
    /// A numbered and a bulleted item in one list.
    ListMarkerMix,
    /// A note inside a note.
    NoteNested,
    /// An empty line inside a note.
    NoteBlank,
    /// A code block never closed.
    CodeUnclosed,
    /// A code block's language other than `text`, `sh` or `json`.
    CodeLanguage,
    /// A table row with another number of cells than the header.
    TableShape,
    /// A table wider than [`MAX_TABLE_COLUMNS`](crate::MAX_TABLE_COLUMNS).
    TableTooWide,
    /// A table taller than [`MAX_TABLE_ROWS`](crate::MAX_TABLE_ROWS).
    TableTooTall,
    /// A table whose second row is not the separator row.
    TableSeparator,
    /// A picture that does not stand alone on its line.
    PictureAlone,
    /// A picture line that is not `![alt](site:name)`.
    PictureSyntax,
    /// A picture with no alt text.
    PictureAlt,
    /// A picture whose name is not a hashed-picture name.
    PictureName,
    // inlines
    /// An emphasis opened and never closed.
    UnclosedEmphasis,
    /// A backtick that opens code that is never closed.
    UnclosedCode,
    /// A `[` that makes no link, or a `]` that closes none.
    UnmatchedBracket,
    /// An emphasis, code span or link with nothing in it.
    EmptySpan,
    /// Emphasis nested more than once.
    EmphasisNesting,
    /// A run of four or more stars.
    StarRun,
    /// A backslash before a character that is not escaped.
    UnknownEscape,
    /// A link inside a link.
    LinkInLink,
    /// A link target longer than [`MAX_TARGET_BYTES`](crate::MAX_TARGET_BYTES).
    TargetTooLong,
    /// A link target that is none of the kinds.
    TargetSyntax,
    /// A web address that is not on an allowed site.
    TargetWeb,
    /// A `key:` target that is not a key.
    TargetKey,
    /// A `topic:`, `ctl:` or `cmd:` target that is not an id, or a `#` that is not an anchor.
    TargetId,
    // tables of rows
    /// A row with the wrong number of columns.
    RowColumns,
    /// A row with an empty key or place.
    RowKey,
    /// Two rows with one key.
    RowDuplicate,
    /// A row with an escape the format does not have.
    RowEscape,
    /// A row longer than [`MAX_ROW_BYTES`](crate::MAX_ROW_BYTES).
    RowTooLong,
    /// A control character in a row.
    RowControl,
    /// More rows than a table holds.
    TooManyRows,
    /// A description longer than [`MAX_DESCRIPTION_CHARS`](crate::MAX_DESCRIPTION_CHARS), or missing.
    DescriptionLength,
    /// More than [`MAX_KEYWORDS`](crate::MAX_KEYWORDS) keywords.
    TooManyKeywords,
    /// A help map place that is none of the kinds.
    PlaceSyntax,
    /// A help map target that is neither a topic, a topic and an anchor, nor `none` with a note.
    MapTarget,
    // catalogs
    /// A catalog larger than [`MAX_CATALOG_BYTES`](crate::MAX_CATALOG_BYTES).
    CatalogTooLarge,
    /// A catalog row with a context the format does not have.
    CatalogContext,
    /// A catalog row with an empty source or translation.
    CatalogEmpty,
    /// A bidirectional embedding or override character in a translation.
    CatalogBidi,
    /// A translation that Help Markdown refuses.
    TranslationMarkup,
    /// A translation whose link targets differ from the English.
    TranslationTargets,
    /// A translation whose code spans differ from the English.
    TranslationCode,
    /// A translation of keywords that is not words.
    TranslationWords,
    // the packed file
    /// A packed bundle that does not follow its format.
    PackFormat,
}

impl Code {
    /// The words of the rule, for a person who has to fix the file. They hold no line and no text of the file.
    #[expect(clippy::too_many_lines, reason = "message table: one arm per message")]
    pub const fn words(self) -> &'static str {
        match self {
            Code::TopicTooLarge => "the topic is larger than a topic may be (256 KiB)",
            Code::LineTooLong => "a line is longer than a line may be (16 KiB)",
            Code::HeaderTooLarge => "the header is larger than a header may be (8 KiB)",
            Code::TooManyBlocks => "the topic has more than 4,000 blocks; the rest is cut",
            Code::TooManySpans => "a run of text has more than 512 spans of emphasis, code and links; the rest of it is cut",
            Code::BundleTooLarge => "the topics are more than a bundle may hold",
            Code::TopicDuplicate => "two topics have the same id",
            Code::TooManyAliases => "more than 32 aliases; the rest are dropped",
            Code::AliasTaken => "an alias is the id of a topic: an id is one topic's own or one topic's alias",
            Code::AliasRepeated => "two entries of `aliases` name the same id",
            Code::NoHeader => "the file does not start with a header (a line of three dashes, `key: value` lines, a line of three dashes)",
            Code::HeaderNotClosed => "the header is never closed by a line of three dashes",
            Code::HeaderLine => "a header line is not `key: value`",
            Code::HeaderUnknownKey => "unknown header key",
            Code::HeaderDuplicateKey => "a header key is written twice",
            Code::HeaderMissing => "a required header key is missing",
            Code::HeaderValue => "a header value is not valid",
            Code::HeaderLength => "a header value has the wrong length",
            Code::Html => "HTML is not allowed in help: write Help Markdown",
            Code::Setext => "a heading underlined with = or - is not allowed: start the line with ## or ###",
            Code::ThematicBreak => "a line of dashes, stars or underscores is not allowed",
            Code::IndentedLine => {
                "an indented line is not allowed here: there is no indented code, and a list item is indented by two spaces a level"
            }
            Code::ControlCharacter => "a control character is not allowed in the text",
            Code::HeadingLevel => "a heading starts with ## or ###: the topic's title comes from its header",
            Code::HeadingEmpty => "a heading has no text",
            Code::AnchorSyntax => "an anchor is {#words-with-dashes} at the end of the heading",
            Code::AnchorDuplicate => "two headings have the same anchor",
            Code::AnchorEmpty => "a heading with no ASCII letter or digit needs an anchor: end it with {#words-with-dashes}",
            Code::ListTooDeep => "a list goes more than two levels deep",
            Code::ListIndent => "a list line is indented other than by two spaces for each level",
            Code::ListMarkerMix => "a numbered and a bulleted item are mixed in one list: end the list with a blank line",
            Code::NoteNested => "a note inside a note is not allowed",
            Code::NoteBlank => "an empty line inside a note is not allowed: end the note with a blank line",
            Code::CodeUnclosed => "a code block is never closed by a line of three backticks",
            Code::CodeLanguage => "a code block's language is `text`, `sh` or `json`",
            Code::TableShape => "a table row has another number of cells than the header",
            Code::TableTooWide => "a table has more than six columns",
            Code::TableTooTall => "a table has more than sixty rows",
            Code::TableSeparator => "a table's second row is a separator row, like |---|---|",
            Code::PictureAlone => "a picture stands alone on its line",
            Code::PictureSyntax => "a picture is written ![alt text](site:name)",
            Code::PictureAlt => "a picture has no alt text",
            Code::PictureName => "a picture's name is lowercase words with dashes",
            Code::UnclosedEmphasis => "emphasis is opened and never closed: write \\* for a star that is only a star",
            Code::UnclosedCode => "a backtick opens code that is never closed: write \\` for a backtick that is only a backtick",
            Code::UnmatchedBracket => "a bracket makes no link: write \\[ or \\] for a bracket that is only a bracket",
            Code::EmptySpan => "emphasis, code or a link has nothing in it",
            Code::EmphasisNesting => "emphasis is nested more than once",
            Code::StarRun => "four or more stars in a row: write \\* for a star that is only a star",
            Code::UnknownEscape => "a backslash before a character that is not escaped: the escapes are \\* \\[ \\] \\( \\) \\` \\| and \\\\",
            Code::LinkInLink => "a link inside a link is not allowed",
            Code::TargetTooLong => "a link target is longer than 512 bytes",
            Code::TargetSyntax => "a link target is topic:, #, ctl:, cmd:, key: or a web address on an allowed site",
            Code::TargetWeb => "a web address that is not on an allowed site",
            Code::TargetKey => "a key: target is not a key such as Cmd+Shift+Z or F1",
            Code::TargetId => {
                "a link target is not an id (a topic's lowercase words with dashes, a control's CamelCase name, a command's dotted name)"
            }
            Code::RowColumns => "a row has the wrong number of columns",
            Code::RowKey => "a row has an empty key",
            Code::RowDuplicate => "two rows have the same key",
            Code::RowEscape => "a row has an escape the format does not have: the escapes are \\n, \\t and \\\\",
            Code::RowTooLong => "a row is longer than a row may be (16 KiB)",
            Code::RowControl => "a row has a control character",
            Code::TooManyRows => "more rows than the table holds; the rest are skipped",
            Code::DescriptionLength => "a description is empty or longer than 400 characters",
            Code::TooManyKeywords => "more than 32 keywords",
            Code::PlaceSyntax => "a place is not ribbon:, group:, tab:, dialog:, pane:, backstage:, window: or cmd: with a name",
            Code::MapTarget => "a target is a topic id, a topic id and #anchor, or none with a note that says why",
            Code::CatalogTooLarge => "the catalog is larger than a catalog may be (2 MiB)",
            Code::CatalogContext => "a catalog row has a context the help format does not have",
            Code::CatalogEmpty => "a catalog row has an empty source or translation",
            Code::CatalogBidi => "a translation holds a bidirectional embedding or override character",
            Code::TranslationMarkup => "a translation is not valid Help Markdown",
            Code::TranslationTargets => "a translation changes the link targets of the English",
            Code::TranslationCode => "a translation changes the code spans of the English",
            Code::TranslationWords => "a translation of keywords is not words",
            Code::PackFormat => "a packed bundle does not follow its format",
        }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.words())
    }
}
