//! What the page needs to write itself: the data, the repository the links go to, the release, and the names of the tools.

use super::{Area, Basis, CHECKLIST, DRAWIO, Evidence, Only, OnlyCell, Reference, Row, Score, Source, capital, day};
use crate::help::site_html::attribute;
use crate::site::compare::comparison::Comparison;
use crate::site::compare::edition::Edition;
use crate::site::compare::us::Us;
use crate::site::compare::value::Value;
use std::collections::BTreeSet;

const LIBREOFFICE: &str = "LibreOffice Draw";

const OURS: &str = "DiaCraft";

/// What the page needs to write itself: the data, the repository the links go to, the release, and the names of the tools.
pub(super) struct View<'a> {
    pub(super) cmp: &'a Comparison,
    pub(super) repository: &'a str,
    pub(super) version: &'a str,
    /// The reference app, as a page of the site may name it.
    pub(super) reference: String,
}

impl View<'_> {
    /// The link to a file of the repository on GitHub, marked as `cargo xtask site --write` marks the links it keeps current.
    fn repo_link(&self, path: &str, text: &str) -> String {
        format!(
            "<a data-repo=\"/blob/HEAD/{}\" href=\"https://github.com/{}/blob/HEAD/{}\">{}</a>",
            attribute(path),
            attribute(self.repository),
            attribute(path),
            attribute(text)
        )
    }

    /// A sentence that says what was read, with the name of the reference app where the data says "the reference app".
    fn sentence(&self, text: &str) -> String {
        attribute(&capital(&text.replace("the reference app", &self.reference)))
    }

    /// The list of sources of a cell: an address is a link, a sentence is text.
    fn source_list(&self, sources: &[Source]) -> String {
        if sources.is_empty() {
            return String::new();
        }
        let mut out = String::from("<ul class=\"cmp-src\">");
        for source in sources {
            match source {
                Source::Link(url) => out.push_str(&format!("<li><a href=\"{}\">{}</a></li>", attribute(url), attribute(&link_label(url)))),
                Source::Text(text) => out.push_str(&format!("<li>{}</li>", self.sentence(text))),
            }
        }
        out.push_str("</ul>");
        out
    }

    fn reference_cell(&self, cell: &Reference) -> String {
        let mut inner = mark(cell.value, cell.found);
        if let Some((caption, _)) = cell.edition.caption() {
            inner.push_str(&format!("<span class=\"cmp-sub\">{caption}</span>"));
        }
        if !cell.note.is_empty() {
            inner.push_str(&why("Note", &format!("<p>{}</p>{}", self.sentence(&cell.note), self.source_list(&cell.sources))));
        }
        td(&self.reference, "cmp-ref", &inner)
    }

    fn evidence_cell(&self, column: &str, class: &str, cell: &Evidence) -> String {
        let mut inner = mark(cell.value, cell.basis != Basis::Absent);
        let label = if cell.sources.iter().any(|s| matches!(s, Source::Link(_))) { "Sources" } else { "Note" };
        let note = if cell.note.is_empty() { String::new() } else { format!("<p>{}</p>", self.sentence(&cell.note)) };
        let body = format!("{note}{}<p class=\"cmp-read\">Read {}</p>", self.source_list(&cell.sources), day(&cell.read, false));
        inner.push_str(&why(label, &body));
        td(column, class, &inner)
    }

    /// The DiaCraft cell of the row `id`: the mark, what the checklist says in numbers, the link to it, and the row's id, which a correction can name.
    fn us_cell(&self, id: &str, us: &Us) -> String {
        let mut inner = mark(us.value(), true);
        let named = format!("<p class=\"cmp-read\">Row id {}</p>", attribute(id));
        match us {
            Us::Checklist { items, .. } => {
                let count = |wanted: Score| items.iter().filter(|(_, score)| *score == wanted).count();
                let (done, part, missing) = (count(Score::Done), count(Score::Part), count(Score::Missing));
                let rows = if items.len() == 1 { "row" } else { "rows" };
                let body = format!(
                    "<p>{done} done, {part} in part and {missing} not yet, of the {} checklist {rows} this row covers.</p><p>{}</p>{named}",
                    items.len(),
                    self.repo_link(CHECKLIST, "The full checklist")
                );
                inner.push_str(&why(&format!("{done} of {} done", items.len()), &body));
            }
            Us::Manual { source, note, .. } => {
                let body = format!("<p>{}</p><p>{}</p>{named}", self.sentence(note), self.repo_link(source, "Where it is read from"));
                inner.push_str(&why("Source", &body));
            }
        }
        td(OURS, "cmp-us", &inner)
    }

    fn row(&self, row: &Row) -> String {
        format!(
            "<tr role=\"row\"><th scope=\"row\" role=\"rowheader\" id=\"{}\">{}</th>{}{}{}{}</tr>\n",
            attribute(&row.id),
            attribute(&row.feature),
            self.reference_cell(&row.reference),
            self.evidence_cell(DRAWIO, "cmp-io", &row.drawio),
            self.evidence_cell(LIBREOFFICE, "cmp-lo", &row.libreoffice),
            self.us_cell(&row.id, &row.diacraft)
        )
    }

    /// The head of every table: the tools, in the order of the columns. The name of each is bold, which sets it apart, and LibreOffice carries its mark.
    fn thead(&self) -> String {
        format!(
            "<thead role=\"rowgroup\"><tr role=\"row\"><th scope=\"col\" role=\"columnheader\">Feature</th><th scope=\"col\" role=\"columnheader\"><b>{}</b></th>\
             <th scope=\"col\" role=\"columnheader\"><b>{DRAWIO}</b></th><th scope=\"col\" role=\"columnheader\"><b>LibreOffice®</b> Draw</th>\
             <th scope=\"col\" role=\"columnheader\" class=\"cmp-us\"><b>{OURS}</b></th></tr></thead>",
            attribute(&self.reference)
        )
    }

    fn area(&self, at: usize, area: &Area) -> String {
        let rows: Vec<&Row> = self.cmp.rows.iter().filter(|row| row.area == at).collect();
        let label = attribute(&area.label);
        let mut out = format!(
            "<section class=\"cmp-area\" id=\"area-{key}\"><details open=\"open\"><summary><h2>{label}</h2><span class=\"cmp-count\">{n} rows</span></summary>\n\
             <div class=\"cmp-scroll\" role=\"region\" aria-label=\"{label}: the comparison\" tabindex=\"0\">\n\
             <table class=\"cmp-table\" role=\"table\"><caption class=\"visually-hidden\">{label}: each feature in {reference}, {DRAWIO}, {LIBREOFFICE} and {OURS}</caption>\n{head}\n<tbody role=\"rowgroup\">\n",
            key = attribute(&area.key),
            n = rows.len(),
            reference = attribute(&self.reference),
            head = self.thead()
        );
        for row in rows {
            out.push_str(&self.row(row));
        }
        out.push_str("</tbody></table>\n</div></details></section>\n");
        out
    }

    pub(super) fn areas(&self) -> String {
        self.cmp.areas.iter().enumerate().map(|(at, area)| self.area(at, area)).collect()
    }

    pub(super) fn toc(&self) -> String {
        let mut out = String::new();
        for area in &self.cmp.areas {
            out.push_str(&format!("<li><a href=\"#area-{}\"><span>{}</span></a></li>\n", attribute(&area.key), attribute(&area.label)));
        }
        out.push_str("<li><a href=\"#only\"><span>Only in DiaCraft</span></a></li>\n");
        out
    }

    pub(super) fn facts(&self) -> String {
        let mut days: BTreeSet<String> = self.cmp.reference_read.clone();
        for row in &self.cmp.rows {
            days.insert(row.libreoffice.read.clone());
            days.insert(row.drawio.read.clone());
        }
        let read: Vec<String> = days.iter().map(|d| day(d, false)).collect();
        format!(
            "<div><dt>Rows</dt><dd><b>{}</b></dd></div>\n<div><dt>Areas</dt><dd><b>{}</b></dd></div>\n<div><dt>Sources read</dt><dd>{}</dd></div>\n<div><dt>DiaCraft</dt><dd>Release <b>{}</b></dd></div>\n",
            self.cmp.rows.len(),
            self.cmp.areas.len(),
            attribute(&read.join(" · ")),
            attribute(self.version)
        )
    }

    /// The line that says where the cells come from and when they were read, and where to report a correction. It names the copy of
    /// LibreOffice Draw run as a black box only when a cell of it, in a row or in the list of what only DiaCraft has, rests on one.
    pub(super) fn asof(&self) -> String {
        let (mut io, mut lo) = (BTreeSet::new(), BTreeSet::new());
        for row in &self.cmp.rows {
            io.insert(row.drawio.read.clone());
            lo.insert(row.libreoffice.read.clone());
        }
        let others: BTreeSet<String> = io.union(&lo).cloned().collect();
        let all: BTreeSet<String> = others.union(&self.cmp.reference_read).cloned().collect();
        let black_box = self.cmp.rows.iter().any(|row| row.libreoffice.basis == Basis::Oracle)
            || self.cmp.only.iter().any(|item| item.libreoffice.basis == Basis::Oracle);
        let from = if black_box {
            format!("public documentation or, for some of {LIBREOFFICE}'s, from a copy of it run as a black box")
        } else {
            "public documentation".to_owned()
        };
        format!(
            "<p class=\"cmp-asof\"><strong>As of {all_phrase}.</strong> Every cell comes from {from}: the pages of {reference} were read on {reference_phrase}, \
             and those of {DRAWIO} and {LIBREOFFICE} on {others_phrase}. The {OURS} column is computed from its parity checklist, whose scores were last reviewed on {reviewed}, for release {version}. \
             <a data-repo=\"/issues/new\" href=\"https://github.com/{repository}/issues/new\">Report a correction</a> on GitHub with the row, the cell and a public source.</p>\n",
            all_phrase = days_phrase(&all),
            others_phrase = days_phrase(&others),
            reference = attribute(&self.reference),
            reference_phrase = days_phrase(&self.cmp.reference_read),
            reviewed = day(&self.cmp.reviewed, true),
            version = attribute(self.version),
            repository = attribute(self.repository)
        )
    }

    /// What each caption under a cell of the reference app means, for the captions the table uses.
    pub(super) fn editions(&self) -> String {
        let used: BTreeSet<Edition> = self.cmp.rows.iter().map(|row| row.reference.edition).collect();
        let mut out = String::new();
        for (caption, meaning) in used.into_iter().filter_map(Edition::caption) {
            out.push_str(&format!("<li><strong>{caption}:</strong> {}.</li>\n", attribute(meaning)));
        }
        out
    }

    /// What the other tools say of one feature that only DiaCraft has.
    fn only_tool(&self, name: &str, cell: &OnlyCell) -> String {
        let note = if cell.note.is_empty() { String::new() } else { format!("{}. ", self.sentence(&cell.note)) };
        format!(
            "<div><dt>{}</dt><dd>{note}{}<span class=\"cmp-read\">Read {}</span></dd></div>",
            attribute(name),
            self.source_list(&cell.sources),
            day(&cell.read, false)
        )
    }

    fn only_item(&self, item: &Only) -> String {
        let docs: Vec<String> = item.docs.iter().map(|path| self.repo_link(path, path.strip_prefix("docs/").unwrap_or(path))).collect();
        format!(
            "<li id=\"{}\"><p class=\"cmp-only-name\">{}</p><dl class=\"cmp-others\">{}{}{}</dl><p class=\"cmp-docs\">In DiaCraft: {}</p></li>\n",
            attribute(&item.id),
            attribute(&item.feature),
            self.only_tool(&self.reference, &item.reference),
            self.only_tool(DRAWIO, &item.drawio),
            self.only_tool(LIBREOFFICE, &item.libreoffice),
            docs.join(" · ")
        )
    }

    pub(super) fn only(&self) -> String {
        self.cmp.only.iter().map(|item| self.only_item(item)).collect()
    }
}

