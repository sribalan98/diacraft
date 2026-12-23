//! The marks of a Markdown string that make a run bold or italic.

/// A run of marks that may open a bold or an italic run: the byte it starts at and how many of its marks nothing has closed.
struct Open {
    at: usize,
    left: usize,
}

/// Which bytes of `raw` are marks that open or close a run, and no text: `**`, `__`, `*` and `_` in pairs, the one before a letter and the other after one. A `_` between two letters is text.
///
/// Every run of marks is looked at once, and each open one is closed or given up once.
pub(super) fn marks(raw: &str) -> Vec<bool> {
    let bytes = raw.as_bytes();
    let mut is_mark = vec![false; bytes.len()];
    let mut open: [Vec<Open>; 2] = [Vec::new(), Vec::new()];
    let mut at = 0;
    while let Some(found) = raw.get(at..).and_then(|rest| rest.find(['*', '_'])) {
        at = at.saturating_add(found);
        let mark = bytes.get(at).copied().unwrap_or_default();
        let length = bytes.get(at..).unwrap_or_default().iter().take_while(|byte| **byte == mark).count();
        let before = raw.get(..at).and_then(|text| text.chars().next_back());
        let after = raw.get(at.saturating_add(length)..).and_then(|text| text.chars().next());
        let is_word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let is_text = |c: Option<char>| c.is_some_and(|c| !c.is_whitespace());
        let (closes, opens) = (is_text(before), is_text(after));
        let (closes, opens) = if mark == b'_' { (closes && !is_word(after), opens && !is_word(before)) } else { (closes, opens) };
        let mut left = length;
        let [stars, lines] = &mut open;
        let (same, other) = if mark == b'*' { (stars, lines) } else { (lines, stars) };
        while closes && left > 0 {
            let Some(run) = same.last_mut() else { break };
            let pairs = run.left.min(left);
            run.left = run.left.saturating_sub(pairs);
            // The marks next to the text between the two are the ones that go.
            for mark in [run.at.saturating_add(run.left), at.saturating_add(length.saturating_sub(left))] {
                is_mark.iter_mut().skip(mark).take(pairs).for_each(|byte| *byte = true);
            }
            left = left.saturating_sub(pairs);
            // What was opened inside the pair of the other kind and not closed is text.
            let inside = run.at;
            while other.last().is_some_and(|open| open.at > inside) {
                other.pop();
            }
            if run.left == 0 {
                same.pop();
            }
        }
        if opens && left > 0 {
            same.push(Open { at: at.saturating_add(length.saturating_sub(left)), left });
        }
        at = at.saturating_add(length);
    }
    is_mark
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/label/markdown/tests.rs"]
mod tests;
