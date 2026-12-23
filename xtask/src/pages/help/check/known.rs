//! What exists in the window and the engine, by name: `None` where the check does not look.

use crate::pages::help::engine_commands;
use std::collections::BTreeSet;
use std::path::Path;

/// The ribbon's declarations, by text.
const RIBBON: [&str; 2] = ["crates/ui-egui/src/ribbon/spec.rs", "crates/ui-egui/src/ribbon/spec/ctl.rs"];

/// The window's commands.
const WINDOW_COMMANDS: &str = "crates/ui-egui/src/commands.rs";

/// The window's registry of dialogs (`DIALOGS`).
const DIALOGS: &str = "crates/ui-egui/src/help/context.rs";

/// The window's panes.
const PANES: &str = "crates/ui-egui/src/panes/pane.rs";

/// The pages of the File view.
const BACKSTAGE: &str = "crates/ui-egui/src/state/backstage_page.rs";

/// The fewest of each kind the scan of the source accepts: fewer means a declaration changed its shape and the scan sees nothing, which would pass every link.
const FLOOR_CONTROLS: usize = 200;

const FLOOR_GROUPS: usize = 20;

const FLOOR_TABS: usize = 10;

const FLOOR_COMMANDS: usize = 150;

const FLOOR_DIALOGS: usize = 40;

const FLOOR_PANES: usize = 6;

const FLOOR_PAGES: usize = 4;

/// What exists in the window and the engine, by name: `None` where the check does not look. The window's own coverage test holds the dialogs, the
/// panes and the File view's pages to the real ones.
#[derive(Debug, Default)]
pub struct Known {
    /// The ribbon's controls (menu items and launchers too).
    pub controls: Option<BTreeSet<String>>,
    /// The ribbon's groups.
    pub groups: Option<BTreeSet<String>>,
    /// The ribbon's tabs.
    pub tabs: Option<BTreeSet<String>>,
    /// The registered commands, the engine's and the window's.
    pub commands: Option<BTreeSet<String>>,
    /// The dialogs, `id` and `id/tab`.
    pub dialogs: Option<BTreeSet<String>>,
    /// The panes.
    pub panes: Option<BTreeSet<String>>,
    /// The pages of the File view.
    pub backstage: Option<BTreeSet<String>>,
}

impl Known {
    /// What the repository at `root` declares: the ribbon's controls, groups and tabs, the registered commands, the dialogs (`DIALOGS`), the panes and the File
    /// view's pages, read from the source as text.
    pub fn scan(root: &Path) -> Result<Known, String> {
        let ribbon = read_sources(root, &RIBBON)?;
        let mut commands: BTreeSet<String> = ids_after(&read_source(root, WINDOW_COMMANDS)?, "UiCommand {", Some("id:")).into_iter().collect();
        let engine: BTreeSet<String> = engine_commands::sources(root)?.iter().flat_map(|text| ids_after(text, "cmd!(", None)).collect();
        let engine_count = engine.len();
        commands.extend(engine);
        let controls: BTreeSet<String> = ribbon.iter().flat_map(|text| ids_after(text, "c(", None)).collect();
        let groups: BTreeSet<String> = ribbon.iter().flat_map(|text| ids_after(text, "g(", None)).collect();
        let tabs: BTreeSet<String> = ribbon.iter().flat_map(|text| ids_after(text, "Tab {", Some("id:"))).collect();
        let dialogs = dialogs_of(&read_source(root, DIALOGS)?);
        let panes = arms_between(&read_source(root, PANES)?, "const fn word(self)", "const fn title(self)");
        let pages = arms_between(&read_source(root, BACKSTAGE)?, "impl BackstagePage", "fn from_name");
        for (what, count, floor) in [
            ("controls", controls.len(), FLOOR_CONTROLS),
            ("groups", groups.len(), FLOOR_GROUPS),
            ("tabs", tabs.len(), FLOOR_TABS),
            ("commands", commands.len(), FLOOR_COMMANDS),
            ("dialogs", dialogs.len(), FLOOR_DIALOGS),
            ("panes", panes.len(), FLOOR_PANES),
            ("pages of the File view", pages.len(), FLOOR_PAGES),
        ] {
            if count < floor {
                return Err(format!(
                    "help: the scan of the source found only {count} {what} (at least {floor} are expected): a declaration changed its shape, so update the scan in xtask/src/pages/help/check/known.rs"
                ));
            }
        }
        // After the other floors, so that a broken declaration is named first; the window's commands alone pass the floor of all commands.
        engine_commands::require_floor(engine_count)?;
        Ok(Known {
            controls: Some(controls),
            groups: Some(groups),
            tabs: Some(tabs),
            commands: Some(commands),
            dialogs: Some(dialogs),
            panes: Some(panes),
            backstage: Some(pages),
        })
    }
}

