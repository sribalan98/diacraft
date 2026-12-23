//! Text edited in place: the shape's characters, edited where the shape shows them, in the shape's own formatting (`text_view.rs`), and sent with
//! `shape.set_text` when the edit ends.
//!
//! The rules are `docs/commands/text.md`, "Editing text in the window": the editor holds the characters the shape shows and never its fields;
//! F2, a double click, typing and Edit Text open it unless the text is locked; a connector's
//! opens on its text block and a group's on the member `group_text.rs` names. Only the range that changed is
//! sent (`changed_range`), so a run's formatting and a field survive one changed letter. Escape, Ctrl+Enter or a click away ends the edit and
//! keeps the text, and Enter is a line break; an open edit is sent before anything else changes the drawing or leaves it.
//! Right-to-left paragraphs are `bidi_text.rs`'s, Copy and Cut of selected characters `text_copy.rs`'s, and the wavy line
//! under a misspelled word `window/proof.rs`'s, from the engine's check of the text as it will be once it is sent.

mod draw;
mod review;
mod spelling;

use std::ops::Range;
use std::sync::Arc;

use diacraft_engine::doc::{Document, Owner, TextPart};
use diacraft_engine::draw::double_click::{DoubleClick, NO_GROUP_WINDOWS, on_double_click};
use diacraft_engine::draw::{TextField, shown_text_view, text_edit_refusal};
use diacraft_engine::formatting::editor_paragraphs;
use diacraft_engine::shown;
use diacraft_engine::stencil::{text_box_click_offset, text_box_size};
use egui::text::{CCursor, CCursorRange};
use egui::{
    Context, CornerRadius, Event, Frame, Galley, Id, Key, Margin, Modifiers, Order, PointerButton, Pos2, Rect, RichText, Sense, Stroke, Ui, vec2,
};
use serde_json::json;

use super::bidi_text::{self, EditorLook};
use super::group_text;
use super::text_copy::Asked;
use super::text_view::{Board, Marks, Source, Target};
use crate::app::DiacraftApp;
use crate::canvas::grid;
use crate::canvas::page_drawing::{PageFrame, PageSettings};
use crate::edit::drags::gesture::Gesture;
use crate::edit::geom::{self, P};
use crate::edit::scene::Kind;
use crate::edit::{Cx, LEAST_SIZE, Tool, inch};
use crate::help::ScreenTips as _;
use crate::window::proof::EditorMarks;
use crate::window::theme::{self, Tokens, size};

/// The most characters of a field's result a chip shows.
const FIELD_CHARS: usize = 40;

/// A text box the Text tool is making, which is not a shape yet: its middle on the page and its size, in paper inches, and the way its words run. A
/// click gives no size (the engine's `text.box` has one of its own: `text_box_size`) and puts the middle where the engine says a click's box goes
/// (`text_box_click_offset`), a drag gives the size dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct NewBox {
    pub x: f64,
    pub y: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
    /// A vertical box (Insert, Text Box, Vertical Text Box): `text.box` with `vertical`.
    pub vertical: bool,
}

/// A text editor open on a shape, or on the place a new box will be.
pub(in crate::edit) struct TextEditing {
    /// The shape being edited; 0 while the box is a new one (`new`): no shape has the `ID` 0. **It may be a member of the shape that is selected**: typing
    /// on a group goes to the member that holds its text (`group_text.rs`).
    pub id: u32,
    /// Where the shape is on the page, lower left and upper right in inches, **when the scene does not read it**: a member of a group set to group
    /// only has no place in the scene, and typing on such a group still reaches its member, so the box is drawn from the place the
    /// engine finds for it. `None` for a shape the scene reads (its place is then the scene's, which follows every edit).
    unread: Option<(P, P)>,
    /// The box the Text tool is making. **Nothing is sent until the edit ends with characters in it** (`text.box` goes with its text), so that no
    /// empty box is left on the page to delete.
    pub new: Option<NewBox>,
    /// The page the shape is on: the edit is sent there, whatever page is on view by then.
    pub page: u32,
    /// The characters being edited (the `chars` of `shown_text_view`).
    pub text: String,
    original: String,
    /// The shape's fields, shown under the characters and never edited.
    fields: Vec<TextField>,
    /// The first frame: the box takes the keyboard and selects all.
    fresh: bool,
    /// Show the blinking caret. Typing and a new box start with it visible; F2 and double-click wait for an editing key or a click.
    armed: bool,
    /// Where the box was drawn in the last frame, to tell a click on it from one away from it.
    rect: Option<Rect>,
    /// The characters selected in the box as the last frame left them, `(start, end)` counted in characters with `start` not above `end`.
    /// A caret with nothing selected is `start == end`. `None` before the box has been drawn once. Formatting reads it (`format.rs`).
    selection: Option<(usize, usize)>,
    /// What is selected when the box opens: all of its characters when `None`.
    initial: Option<(usize, usize)>,
    /// Home > Copy or Cut, asked of the box and done when it is next drawn (`text_copy.rs`).
    pub(in crate::edit) asked: Option<Asked>,
    /// The text as the last frame laid it out, and where on the screen the layout stands. The canvas paints the selection from it, and the tests of what the editor
    /// shows read it (`edited_text_rows`, `edited_text_caret_rect`); the shape's text block it stood in is told to the tests' support (`test_support::edit`).
    shown: Option<Shown>,
    /// Which way the rows of text that reads right to left, or has a letter that does, are read (`bidi_text.rs`); `None` for text that reads left to right. Read again when the
    /// text, or the drawing, has changed since `look_of`.
    look: Option<EditorLook>,
    look_of: Option<(u64, String)>,
    /// For a one-dimensional shape (a connector or a line), where its text block is on the page in inches, the box round the block's corners, and the revision of the
    /// drawing it was read at: **the box opens on the text's place on the line** (`TxtPinX` and `TxtPinY`, which a connector DiaCraft routes keeps on its middle leg),
    /// and not at the middle of the box round the route, which is off the line where the route turns a corner. `None` until it is read.
    block: Option<(u64, Option<(P, P)>)>,
    /// The words marked, and what the marks follow of the typing (`proof/marks.rs`).
    proof: EditorMarks,
    /// The text is shown for reading only, with a word selected, for the Spelling window (`review.rs`): it takes no key and sends nothing.
    review: bool,
}

