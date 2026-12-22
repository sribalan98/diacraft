//! The phases of one frame of the drawing area: comments and modals, the pointer frame, the scene and handle updates, the context click, text and extension input, the canvas pointer and tips.

use egui::{Context, Response, Ui};

use super::{Pointer, Tool, held_keys};
use crate::app::DiacraftApp;
use crate::edit::{Cx, HIT_REACH};
use crate::help::ScreenTips as _;

impl DiacraftApp {
    /// The comments of the drawing, read once for each revision (`features/comments.rs`): the markers are painted from them, and a question or a file read drops the drag.
    pub(super) fn edit_comments_and_modal(&mut self, ctx: &Context, cx: &Cx) -> bool {
        // The comments of the drawing, read once for each revision (`features/comments.rs`): the markers are painted from them.
        self.comments_listing();
        // A question is on the screen, or a file is being read: the pointer is the card's, not the drawing's. A
        // drag that was on when the card came up is dropped, and not finished at the card's button.
        if self.is_modal_open() {
            self.ui.edit.gesture = None;
            self.ui.edit.tile = None;
            self.ui.edit.ruler = None;
            // The Spelling window shows its word in the shape, which is drawn under it.
            if self.reviewing() {
                self.text_box_input(ctx, cx, false);
            }
            return true;
        }
        false
    }