/// A cell of a table of the page, in the column `column`.
fn td(column: &str, class: &str, inner: &str) -> String {
    format!("<td role=\"cell\" data-col=\"{}\" class=\"{class}\">{inner}</td>", attribute(column))
}

/// `26 October 2026`, `26 October and 26 November 2026`, `1 October, 2 October and 3 November 2026`: the days in one phrase.
fn days_phrase(days: &BTreeSet<String>) -> String {
    let words: Vec<String> = days.iter().map(|d| day(d, true)).collect();
    match words.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// The mark of a value: a shape that differs for each (a disc, a half disc, a ring, a dashed ring, a question mark) and the word, so that colour is never the only difference. A Not yet that rests
/// on a documentation that does not mention the feature says so under the word.
fn mark(value: Value, found: bool) -> String {
    match (value, found) {
        (Value::Full, _) => r#"<span class="cmp-mark cmp-full"><i aria-hidden="true"></i>Full</span>"#.to_owned(),
        (Value::Partial, _) => r#"<span class="cmp-mark cmp-part"><i aria-hidden="true"></i>Partial</span>"#.to_owned(),
        (Value::NotYet, true) => r#"<span class="cmp-mark cmp-no"><i aria-hidden="true"></i>Not yet</span>"#.to_owned(),
        (Value::NotYet, false) => {
            r#"<span class="cmp-mark cmp-no cmp-nf"><i aria-hidden="true"></i>Not yet</span><span class="cmp-sub">not found in docs</span>"#
                .to_owned()
        }
        (Value::Unknown, _) => {
            r#"<span class="cmp-mark cmp-unk"><i aria-hidden="true">?</i><span class="visually-hidden">Unknown</span></span>"#.to_owned()
        }
    }
}

/// An address as the text of its link: the host without `www.`, and the last part of the path after an ellipsis when the path is long.
fn link_label(url: &str) -> String {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let path = path.trim_end_matches('/');
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        [] | [""] => host.to_owned(),
        [_, _] | [_] => format!("{host}/{path}"),
        [.., last] => format!("{host}/…/{last}"),
    }
}

/// A details element of a cell: the label, and what it opens.
fn why(label: &str, body: &str) -> String {
    format!("<details class=\"cmp-why\"><summary>{}</summary>{body}</details>", attribute(label))
}
