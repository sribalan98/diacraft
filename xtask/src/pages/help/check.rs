//! `cargo xtask help check`: every file of the help tree held to the rules of the format.
//!
//! The topics are read by `diacraft_help::parse`, the very code the program reads them with, so a topic that passes is a topic the Help pane can
//! draw. [`check`] says what holds the tree together. What a control or a command is comes from the source code, by text ([`Known::scan`]), so this
//! tool needs none of the window's or the engine's code.

mod ids;
mod known;

pub use known::Known;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;

use diacraft_help::tables::{Map, MapTarget, Place, Sections, Tips};
use diacraft_help::{Problem, Topic, header, host, parse};

use crate::release::brands;
use ids::Ids;

/// The most bytes of any one file of the help tree that is read: a larger file is reported and not read.
const MAX_FILE_BYTES: usize = 1024 * 1024;
/// The most files of the help tree: more is reported and the rest are not read.
const MAX_FILES: usize = 10_000;
/// The deepest folder of the help tree that is read.
const MAX_DEPTH: usize = 8;

/// The targets that belong in a link, never in a topic's text as they are.
const BARE_TARGETS: [&str; 3] = ["ctl:", "cmd:", "key:"];

/// The files of the help tree, read.
#[derive(Debug, Default)]
pub struct Tree {
    /// The topics: path from the repository's root, and text.
    pub topics: Vec<(String, String)>,
    /// `help/tips.tsv`.
    pub tips: Option<String>,
    /// `help/map.tsv`.
    pub map: Option<String>,
    /// `help/sections.tsv`.
    pub sections: Option<String>,
    /// `help/published.txt`.
    pub published: Option<String>,
    /// Every file of the tree with its text, for the check of names.
    pub texts: Vec<(String, String)>,
    /// What could not be read (a file too large, not text, a link, a folder too deep or too many files), as `path: why`.
    pub unreadable: Vec<String>,
}

/// What the site says that the program must agree with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteInfo {
    /// `domain` of `site/site.json`.
    pub domain: String,
    /// `app_url`.
    pub app_url: String,
    /// `repository`, `owner/name`.
    pub repository: String,
}

// ------------------------------------------------------------------------------------------------ what exists, by text

/// `cargo xtask help check`.
pub fn run(root: &Path) -> Result<(), String> {
    let known = Known::scan(root)?;
    let tree = read_tree(root)?;
    let mut found = check(&tree, &known, &read_site(root)?);
    found.extend(crate::pages::help::whatsnew::stale(root)?);
    if found.is_empty() {
        let rows = |t: &Option<String>| t.as_deref().map_or(0, |t| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).count());
        println!(
            "help: ok ({} topics, {} sections rows, {} tips, {} map rows)",
            tree.topics.len(),
            rows(&tree.sections),
            rows(&tree.tips),
            rows(&tree.map)
        );
        return Ok(());
    }
    Err(format!("help: {} problem(s) in the help tree:\n  {}", found.len(), found.join("\n  ")))
}

// ------------------------------------------------------------------------------------------------ reading

/// Reads `help/` under `root`. The folder must be there, with its four files.
pub fn read_tree(root: &Path) -> Result<Tree, String> {
    let base = root.join(host::HELP_TREE);
    if !base.is_dir() {
        return Err(format!("help: the help tree `{}/` is missing", host::HELP_TREE));
    }
    let mut tree = Tree::default();
    let mut count = 0usize;
    let mut stack = vec![(base, 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| format!("help: cannot list {}: {e}", dir.display()))?
            .collect::<Result<_, _>>()
            .map_err(|e| format!("help: cannot list {}: {e}", dir.display()))?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            let meta = std::fs::symlink_metadata(&path).map_err(|e| format!("help: cannot read {rel}: {e}"))?;
            if meta.file_type().is_symlink() {
                tree.unreadable.push(format!("{rel}: is a link, which the help tree does not hold"));
            } else if meta.is_dir() {
                if depth + 1 > MAX_DEPTH {
                    tree.unreadable.push(format!("{rel}: is more than {MAX_DEPTH} folders deep"));
                } else {
                    stack.push((path, depth + 1));
                }
            } else {
                count += 1;
                if count > MAX_FILES {
                    tree.unreadable.push(format!("{rel}: is past the {MAX_FILES} files of the help tree; the rest are not read"));
                    return Ok(tree);
                }
                read_file(&path, &rel, &mut tree);
            }
        }
    }
    tree.topics.sort();
    tree.texts.sort();
    Ok(tree)
}