/// The dialogs of the window's registry: `plain("id")` and `tabbed("id", &["tab", ...])`, as `id` and `id/tab`.
fn dialogs_of(text: &str) -> BTreeSet<String> {
    let mut found: BTreeSet<String> = ids_after(text, "plain(", None).into_iter().collect();
    for (at, _) in text.match_indices("tabbed(\"") {
        let Some(rest) = text.get(at..).and_then(|r| r.split_once('"')).map(|(_, r)| r) else { continue };
        let Some((id, rest)) = rest.split_once('"') else { continue };
        let tabs = rest.split_once('[').and_then(|(_, r)| r.split_once(']')).map_or("", |(list, _)| list);
        found.insert(id.to_owned());
        // The literals of the list are every other piece between the quotes.
        found.extend(tabs.split('"').skip(1).step_by(2).map(|tab| format!("{id}/{tab}")));
    }
    found
}

/// The string literals that follow `=>` between `from` and `to`: the words of a `match` that names things.
fn arms_between(text: &str, from: &str, to: &str) -> BTreeSet<String> {
    let block = text.split_once(from).and_then(|(_, r)| r.split_once(to)).map_or("", |(block, _)| block);
    block.match_indices("=> \"").filter_map(|(at, arrow)| block.get(at + arrow.len()..)?.split_once('"').map(|(word, _)| word.to_owned())).collect()
}

fn read_sources(root: &Path, rels: &[&str]) -> Result<Vec<String>, String> {
    rels.iter().map(|rel| read_source(root, rel)).collect()
}

fn read_source(root: &Path, rel: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(rel)).map_err(|e| format!("help: cannot read {rel}: {e}"))
}

/// The string literals that follow `opener` where it stands as a call or a struct: not inside a longer name and not after a dot. After the opener come white space,
/// then (with `field`) that field name and white space, then (for `cmd!`) the word `query`, then the literal.
fn ids_after(text: &str, opener: &str, field: Option<&str>) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut from = 0usize;
    while let Some(at) = text.get(from..).and_then(|rest| rest.find(opener)).map(|i| i + from) {
        from = at + opener.len();
        let before = at.checked_sub(1).and_then(|i| bytes.get(i)).copied();
        if before.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'"') {
            continue;
        }
        let mut i = from;
        i = skip_space(bytes, i);
        if let Some(field) = field {
            if !text.get(i..).is_some_and(|r| r.starts_with(field)) {
                continue;
            }
            i = skip_space(bytes, i + field.len());
        }
        if text.get(i..).is_some_and(|r| r.starts_with("query") && r.as_bytes().get(5).is_some_and(u8::is_ascii_whitespace)) {
            i = skip_space(bytes, i + 5);
        }
        if bytes.get(i) != Some(&b'"') {
            continue;
        }
        if let Some(len) = text.get(i + 1..).and_then(|r| r.find('"'))
            && let Some(id) = text.get(i + 1..i + 1 + len)
            && !id.is_empty()
            && id.len() <= 96
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
        {
            found.push(id.to_owned());
        }
    }
    found
}

fn skip_space(bytes: &[u8], mut i: usize) -> usize {
    while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}
