//! A line being written: its fields in order.

use std::fmt::Write as _;

use super::{Alias, BANNER, Coordinate, Does, FileMaster, JOIN, Local, Master, Member, Opens, Says, Size, Stencil, Top, Written, number, value};

/// A line being written: its fields in order.
struct Line(String);

impl Line {
    fn new(kind: &str) -> Line {
        Line(kind.to_owned())
    }

    fn field(&mut self, text: &str) -> Result<(), String> {
        let _ = write!(self.0, "\t{}", value(text)?);
        Ok(())
    }

    fn pair(&mut self, key: &str, text: &str) -> Result<(), String> {
        let _ = write!(self.0, "\t{key}={}", value(text)?);
        Ok(())
    }

    fn flag(&mut self, word: &str, on: bool) {
        if on {
            let _ = write!(self.0, "\t{word}");
        }
    }

    pub(super) fn size(&mut self, key: &str, size: Option<Size>) -> Result<(), String> {
        match size {
            Some(size) => self.pair(key, &size_text(size)?),
            None => Ok(()),
        }
    }

    pub(super) fn end(self, out: &mut String) {
        out.push_str(&self.0);
        out.push('\n');
    }
}

/// An alias as it is written: [`JOIN`] where a small letter is followed by a capital.
fn apart(key: &str) -> Result<String, String> {
    if key.contains(JOIN) {
        return Err(format!("an alias holds `{JOIN}`: {key:?}"));
    }
    let mut out = String::with_capacity(key.len() + 2);
    let mut small = false;
    for c in key.chars() {
        if small && c.is_uppercase() {
            out.push(JOIN);
        }
        small = c.is_lowercase();
        out.push(c);
    }
    Ok(out)
}

fn size_text(size: Size) -> Result<String, String> {
    Ok(format!("{}:{}", number(size.0)?, number(size.1)?))
}

/// A coordinate with the zeros at its end left out, `0` for none.
fn coordinate_text(c: &Coordinate) -> Result<String, String> {
    let held = c.iter().rposition(|n| *n != 0.0).map_or(1, |at| at + 1);
    let numbers: Result<Vec<String>, String> = c.iter().take(held).map(|n| number(*n)).collect();
    Ok(numbers?.join(":"))
}

fn stencil_line(s: &Stencil, out: &mut String) -> Result<(), String> {
    let mut line = Line::new("stencil");
    line.field(&s.id)?;
    line.pair("title", &s.title)?;
    line.pair("folder", &s.folder)?;
    for folder in &s.also {
        line.pair("also", folder)?;
    }
    line.flag("default", s.default_open);
    line.pair("shown", &s.shown.to_string())?;
    if let Some(quick) = &s.quick {
        line.flag("quick-none", quick.is_empty());
        for id in quick {
            line.pair("quick", id)?;
        }
    }
    for title in &s.former_titles {
        line.pair("former", title)?;
    }
    line.end(out);
    Ok(())
}

fn member_line(m: &Member, out: &mut String) -> Result<(), String> {
    let mut line = Line::new("member");
    line.field(&m.id)?;
    line.flag("context", m.context);
    if let Some(layers) = &m.layers {
        line.flag("no-layers", layers.is_empty());
        for layer in layers {
            line.pair("layer", layer)?;
        }
    }
    line.size("observed-us", m.observed_us)?;
    line.size("observed-metric", m.observed_metric)?;
    line.end(out);
    Ok(())
}

fn alias_key(alias: &Alias) -> Result<String, String> {
    let kind = if alias.searched { "alias" } else { "id-alias" };
    match &alias.scope {
        Some(scope) => Ok(format!("{kind}@{}", value(scope)?)),
        None => Ok(kind.to_owned()),
    }
}

