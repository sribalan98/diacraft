//! The rules of every style sheet of a drawing, and what they hold that cannot be applied.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_container::xml::El;

use crate::read::css::{Budget, Selector, is_ident};
use crate::read::error::ReadError;

/// The most rules (a rule per selector) of all style sheets.
const MAX_RULES: usize = 4_096;
/// The most declarations of one block or `style` attribute.
const MAX_DECLARATIONS: usize = 256;

/// One `name: value` declaration; the name is in lower case.
#[derive(Debug, Clone)]
pub(in crate::read) struct Declaration {
    pub name: String,
    pub value: String,
    pub important: bool,
}

struct Rule {
    selector: Selector,
    declarations: Rc<Vec<Declaration>>,
}

/// The rules of every style sheet of a drawing, and what they hold that cannot be applied.
#[derive(Default)]
pub(in crate::read) struct Sheet {
    rules: Vec<Rule>,
    ids: HashMap<String, Vec<usize>>,
    classes: HashMap<String, Vec<usize>>,
    tags: HashMap<String, Vec<usize>>,
    any: Vec<usize>,
    /// A rule that says how something looks has a selector this cascade cannot apply.
    pub(in crate::read) unsupported_selector: bool,
    /// A sheet imports another.
    pub(in crate::read) imports: bool,
    /// A rule applies only sometimes (`@media`, `@supports`).
    pub(in crate::read) conditional: bool,
}

impl Sheet {
    /// Reads the rules of one style sheet's text.
    pub(in crate::read) fn add(&mut self, css: &str) -> Result<(), ReadError> {
        let text = without_comments(css);
        let mut rest = text.as_str();
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                return Ok(());
            }
            if rest.starts_with('@') {
                rest = self.at_rule(rest);
                continue;
            }
            let Some(open) = rest.find('{') else { return Ok(()) };
            let head = rest.get(..open).unwrap_or_default().trim();
            let end = rest.get(open..).map_or(rest.len(), |r| open + block_end(r));
            let close = if rest.get(end.saturating_sub(1)..end) == Some("}") { end - 1 } else { end };
            let body = rest.get(open + 1..close).unwrap_or_default();
            let declarations = Rc::new(declarations(body)?);
            for selector in top_level_commas(head) {
                self.rule(selector, &declarations)?;
            }
            rest = rest.get(end..).unwrap_or_default();
        }
    }

    /// Passes over one at-rule, noting what it says, and gives what is left.
    fn at_rule<'a>(&mut self, rest: &'a str) -> &'a str {
        let name: String = rest.chars().skip(1).take_while(|c| is_ident(*c)).collect::<String>().to_ascii_lowercase();
        match name.as_str() {
            "import" => self.imports = true,
            "media" | "supports" => self.conditional = true,
            _ => {}
        }
        // The first of the two ends the rule: searching for each apart would read the rest of the sheet for every at-rule.
        let Some(end) = rest.find([';', '{']) else { return "" };
        let tail = rest.get(end..).unwrap_or_default();
        let past = if tail.starts_with('{') { block_end(tail) } else { 1 };
        tail.get(past..).unwrap_or_default()
    }

    fn rule(&mut self, selector: &str, declarations: &Rc<Vec<Declaration>>) -> Result<(), ReadError> {
        let Some(selector) = Selector::parse(selector) else {
            self.unsupported_selector |= visual(declarations);
            return Ok(());
        };
        if self.rules.len() >= MAX_RULES {
            return Err(ReadError::TooLarge { what: "style rules", limit: MAX_RULES as u64 });
        }
        let at = self.rules.len();
        let list = match selector.parts.first() {
            Some((c, _)) => match (c.ids.first(), c.classes.first(), &c.tag) {
                (Some(id), _, _) => self.ids.entry(id.clone()).or_default(),
                (None, Some(class), _) => self.classes.entry(class.clone()).or_default(),
                (None, None, Some(tag)) => self.tags.entry(tag.clone()).or_default(),
                (None, None, None) => &mut self.any,
            },
            None => &mut self.any,
        };
        list.push(at);
        self.rules.push(Rule { selector, declarations: Rc::clone(declarations) });
        Ok(())
    }

    /// The positions of the rules that may pick `el`, each once, in sheet order.
    fn candidates(&self, el: &El) -> Vec<usize> {
        let mut out = self.any.clone();
        let mut add = |list: Option<&Vec<usize>>| out.extend(list.into_iter().flatten());
        add(el.attr("id").and_then(|id| self.ids.get(id)));
        let mut seen = HashSet::new();
        for class in el.attr("class").into_iter().flat_map(str::split_ascii_whitespace).filter(|c| seen.insert(*c)) {
            add(self.classes.get(class));
        }
        add(self.tags.get(el.local()));
        out.sort_unstable();
        out
    }

    /// The value each property has on the last element of `path` after the cascade of the sheets' rules and its `style` attribute.
    pub(in crate::read) fn declared<'s>(
        &'s self,
        path: &[&El],
        inline: &'s [Declaration],
        work: &mut Budget,
    ) -> Result<HashMap<&'s str, &'s str>, ReadError> {
        // (important, inline, specificity, order): the highest wins.
        type Key = (bool, bool, (u32, u32, u32), usize);
        let mut best: HashMap<&'s str, (Key, &'s str)> = HashMap::new();
        let mut order = 0usize;
        let mut put = |name: &'s str, value: &'s str, key: Key| {
            if best.get(name).is_none_or(|(k, _)| key >= *k) {
                best.insert(name, (key, value));
            }
        };
        if let Some(el) = path.last() {
            for i in self.candidates(el) {
                let Some(rule) = self.rules.get(i) else { continue };
                if !rule.selector.matches(path, work)? {
                    continue;
                }
                work.take(rule.declarations.len() as u64)?;
                for d in rule.declarations.iter() {
                    order += 1;
                    put(&d.name, &d.value, (d.important, false, rule.selector.specificity, order));
                }
            }
        }
        for d in inline {
            order += 1;
            put(&d.name, &d.value, (d.important, true, (0, 0, 0), order));
        }
        Ok(best.into_iter().map(|(name, (_, value))| (name, value)).collect())
    }
}

