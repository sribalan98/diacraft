//! The value of an expression a command table writes a text with.
//!
//! The expressions are string literals, `concat!` of them, the constants of the command files and macros with `literal` parameters. Anything else is an error, so
//! that no text is left out of a page without a word.

use super::defs::Defs;
use crate::pages::help::keys::{closing, code, literal, split};

/// How deep constants, macros and `concat!` may call one another.
const MAX_DEPTH: usize = 16;

/// The text of `expr`, written in `file`, where `bindings` holds the parameters of the macro it is written in.
pub(super) fn text_of(defs: &Defs, file: &str, expr: &str, bindings: &[(String, String)], depth: usize) -> Result<String, String> {
    if depth > MAX_DEPTH {
        return Err(format!("the constants and macros call one another more than {MAX_DEPTH} deep"));
    }
    let expr = code(expr);
    if expr.starts_with('"') || expr.starts_with("r\"") || expr.starts_with("r#") {
        return literal(expr).ok_or_else(|| format!("cannot read the string `{}`", excerpt(expr)));
    }
    if let Some(name) = expr.strip_prefix('$') {
        return bindings.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()).ok_or_else(|| format!("`${name}` is not a parameter here"));
    }
    if let Some((name, args)) = macro_call(expr) {
        return expand(defs, file, name, &args, bindings, depth);
    }
    if !expr.is_empty() && expr.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b':') {
        let name = expr.rsplit("::").next().unwrap_or(expr);
        let (home, value) = defs.constant(file, name)?;
        return text_of(defs, home, value, &[], depth + 1);
    }
    Err(format!("cannot read the expression `{}`", excerpt(expr)))
}

/// The strings of an array, `[…]` or `&[…]`.
pub(super) fn strings(defs: &Defs, file: &str, expr: &str) -> Result<Vec<String>, String> {
    let expr = code(expr);
    let expr = expr.strip_prefix('&').unwrap_or(expr);
    let inner = expr.strip_prefix('[').and_then(|e| e.strip_suffix(']')).ok_or_else(|| format!("`{}` is not an array", excerpt(expr)))?;
    split(inner).into_iter().map(|part| text_of(defs, file, part, &[], 0)).collect()
}

/// The text of `None` or `Some(…)`.
pub(super) fn optional(defs: &Defs, file: &str, expr: &str) -> Result<Option<String>, String> {
    let expr = code(expr);
    if expr == "None" {
        return Ok(None);
    }
    let inner = expr.strip_prefix("Some(").and_then(|e| e.strip_suffix(')'));
    let inner = inner.ok_or_else(|| format!("`{}` is neither `None` nor `Some(…)`", excerpt(expr)))?;
    text_of(defs, file, inner, &[], 0).map(Some)
}

/// The name and arguments of `name!(…)` when that is the whole of `expr`.
fn macro_call(expr: &str) -> Option<(&str, Vec<&str>)> {
    let bang = expr.find("!(")?;
    let name = expr.get(..bang)?;
    let open = bang + 1;
    let whole = closing(expr, open)? + 1 == expr.len();
    let named = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    (named && whole).then(|| (name, split(expr.get(open + 1..expr.len() - 1).unwrap_or_default())))
}

fn expand(defs: &Defs, file: &str, name: &str, args: &[&str], bindings: &[(String, String)], depth: usize) -> Result<String, String> {
    let mut values = Vec::with_capacity(args.len());
    for arg in args {
        values.push(text_of(defs, file, arg, bindings, depth + 1)?);
    }
    if name == "concat" {
        return Ok(values.concat());
    }
    let def = defs.macro_of(file, name)?;
    let params = def.params.as_ref().ok_or_else(|| format!("cannot expand `{name}!`: it is not one rule of `literal` parameters"))?;
    if params.len() != values.len() {
        return Err(format!("`{name}!` takes {} arguments and is given {}", params.len(), values.len()));
    }
    let bound: Vec<(String, String)> = params.iter().cloned().zip(values).collect();
    text_of(defs, file, &def.body, &bound, depth + 1)
}

/// The start of `text`, for an error.
fn excerpt(text: &str) -> String {
    text.chars().take(60).collect()
}