fn master_numbers(m: &Master, line: &mut Line) -> Result<(), String> {
    line.pair("id", &format!("{}:{}", m.series, m.ordinal))?;
    line.size("size", Some(m.size))?;
    line.size("us", m.variants.map(|v| v.0))?;
    line.size("metric", m.variants.map(|v| v.1))?;
    line.size("built-us", m.built_us)?;
    line.size("built-metric", m.built_metric)
}

fn master_facts(m: &Master, line: &mut Line) -> Result<(), String> {
    for (word, on) in [
        ("hidden", m.hidden),
        ("scaled", m.scaled),
        ("connector", m.connector),
        ("fixed-1d", m.fixed_1d),
        ("part", m.part),
        ("container", m.container),
        ("structure", m.structure),
        ("strip", m.strip),
        ("group", m.group),
        ("drops-us", m.drops_group_us),
        ("drops-metric", m.drops_group_metric),
        ("filled", m.filled),
    ] {
        line.flag(word, on);
    }
    if let Some(kind) = &m.part_kind {
        line.pair("kind", kind)?;
    }
    if !m.points.is_empty() {
        let mut points = Vec::with_capacity(m.points.len());
        for [x, y] in &m.points {
            points.push(format!("{},{}", coordinate_text(x)?, coordinate_text(y)?));
        }
        line.pair("points", &points.join(";"))?;
    }
    if let Some((begin, end, pattern)) = m.ends {
        line.pair("ends", &format!("{begin}:{end}:{pattern}"))?;
    }
    for (key, text) in [("pattern", &m.pattern), ("report", &m.report), ("built", &m.built)] {
        if let Some(text) = text {
            line.pair(key, text)?;
        }
    }
    line.size("observed-us", m.observed_us)?;
    line.size("observed-metric", m.observed_metric)?;
    for layer in &m.layers {
        line.pair("layer", layer)?;
    }
    for brought in &m.brings {
        line.pair("brings", brought)?;
    }
    if !m.words.is_empty() {
        line.pair("words", &m.words)?;
    }
    for alias in &m.aliases {
        line.pair(&alias_key(alias)?, &apart(&alias.key)?)?;
    }
    Ok(())
}

/// A value that may hold the end of a line or a tab, as one field: `\\`, `\n`, `\r` and `\t` are written as two characters each.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn local_text(local: &Local) -> String {
    format!("{}:{}", if local.property { "p" } else { "u" }, local.name)
}

fn opens_fields(opens: &Opens, line: &mut Line) -> Result<(), String> {
    match opens {
        Opens::Data(rows) => {
            line.field("data")?;
            for row in rows {
                line.pair("ask", row)?;
            }
        }
        Opens::Ends => line.field("ends")?,
        Opens::Own(name) => {
            line.field("own")?;
            line.pair("name", name)?;
        }
    }
    Ok(())
}

fn value_fields(value: &Written, line: &mut Line) -> Result<(), String> {
    match value {
        Written::Number(n) => line.pair("n", &number(*n)?),
        Written::Bool(on) => line.pair("b", if *on { "1" } else { "0" }),
        Written::Text(text) => line.pair("t", text),
    }
}

fn does_fields(does: &Does, line: &mut Line) -> Result<(), String> {
    match does {
        Does::Size => line.field("size"),
        Does::Choose { cell, value } => {
            line.field("choose")?;
            line.pair("cell", &local_text(cell))?;
            value_fields(value, line)
        }
        Does::Toggle { cell } => {
            line.field("toggle")?;
            line.pair("cell", &local_text(cell))
        }
        Does::Step { cell, by, low, top, wrap } => {
            line.field("step")?;
            line.pair("cell", &local_text(cell))?;
            line.pair("by", &by.to_string())?;
            line.pair("low", &low.to_string())?;
            match top {
                Top::Fixed(n) => line.pair("high", &n.to_string())?,
                Top::Of(other) => line.pair("top", &local_text(other))?,
            }
            line.flag("wrap", *wrap);
            Ok(())
        }
        Does::Open(opens) => opens_fields(opens, line),
        Does::Run(key) => {
            line.field("run")?;
            line.pair("key", key)
        }
        Does::Make(key) => {
            line.field("make")?;
            line.pair("key", key)
        }
    }
}

