//! Paste as Hyperlink: Home › Clipboard › Paste › Paste as Hyperlink.
//!
//! DiaCraft shapes on the system clipboard that name the file they were copied from give a text shape that shows the file's
//! name and links to its path; with none, plain text that is one web, FTP, mail or file address gives a text shape that links to it. Either is
//! `edit.paste_hyperlink`, one undo step, and anything else is refused in words with nothing pasted. The item is quiet with no drawing, with a
//! text box open, for a program's call and with no host that lists the clipboard's formats, and an open Paste menu waits for that list.
//! The list and the read are the host's, on its own thread, polled each frame (`advance_paste_hyperlink`), so the window never blocks.
//! `docs/commands/clipboard.md`, "Paste as Hyperlink", gives the rules.

use diacraft_engine::EngineError;
use diacraft_engine::draw::links::address_in;
use diacraft_engine::external::Content;
use diacraft_engine::native_fragment;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::host::system_clipboard::{Ask, Listed, OneRead, PasteFormat, PendingAnswer, ShapesOffer};

const COMMAND: &str = "window.pasteAsHyperlink";

/// What is said when the clipboard holds neither DiaCraft shapes nor an address.
pub const NOTHING: &str = "Nothing was pasted: the clipboard holds no address and no DiaCraft shapes to link to";

/// What is said when the clipboard's text is not one address.
pub(crate) const NOT_AN_ADDRESS: &str = "Nothing was pasted: the clipboard's text is not one web, FTP, mail or file address";

/// What is said when the shapes on the clipboard name no file (DiaCraft's own words).
pub(crate) const NO_FILE: &str =
    "Nothing was pasted: the shapes on the clipboard name no drawing file to link to (they were copied from a drawing never saved, or in a browser)";

/// What is said when the clipboard changed while it was read.
pub const CHANGED: &str = "Nothing was pasted: the system clipboard changed while it was read";

/// A Paste as Hyperlink on its way: the list of the clipboard's formats, then the read of the one that gives the link.
pub(crate) struct LinkReading {
    phase: Phase,
    ask: Ask,
    /// The window's generation of the drawing when it was asked: another drawing drops it.
    generation: u64,
}

enum Phase {
    Listing(Box<dyn PendingAnswer<Result<Listed, String>>>),
    Reading(Box<dyn PendingAnswer<OneRead>>),
}

/// The list of the clipboard's formats the open menu asked for, which says whether its Paste is quiet.
pub(crate) struct LinkProbe {
    pending: Option<Box<dyn PendingAnswer<Result<Listed, String>>>>,
    /// The formats it listed, once listed; why it could not be listed.
    listed: Option<Result<Listed, String>>,
    generation: u64,
    /// The pass of the window that last drew the item: one that is not drawn drops it.
    kept: u64,
}