/// Reads one file into `tree` by its place.
fn read_file(path: &Path, rel: &str, tree: &mut Tree) {
    let mut bytes = Vec::new();
    let read = std::fs::File::open(path).and_then(|f| f.take(MAX_FILE_BYTES as u64 + 1).read_to_end(&mut bytes));
    if let Err(e) = read {
        tree.unreadable.push(format!("{rel}: cannot be read: {e}"));
        return;
    }
    if bytes.len() > MAX_FILE_BYTES {
        tree.unreadable.push(format!("{rel}: is more than {MAX_FILE_BYTES} bytes, more than any file of the help tree may be"));
        return;
    }
    let Ok(text) = String::from_utf8(bytes) else {
        tree.unreadable.push(format!("{rel}: is not UTF-8 text"));
        return;
    };
    let name = rel.strip_prefix(&format!("{}/", host::HELP_TREE)).unwrap_or(rel);
    let topics = format!("{}/", host::TOPICS_DIR);
    match name {
        n if n == host::TIPS_FILE => tree.tips = Some(text.clone()),
        n if n == host::MAP_FILE => tree.map = Some(text.clone()),
        n if n == host::SECTIONS_FILE => tree.sections = Some(text.clone()),
        "published.txt" => tree.published = Some(text.clone()),
        n if n.starts_with(&topics) => tree.topics.push((rel.to_owned(), text.clone())),
        _ => {}
    }
    tree.texts.push((rel.to_owned(), text));
}

/// Reads `site/site.json`.
pub fn read_site(root: &Path) -> Result<SiteInfo, String> {
    let path = root.join("site/site.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("help: cannot read site/site.json: {e}"))?;
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("help: site/site.json is not JSON: {e}"))?;
    let field =
        |name: &str| json.get(name).and_then(|v| v.as_str()).map(str::to_owned).ok_or_else(|| format!("help: site/site.json has no `{name}`"));
    Ok(SiteInfo { domain: field("domain")?, app_url: field("app_url")?, repository: field("repository")? })
}

// ------------------------------------------------------------------------------------------------ the check

/// A problem as a line: `path:line: words (text)`.
fn describe(path: &str, p: &Problem) -> String {
    let detail = if p.detail.is_empty() { String::new() } else { format!(" (`{}`)", p.detail) };
    if p.line > 0 { format!("{path}:{}: {}{detail}", p.line, p.code.words()) } else { format!("{path}: {}{detail}", p.code.words()) }
}

/// The name of a file without its folders and its extension.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".md").unwrap_or(name)
}