/// Splits on the `;`s that are outside quoted strings and brackets (`url(data:…;base64,…)`).
fn split_declarations(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut depth, mut quote, mut escaped) = (0, 0usize, None::<char>, false);
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else {
            match c {
                '\'' | '"' => quote = Some(c),
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {
                    parts.push(s.get(start..i).unwrap_or_default());
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    parts.push(s.get(start..).unwrap_or_default());
    parts
}

/// The declarations of a block or a `style` attribute. `Err` for more than [`MAX_DECLARATIONS`].
pub(in crate::read) fn declarations(s: &str) -> Result<Vec<Declaration>, ReadError> {
    let text = without_comments(s);
    let mut out = Vec::new();
    for part in split_declarations(&text) {
        let Some((name, value)) = part.split_once(':') else { continue };
        let value = value.trim();
        let stem = value.len().checked_sub("important".len()).and_then(|i| value.get(..i).zip(value.get(i..)));
        let flagged = stem.filter(|(_, word)| word.eq_ignore_ascii_case("important"));
        let (value, important) = match flagged.map(|(head, _)| head.trim_end()).and_then(|v| v.strip_suffix('!')) {
            Some(v) => (v.trim_end(), true),
            None => (value, false),
        };
        if out.len() >= MAX_DECLARATIONS {
            return Err(ReadError::TooLarge { what: "declarations in one style rule", limit: MAX_DECLARATIONS as u64 });
        }
        out.push(Declaration { name: name.trim().to_ascii_lowercase(), value: value.to_owned(), important });
    }
    Ok(out)
}

/// Whether the declarations say how something looks.
fn visual(declarations: &[Declaration]) -> bool {
    declarations.iter().any(|d| {
        let n = d.name.as_str();
        n.starts_with("fill")
            || n.starts_with("stroke")
            || n.starts_with("font")
            || n.starts_with("marker")
            || matches!(n, "opacity" | "display" | "visibility" | "color" | "clip-path" | "mask" | "filter" | "transform" | "text-anchor")
    })
}

/// `list` split at the commas outside brackets.
fn top_level_commas(list: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0usize;
    list.split(move |c| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    })
}

/// `css` with its comments out; one inside a quoted string stays.
fn without_comments(css: &str) -> String {
    let mut text = String::with_capacity(css.len());
    let mut chars = css.chars().peekable();
    let (mut quote, mut escaped) = (None, false);
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            text.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
            text.push(c);
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut star = false;
            for c in chars.by_ref() {
                if star && c == '/' {
                    break;
                }
                star = c == '*';
            }
        } else {
            text.push(c);
        }
    }
    text
}

/// Where the block that opens at the start of `s` ends: just past its closing bracket, or the end. A bracket in a quoted string
/// is part of the string.
fn block_end(s: &str) -> usize {
    let (mut depth, mut quote, mut escaped) = (0usize, None::<char>, false);
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else {
            match c {
                '\'' | '"' => quote = Some(c),
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return i + 1;
                    }
                }
                _ => {}
            }
        }
    }
    s.len()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/svg/src/read/css/sheet/tests.rs"]
mod tests;