impl DiacraftApp {
    /// Whether Paste as Hyperlink can run now, and if not why: a drawing, no text box, a person's call, a system clipboard whose formats can be listed, and,
    /// while the Paste menu lists them, a clipboard that holds DiaCraft shapes or text.
    pub(crate) fn paste_hyperlink_enabled(&self) -> Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        if self.ui.edit.editing_text() {
            return Err("a text box is open: its text is pasted by its own key".to_owned());
        }
        if self.automated() {
            return Err(
                "a program's call does not read the system clipboard: edit.paste_hyperlink makes a link to the address it is given".to_owned()
            );
        }
        if !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            return Err("there is no system clipboard here whose formats can be listed".to_owned());
        }
        match self.board.link_probe.as_ref().filter(|probe| probe.generation == self.ui.generation).map(|probe| &probe.listed) {
            Some(None) => Err("reading what the clipboard holds".to_owned()),
            Some(Some(Ok(listed))) if !linkable(listed) => Err("the clipboard holds no address and no DiaCraft shapes to link to".to_owned()),
            // Not listed (the menu is closed), listed with something to read, or a list that failed: the command reads and says what it found.
            None | Some(Some(Ok(_) | Err(_))) => Ok(()),
        }
    }

    /// The verdict of the open text's Paste while the menu lists the clipboard's formats: `None` where the window cannot list them before the
    /// paste key (no host, a browser, or a program's frame), where the row's own rule stands.
    pub(crate) fn text_paste_verdict(&self) -> Option<Result<(), String>> {
        if self.automated() || !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            return None;
        }
        let probe = self.board.link_probe.as_ref().filter(|probe| probe.generation == self.ui.generation);
        Some(match probe.and_then(|probe| probe.listed.as_ref()) {
            None => Err("reading what the clipboard holds".to_owned()),
            Some(Ok(listed)) if listed.formats.contains(&PasteFormat::Text) => Ok(()),
            Some(Ok(_)) => Err("the clipboard holds no text".to_owned()),
            // A list that failed leaves the paste to the key, which reads the clipboard when it is pressed.
            Some(Err(_)) => Ok(()),
        })
    }

    /// The open Paste menu draws the item in this pass: its list of the clipboard's formats is kept, and started when there is none.
    pub(crate) fn keep_link_probe(&mut self, ctx: &egui::Context) {
        self.keep_clipboard_probe(ctx, self.paste_hyperlink_lists());
    }

    /// The menu of the open text draws its Paste row in this pass: its list of the clipboard's formats is kept, and started when there is none.
    pub(crate) fn keep_text_paste_probe(&mut self, ctx: &egui::Context) {
        let lists = !self.automated() && self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats());
        self.keep_clipboard_probe(ctx, lists);
    }

    /// Keeps the list of the clipboard's formats while a menu asks for it, and starts one when `start` says the host can list them.
    fn keep_clipboard_probe(&mut self, ctx: &egui::Context, start: bool) {
        let pass = ctx.cumulative_pass_nr();
        let generation = self.ui.generation;
        if let Some(probe) = self.board.link_probe.as_mut().filter(|probe| probe.generation == generation) {
            probe.kept = pass;
            return;
        }
        let wake = self.clipboard_wake();
        let pending = if start { self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)) } else { None };
        // A host that cannot list leaves the item quiet by its own rule: nothing is kept.
        self.board.link_probe = pending.map(|pending| LinkProbe { pending: Some(pending), listed: None, generation, kept: pass });
    }

    /// Whether the item would be listed for: everything [`Self::paste_hyperlink_enabled`] asks but what the clipboard holds.
    fn paste_hyperlink_lists(&self) -> bool {
        self.session().document().is_some()
            && !self.ui.edit.editing_text()
            && !self.automated()
            && self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats())
    }

    /// Starts Paste as Hyperlink: the clipboard's formats are listed, then the one that gives the link is read (`advance_paste_hyperlink`). It goes where
    /// `at` says (paper inches), else where pasted text goes.
    pub(crate) fn paste_as_hyperlink(&mut self, at: Option<(f64, f64)>) -> diacraft_engine::Result<()> {
        if self.board.link.is_some() {
            return Err(failed("a Paste as Hyperlink is still reading the system clipboard"));
        }
        let page = self.current_page().ok_or_else(|| failed("no document open"))?;
        let wake = self.clipboard_wake();
        let pending =
            self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)).ok_or_else(|| failed("the system clipboard cannot be listed"))?;
        self.board.link = Some(LinkReading { phase: Phase::Listing(pending), ask: Ask { page, at }, generation: self.ui.generation });
        Ok(())
    }

    /// Whether an answer of the host is awaited: the Paste menu's list, or a Paste as Hyperlink on its way.
    pub(crate) fn paste_hyperlink_waiting(&self) -> bool {
        self.board.link.is_some() || self.board.link_probe.as_ref().is_some_and(|probe| probe.pending.is_some())
    }

    /// The frame's look at the answers of the host: the Paste menu's list, dropped once the menu is no longer drawn, and a Paste as Hyperlink on its way.
    pub(crate) fn advance_paste_hyperlink(&mut self, ctx: &egui::Context) {
        let generation = self.ui.generation;
        let pass = ctx.cumulative_pass_nr();
        if self.board.link_probe.as_ref().is_some_and(|probe| probe.generation != generation || probe.kept < pass) {
            self.board.link_probe = None;
        }
        if let Some(probe) = self.board.link_probe.as_mut()
            && let Some(answer) = probe.pending.as_mut().and_then(|pending| pending.poll())
        {
            probe.pending = None;
            probe.listed = Some(answer);
        }
        let Some(reading) = self.board.link.take() else { return };
        if reading.generation != generation {
            log::debug!("a Paste as Hyperlink was dropped: another drawing");
            return;
        }
        let LinkReading { phase, ask, .. } = reading;
        match phase {
            Phase::Listing(mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Listing(pending), ask, generation }),
                Some(Err(why)) => self.set_notice(&format!("Nothing was pasted: the system clipboard could not be read: {why}")),
                Some(Ok(listed)) => {
                    let Some(format) = format_to_read(&listed) else {
                        self.set_notice(NOTHING);
                        return;
                    };
                    let wake = self.clipboard_wake();
                    match self.system_clipboard.as_mut().and_then(|host| host.read_format(format, Some(listed.snapshot), wake)) {
                        Some(pending) => self.board.link = Some(LinkReading { phase: Phase::Reading(pending), ask, generation }),
                        None => self.set_notice("Nothing was pasted: the system clipboard cannot be read"),
                    }
                }
            },
            Phase::Reading(mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Reading(pending), ask, generation }),
                Some(OneRead::Changed) => self.set_notice(CHANGED),
                Some(OneRead::Read(offer)) => {
                    let made = link_of(&offer).and_then(|(address, text)| self.paste_link(&address, &text, ask).map_err(|e| e.to_string()));
                    if let Err(words) = made {
                        self.set_notice(&words);
                    }
                }
            },
        }
    }

    /// `edit.paste_hyperlink` of `address` showing `text` where `ask` says; the shape made is selected.
    fn paste_link(&mut self, address: &str, text: &str, ask: Ask) -> diacraft_engine::Result<()> {
        let mut params = ask.params();
        if let Some(map) = params.as_object_mut() {
            map.insert("address".to_owned(), json!(address));
            map.insert("description".to_owned(), json!(text));
        }
        let answer = self.execute("edit.paste_hyperlink", &params)?;
        let ids: Vec<u32> = answer
            .get("ids")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
            .unwrap_or_default();
        self.select(&ids);
        Ok(())
    }
}