/// What the text edit of the box gave back in the last frame.
struct Shown {
    galley: Arc<Galley>,
    /// Where the galley's own origin (x and y of 0) is on the screen.
    at: Pos2,
    /// The caret as the text edit has it, with the side of a change of direction it sticks to.
    caret: Option<CCursor>,
    /// Which characters are drawn light (`text_view.rs`).
    light: Arc<[bool]>,
}

/// The box that is open: the shape it edits, the page the shape is on and the characters selected in it, as the last frame left them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OpenText {
    pub page: u32,
    pub id: u32,
    /// `(start, end)` in characters, `start` not above `end`; a caret is `start == end`; `None` before the box has been drawn.
    pub range: Option<(usize, usize)>,
}

impl TextEditing {
    /// What the editor edits, for its layout (`text_view.rs`).
    fn target(&self) -> Target {
        match self.new {
            Some(new) => Target::New { page: self.page, new },
            None => Target::Shape { page: self.page, id: self.id },
        }
    }

    /// Whether the characters in the box differ from the ones the shape had when the box opened.
    pub(in crate::edit) fn changed(&self) -> bool {
        self.text != self.original
    }

    /// Keeps the characters `range` selects, as the text edit has them now.
    fn keep_selection(&mut self, ctx: &Context, range: CCursorRange) {
        let [from, to] = range.sorted_cursors();
        let selected = (from.index.0, to.index.0);
        // The ribbon was drawn before the box: Copy and Cut follow characters selected or let go from the next frame.
        if self.selection.is_some_and(|(a, b)| (a == b) != (selected.0 == selected.1)) {
            ctx.request_repaint();
        }
        self.selection = Some(selected);
    }

    /// Whether the shape is one the scene does not read (`unread`) and the document still has: its box stays open though the scene lacks it.
    pub(in crate::edit) fn is_unread_member_still_there(&self, doc: Option<&Document>) -> bool {
        self.unread.is_some() && doc.is_some_and(|doc| doc.find_shape(Owner::Page(self.page), self.id).is_some())
    }
}

impl DiacraftApp {
    /// The Text tool's release, the vertical one's too: a click on a shape types into it, a click on bare page opens a box there, a drag opens one of the size dragged. The
    /// tool is used up by it, so that the next click is a Pointer Tool's. **Nothing is sent: `text.box` goes when the edit ends with characters in it.**
    pub(in crate::edit) fn finish_text_box(&mut self, cx: &Cx, gesture: &Gesture, on: Option<u32>) {
        let vertical = self.ui.edit.tool == Tool::VerticalText;
        self.set_tool(Tool::Pointer);
        if !gesture.active {
            if let Some(id) = on {
                self.select(&[id]);
                self.start_text(cx.page, id);
            } else {
                let at = self.land_place(cx, gesture.origin, gesture.alt, &[], &mut Vec::new());
                // From the place the click lands, which the snap may have moved: a vertical box does not stand centred on it.
                let (right, up) = text_box_click_offset(vertical);
                self.open_new_text_box(cx.page, NewBox { x: at.0 + right, y: at.1 + up, width: None, height: None, vertical });
            }
            return;
        }
        let (first, second) = drag_corners(gesture);
        let (lo, hi) = geom::ordered(first, second);
        let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
        // A side the grid made nothing of is left to the engine's own.
        let side = |n: f64| (n >= LEAST_SIZE).then_some(n);
        let new = NewBox { x: (lo.0 + hi.0) / 2.0, y: (lo.1 + hi.1) / 2.0, width: side(w), height: side(h), vertical };
        self.open_new_text_box(cx.page, new);
    }

