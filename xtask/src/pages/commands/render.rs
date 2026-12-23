//! A table of commands as Markdown.

use super::row::Row;

/// The table of `rows`, one command to a line. `with_kind` adds the column that says whether a command is a query or an edit.
pub(super) fn table(rows: &[&Row], with_kind: bool) -> String {
    let kind_head = if with_kind { " Kind |" } else { "" };
    let kind_rule = if with_kind { " --- |" } else { "" };
    let mut text = format!("| Id | Label | Menu | Shortcut | Parameters |{kind_head}\n| --- | --- | --- | --- | --- |{kind_rule}\n");
    for row in rows {
        let menu = row.menu.join(" > ");
        let shortcut = row.shortcut.as_deref().map(code_span).unwrap_or_default();
        text.push_str(&format!("| {} | {} | {} | {shortcut} | {} |", code_span(&row.id), cell(&row.label), cell(&menu), cell(&row.params)));
        if with_kind {
            text.push_str(&format!(" {} |", row.kind.map_or("", |k| k.word())));
        }
        text.push('\n');
    }
    text
}

/// `text` as inline code in a table cell.
fn code_span(text: &str) -> String {
    let text = one_line(text).replace('|', "\\|");
    if text.contains('`') { format!("`` {text} ``") } else { format!("`{text}`") }
}

fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

/// `text` as the content of a table cell: inline code stays as written, and outside it nothing is read as a tag, an entity, emphasis or a link.
pub(super) fn cell(text: &str) -> String {
    let text = one_line(text);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(c) = rest.chars().next() {
        if c == '`' {
            let ticks = rest.len() - rest.trim_start_matches('`').len();
            let length = span_length(rest, ticks);
            let (span, after) = rest.split_at_checked(length.unwrap_or(ticks)).unwrap_or((rest, ""));
            out.push_str(&span.replace('|', "\\|"));
            rest = after;
            continue;
        }
        let after = rest.get(c.len_utf8()..).unwrap_or_default();
        match c {
            '|' => out.push_str("\\|"),
            '*' => out.push_str("\\*"),
            '<' if after.starts_with(|n: char| n.is_ascii_alphabetic() || matches!(n, '/' | '!' | '?')) => out.push_str("&lt;"),
            '&' if starts_an_entity(after) => out.push_str("&amp;"),
            ']' if after.starts_with('(') => out.push_str("\\]"),
            _ => out.push(c),
        }
        rest = after;
    }
    out
}

/// The length in bytes of the code span that opens `text` with `ticks` backticks, or `None` when it has no close.
fn span_length(text: &str, ticks: usize) -> Option<usize> {
    let mut from = ticks;
    while let Some(found) = text.get(from..).and_then(|r| r.find('`')) {
        let start = from + found;
        let run = text.get(start..).map_or(0, |r| r.len() - r.trim_start_matches('`').len());
        if run == ticks {
            return Some(start + run);
        }
        from = start + run;
    }
    None
}

/// Whether `after` is what follows the `&` of an entity: a name or `#` digits, then `;`.
fn starts_an_entity(after: &str) -> bool {
    let body = after.strip_prefix('#').unwrap_or(after);
    let length = body.bytes().take_while(u8::is_ascii_alphanumeric).count();
    length > 0 && body.as_bytes().get(length) == Some(&b';')
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/pages/commands/render/tests.rs"]
mod tests;