/// One problem per line, each `path:line: what`, for the whole tree; empty when it is right. On top of what one topic says about itself:
///
/// - ids are unique and named by their file, and none that was published is lost (a topic that lists it in `aliases` holds it);
/// - every link goes somewhere that exists, and every topic is in a section or unlisted;
/// - the three tables name only topics, controls, commands and places that exist;
/// - the web prefixes the program allows are the site's, and the words follow the rules about names (`cargo xtask brands`).
pub fn check(tree: &Tree, known: &Known, site: &SiteInfo) -> Vec<String> {
    let mut out: Vec<String> = tree.unreadable.clone();
    let mut topics: Vec<(String, Topic)> = Vec::new();
    let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
    for (path, text) in &tree.topics {
        if !path.ends_with(".md") {
            out.push(format!("{path}: a topic is a `.md` file"));
            continue;
        }
        let parsed = match parse(text) {
            Ok(parsed) => parsed,
            Err(p) => {
                out.push(describe(path, &p));
                continue;
            }
        };
        out.extend(parsed.problems.iter().map(|p| describe(path, p)));
        check_bare_targets(path, text, &mut out);
        let id = parsed.topic.header.id.clone();
        if stem(path) != id {
            out.push(format!("{path}: a topic's file is named by its id: this is `{id}`, so the file is `{id}.md`"));
        }
        if let Some(&first) = by_id.get(&id) {
            let other = topics.get(first).map_or("another file", |(p, _)| p.as_str());
            out.push(format!("{path}: the id `{id}` is also the id of {other}"));
            continue;
        }
        by_id.insert(id, topics.len());
        topics.push((path.clone(), parsed.topic));
    }
    out.extend(missing_files(tree));
    let aliases = check_aliases(tree, &topics, &by_id, &mut out);
    let ids = Ids { topics: &topics, by_id: &by_id, aliases };
    check_links(&ids, known, &mut out);
    check_published(tree, &ids, &mut out);
    check_sections(tree, &ids, &mut out);
    check_tips(tree, known, &mut out);
    check_map(tree, &ids, known, &mut out);
    check_site(site, &mut out);
    check_names(tree, &mut out);
    out
}

/// The files the tree must have.
fn missing_files(tree: &Tree) -> Vec<String> {
    [(&tree.sections, host::SECTIONS_FILE), (&tree.tips, host::TIPS_FILE), (&tree.map, host::MAP_FILE), (&tree.published, "published.txt")]
        .iter()
        .filter(|(text, _)| text.is_none())
        .map(|(_, name)| format!("{}/{name}: the file is missing", host::HELP_TREE))
        .collect()
}

fn generated(id: &str) -> bool {
    host::GENERATED_TOPICS.contains(&id)
}

/// The ids of `published.txt`, each with its line.
fn published_ids(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(n, line)| (n + 1, line.trim())).filter(|(_, id)| !id.is_empty() && !id.starts_with('#'))
}

/// The `aliases` of every topic held to their rules: an id is one topic's own or one topic's alias, names an id that was published, and the topic that lists it is
/// published, since its page is what the old address opens. The answer is the aliases that stand, each to the topic that lists it.
fn check_aliases(tree: &Tree, topics: &[(String, Topic)], by_id: &BTreeMap<String, usize>, out: &mut Vec<String>) -> BTreeMap<String, usize> {
    let published: BTreeSet<&str> = tree.published.as_deref().map_or_else(BTreeSet::new, |text| published_ids(text).map(|(_, id)| id).collect());
    let mut aliases: BTreeMap<String, usize> = BTreeMap::new();
    for (index, (path, topic)) in topics.iter().enumerate() {
        let header = &topic.header;
        for alias in &header.aliases {
            let at = format!("{path}:{}: the alias `{}`", header.lines.aliases, alias.id);
            if by_id.contains_key(&alias.id) || generated(&alias.id) {
                out.push(format!("{at} is the id of a topic: an id is one topic's own or one topic's alias"));
            } else if let Some(&first) = aliases.get(&alias.id) {
                let other = topics.get(first).map_or("another topic", |(p, _)| p.as_str());
                out.push(format!("{at} is listed twice: first by {other}"));
            } else {
                if !published.contains(alias.id.as_str()) {
                    out.push(format!("{at} is no id of {}/published.txt: an alias is the id of a topic that was published", host::HELP_TREE));
                } else if !header.site.publish {
                    out.push(format!("{at} was published, so `{}` must be published: without its page the old address stops working", header.id));
                }
                aliases.insert(alias.id.clone(), index);
            }
        }
    }
    aliases
}

