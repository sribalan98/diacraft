//! The kind of a Markdown page and the limits it sets, from one table of path patterns.
//!
//! The limits are those of the docs style guide, section 1. A page takes the kind of the first row that matches its path.

/// The limits of pages written for people who draw.
pub(super) const PLAIN_LIMITS: Limits = Limits { sentence: 30, block: 60, cell: 25 };

/// The pages the style guide names, and the folders it puts whole under one kind. In a pattern, a segment may hold one `*`, a
/// first segment `**` stands for any folders, and a last segment `**` for any rest of the path.
const NAMED: &[(&str, Kind)] = &[
    ("**/AGENTS.md", Kind::Rules),
    (".github/pull_request_template.md", Kind::Plain),
    (".*/**", Kind::Rules),
    ("README.md", Kind::Plain),
    ("ROADMAP.md", Kind::Plain),
    ("SECURITY.md", Kind::Plain),
    ("CONTRIBUTING.md", Kind::Plain),
    ("ATTRIBUTION.md", Kind::Record),
    ("help/topics/**", Kind::HelpTopic),
    ("help/README.md", Kind::Contributor),
    ("i18n/README.md", Kind::Contributor),
    ("docs/stencils.md", Kind::Plain),
    ("docs/cli.md", Kind::Reference),
    ("docs/mcp.md", Kind::Reference),
    ("docs/scene-json-import.md", Kind::Reference),
    ("docs/provenance.md", Kind::Record),
    ("docs/gaps.md", Kind::Status),
    ("docs/*-parity.md", Kind::Status),
    ("docs/parity-*.md", Kind::Status),
    ("docs/development.md", Kind::Contributor),
    ("docs/releasing.md", Kind::Contributor),
    ("docs/website.md", Kind::Contributor),
    ("docs/web-app.md", Kind::Contributor),
    ("docs/branding.md", Kind::Contributor),
    ("docs/translating.md", Kind::Contributor),
    ("docs/forked-dependencies.md", Kind::Contributor),
    ("docs/code-conventions.md", Kind::Contributor),
    ("docs/writing-style.md", Kind::Contributor),
    ("docs/architecture.md", Kind::LowLevel),
    ("docs/control-protocol.md", Kind::LowLevel),
    ("docs/recalculation.md", Kind::LowLevel),
    ("docs/diacraft-format.md", Kind::LowLevel),
    ("docs/editing-commands.md", Kind::LowLevel),
    ("docs/testing.md", Kind::LowLevel),
    ("docs/proofs.md", Kind::LowLevel),
    ("docs/commands/**", Kind::LowLevel),
    ("docs/design/**", Kind::LowLevel),
    ("crates/*/README.md", Kind::LowLevel),
];

/// Where a page the rows above do not name lands: a root page holds rules, a new page of `docs/` is for contributors, and
/// everything else is exact low-level detail.
const FALLBACK: &[(&str, Kind)] = &[("*.md", Kind::Rules), ("docs/*.md", Kind::Contributor), ("**", Kind::LowLevel)];

/// Who a page is written for. It decides the limits and which rules hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Plain,
    Reference,
    Status,
    Contributor,
    LowLevel,
    /// Instructions for the tools and people who work on the project.
    Rules,
    /// A dated or sourced list that only grows: attributions, provenance.
    Record,
    HelpTopic,
}

/// The most words a sentence, a paragraph or list item, and a table cell may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub sentence: usize,
    pub block: usize,
    pub cell: usize,
}

impl Kind {
    pub const ALL: [Kind; 8] =
        [Kind::Plain, Kind::Reference, Kind::Status, Kind::Contributor, Kind::LowLevel, Kind::Rules, Kind::Record, Kind::HelpTopic];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Plain => "plain",
            Kind::Reference => "reference",
            Kind::Status => "status",
            Kind::Contributor => "contributor",
            Kind::LowLevel => "low-level",
            Kind::Rules => "rules",
            Kind::Record => "record",
            Kind::HelpTopic => "help topic",
        }
    }

    pub fn limits(self) -> Limits {
        match self {
            Kind::Plain | Kind::HelpTopic => PLAIN_LIMITS,
            Kind::Reference | Kind::Status => Limits { sentence: 40, block: 80, cell: 40 },
            Kind::Contributor | Kind::Rules | Kind::Record => Limits { sentence: 40, block: 100, cell: 60 },
            Kind::LowLevel => Limits { sentence: 40, block: 150, cell: 80 },
        }
    }
}

/// The kind of the page at `path` (from the root, with `/`).
pub fn kind_of(path: &str) -> Kind {
    NAMED.iter().chain(FALLBACK).find(|(pattern, _)| matches(pattern, path)).map_or(Kind::LowLevel, |&(_, kind)| kind)
}

/// Whether a row other than the fallbacks names the page.
pub fn is_named(path: &str) -> bool {
    NAMED.iter().any(|(pattern, _)| matches(pattern, path))
}

/// Whether `path` is a crate's README, whose first paragraph is for people.
pub(super) fn is_crate_readme(path: &str) -> bool {
    matches("crates/*/README.md", path)
}

fn matches(pattern: &str, path: &str) -> bool {
    if let Some(name) = pattern.strip_prefix("**/") {
        return path.rsplit('/').next().is_some_and(|last| segment_matches(name, last));
    }
    let mut parts = path.split('/');
    let mut want = pattern.split('/').peekable();
    while let Some(segment) = want.next() {
        if segment == "**" && want.peek().is_none() {
            return parts.next().is_some();
        }
        if !parts.next().is_some_and(|part| segment_matches(segment, part)) {
            return false;
        }
    }
    parts.next().is_none()
}

fn segment_matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        Some((head, tail)) => name.len() >= head.len() + tail.len() && name.starts_with(head) && name.ends_with(tail),
        None => pattern == name,
    }
}