fn failed(msg: impl Into<String>) -> EngineError {
    EngineError::Failed { cmd: COMMAND.to_owned(), msg: msg.into() }
}

/// Whether `listed` holds a format that may give a link: DiaCraft's shapes, or plain text.
fn linkable(listed: &Listed) -> bool {
    listed.formats.iter().any(|f| matches!(f, PasteFormat::Shapes | PasteFormat::Text))
}

/// The format Paste as Hyperlink reads: DiaCraft's shapes when they are there, as a plain Paste takes them first, else the plain text.
fn format_to_read(listed: &Listed) -> Option<PasteFormat> {
    [PasteFormat::Shapes, PasteFormat::Text].into_iter().find(|f| listed.formats.contains(f))
}

/// The name of the file `path` names, without its folder: what follows the last `/` or `\`. The path as it is when it ends in one.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().filter(|name| !name.is_empty()).unwrap_or(path)
}

/// The address and the text of the link what one read found gives, or why it gives none, as a sentence.
fn link_of(offer: &ShapesOffer) -> Result<(String, String), String> {
    match offer {
        ShapesOffer::Shapes(bytes) => match native_fragment::source_of(bytes) {
            Ok(Some(path)) => {
                let name = file_name(&path).to_owned();
                Ok((path, name))
            }
            Ok(None) => Err(NO_FILE.to_owned()),
            Err(why) => Err(format!("Nothing was pasted: {why}")),
        },
        ShapesOffer::External(content) => match &content.content {
            Content::Text(text) => address_in(text).map(|address| (address.to_owned(), address.to_owned())).ok_or_else(|| NOT_AN_ADDRESS.to_owned()),
            Content::Picture(_) | Content::Shapes(_) | Content::Files(_) => Err(NOTHING.to_owned()),
        },
        ShapesOffer::Refused(why) => Err(format!("Nothing was pasted: {why}")),
        ShapesOffer::Unreadable(why) => Err(format!("Nothing was pasted: the system clipboard could not be read: {why}")),
        ShapesOffer::Unavailable => Err("Nothing was pasted: the system clipboard cannot be reached".to_owned()),
        ShapesOffer::Own | ShapesOffer::Other | ShapesOffer::Empty => Err(NOTHING.to_owned()),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/paste_hyperlink/tests.rs"]
mod tests;