/// Every link of every topic goes to something that exists.
fn check_links(ids: &Ids<'_>, known: &Known, out: &mut Vec<String>) {
    use diacraft_help::Target;
    for (path, topic) in ids.topics {
        let own = topic.anchors();
        for (line, target) in topic.links() {
            let at = |what: String| format!("{path}:{line}: {what}");
            match target {
                Target::Topic { id, anchor } => {
                    if generated(id) {
                        if anchor.is_some() {
                            out.push(at(format!("`{id}` is made by the program and has no fixed anchors")));
                        }
                    } else if let Some((_, other)) = ids.find(id) {
                        if let Some(anchor) = anchor
                            && !other.anchors().contains(&anchor.as_str())
                        {
                            out.push(at(format!("the topic `{id}` has no anchor `{anchor}`")));
                        }
                    } else {
                        out.push(at(format!("the link goes to the topic `{id}`, which does not exist")));
                    }
                }
                Target::Anchor(anchor) => {
                    if !own.contains(&anchor.as_str()) {
                        out.push(at(format!("this topic has no anchor `{anchor}`")));
                    }
                }
                Target::Control(id) => {
                    if known.controls.as_ref().is_some_and(|set| !set.contains(id)) {
                        out.push(at(format!("`ctl:{id}` is no control of the ribbon")));
                    }
                }
                Target::Command(id) => {
                    if known.commands.as_ref().is_some_and(|set| !set.contains(id)) {
                        out.push(at(format!("`cmd:{id}` is no registered command")));
                    }
                }
                Target::Key(_) | Target::Web(_) => {}
            }
        }
    }
}

/// A `ctl:`, `cmd:` or `key:` target written as text outside a link, a code span and a code block: the reader would see the target's characters instead of the
/// control, command or key they name. A target inside a link, `` `code` `` or a fenced block is where it belongs and is not refused.
fn check_bare_targets(path: &str, text: &str, out: &mut Vec<String>) {
    let mut ignored = Vec::new();
    let Ok((_, body, first_line)) = header::read(text, &mut ignored) else { return };
    let mut fenced = false;
    for (offset, line) in body.lines().enumerate() {
        let line_no = first_line.saturating_add(offset);
        if fenced {
            fenced = line.trim_end() != "```";
            continue;
        }
        if line.trim_start().starts_with("```") {
            fenced = true;
            continue;
        }
        scan_bare_targets(path, line_no, line, out);
    }
}

/// The bare targets of one line of a topic's body, outside its code spans and the targets of its links.
fn scan_bare_targets(path: &str, line_no: usize, line: &str, out: &mut Vec<String>) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes.get(i) {
            Some(b'\\') => i = i.saturating_add(if bytes.get(i.saturating_add(1)).is_some_and(|b| escapes(*b)) { 2 } else { 1 }),
            Some(b'`') => {
                i = match line.get(i.saturating_add(1)..).and_then(|rest| rest.find('`')) {
                    Some(len) => i.saturating_add(len).saturating_add(2),
                    None => i.saturating_add(1),
                };
            }
            Some(b']') if bytes.get(i.saturating_add(1)) == Some(&b'(') => i = skip_target(bytes, i.saturating_add(2)),
            _ => {
                let Some(rest) = line.get(i..) else {
                    i = i.saturating_add(1);
                    continue;
                };
                let Some(prefix) = BARE_TARGETS.iter().find(|prefix| rest.starts_with(**prefix)) else {
                    i = i.saturating_add(1);
                    continue;
                };
                let after = i.saturating_add(prefix.len());
                if starts_a_target(bytes, i, after) {
                    let end = target_end(bytes, after);
                    let token = line.get(i..end).unwrap_or_default();
                    out.push(format!("{path}:{line_no}: `{token}` is written as text: write it as a link, `[text]({token})`"));
                    i = end;
                } else {
                    i = i.saturating_add(1);
                }
            }
        }
    }
}

/// Whether the bytes after a target's prefix are the start of a target and not of a word that merely follows one: a target starts a word and holds no white
/// space after its prefix.
fn starts_a_target(bytes: &[u8], at: usize, after: usize) -> bool {
    let before = at == 0 || !bytes.get(at.saturating_sub(1)).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
    let first = bytes.get(after).copied();
    before && first.is_some_and(|b| !b.is_ascii_whitespace() && !matches!(b, b')' | b']' | b'}' | b',' | b';' | b':'))
}

