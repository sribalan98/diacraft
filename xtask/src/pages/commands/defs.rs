//! The constants and macros the engine's command tables write their texts with.

use std::collections::BTreeMap;

use super::macro_def::MacroDef;
use super::source_file::SourceFile;
use crate::pages::help::keys::{closing, places, split};

/// The `const &str` items and the `macro_rules!` macros of the engine's command files.
#[derive(Debug, Default)]
pub(super) struct Defs {
    /// Name to the file and the expression of each constant of that name.
    consts: BTreeMap<String, Vec<(String, String)>>,
    /// File and name to the macro.
    macros: BTreeMap<(String, String), MacroDef>,
}

impl Defs {
    pub(super) fn collect(files: &[SourceFile]) -> Defs {
        let mut defs = Defs::default();
        for file in files {
            defs.collect_consts(file);
            defs.collect_macros(file);
        }
        defs
    }

    /// The file and the expression of the constant `name` as `file` sees it.
    pub(super) fn constant(&self, file: &str, name: &str) -> Result<(&str, &str), String> {
        let found = self.consts.get(name).map_or(&[][..], Vec::as_slice);
        let own = found.iter().find(|(f, _)| f == file);
        let chosen = match own {
            Some(own) => own,
            None => match found.first() {
                Some(first) if found.iter().all(|(_, expr)| expr == &first.1) => first,
                Some(_) => return Err(format!("`{name}` is defined more than once, differently")),
                None => return Err(format!("`{name}` is no constant of the command files")),
            },
        };
        Ok((chosen.0.as_str(), chosen.1.as_str()))
    }

    /// The macro `name` of `file`.
    pub(super) fn macro_of(&self, file: &str, name: &str) -> Result<&MacroDef, String> {
        self.macros.get(&(file.to_owned(), name.to_owned())).ok_or_else(|| format!("`{name}!` is no macro of this file"))
    }

    fn collect_consts(&mut self, file: &SourceFile) {
        for at in places(&file.text, "const ") {
            let Some((name, expr)) = constant_at(&file.text, at) else { continue };
            self.consts.entry(name).or_default().push((file.rel.clone(), expr));
        }
    }

    fn collect_macros(&mut self, file: &SourceFile) {
        for at in places(&file.text, "macro_rules!") {
            let Some((name, def)) = macro_at(&file.text, at) else { continue };
            self.macros.insert((file.rel.clone(), name), def);
        }
    }
}

/// The leading identifier of `text`, and what follows it.
fn identifier(text: &str) -> (&str, &str) {
    let len = text.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
    text.split_at_checked(len).unwrap_or((text, ""))
}

/// The name and the expression of a `const NAME: &str = …;` that starts at `at`; `None` for any other `const`.
fn constant_at(text: &str, at: usize) -> Option<(String, String)> {
    let rest = text.get(at + "const ".len()..)?.trim_start();
    let (name, rest) = identifier(rest);
    let kind = rest.trim_start().strip_prefix(':')?.trim_start();
    let kind = kind.strip_prefix("&'static str").or_else(|| kind.strip_prefix("&str"))?;
    let after = kind.trim_start().strip_prefix('=')?;
    let end = statement_end(after)?;
    Some((name.to_owned(), after.get(..end)?.trim().to_owned()))
}

/// Where the statement that starts `text` ends: the first `;` outside brackets, comments and literals.
fn statement_end(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let (mut depth, mut i) = (0usize, 0usize);
    while i < b.len() {
        if let Some(next) = crate::pages::help::keys::skip_atom(b, i) {
            i = next;
            continue;
        }
        match b.get(i) {
            Some(b'(' | b'[' | b'{') => depth += 1,
            Some(b')' | b']' | b'}') => depth = depth.checked_sub(1)?,
            Some(b';') if depth == 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The inside of the bracket that starts `text`, and what follows its close.
fn bracketed(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if !text.starts_with(['(', '[', '{']) {
        return None;
    }
    let close = closing(text, 0)?;
    Some((text.get(1..close)?, text.get(close + 1..)?))
}

/// The name and the rule of the `macro_rules!` that starts at `at`.
fn macro_at(text: &str, at: usize) -> Option<(String, MacroDef)> {
    let rest = text.get(at + "macro_rules!".len()..)?.trim_start();
    let (name, rest) = identifier(rest);
    let (rules, _) = bracketed(rest)?;
    let (pattern, after) = bracketed(rules)?;
    let (body, after) = bracketed(after.trim_start().strip_prefix("=>")?)?;
    let one_rule = after.trim().trim_start_matches(';').trim().is_empty();
    let params = if one_rule { literal_params(pattern) } else { None };
    Some((name.to_owned(), MacroDef { params, body: body.trim().to_owned() }))
}

/// The names of a pattern made of `$name:literal` parts alone.
fn literal_params(pattern: &str) -> Option<Vec<String>> {
    split(pattern)
        .into_iter()
        .map(|part| {
            let (name, fragment) = part.trim().strip_prefix('$')?.split_once(':')?;
            (fragment.trim() == "literal").then(|| name.trim().to_owned())
        })
        .collect()
}
