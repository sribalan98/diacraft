//! The findings of one page: each unit against the limits and the rules of the page's kind.

mod scope;

use std::collections::BTreeSet;

use super::blocks::{self, Block, BlockKind, DatedTable};
use super::kind::{Limits, PLAIN_LIMITS};
use super::{ids, inline, sentence};
use scope::Scope;

/// The most words an evidence cell of a status page may hold.
const EVIDENCE_WORDS: usize = 80;
/// Words that go stale in a page that says what is true.
const TIME_WORDS: &[&str] = &["now", "yet", "since", "currently", "new"];

/// A rule of the style guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Sentence,
    Paragraph,
    Cell,
    Id,
    HistoryHeading,
    DatedRows,
    SinceLine,
    TimeWord,
    Nesting,
    Unreadable,
    Unclosed,
}

/// One break of a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub rule: Rule,
    pub detail: String,
}

/// What the check made of one page.
#[derive(Debug, Clone, Default)]
pub struct Checked {
    /// The findings, in line order.
    pub findings: Vec<Finding>,
    /// How many generated blocks it skipped.
    pub generated: usize,
    /// How many units it read outside them.
    pub units: usize,
}

impl Rule {
    pub const ALL: [Rule; 11] = [
        Rule::Sentence,
        Rule::Paragraph,
        Rule::Cell,
        Rule::Id,
        Rule::HistoryHeading,
        Rule::DatedRows,
        Rule::SinceLine,
        Rule::TimeWord,
        Rule::Nesting,
        Rule::Unreadable,
        Rule::Unclosed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Rule::Sentence => "sentence",
            Rule::Paragraph => "paragraph",
            Rule::Cell => "cell",
            Rule::Id => "id",
            Rule::HistoryHeading => "history heading",
            Rule::DatedRows => "dated rows",
            Rule::SinceLine => "since line",
            Rule::TimeWord => "time word",
            Rule::Nesting => "nested parentheses",
            Rule::Unreadable => "unreadable",
            Rule::Unclosed => "unclosed generated block",
        }
    }

    /// Whether a finding of the rule fails the check on every page, held back or not.
    pub fn fails_every_page(self) -> bool {
        matches!(self, Rule::Unreadable | Rule::Unclosed)
    }
}

/// The findings of the page at `path` (from the root, with `/`) whose text is `text`, in line order.
pub fn page_findings(path: &str, text: &str) -> Vec<Finding> {
    check_page(path, text, &BTreeSet::new()).findings
}

/// The findings of the page at `path` whose text is `text`, with what it skipped and read. `names` are the feature names of
/// the parity checklist, which a `Feature` cell of the parity pages may hold with a time word.
pub fn check_page(path: &str, text: &str, names: &BTreeSet<String>) -> Checked {
    let scope = Scope::of(path);
    let page = blocks::split(text);
    let mut found = Vec::new();
    let mut first_paragraph = scope.crate_readme;
    for block in &page.blocks {
        let mut limits = scope.limits;
        if first_paragraph && block.kind == BlockKind::Paragraph {
            // The first paragraph of a crate's README is for people.
            limits = PLAIN_LIMITS;
            first_paragraph = false;
        }
        check_block(scope, limits, block, names, &mut found);
    }
    if scope.history {
        found.extend(page.dated.iter().map(dated_finding));
    }
    if let Some(line) = page.unclosed {
        let detail = format!("a generated block opens here and has no `{}`, so the rest of the page goes unread", blocks::END_GENERATED);
        found.push(Finding { line, rule: Rule::Unclosed, detail });
    }
    found.sort_by_key(|f| (f.line, f.rule));
    Checked { findings: found, generated: page.generated, units: page.blocks.len() }
}

fn dated_finding(table: &DatedTable) -> Finding {
    let detail = format!("a table with {} rows that start with a date: git and the changelog hold the history", table.rows);
    Finding { line: table.line, rule: Rule::DatedRows, detail }
}

fn check_block(scope: Scope, limits: Limits, block: &Block, names: &BTreeSet<String>, found: &mut Vec<Finding>) {
    let text = inline::clean(&block.raw);
    let count = sentence::words(&text);
    if count == 0 {
        return;
    }
    let mut add = |rule, detail: String| found.push(Finding { line: block.line, rule, detail });
    if block.kind == BlockKind::Heading {
        if scope.history && is_history_heading(&text) {
            add(Rule::HistoryHeading, format!("`{text}` is a history heading: git and the changelog hold the history"));
        }
    } else {
        length_findings(scope, limits, block, count, &mut add);
        if scope.since && starts_with_since(&text) {
            add(Rule::SinceLine, "a line that starts with `Since 0.`: say what is true".to_string());
        }
    }
    if scope.ids {
        for id in ids::find(&text) {
            add(Rule::Id, format!("`{id}` is an internal id"));
        }
    }
    // A feature's name is the inventory's, so its words stay as they are.
    let name = scope.feature_names && block.kind == BlockKind::Cell && block.feature && names.contains(&text);
    if scope.time_words || scope.nesting {
        let prose = inline::without_code(&block.raw);
        if scope.time_words && !name {
            for word in time_words(&prose) {
                add(Rule::TimeWord, format!("`{word}` goes stale"));
            }
        }
        if scope.nesting && has_nesting(&prose) {
            add(Rule::Nesting, "a parenthesis inside a parenthesis".to_string());
        }
    }
}

/// The word limits of the unit and of each of its sentences.
fn length_findings(scope: Scope, limits: Limits, block: &Block, count: usize, add: &mut impl FnMut(Rule, String)) {
    let (rule, name, limit) = match block.kind {
        BlockKind::Cell if block.evidence && scope.status => (Rule::Cell, "evidence cell", EVIDENCE_WORDS),
        BlockKind::Cell => (Rule::Cell, "table cell", limits.cell),
        BlockKind::Item => (Rule::Paragraph, "list item", limits.block),
        _ => (Rule::Paragraph, "paragraph", limits.block),
    };
    if count > limit {
        add(rule, format!("{name} of {count} words (limit {limit})"));
    }
    // A short cell is a label and holds no sentence.
    if block.kind == BlockKind::Cell && count < 12 {
        return;
    }
    // A code span can start a sentence, so the split reads its backticks.
    let text = inline::clean_keeping_code(&block.raw);
    for words in sentence::lengths(&text).into_iter().filter(|&w| w > limits.sentence) {
        add(Rule::Sentence, format!("sentence of {words} words (limit {})", limits.sentence));
    }
}

fn is_history_heading(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    let lower = lower.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ')' | ' '));
    matches!(lower, "history" | "changelog" | "change log") || lower.starts_with("revision history") || lower.starts_with("progress log")
}

fn starts_with_since(text: &str) -> bool {
    text.strip_prefix("Since 0.").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// The time words of the text, each as written without the punctuation around it.
fn time_words(prose: &str) -> Vec<String> {
    let words: Vec<String> = prose.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_ascii_lowercase()).collect();
    let mut out: Vec<String> = words.iter().filter(|w| TIME_WORDS.contains(&w.as_str())).cloned().collect();
    let gone = words.iter().zip(words.iter().skip(1)).filter(|(a, b)| a.as_str() == "no" && b.as_str() == "longer");
    out.extend(gone.map(|_| "no longer".to_string()));
    out
}

fn has_nesting(prose: &str) -> bool {
    let mut depth = 0usize;
    for c in prose.chars() {
        match c {
            '(' if depth > 0 => return true,
            '(' => depth = 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    false
}