/// The end of a target that starts at `from`: its ASCII letters, digits and the characters a target's ids, keys and anchors use. A full stop after more than
/// one character is the sentence's and not the target's, so that the words of the problem name a target that could be written in a link.
fn target_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while bytes.get(i).is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'+' | b'#' | b'-' | b'/')) {
        i = i.saturating_add(1);
    }
    if i > from.saturating_add(1) && bytes.get(i.saturating_sub(1)) == Some(&b'.') {
        i = i.saturating_sub(1);
    }
    i
}

/// The end of a link's target, which starts after its `](`: the `)`, with a backslash escaping the byte after it.
fn skip_target(bytes: &[u8], mut i: usize) -> usize {
    while let Some(b) = bytes.get(i) {
        i = i.saturating_add(1);
        match *b {
            b'\\' => i = i.saturating_add(1),
            b')' => break,
            _ => {}
        }
    }
    i
}

/// The characters a backslash escapes in Help Markdown.
fn escapes(b: u8) -> bool {
    matches!(b, b'*' | b'[' | b']' | b'(' | b')' | b'`' | b'|' | b'\\')
}

/// An id that was published is still there: a topic's own, or an alias of one.
fn check_published(tree: &Tree, ids: &Ids<'_>, out: &mut Vec<String>) {
    let Some(text) = &tree.published else { return };
    let path = format!("{}/published.txt", host::HELP_TREE);
    let mut seen = BTreeSet::new();
    for (line, id) in published_ids(text) {
        if !seen.insert(id.to_owned()) {
            out.push(format!("{path}:{line}: the id `{id}` is listed twice"));
        } else if ids.find(id).is_none() && !generated(id) {
            out.push(format!("{path}:{line}: the topic `{id}` was published and is gone: a published id never disappears, so restore the topic (it may move to another file), or list `{id}` in the `aliases:` of the topic it was merged into"));
        }
    }
}

/// The sections name topics that exist, and every topic is in a section or unlisted.
fn check_sections(tree: &Tree, ids: &Ids<'_>, out: &mut Vec<String>) {
    let Some(text) = &tree.sections else { return };
    let path = format!("{}/{}", host::HELP_TREE, host::SECTIONS_FILE);
    let (sections, problems) = Sections::parse(text);
    out.extend(problems.iter().map(|p| describe(&path, p)));
    let mut listed = BTreeSet::new();
    for section in sections.sections() {
        for (id, line) in section.topics.iter().zip(&section.lines) {
            listed.insert(id.as_str());
            if !ids.by_id.contains_key(id) && !generated(id) {
                let why = match ids.find(id) {
                    // Listed, the home would show the topic under an id it has no more.
                    Some((_, topic)) => format!("which is now part of `{}`: list that", topic.header.id),
                    None => "which does not exist".to_owned(),
                };
                out.push(format!("{path}:{line}: the section `{}` lists the topic `{id}`, {why}", section.title));
            }
        }
    }
    for (file, topic) in ids.topics {
        if !listed.contains(topic.header.id.as_str()) && !topic.header.unlisted {
            out.push(format!(
                "{file}: the topic `{}` is in no section of {}: add a row there, or write `unlisted: yes` in its header",
                topic.header.id,
                host::SECTIONS_FILE
            ));
        }
    }
}

fn check_tips(tree: &Tree, known: &Known, out: &mut Vec<String>) {
    let Some(text) = &tree.tips else { return };
    let path = format!("{}/{}", host::HELP_TREE, host::TIPS_FILE);
    let (tips, problems) = Tips::parse(text);
    out.extend(problems.iter().map(|p| describe(&path, p)));
    let (Some(controls), Some(commands)) = (&known.controls, &known.commands) else { return };
    for tip in tips.rows() {
        if !controls.contains(&tip.key) && !commands.contains(&tip.key) {
            out.push(format!("{path}:{}: `{}` is no control of the ribbon and no registered command", tip.line, tip.key));
        }
    }
}