fn says_line(says: &Says, out: &mut String) -> Result<(), String> {
    let mut line = Line::new("says");
    match says {
        Says::Words(text) => line.pair("words", &escaped(text))?,
        Says::Fields(fields) => {
            line.flag("fields", fields.is_empty());
            for field in fields {
                line.pair("field", &format!("{}:{}:{}", field.chars, u8::from(field.line_after), escaped(&field.text)))?;
            }
        }
    }
    line.end(out);
    Ok(())
}

/// The lines of what the hooks registry reads of a master: its menu's effects, its drop's dialog and its dropped text.
fn hook_lines(m: &Master, out: &mut String) -> Result<(), String> {
    for action in &m.actions {
        let mut line = Line::new("act");
        line.field(&action.row)?;
        does_fields(&action.does, &mut line)?;
        if let Some(formula) = &action.formula {
            line.pair("formula", formula)?;
        }
        line.end(out);
    }
    if let Some(opens) = &m.on_drop {
        let mut line = Line::new("drop");
        opens_fields(opens, &mut line)?;
        line.end(out);
    }
    match &m.says {
        Some(says) => says_line(says, out),
        None => Ok(()),
    }
}

fn master_lines(m: &Master, out: &mut String) -> Result<(), String> {
    let mut line = Line::new("master");
    line.field(&m.id)?;
    line.field(&m.name)?;
    master_numbers(m, &mut line)?;
    master_facts(m, &mut line)?;
    line.end(out);
    for field in &m.data {
        let mut line = Line::new("data");
        for text in [&field.row, &field.label, &field.kind, &field.items, &field.value, &field.prompt] {
            line.field(text)?;
        }
        line.end(out);
    }
    hook_lines(m, out)
}

/// An `entry` line: a master of a bundled stencil's file.
fn entry_line(m: &FileMaster, out: &mut String) -> Result<(), String> {
    let mut line = Line::new("entry");
    line.field(&m.number.to_string())?;
    line.field(&m.name)?;
    line.size("size", Some(m.size))?;
    line.pair("points", &m.points.to_string())?;
    for (word, on) in [("one-d", m.one_d), ("hidden", m.hidden), ("part", m.part)] {
        line.flag(word, on);
    }
    if let Some((kind, bytes)) = &m.icon {
        line.pair("icon", &format!("{kind}:{bytes}"))?;
    }
    for words in &m.words {
        line.pair("words", &escaped(words))?;
    }
    line.end(out);
    Ok(())
}

/// The text of the file of one stencil.
pub fn write(s: &Stencil) -> Result<String, String> {
    let mut out = format!("{BANNER}\n");
    if s.bundled {
        let mut line = Line::new("bundled");
        line.field(&s.id)?;
        line.pair("title", &s.title)?;
        line.pair("folder", &s.folder)?;
        line.pair("shown", &s.shown.to_string())?;
        line.end(&mut out);
    } else {
        stencil_line(s, &mut out)?;
    }
    if let Some(file) = &s.file {
        let mut line = Line::new("file");
        line.field(&file.name)?;
        line.field(&file.bytes.to_string())?;
        line.field(&file.sha256)?;
        line.end(&mut out);
    }
    for part in &s.parts {
        let mut line = Line::new("part");
        line.field(&part.master)?;
        line.field(&part.us.to_string())?;
        line.field(&part.metric.to_string())?;
        line.end(&mut out);
    }
    for member in &s.members {
        member_line(member, &mut out)?;
    }
    for master in &s.masters {
        master_lines(master, &mut out)?;
    }
    for entry in &s.entries {
        entry_line(entry, &mut out)?;
    }
    Ok(out)
}