    /// Opens the editor over the place a new text box will have. The box is made when the edit ends with characters in it.
    fn open_new_text_box(&mut self, page: u32, new: NewBox) {
        self.commit_pending_text();
        self.ui.edit.text_canvas.forget_open();
        self.ui.edit.gesture = None;
        self.set_selection(page, Vec::new());
        self.ui.edit.text = Some(TextEditing {
            id: 0,
            unread: None,
            new: Some(new),
            page,
            original: String::new(),
            text: String::new(),
            fields: Vec::new(),
            fresh: true,
            // A new box has nothing selected: its caret shows where the words will go.
            armed: true,
            rect: None,
            selection: None,
            initial: None,
            asked: None,
            shown: None,
            look: None,
            look_of: None,
            block: None,
            proof: EditorMarks::default(),
            review: false,
        });
    }

    /// The edit of a new box ended: `text.box` with the characters typed, if there are any, and the box is selected. One command, one undo step.
    /// → the box made.
    fn commit_new_text_box(&mut self, page: u32, new: NewBox, typed: &str) -> Option<u32> {
        let text = storable(typed);
        if text.is_empty() {
            return None;
        }
        let mut params = json!({"page": page, "x": inch(new.x), "y": inch(new.y), "text": text});
        if let (Some(width), Some(object)) = (new.width, params.as_object_mut()) {
            object.insert("width".to_owned(), inch(width));
        }
        if let (Some(height), Some(object)) = (new.height, params.as_object_mut()) {
            object.insert("height".to_owned(), inch(height));
        }
        if let (true, Some(object)) = (new.vertical, params.as_object_mut()) {
            object.insert("vertical".to_owned(), true.into());
        }
        let made = self
            .run_edit("text.box", &params)
            .and_then(|answer| answer.get("id").and_then(serde_json::Value::as_u64))
            .and_then(|id| u32::try_from(id).ok());
        if let Some(id) = made {
            self.select(&[id]);
            self.keep_preview(page, &[id]);
        }
        made
    }

    /// Paints the box the Text tool's drag has made so far.
    pub(in crate::edit) fn paint_text_box_drag(&self, painter: &egui::Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        if !gesture.active {
            return;
        }
        let (a, b) = drag_corners(gesture);
        let rect = egui::Rect::from_two_pos(cx.screen_at(a), cx.screen_at(b));
        painter.rect(rect, CornerRadius::ZERO, t.edit_fill, Stroke::new(1.0, t.edit_line), egui::StrokeKind::Inside);
        crate::edit::overlay::paint::paint_marks(painter, t, cx, &gesture.landing.marks);
    }

    /// Opens the text box over the shape under `over`, if the pointer is on one. A double-click.
    ///
    /// **A member that is selected on its own, with the pointer on it, is the shape double clicked**, and not the group it is in: its text is edited, whatever
    /// the group's `IsTextEditTarget` says. (A group selected is not a member: the second click of the pair did not go in to the member under it,
    /// `gesture.rs`, and the group sends the text where its cell says, `start_text`.)
    ///
    /// **A shape whose `EventDblClick` calls `OPENGROUPWIN()` opens no text box** (`diacraft_engine::draw::double_click`): no group window exists, so
    /// nothing opens, and on a group the status bar says so.
    pub(in crate::edit) fn edit_text_at(&mut self, cx: &Cx, over: Option<Pos2>) {
        let Some(at) = over else { return };
        self.ensure_scene(cx.page);
        let (p, reach) = (cx.page_at(at), cx.reach(crate::edit::HIT_REACH));
        let member = self.single().filter(|item| item.parent.is_some() && item.meets(p, reach)).map(|item| item.id);
        let hit = member.or_else(|| self.ui.edit.scene.as_ref().and_then(|s| s.hit(p, reach)).map(|i| i.id));
        if let Some(id) = hit {
            self.select(&[id]);
            match self.session.document().map_or(DoubleClick::EditText, |doc| on_double_click(doc, cx.page, id)) {
                DoubleClick::EditText => self.start_text(cx.page, id),
                DoubleClick::GroupWindow => self.set_notice(NO_GROUP_WINDOWS),
                DoubleClick::Nothing => {}
            }
        }
    }

    /// Opens the text box over the one selected shape (F2, or typing on it). `typed` is only a sign that the box is opened by typing: the
    /// box sees the same key event this frame and takes it.
    pub(in crate::edit) fn edit_selected_text(&mut self, typed: Option<String>) {
        let Some(page) = self.current_page() else { return };
        if let [only] = self.ui.edit.selection.as_slice() {
            let id = *only;
            self.start_text(page, id);
            if let Some(editing) = self.ui.edit.text.as_mut() {
                editing.armed = typed.is_some();
            }
        }
    }