    /// What the reader of the page has made ready since the last frame is taken before the drag is landed, and the pointer over the drawing area is read for the frame.
    pub(super) fn read_edit_pointer(&mut self, ui: &Ui, response: &Response, cx: &Cx, ctx: &Context) -> Pointer {
        // What the reader of the page has made ready since the last frame is taken before the drag is landed.
        self.poll_snap_reads(ctx);
        let (pointer, pressed, down, released, mods) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(egui::PointerButton::Primary),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                held_keys(i),
            )
        });
        let over = pointer.filter(|p| response.hovered() && cx.area.contains(*p));
        self.ui.edit.hover = over.map(|p| cx.page_at(p));
        // Where the last press on the drawing area was: where the keyboard's menu opens with nothing selected (`keyboard_menu.rs`).
        if pressed && let Some(at) = over {
            self.ui.edit.last_press = Some(cx.page_at(at));
        }
        Pointer { latest: pointer, over, pressed, down, released, mods }
    }

    /// The scene, the guide selection, the preview and the text block are brought up to date for the frame's pointer.
    pub(super) fn refresh_edit_scene(&mut self, ctx: &Context, cx: &Cx, frame: &Pointer) {
        let (pressed, over) = (frame.pressed, frame.over);
        let wants_scene = pressed && over.is_some()
            || self.ui.edit.gesture.is_some()
            || !self.ui.edit.selection.is_empty()
            || (matches!(self.ui.edit.tool, Tool::Connector | Tool::Text | Tool::VerticalText | Tool::TextBlock | Tool::Draw(_)) && over.is_some())
            || self.ui.edit.after.is_some()
            // View > Connection Points marks the points of the shapes in view, which the scene holds.
            || self.ui.show_connection_points
            // AutoConnect's arrows are on the shape the pointer rests on, which the scene finds.
            || (over.is_some() || self.ui.edit.tile.is_some()) && self.autoconnect_live();
        if wants_scene {
            self.ensure_scene(cx.page);
        }
        self.prune_guide(cx.page);
        self.settle_preview(ctx, cx.page);
        self.refresh_block(cx.page);
    }

    /// The handles of the selection, the pin, the points for accessibility, and the notice of the shapes the mouse cannot select yet.
    pub(super) fn update_edit_handles(&mut self, ui: &Ui, ctx: &Context, cx: &Cx, frame: &Pointer) {
        // The handles on the legs of the connector selected (`legs.rs`).
        self.legs_update(cx);
        // The yellow handle at the end of the leader of the callout selected (`callout.rs`).
        self.tip_update(cx);
        // The control handles of the shape selected (`controls.rs`).
        self.controls_update(cx);
        // The vertices and control points the Pencil shows on the shape selected (`points.rs`).
        self.points_update(cx);
        // Whether the pin shows (`pin.rs`): before the press, so that a press on the pin that shows is the pin's.
        let finger = frame.pressed && ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Touch { .. })));
        self.pin_update(ctx, cx, frame.over, crate::edit::handles::pin::Touch { pressed: frame.pressed, finger });
        self.points_accessibility(ui, cx);
        if let Some(unread) = self.ui.edit.scene.as_ref().map(|s| s.unread).filter(|n| *n > 0)
            && !self.ui.edit.told_unread
        {
            self.ui.edit.told_unread = true;
            self.set_notice(&format!(
                "This page has more shapes than the mouse can select yet; {unread} are left out. The commands still reach them."
            ));
        }
    }

    /// A right click on the page selects the shape under it and keeps the point, and the AutoConnect arrows follow the pointer.
    pub(super) fn edit_context_and_auto(&mut self, ui: &Ui, response: &Response, cx: &Cx, frame: &Pointer) {
        // A right click on the page: the shape under it is selected if it is not, and the point is kept for Paste in the context menu. The shape is what a click would
        // select, and a shape selected under the pointer keeps the selection: a member a second click selected, or the group selected (`gesture.rs`).
        if response.secondary_clicked()
            && let Some(at) = ui.input(|i| i.pointer.latest_pos()).filter(|p| cx.area.contains(*p))
        {
            let p = cx.page_at(at);
            self.ui.edit.context = Some(p);
            self.ui.edit.context_hit = None;
            if self.ui.edit.text.is_none() && self.ensure_scene(cx.page) {
                let hit = self.context_pick(p, cx.reach(HIT_REACH));
                self.ui.edit.context_hit = hit;
                if let Some(id) = hit.filter(|id| !self.ui.edit.selection.contains(id)) {
                    self.set_selection(cx.page, vec![id]);
                }
            }
        }
        // The arrows of the shape the pointer rests on, and the flyout of masters (`autoconnect.rs`).
        self.auto_update(ui, cx, frame.latest, frame.over);
    }

    /// The open text box's input and menu, the places the pointer went through for a stroke, and the extension preview.
    pub(super) fn edit_text_and_extend(&mut self, ui: &Ui, ctx: &Context, response: &Response, cx: &Cx, frame: &Pointer) {
        if self.ui.edit.text.is_some() {
            self.text_box_input(ctx, cx, frame.pressed);
            self.text_menu_input(ctx, response);
        }
        // The places the pointer went through this frame, for a stroke (`draw.rs`).
        self.ui.edit.trail = if matches!(self.ui.edit.tool, Tool::Draw(_) | Tool::Lasso) {
            ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::PointerMoved(at) = e { Some(*at) } else { None }).collect())
        } else {
            Vec::new()
        };
        // The shapes a drawing tool comes near before its press, and their extension lines (`extend.rs`).
        if self.ui.edit.gesture.is_none() {
            self.extend_preview(cx, self.ui.edit.hover, frame.mods.alt);
        }
    }

    /// The canvas pointer, the editor a press opened in this frame, and the cursor over the drawing area.
    pub(super) fn drive_edit_pointer(&mut self, ctx: &Context, response: &Response, cx: &Cx, frame: &Pointer) {
        if self.ui.edit.text.is_none() {
            self.canvas_pointer(ctx, response, cx, frame);
            // An editor this frame's pointer opened (a double click, the Text tool) is drawn in the same frame, with its selection.
            if self.ui.edit.text.is_some() {
                self.text_box_input(ctx, cx, false);
            }
        }
        self.canvas_cursor(ctx, cx, frame.over);
    }

    /// The control handle's tip, a shape's ScreenTip, or the gesture's one tip over the drawing area.
    pub(super) fn show_edit_tips(&mut self, ctx: &Context, response: &Response, cx: &Cx, frame: &Pointer) {
        // Hovering a control handle shows what it does: its row's tip. Where there is none, a shape that has a ScreenTip shows it (`insert/screen_tip.rs`). Both are the
        // drawing's tip of Show other ScreenTips, and one tip is up at a time.
        let mut tip = frame.over.and_then(|at| self.control_tip(cx, cx.page_at(at)).or_else(|| self.points_tip(cx, cx.page_at(at))));
        // A press on the drawing begins a gesture, and no tip comes up while it lasts. The press itself reaches the tip, which it shuts as a press does a ribbon control's.
        if tip.is_none()
            && (self.ui.edit.gesture.is_none() || frame.pressed)
            && let Some(at) = frame.over
        {
            tip = self.shape_screen_tip(ctx, cx, at);
        }
        if let Some(tip) = tip {
            response.clone().drawing_tip(tip);
        }
    }
}
