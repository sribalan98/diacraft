//! Finds the internal ids in a piece of text: task ids, ruling numbers, the ids of spec rules and decisions, and commit hashes.
//!
//! An id stands alone: no letter, digit or `_` touches it. A file name is no id: in a task id every part after a point starts
//! with a capital or a digit.

/// The longest name of a rule that is looked at.
const MAX_NAME: usize = 96;
/// First parts of a dotted name that are no task: a reference to a shape, a unit, a standard.
const NOT_TASK_FIRST: &[&str] = &["SHEET", "SQ", "BT"];
/// Dotted names in capitals that are file names or placeholders.
const NOT_TASKS: &[&str] = &["LICENSE.MIT", "COPYING.LIB", "CUSTOM.DIC", "MAJOR.MINOR.PATCH"];
/// Starts of dashed names that are standards, encodings, digests, licences and advisories.
const NOT_RULES: &[&str] = &["CC-BY-", "CRC-", "CVE-", "ECMA-", "FNV-", "IEC-", "ISO-", "MIT-", "RFC-", "RUSTSEC-", "SHA-", "UTF-"];

/// The ids in `text`, as written, in order.
pub fn find(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let free = at == 0 || !chars.get(at - 1).is_some_and(|&c| is_word(c));
        let end = free.then(|| id_end(&chars, at)).flatten();
        match end {
            Some(end) => {
                found.push(chars.get(at..end).unwrap_or_default().iter().collect());
                at = end;
            }
            None => at += 1,
        }
    }
    found
}

/// Where the id that starts at `at` ends.
fn id_end(chars: &[char], at: usize) -> Option<usize> {
    task_end(chars, at).or_else(|| ruling_end(chars, at)).or_else(|| rule_end(chars, at)).or_else(|| hash_end(chars, at))
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn run(chars: &[char], mut at: usize, take: impl Fn(char) -> bool) -> usize {
    while chars.get(at).is_some_and(|&c| take(c)) {
        at += 1;
    }
    at
}

fn capital_or_digit(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

fn is_at(chars: &[char], at: usize, take: impl Fn(char) -> bool) -> bool {
    chars.get(at).is_some_and(|&c| take(c))
}

/// Two or more capitals or digits, then parts that a point joins, each starting with a capital or a digit, with `-` inside.
fn task_end(chars: &[char], at: usize) -> Option<usize> {
    let first = run(chars, at, capital_or_digit);
    if !is_at(chars, at, |c| c.is_ascii_uppercase()) || first - at < 2 {
        return None;
    }
    let mut end = first;
    while chars.get(end) == Some(&'.') && is_at(chars, end + 1, capital_or_digit) {
        end = run(chars, end + 1, |c| c.is_ascii_alphanumeric());
        while chars.get(end) == Some(&'-') && is_at(chars, end + 1, |c| c.is_ascii_alphanumeric()) {
            end = run(chars, end + 1, |c| c.is_ascii_alphanumeric());
        }
    }
    let goes_on = chars.get(end) == Some(&'.') && is_at(chars, end + 1, |c| c.is_ascii_alphanumeric());
    if end == first || goes_on || is_at(chars, end, is_word) {
        return None;
    }
    let text: String = chars.get(at..end).unwrap_or_default().iter().collect();
    let head: String = chars.get(at..first).unwrap_or_default().iter().collect();
    (!NOT_TASK_FIRST.contains(&head.as_str()) && !NOT_TASKS.contains(&text.as_str())).then_some(end)
}

/// `P` and two or three digits.
fn ruling_end(chars: &[char], at: usize) -> Option<usize> {
    if chars.get(at) != Some(&'P') {
        return None;
    }
    let end = run(chars, at + 1, |c| c.is_ascii_digit());
    ((3..=4).contains(&(end - at)) && !is_at(chars, end, is_word)).then_some(end)
}

/// The id of a spec rule, a vector or a decision: a name of two or more capitals and digits (parts that `-` joins, perhaps
/// after one `_`), a dash, then up to two capitals, digits and perhaps one small letter. A mark that joins it to a longer
/// word on either side makes it no id.
fn rule_end(chars: &[char], at: usize) -> Option<usize> {
    if at > 0 && matches!(chars.get(at - 1), Some('.' | '-' | '/' | '\\' | '#' | '$' | '@')) {
        return None;
    }
    let start = at + usize::from(chars.get(at) == Some(&'_'));
    let stop = run(chars, start, |c| c.is_ascii_alphanumeric() || c == '-' || c == '_').min(start + MAX_NAME);
    // The last dash that a number follows ends the name.
    let end = (start..stop).rev().filter(|&dash| chars.get(dash) == Some(&'-')).find_map(|dash| {
        let name = chars.get(start..dash).unwrap_or_default();
        numbered_end(chars, dash + 1).filter(|_| is_rule_name(name))
    })?;
    let version = chars.get(end) == Some(&'.') && is_at(chars, end + 1, |c| c.is_ascii_digit());
    let longer = chars.get(end) == Some(&'-') && is_at(chars, end + 1, |c| c.is_ascii_alphanumeric());
    if version || longer || is_at(chars, end, is_word) {
        return None;
    }
    let text: String = chars.get(start..end).unwrap_or_default().iter().collect();
    (!NOT_RULES.iter().any(|p| text.starts_with(p))).then_some(end)
}

/// Where the number of a rule that starts at `at` ends.
fn numbered_end(chars: &[char], at: usize) -> Option<usize> {
    let capitals = run(chars, at, |c| c.is_ascii_uppercase()).min(at + 2);
    let digits = run(chars, capitals, |c| c.is_ascii_digit());
    if digits == capitals {
        return None;
    }
    let small = is_at(chars, digits, |c| c.is_ascii_lowercase()) && !is_at(chars, digits + 1, |c| c.is_ascii_alphanumeric());
    Some(digits + usize::from(small))
}

/// Whether the parts of a rule's name each start with a capital and hold capitals, digits and `_`, two or more in all.
fn is_rule_name(name: &[char]) -> bool {
    let parts_ok = name.split(|&c| c == '-').all(|part| {
        part.first().is_some_and(char::is_ascii_uppercase) && part.last() != Some(&'_') && part.iter().all(|&c| capital_or_digit(c) || c == '_')
    });
    parts_ok && name.iter().filter(|&&c| c != '-').count() >= 2
}

/// Seven to forty lower-case hexadecimal digits with both digits and letters: not a part of a longer dashed name or a colour.
fn hash_end(chars: &[char], at: usize) -> Option<usize> {
    let end = run(chars, at, |c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    let glued = at > 0 && matches!(chars.get(at - 1), Some('-' | '#'));
    if !(7..=40).contains(&(end - at)) || glued || is_at(chars, end, |c| is_word(c) || c == '-') {
        return None;
    }
    let text = chars.get(at..end).unwrap_or_default();
    (text.iter().any(char::is_ascii_digit) && text.iter().any(char::is_ascii_alphabetic)).then_some(end)
}
