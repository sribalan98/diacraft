//! The spelling check of the open text box: what it keeps of the marks as the box is typed into, what the box asks the engine and how the menu's rows change the text.

use std::ops::Range;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::{MAX_TEXT_CHARS, shown_text_view};
use diacraft_engine::proof::{EditorCheck, LIVE_CHECK_BYTES};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Context, CornerRadius, Event, Frame, Key, Margin, PointerButton, RichText, Stroke, Ui};

use super::{TextEditing, storable, text_field_id};
use crate::app::DiacraftApp;
use crate::window::proof::{EditorMarks, Mark, marks_of, word_rects};
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// What the open box keeps of the check, and where its caret is: what the spelling rows of its menu read.
    pub(crate) fn editor_marks(&mut self) -> Option<(&mut EditorMarks, Option<usize>)> {
        let editing = self.ui.edit.text.as_mut()?;
        Some((&mut editing.proof, editing.selection.map(|(from, _)| from)))
    }

    /// Puts `with` where the characters `chars` of the open box's text are, when they are `expected` (whatever they are when it is empty), as one step of the box's own
    /// undo, with the caret after it. → whether the text changed. Nothing is sent: the box's text is sent when the edit ends.
    pub(crate) fn replace_in_editor(&mut self, ctx: &Context, chars: Range<usize>, expected: &str, with: &str) -> bool {
        let Some(editing) = self.ui.edit.text.as_mut() else { return false };
        let old: Vec<char> = editing.text.chars().collect();
        let (Some(before), Some(there), Some(after)) = (old.get(..chars.start), old.get(chars.clone()), old.get(chars.end..)) else { return false };
        if !expected.is_empty() && !there.iter().copied().eq(expected.chars()) {
            return false;
        }
        let new: String = before.iter().copied().chain(with.chars()).chain(after.iter().copied()).collect();
        if new.chars().count() > MAX_TEXT_CHARS {
            return false;
        }
        let field = text_field_id(editing.id);
        let mut state = TextEditState::load(ctx, field).unwrap_or_default();
        let was = state.cursor.char_range().unwrap_or_else(|| CCursorRange::one(CCursor::new(chars.start)));
        let mut undoer = state.undoer();
        undoer.add_undo(&(was, editing.text.clone()));
        state.set_undoer(undoer);
        let caret = chars.start.saturating_add(with.chars().count());
        state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(caret))));
        state.store(ctx, field);
        editing.text = new;
        editing.selection = Some((caret, caret));
        editing.armed = true;
        editing.proof.edited(&editing.text, editing.selection);
        true
    }

    /// As the box opens: a dictionary that was loading when the box asked draws the window again when it comes.
    pub(super) fn wake_when_a_dictionary_comes(&mut self, ctx: &Context) {
        if self.ui.edit.text.as_ref().is_some_and(|editing| editing.fresh) {
            let waker = ctx.clone();
            self.session.set_dictionary_wake(move || waker.request_repaint());
        }
    }

    /// Asks the engine what is wrong with the text the open box holds, as it will be once it is sent (`drawn`: that drawing and the shape in it that holds the text),
    /// and keeps the marks. Nothing is marked where the drawing cannot take what is typed. A frame reads so much of a long text, and asks for another while some is left.
    pub(super) fn mark_the_text(&mut self, ctx: &Context, drawn: Option<(Arc<Document>, u32)>) {
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        let (page, sent, load) = (editing.page, storable(&editing.text), self.dictionary_load());
        let check = drawn
            .filter(|(doc, shape)| shown_text_view(doc, page, *shape).is_some_and(|view| view.chars == sent))
            .map_or_else(EditorCheck::default, |(doc, shape)| self.session.check_editor_text(&doc, page, shape, LIVE_CHECK_BYTES, load));
        let note = self.dictionary_note(&check.missing);
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let mut marks = marks_of(&editing.text, &check.findings);
        // The word the Spelling window is at is marked whatever the settings say.
        if editing.review {
            include_selected(&mut marks, &editing.text, editing.selection);
        }
        if editing.proof.take(marks, check.loading, note) || check.more {
            ctx.request_repaint();
        }
    }
}

/// Adds a mark on the characters `selected` of `text` when none covers them, keeping the order of the text.
fn include_selected(marks: &mut Vec<Mark>, text: &str, selected: Option<(usize, usize)>) {
    let Some((from, to)) = selected.filter(|(from, to)| from < to) else { return };
    if marks.iter().any(|mark| mark.chars == (from..to)) {
        return;
    }
    let word: String = text.chars().skip(from).take(to - from).collect();
    let at = marks.iter().position(|mark| mark.chars.start >= from).unwrap_or(marks.len());
    marks.insert(at, Mark { chars: from..to, word, language: None, repeated: false });
}

/// Keeps what the menu of the text will be about: the marked word a right press of this frame is on, or none for a press off every word; the key that opens a menu makes
/// it the word at the caret.
pub(super) fn follow_menu_asking(ctx: &Context, editing: &mut TextEditing) {
    let press = ctx.input(|i| i.pointer.button_pressed(PointerButton::Secondary).then(|| i.pointer.interact_pos()).flatten());
    if let (Some(press), Some(rect), Some(shown)) = (press, editing.rect, editing.shown.as_ref())
        && rect.contains(press)
    {
        let at = shown.at.to_vec2();
        let holds = |chars: &Range<usize>| word_rects(&shown.galley, chars).iter().any(|word| word.translate(at).contains(press));
        let word = editing.proof.all().map(|mark| mark.chars.clone()).find(holds);
        editing.proof.pressed(word);
    } else if ctx.input(|i| i.events.iter().any(asks_for_the_menu)) {
        editing.proof.keyed();
    }
}

/// Whether `event` is a key that undoes or redoes a change in the box.
pub(super) fn undoes(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::Z | Key::Y, pressed: true, modifiers, .. } if modifiers.command)
}

/// Whether `event` is the key that opens a menu: Shift+F10 or the Menu key.
fn asks_for_the_menu(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::F10, pressed: true, modifiers, .. } if modifiers.shift)
        || matches!(event, Event::Key { key: Key::Menu, pressed: true, .. })
}

/// The line under the box that says a dictionary is on its way or will not come, when one is.
pub(super) fn loading_line(ui: &mut Ui, t: &Tokens, marks: &EditorMarks) {
    let Some(words) = marks.status_words() else { return };
    ui.add_space(2.0);
    Frame::new()
        .fill(t.accent_soft)
        .stroke(Stroke::new(1.0, t.input_border))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).selectable(false)));
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/spelling/seams.rs"]
mod seams;