    /// Whose text Edit Text opens (`window.editText`, the shape menu's row): shape `id` of the page on view, or when it is left out the one shape selected there;
    /// and why it cannot be opened if it cannot: no drawing, nothing or several shapes selected, or what [`text_edit_refusal`] says of the shape the text goes to (a
    /// group whose `IsTextEditTarget` is FALSE sends it to a member, `group_text.rs`). → the page and the shape.
    pub(crate) fn edit_text_verdict(&self, id: Option<u32>) -> Result<(u32, u32), String> {
        let (Some(doc), Some(page)) = (self.session.document(), self.page_on_view()) else { return Err("no document open".to_owned()) };
        let id = match id {
            Some(id) => id,
            None => {
                let selected: &[u32] = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection.as_slice() } else { &[] };
                match selected {
                    [] => return Err("nothing is selected".to_owned()),
                    [one] => *one,
                    _ => return Err("several shapes are selected: the text of one shape is edited at a time".to_owned()),
                }
            }
        };
        if doc.find_shape(Owner::Page(page), id).is_none() {
            return Err(format!("shape {id} is not on the page on view"));
        }
        match text_edit_refusal(doc, page, group_text::text_target(doc, page, id)) {
            Some(why) => Err(why),
            None => Ok((page, id)),
        }
    }

    /// `window.editText`: opens the text of shape `id` of the page on view, which it selects, or of the one shape selected, as F2 and a double click do (`start_text`).
    pub(crate) fn edit_text_command(&mut self, id: Option<u32>) -> diacraft_engine::Result<()> {
        let (page, id) =
            self.edit_text_verdict(id).map_err(|reason| diacraft_engine::EngineError::Disabled { cmd: "window.editText".to_owned(), reason })?;
        if self.ui.edit.selection.as_slice() != [id] {
            self.select(&[id]);
        }
        self.start_text(page, id);
        Ok(())
    }

    /// Opens the box where text typed on shape `id` goes: the shape itself, or for a group whose `IsTextEditTarget` is FALSE the member on top of its stack,
    /// the last in document order (`group_text.rs`). The selection stays as it is. **A text that is locked opens no box**, and the status bar
    /// says why (typing and a double click leave the text;
    /// "refused in words"): F2, a double click, typing, the Text tool's click and Edit Text all come here.
    pub(crate) fn start_text(&mut self, page: u32, id: u32) {
        let target = self.session.document().map_or(id, |doc| group_text::text_target(doc, page, id));
        if let Some(why) = self.session.document().and_then(|doc| text_edit_refusal(doc, page, target)) {
            self.set_notice(&why);
            return;
        }
        self.open_text_box(page, target, None);
    }

    /// Opens the box over shape `id` with `initial` selected, or all of its characters.
    fn open_text_box(&mut self, page: u32, id: u32, initial: Option<(usize, usize)>) {
        // A box that is open on another shape ends first: what was typed in it is kept.
        self.commit_pending_text();
        self.ui.edit.text_canvas.forget_open();
        let Some(view) = self.session.document().and_then(|doc| shown_text_view(doc, page, id)) else { return };
        self.ui.edit.gesture = None;
        let unread = self.place_not_in_scene(page, id);
        self.ui.edit.text = Some(TextEditing {
            id,
            unread,
            page,
            proof: EditorMarks::of(&view.chars),
            original: view.chars.clone(),
            text: view.chars,
            fields: view.fields,
            new: None,
            fresh: true,
            armed: false,
            rect: None,
            selection: None,
            initial,
            asked: None,
            shown: None,
            look: None,
            look_of: None,
            block: None,
            review: false,
        });
    }

    /// Where shape `id` is on the page, in inches, when the scene does not read it (a member of a group set to group only): the corners the
    /// engine gives it, carried up through its groups. `None` when the scene reads it, and for a shape the engine cannot place either (the box then ends at
    /// once, as it does for any shape that is not there).
    fn place_not_in_scene(&mut self, page: u32, id: u32) -> Option<(P, P)> {
        self.ensure_scene(page);
        if self.ui.edit.scene.as_ref().is_some_and(|scene| scene.get(id).is_some()) {
            return None;
        }
        let per_inch = self.page_read(page)?.units_per_inch;
        let doc = self.session.document()?;
        let corners = diacraft_engine::draw::shape_corners(doc, page, id)?.map(|(x, y)| (x / per_inch, y / per_inch));
        geom::bounds_of(&corners).filter(|(lo, hi)| [lo.0, lo.1, hi.0, hi.1].iter().all(|n| n.is_finite()))
    }

    /// The box that is open, if one is, and the characters selected in it: what formatting needs before it sends what was typed.
    pub(crate) fn open_text_selection(&self) -> Option<OpenText> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none())?;
        Some(OpenText { page: editing.page, id: editing.id, range: editing.selection })
    }

    /// The id of the text field of the box that is open: how to tell the shape's box from any other text field that has the keyboard.
    pub(crate) fn text_box_field(&self) -> Option<Id> {
        self.ui.edit.text.as_ref().map(|editing| text_field_id(editing.id))
    }

    /// Where the box was drawn in the last frame.
    pub(in crate::edit) fn text_box_rect(&self) -> Option<Rect> {
        self.ui.edit.text.as_ref().and_then(|editing| editing.rect)
    }

    /// The characters selected in the box, or to be selected in one that has not been drawn since it opened.
    pub(crate) fn box_selection(&self) -> Option<(usize, usize)> {
        self.ui.edit.text.as_ref().and_then(|editing| editing.selection.or(editing.initial))
    }

    /// The characters selected in the text box that is open, `(start, end)` counted in characters (a caret is `start == end`).
    pub fn edited_text_selection(&self) -> Option<(usize, usize)> {
        self.ui.edit.text.as_ref().and_then(|t| t.selection)
    }

    /// How many characters the editable text of shape `id` has now.
    pub(crate) fn text_chars(&self, page: u32, id: u32) -> Option<usize> {
        let view = self.session.document().and_then(|doc| shown_text_view(doc, page, id))?;
        Some(view.chars.chars().count())
    }

    /// Opens the box again over shape `id` after a format, with the same characters selected, so that the person goes on typing.
    pub(crate) fn reopen_text(&mut self, page: u32, id: u32, selected: Option<(usize, usize)>) {
        let n = self.text_chars(page, id).unwrap_or(0);
        self.open_text_box(page, id, selected.map(|(from, to)| (from.min(n), to.min(n))));
        // The person is in the middle of the edit: the caret goes on showing.
        if let Some(editing) = self.ui.edit.text.as_mut() {
            editing.armed = true;
        }
    }

    /// The shape the open text box edits, if one is open over a shape (a new text box has none until its edit ends). **It may be a member of the
    /// shape that is selected**: typing on a group reaches the member that holds its text.
    pub fn edited_text_shape(&self) -> Option<u32> {
        self.ui.edit.text.as_ref().filter(|t| t.new.is_none()).map(|t| t.id)
    }

    /// The characters in the text box, if one is open.
    pub fn edited_text(&self) -> Option<&str> {
        self.ui.edit.text.as_ref().map(|t| t.text.as_str())
    }

    /// Where the caret of the open box is on the screen, as the last frame drew it: where a change of direction puts one index in two places, the one the caret sticks
    /// to. `None` when no box is open, none has been drawn, or the box has not the keyboard.
    pub fn edited_text_caret(&self) -> Option<Rect> {
        let shown = self.ui.edit.text.as_ref()?.shown.as_ref()?;
        Some(shown.galley.pos_from_cursor(shown.caret?).translate(shown.at.to_vec2()))
    }

    /// Whether a text box is open with characters in it that the drawing does not have yet.
    pub fn has_unsent_text(&self) -> bool {
        self.ui.edit.text.as_ref().is_some_and(TextEditing::changed)
    }

    /// Ends the text edit that is open, if one is, and sends what was typed. Called before anything that changes the drawing, leaves it, or
    /// asks whether it has changes: a page change, Undo and Redo, Save, New, Open, a close, so that a label being typed is not lost.
    ///
    /// **Only the characters that changed are sent**, as a range, against the characters the shape has now (the shape may have been changed
    /// by a program while the box was open): the markers and the fields are not touched. A failure is told in the status bar.
    pub(crate) fn commit_pending_text(&mut self) {
        // The summary fields of the File view's Info page are typed text too: what a person has typed there is sent first.
        self.commit_info_edits();
        let Some(editing) = self.ui.edit.text.take() else { return };
        // A reading view holds the text as it was when it opened: nothing of it is sent.
        if editing.review {
            self.ui.edit.text_canvas.forget_open();
            return;
        }
        let before = self.session.revision();
        let id = match editing.new {
            Some(new) => self.commit_new_text_box(editing.page, new, &editing.text),
            None => {
                self.send_text(&editing);
                Some(editing.id)
            }
        };
        // The new text is drawn over its block until the page's picture has it (`text_view.rs`).
        let (generation, revision) = (self.ui.generation, self.session.revision());
        match id.filter(|_| revision != before) {
            Some(id) => self.ui.edit.text_canvas.linger(generation, editing.page, revision, id),
            None => self.ui.edit.text_canvas.forget_open(),
        }
    }

    /// Sends the characters of an editor of a shape that differ from the ones the shape shows, as a range.
    fn send_text(&mut self, editing: &TextEditing) {
        let Some(view) = self.session.document().and_then(|doc| shown_text_view(doc, editing.page, editing.id)) else { return };
        let Some((start, end, text)) = changed_range(&view.chars, &storable(&editing.text)) else { return };
        let params = json!({"id": editing.id, "text": text, "start": start, "end": end, "page": editing.page});
        self.run_edit("shape.set_text", &params);
    }

    /// One frame of the open editor: ends the edit on Escape, Ctrl+Enter or a press away from it, and draws it.
    pub(in crate::edit) fn text_box_input(&mut self, ctx: &Context, cx: &Cx, pressed: bool) {
        let Some(editing) = &self.ui.edit.text else { return };
        let (id, page, unread, previous, new) = (editing.id, editing.page, editing.unread, editing.rect, editing.new);
        let bounds = match new {
            Some(new) => new_box_bounds(new),
            None => {
                let read = self.ui.edit.scene.as_ref().and_then(|s| s.get(id)).map(|item| (item.bounds, item.kind == Kind::Connector));
                let Some((bounds, one_d)) = read.or(unread.map(|bounds| (bounds, false))) else {
                    self.ui.edit.text = None;
                    self.ui.edit.text_canvas.forget_open();
                    return;
                };
                // A connector's or a line's editor goes where its text goes, on the line (the fallback of a block that cannot be laid out); a shape that has two dimensions has it over the shape.
                if one_d { self.text_block_bounds(page, id).unwrap_or(bounds) } else { bounds }
            }
        };
        // A reading view takes no key and no press of its own: the Spelling window over it ends it.
        if self.ui.edit.text.as_ref().is_some_and(|editing| editing.review) {
            self.draw_text_box(ctx, cx, bounds);
            return;
        }
        // With the menu of the words or the mini toolbar open, Escape closes that and leaves the box.
        let held = self.text_menu_up(ctx) || self.mini_open(ctx);
        let escape = !held && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let ctrl_enter = ctx.input_mut(|i| crate::commands::shortcuts::consume_exact(i, Modifiers::COMMAND, Key::Enter));
        let press_at = ctx.input(|i| i.pointer.latest_pos());
        // A press away from the box ends the edit, **but not one on the ribbon's body or on something floating over the drawing (a menu, a
        // palette, a list)**: a person selects characters and then presses Bold, Font Color or a size, and goes on typing.
        let on_float = press_at.and_then(|p| ctx.layer_id_at(p)).is_some_and(|layer| layer.order != Order::Background);
        let on_ribbon = press_at.is_some_and(|p| self.ui.ribbon_body.is_some_and(|r| r.contains(p)));
        // So is a press on the title bar's search box or its magnifier: a command run from search goes on in the text.
        let on_search = press_at.is_some_and(|p| self.search_covers(p));
        // So is a press on the status bar's language, which opens the Language window for the characters selected.
        let on_language = press_at.is_some_and(|p| self.ui.status_language_rect.is_some_and(|r| r.contains(p)));
        let away =
            pressed && !on_float && !on_ribbon && !on_search && !on_language && press_at.is_some_and(|p| previous.is_some_and(|r| !r.contains(p)));
        if escape || ctrl_enter || away {
            self.commit_pending_text();
            return;
        }
        self.draw_text_box(ctx, cx, bounds);
    }

    /// Where the text block of shape `id` is on the page, in inches: the box round its four corners (`draw::text_block_place`), read again only when the drawing has
    /// changed since ([`TextEditing::block`]). `None` for a block the engine cannot place, or one that is not finite.
    fn text_block_bounds(&mut self, page: u32, id: u32) -> Option<(P, P)> {
        let revision = self.session.revision();
        if let Some((of, place)) = self.ui.edit.text.as_ref().and_then(|editing| editing.block)
            && of == revision
        {
            return place;
        }
        let place = self.session.document().and_then(|doc| {
            let block = diacraft_engine::draw::text_block_place(doc, page, id)?;
            let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
            if !(per_inch.is_finite() && per_inch > 0.0) {
                return None;
            }
            let corners = block.corners.map(|c| (c.0 / per_inch, c.1 / per_inch));
            geom::bounds_of(&corners).filter(|(lo, hi)| [lo.0, lo.1, hi.0, hi.1].iter().all(|n| n.is_finite()))
        });
        if let Some(editing) = self.ui.edit.text.as_mut() {
            editing.block = Some((revision, place));
        }
        place
    }

    /// Works out how the rows of the text are read (`bidi_text.rs`), when the text in it or the drawing has changed since it was last worked out: the paragraphs of the
    /// shape are read as they will be once what was typed is sent (`editor_paragraphs`). A new box has no paragraph to read.
    fn refresh_look(&mut self) {
        let revision = self.session.revision();
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        if editing.look_of.as_ref().is_some_and(|(of, text)| *of == revision && *text == editing.text) {
            return;
        }
        let paragraphs = match (&editing.new, self.session.document()) {
            (None, Some(doc)) => shown_text_view(doc, editing.page, editing.id)
                .and_then(|view| {
                    let sent = changed_range(&view.chars, &storable(&editing.text));
                    editor_paragraphs(doc, editing.page, editing.id, sent.as_ref().map(|(start, end, text)| (*start, *end, text.as_str()))).ok()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let look = bidi_text::editor_look(&paragraphs, &editing.text);
        if let Some(editing) = self.ui.edit.text.as_mut() {
            editing.look = look;
            editing.look_of = Some((revision, editing.text.clone()));
        }
    }

    /// Draws the editor over the shape's text block: the text edit, whose rows and characters stand where the renderer has them and are never seen (`text_view.rs`), and the
    /// fields' chips under it. `bounds` is where the shape or the new box is on the page, for a block that cannot be laid out.
    fn draw_text_box(&mut self, ctx: &Context, cx: &Cx, bounds: (P, P)) {
        self.refresh_look();
        self.wake_when_a_dictionary_comes(ctx);
        let Some(mut state) = self.text_box_start(ctx) else { return };
        self.text_box_prepare(ctx, cx, bounds, &mut state);
        draw::text_box_other_field(ctx, &mut state);
        self.text_box_focus_and_fresh(ctx, &mut state);
        self.text_box_home_end(ctx, &state);
        self.text_box_watch(ctx, cx, &mut state);
        self.text_box_area(ctx, cx, &mut state);
        self.text_box_finish(ctx, &mut state);
    }

    /// Paints committed text still missing from the page's picture, then the open editor over it.
    pub(crate) fn paint_text_editor(&mut self, painter: &egui::Painter, t: &Tokens, cx: &Cx, frame: PageFrame, settings: &PageSettings) {
        if self.ui.edit.text.is_none() && !self.ui.edit.text_canvas.lingers() {
            return;
        }
        let ppp = painter.ctx().pixels_per_point();
        let lines = self.ui.show_grid.then(|| {
            let [x, y] = self.grid_looks(cx.page, cx.view.scale());
            grid::GridLines { x, y, ppp }
        });
        let on_screen = PageFrame { id: frame.id, rect: frame.rect, scale: frame.scale };
        let grid = |painter: &egui::Painter| {
            if let Some(lines) = &lines {
                grid::paint_grid(painter, t, &cx.view, cx.area, &on_screen, settings, lines);
            }
        };
        let board = Board { painter, t, cx, frame, grid: &grid };
        let source = Source { session: &self.session, fonts: self.ui.format.shared.as_ref(), generation: self.ui.generation };
        let arrived = self.ui.pictures.image(cx.page).map(|image| image.revision);
        let edit = &mut self.ui.edit;
        edit.text_canvas.paint_lingering(&board, &source, arrived);
        if let Some(editing) = &edit.text
            && editing.page == cx.page
            && let Some(shown) = &editing.shown
        {
            let spelling: Vec<Range<usize>> = editing.proof.shown().map(|mark| mark.chars.clone()).collect();
            let marks = Marks { galley: &shown.galley, at: shown.at, light: &shown.light, selection: editing.selection, spelling: &spelling };
            edit.text_canvas.paint_open(&board, &marks);
        }
    }
}

/// The id of the text field of the box over shape `shape`: one id for the box and for whoever asks whether it has the keyboard.
fn text_field_id(shape: u32) -> Id {
    Id::unique(("shape_text_box", shape))
}

/// The text a shape shows: its characters and its fields' text in order, markers left out.
pub fn plain_text(doc: &Document, page: u32, id: u32) -> String {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return String::new() };
    let Some(shape) = doc.shape(&at) else { return String::new() };
    shape_text(shape)
}

/// The text `shape` shows: its characters and its fields' text in order, markers left out.
pub fn shape_text(shape: &diacraft_engine::doc::Shape) -> String {
    let Some(text) = &shape.text else { return String::new() };
    text.parts
        .iter()
        .map(|part| match part {
            TextPart::Chars(chars) => chars.as_ref(),
            TextPart::Fld { text, .. } => text.as_ref(),
            _ => "",
        })
        .collect()
}

/// What replaces what, to turn the characters `old` into `new`: the range `start..end` of `old` (counted in characters) and the characters
/// that go in its place. The longest common prefix is left alone, and then the longest common suffix of what is left, so the range is as
/// short as it can be (`docs/commands/text.md`, "Editing text in the window"). `None`: the two are the same.
pub(crate) fn changed_range(old: &str, new: &str) -> Option<(usize, usize, String)> {
    if old == new {
        return None;
    }
    let (old, new): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let prefix = old.iter().zip(new.iter()).take_while(|(a, b)| a == b).count();
    let (old_rest, new_rest) = (old.get(prefix..).unwrap_or_default(), new.get(prefix..).unwrap_or_default());
    let suffix = old_rest.iter().rev().zip(new_rest.iter().rev()).take_while(|(a, b)| a == b).count();
    let inserted = new_rest.get(..new_rest.len().saturating_sub(suffix)).unwrap_or_default();
    Some((prefix, old.len().saturating_sub(suffix), inserted.iter().collect()))
}

/// `text` as a shape's text can hold it: no carriage returns, and none of the characters the file format cannot carry (the controls other than
/// a line break and a tab, U+FFFE and U+FFFF), which a paste can bring in. The engine refuses them, and a refusal would lose the label.
pub(in crate::edit) fn storable(text: &str) -> String {
    text.chars().filter(|c| is_storable(*c)).collect()
}

/// Whether a shape's text can hold `c`.
pub(crate) fn is_storable(c: char) -> bool {
    !(c.is_control() && !matches!(c, '\n' | '\t')) && !matches!(c, '\u{fffe}' | '\u{ffff}')
}

/// Where a new text box will stand on the page, lower left and upper right in inches.
fn new_box_bounds(new: NewBox) -> (P, P) {
    // The size `text.box` gives a box with none: where the editor of a new box stands until its layout is made.
    let own = text_box_size(new.vertical);
    let (w, h) = (new.width.unwrap_or(own.0), new.height.unwrap_or(own.1));
    ((new.x - w / 2.0, new.y - h / 2.0), (new.x + w / 2.0, new.y + h / 2.0))
}

/// Whether the input of a frame edits the text or places the caret: it shows the caret (the F2 or the double click that opened the editor does not). A
/// primary press counts inside `within`, the editor.
fn shows_caret(input: &egui::InputState, within: Option<Rect>) -> bool {
    use egui::ImeEvent;

    input.events.iter().any(|event| match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut => true,
        // An input method can edit without a key or text event. Empty composition notifications while idle and standalone
        // line breaks are ignored by the text widget; an ongoing composition has already armed the caret.
        Event::Ime(ImeEvent::Preedit { text, .. } | ImeEvent::Commit(text)) => !matches!(text.as_str(), "" | "\r" | "\n"),
        Event::Ime(ImeEvent::DeleteSurrounding { before_chars, after_chars }) => *before_chars != 0 || *after_chars != 0,
        Event::Ime(ImeEvent::DeleteSurroundingBytes { before_bytes, after_bytes }) => *before_bytes != 0 || *after_bytes != 0,
        Event::Key { key, pressed: true, modifiers, .. } => {
            use Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Backspace, Delete, End, Enter, Home, PageDown, PageUp, Tab};
            matches!(key, ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Home | End | PageUp | PageDown | Backspace | Delete | Enter | Tab)
                || (modifiers.command && *key == Key::A)
        }
        Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. } => within.is_some_and(|rect| rect.contains(*pos)),
        _ => false,
    })
}