fn check_map(tree: &Tree, ids: &Ids<'_>, known: &Known, out: &mut Vec<String>) {
    let Some(text) = &tree.map else { return };
    let path = format!("{}/{}", host::HELP_TREE, host::MAP_FILE);
    let (map, problems) = Map::parse(text);
    out.extend(problems.iter().map(|p| describe(&path, p)));
    let has = |set: &Option<BTreeSet<String>>, name: &str| set.as_ref().is_none_or(|s| s.contains(name));
    for row in map.rows() {
        let (known_place, label) = match &row.place {
            Place::Ribbon(id) => (has(&known.controls, id), "control of the ribbon"),
            Place::Group(id) => (has(&known.groups, id), "group of the ribbon"),
            Place::Tab(id) => (has(&known.tabs, id), "tab of the ribbon"),
            Place::Command(id) => (has(&known.commands, id), "registered command"),
            Place::Window(area) => (host::WINDOW_AREAS.contains(&area.as_str()), "area of the window"),
            Place::Dialog { id, tab } => {
                (has(&known.dialogs, id) && tab.as_ref().is_none_or(|t| has(&known.dialogs, &format!("{id}/{t}"))), "dialog or tab of a dialog")
            }
            Place::Pane(word) => (has(&known.panes, word), "pane"),
            Place::Backstage(page) => (has(&known.backstage, page), "page of the File view"),
        };
        if !known_place {
            out.push(format!("{path}:{}: the place `{}` is no {label}", row.line, place_text(&row.place)));
        }
        if let MapTarget::Topic { id, anchor } = &row.target {
            if generated(id) {
                if anchor.is_some() {
                    out.push(format!("{path}:{}: `{id}` is made by the program and has no fixed anchors", row.line));
                }
            } else if let Some((_, topic)) = ids.find(id) {
                if let Some(anchor) = anchor
                    && !topic.anchors().contains(&anchor.as_str())
                {
                    out.push(format!("{path}:{}: the topic `{id}` has no anchor `{anchor}`", row.line));
                }
            } else {
                out.push(format!("{path}:{}: the topic `{id}` does not exist", row.line));
            }
        }
    }
}

/// A place as it is written in the map.
fn place_text(place: &Place) -> String {
    match place {
        Place::Ribbon(id) => format!("ribbon:{id}"),
        Place::Group(id) => format!("group:{id}"),
        Place::Tab(id) => format!("tab:{id}"),
        Place::Command(id) => format!("cmd:{id}"),
        Place::Window(area) => format!("window:{area}"),
        Place::Dialog { id, tab: Some(tab) } => format!("dialog:{id}/{tab}"),
        Place::Dialog { id, tab: None } => format!("dialog:{id}"),
        Place::Pane(word) => format!("pane:{word}"),
        Place::Backstage(page) => format!("backstage:{page}"),
    }
}

/// The sites a link may open are the site's own, and the feedback repository is its repository.
fn check_site(site: &SiteInfo, out: &mut Vec<String>) {
    let host_file = "crates/help/src/host.rs";
    let expected = [
        (host::WEB_PREFIXES.first().copied().unwrap_or_default().to_owned(), site.domain.trim_end_matches('/').to_owned(), "the website (`domain`)"),
        (host::WEB_PREFIXES.get(1).copied().unwrap_or_default().to_owned(), site.app_url.trim_end_matches('/').to_owned(), "the web app (`app_url`)"),
        (
            host::WEB_PREFIXES.get(2).copied().unwrap_or_default().to_owned(),
            format!("https://github.com/{}", site.repository),
            "the public repository (`repository`)",
        ),
        (host::FEEDBACK_REPOSITORY.to_owned(), site.repository.clone(), "the feedback repository (`repository`)"),
    ];
    for (ours, theirs, what) in expected {
        if ours != theirs {
            out.push(format!("{host_file}: {what} is `{ours}` here and `{theirs}` in site/site.json"));
        }
    }
}

/// The words of every file follow the rules about names.
fn check_names(tree: &Tree, out: &mut Vec<String>) {
    for (path, text) in &tree.texts {
        for hit in brands::scan_text(path, text) {
            out.push(format!("{path}:{}: names \"{}\", which the help may not name (the exceptions are an exact text of PRODUCT_USES, and the site-only header fields `description` and `seo_title`)", hit.line, hit.term));
        }
    }
}
