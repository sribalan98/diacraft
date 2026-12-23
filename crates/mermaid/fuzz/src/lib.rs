//! The law of the Mermaid reader for any bytes. The crate's tests include this file (`integration-tests/crates/mermaid/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

pub mod recipe;

use diacraft_mermaid::{CASES_KEPT, ErrorKind, Flowchart, MAX_LABEL_CHARS, MAX_LINKS, MAX_NODES, has_header, read};

/// Reads the texts `data` stands for: the bytes themselves, their words as a text, and their words as the statements of a flowchart.
pub fn exercise(data: &[u8]) {
    check(data);
    check(&recipe::spelled(data));
    check(&recipe::chart(data));
}

/// What holds for every text: it is read the same twice, a refusal is in words with the line where it has one, and a flowchart is inside the limits with nothing in it that a drawing cannot hold.
fn check(bytes: &[u8]) {
    let found = read(bytes);
    assert_eq!(found, read(bytes), "the same bytes are read the same");
    let is_headed = std::str::from_utf8(bytes).is_ok_and(has_header);
    match found {
        Ok(chart) => {
            assert!(is_headed, "a text that is read is claimed for a flowchart");
            check_chart(&chart);
        }
        Err(error) => {
            assert!(!error.words.is_empty() && error.line != Some(0), "{error}");
            let is_syntax = error.kind == ErrorKind::Syntax;
            assert_eq!(error.line.is_some(), is_syntax, "{error}");
            let lines = bytes.iter().filter(|byte| matches!(byte, b'\n' | b'\r')).count();
            assert!(error.line.unwrap_or(1) <= lines + 1, "{error}");
        }
    }
}

fn check_chart(chart: &Flowchart) {
    assert!(chart.nodes.len() <= MAX_NODES && chart.links.len() <= MAX_LINKS);
    let mut ids: Vec<&str> = chart.nodes.iter().map(|node| node.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), chart.nodes.len(), "no two nodes have one id");
    for node in &chart.nodes {
        assert!(!node.id.is_empty() && node.id != "end" && !node.id.contains(char::is_whitespace));
        check_text(&node.label);
        assert!(node.styles.iter().all(|style| *style < chart.styles.len()));
    }
    for link in &chart.links {
        assert!(link.from < chart.nodes.len() && link.to < chart.nodes.len());
        assert!(link.begin.is_none() || link.begin == link.end, "the marks go together");
        check_text(&link.label);
        assert!(link.styles.iter().all(|style| *style < chart.styles.len()));
    }
    for style in &chart.styles {
        for points in [style.stroke_width, style.letters].into_iter().flatten() {
            assert!(points.is_finite() && (0.0..=1_000.0).contains(&points));
        }
    }
    chart.title.iter().chain(&chart.description).for_each(|text| check_text(text));
    for (class, noted) in chart.notes.iter() {
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{class}: {noted:?}");
    }
}

fn check_text(text: &str) {
    assert!(text.chars().count() <= MAX_LABEL_CHARS.max(1_024));
    assert!(!text.contains(|c: char| (c.is_control() && !matches!(c, '\n' | '\t')) || matches!(c, '\u{202a}'..='\u{202e}')));
}