/// The two corners of the box a drag with the Text tool has made so far: the press and the pointer, each where the engine's snap puts a place (the
/// drag's landing, `snapping.rs`) unless Alt is held.
fn drag_corners(gesture: &Gesture) -> (P, P) {
    gesture.landing.corners.filter(|_| gesture.landing.worked_out()).unwrap_or((gesture.origin, gesture.now))
}

/// A screen rectangle when every corner is a number; else `within`, so that the editor never places its area or its widgets at a place egui cannot hold.
fn finite_rect(rect: Rect, within: Rect) -> Rect {
    if rect.is_finite() { rect } else { within }
}

/// Whether every number of a laid out galley is finite, so that the text edit's widget rectangle stays finite.
fn galley_is_finite(galley: &Galley) -> bool {
    galley.rect.is_finite()
        && galley.rows.iter().all(|row| {
            row.pos.is_finite()
                && row.row.size.is_finite()
                && row.row.glyphs.iter().all(|glyph| glyph.pos.is_finite() && glyph.advance_width.is_finite())
        })
}

/// The fields of the shape under its characters: one chip each, with what it shows. They are labels that sense nothing but the pointer's
/// rest, so the box's keys and clicks never reach them; each says in its hover text that it is not typed over. → where each was drawn.
fn field_chips(ui: &mut Ui, t: &Tokens, fields: &[TextField]) -> Vec<Rect> {
    if fields.is_empty() {
        return Vec::new();
    }
    let mut drawn = Vec::with_capacity(fields.len());
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
        ui.label(RichText::new("Fields:").font(theme::font(size::LABEL - 1.0)).color(t.text_dim));
        for field in fields {
            let result = shown(&field.text, FIELD_CHARS);
            let words = if result.is_empty() {
                "A field. It shows nothing, and is not typed over.".to_owned()
            } else {
                format!("A field. It shows {result}, and is not typed over.")
            };
            let chip = Frame::new()
                .fill(t.accent_soft)
                .stroke(Stroke::new(1.0, t.input_border))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(Margin::symmetric(5, 1))
                .show(ui, |ui| {
                    let text = if result.is_empty() { "(empty)".to_owned() } else { result.clone() };
                    ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text)).selectable(false).sense(Sense::hover()))
                });
            chip.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("Field {result}")));
            drawn.push(chip.response.rect);
            chip.response.screen_tip(words);
        }
    });
    drawn
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/seams.rs"]
mod seams;
