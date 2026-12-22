//! The Cross-Functional Flowchart in the window: the contextual tab that shows while the page on view has swimlanes, and the right-click
//! rows of a lane.
//!
//! `docs/commands/containers.md`, "In the window" and "Styles", gives `window.swimlaneDo` and the Style gallery. The window
//! holds no swimlane state of its own: what the tab knows is read with `swimlane.info` for the shapes selected, once for each revision, page
//! and selection ([`DiacraftApp::refresh_swimlane_view`]), and every press is a `swimlane.*` command of the engine sent by `window.swimlaneDo`.
//! A lane dragged by its header is reordered by the engine when it is let go (`shape.move`), so the window has no drag of its own for it.
//! The Style gallery holds the engine's styles (`draw::container::swimlane_style::FLOWCHART_STYLES`) in its order,
//! and a tile's picture is the style itself, drawn by the renderer from `swimlane_style::sample`: a structure of two lanes and two phases put
//! through the very command, made the first time the menu opens at a screen's scale and then kept.

use std::collections::HashMap;

use diacraft_engine::EngineError;
use diacraft_engine::draw::container::swimlane_style::{self, FLOWCHART_STYLES};
use diacraft_i18n::tc;
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::optional_text;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::ribbon::spec::Mark;
use crate::window::theme::{self, size};
use crate::window::widgets;

/// The tiles in a row of the Style gallery (the engine's, R260: four rows of three), a tile's size in points, the height of its picture (the sample's shape), and the room between two.
const STYLE_COLUMNS: usize = swimlane_style::FLOWCHART_STYLE_COLUMNS;
const STYLE_TILE: egui::Vec2 = vec2(124.0, 114.0);
const STYLE_PICTURE: egui::Vec2 = vec2(116.0, 116.0 * (swimlane_style::SAMPLE_HEIGHT / swimlane_style::SAMPLE_WIDTH) as f32);
const STYLE_GAP: f32 = 6.0;

/// The width the Style gallery's menu needs, in points.
pub(crate) const STYLE_MENU_WIDTH: f32 = STYLE_COLUMNS as f32 * STYLE_TILE.x + (STYLE_COLUMNS as f32 - 1.0) * STYLE_GAP + 16.0;

/// The most shapes the tab asks the engine about at once (a selection of more is not one the tab is read for).
const MAX_ASKED: usize = 4_096;

/// The window command that does one swimlane operation.
const SWIMLANE_DO: &str = "window.swimlaneDo";

/// The pictures of the Style gallery's tiles, by style and by the pixels they were drawn at.
#[derive(Default)]
pub(crate) struct StylePictures {
    kept: HashMap<(&'static str, u32), TextureHandle>,
}

/// What the tab knows of the page and the selection.
#[derive(Debug, Default)]
pub(crate) struct SwimlaneView {
    /// The drawing's generation and revision, the page and the selection this was read for: a session that is opened starts its revision again, so the revision alone
    /// would match what was read for the drawing it replaced.
    key: Option<(u64, u64, u32, Vec<u32>)>,
    /// The page has a structure of lanes.
    pub(crate) present: bool,
    /// How the lanes of the first structure lie: `horizontal` or `vertical`.
    pub(crate) orientation: Option<String>,
    /// The shapes selected that are parts of a structure: the shape, its role (`frame`, `lanes`, `phases`, `lane` or `phase`) and the list of lanes of its structure.
    pub(crate) selected: Vec<(u32, String, u32)>,
    /// The lanes of each structure, in order: the list of lanes and the lane ids.
    lanes: Vec<(u32, Vec<u32>)>,
    /// The first structure's frame and list of lanes, for a command with nothing selected.
    first: Option<(Option<u32>, u32)>,
    /// The style of each structure, by its list of lanes (`swimlane.info`'s `style`; `None` for one with none).
    styles: Vec<(u32, Option<String>)>,
    /// The way each structure runs, by its list of lanes (`swimlane.info`'s `direction`).
    directions: Vec<(u32, String)>,
}

impl DiacraftApp {
    /// Reads what the tab shows, if the drawing, the page or the selection has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_swimlane_view(&mut self) {
        let Some(page) = self.current_page() else {
            self.ui.swimlane = SwimlaneView::default();
            return;
        };
        let selection: Vec<u32> = self.selection().iter().copied().take(MAX_ASKED).collect();
        let key = (self.ui.generation, self.session.revision(), page, selection.clone());
        if self.ui.swimlane.key.as_ref() == Some(&key) {
            return;
        }
        let mut view = SwimlaneView { key: Some(key), ..SwimlaneView::default() };
        if self.session.document().is_some()
            && let Ok(answer) = self.session.execute("swimlane.info", &json!({"ids": selection, "page": page}))
        {
            for st in answer["structures"].as_array().into_iter().flatten() {
                let Some(list) = whole(&st["lane_list"]) else { continue };
                if !view.present {
                    view.present = true;
                    view.orientation = st["orientation"].as_str().map(str::to_owned);
                    view.first = Some((whole(&st["frame"]), list));
                }
                let lanes: Vec<u32> = st["lanes"].as_array().into_iter().flatten().filter_map(|l| whole(&l["id"])).collect();
                view.lanes.push((list, lanes));
                view.styles.push((list, st["style"].as_str().map(str::to_owned)));
                view.directions.extend(st["direction"].as_str().map(|word| (list, word.to_owned())));
            }
            for s in answer["selected"].as_array().into_iter().flatten() {
                if let (Some(id), Some(role), Some(list)) = (whole(&s["id"]), s["role"].as_str(), whole(&s["lane_list"])) {
                    view.selected.push((id, role.to_owned(), list));
                }
            }
        }
        self.ui.swimlane = view;
    }

    /// Whether the page on view has swimlanes: what makes the Cross-Functional Flowchart tab show.
    pub(crate) fn swimlane_present(&self) -> bool {
        self.ui.swimlane.present
    }

    /// What the window knows of swimlanes, for the window state.
    pub(crate) fn swimlane_state(&self) -> Value {
        let v = &self.ui.swimlane;
        let selected: Vec<Value> = v.selected.iter().map(|(id, role, list)| json!({"id": id, "role": role, "laneList": list})).collect();
        json!({"present": v.present, "orientation": v.orientation, "direction": self.swimlane_direction(), "selected": selected, "style": self.swimlane_style()})
    }

    /// The list of lanes of the structure the selection is a part of, else of the page's first: what the tab's menus are about.
    fn swimlane_list(&self) -> Option<u32> {
        let v = &self.ui.swimlane;
        v.selected.first().map(|(_, _, list)| *list).or_else(|| v.first.map(|(_, list)| list))
    }

    /// The style of the structure the selection is a part of, else of the page's first: what the Style gallery marks (`None` for one with no style).
    pub(crate) fn swimlane_style(&self) -> Option<String> {
        let list = self.swimlane_list()?;
        self.ui.swimlane.styles.iter().find(|(l, _)| *l == list).and_then(|(_, style)| style.clone())
    }

    /// The way that structure runs: what the Direction menu marks.
    pub(crate) fn swimlane_direction(&self) -> Option<&str> {
        let list = self.swimlane_list()?;
        self.ui.swimlane.directions.iter().find(|(l, _)| *l == list).map(|(_, word)| word.as_str())
    }

    /// Whether the row of a menu that names an orientation or a direction is the one the structure has.
    pub(crate) fn swimlane_mark_is_current(&self, mark: Mark) -> bool {
        match mark {
            Mark::SwimlaneOrientation(word) => self.ui.swimlane.orientation.as_deref() == Some(word),
            Mark::SwimlaneDirection(word) => self.swimlane_direction() == Some(word),
            _ => false,
        }
    }

    /// Whether a lane or a phase is selected: what gives the right-click menu its Swimlane row.
    pub(crate) fn selection_is_swimlane_part(&self) -> bool {
        self.ui.swimlane.selected.iter().any(|(_, role, _)| matches!(role.as_str(), "lane" | "phase"))
    }

    /// Whether a lane is selected: what gives the right-click menu the two Insert rows of a lane's own.
    pub(crate) fn selection_has_lane(&self) -> bool {
        self.selected_part("lane").is_some()
    }

    /// The first selected shape that is a part of a structure with this role.
    fn selected_part(&self, role: &str) -> Option<u32> {
        self.ui.swimlane.selected.iter().find(|(_, r, _)| r == role).map(|(id, _, _)| *id)
    }

    /// Any selected part of a structure: the shape a command that works on the whole structure names.
    fn any_selected_part(&self) -> Option<u32> {
        self.ui.swimlane.selected.first().map(|(id, _, _)| *id)
    }

    /// `window.swimlaneDo`: what the Cross-Functional Flowchart tab and the right-click rows of a lane do, to the lane, the phase or the structure selected, or to the page's first structure
    /// when none is. The new lane or phase is selected.
    pub(crate) fn swimlane_do(&mut self, op: &str, value: Option<&str>) -> diacraft_engine::Result<()> {
        let page = self.current_page().ok_or_else(|| refused(SWIMLANE_DO, "no document open"))?;
        if !self.ui.swimlane.present {
            return Err(refused(SWIMLANE_DO, "the page has no swimlanes: File > New > Cross-Functional Flowchart starts a drawing with some"));
        }
        match op {
            "insert" => self.swimlane_insert(value, page)?,
            "separator" => self.swimlane_separator(page)?,
            "orientation" => {
                let word = value.ok_or_else(|| refused(SWIMLANE_DO, "`orientation` needs a `value`: horizontal or vertical"))?;
                let mut params = json!({"orientation": word, "page": page});
                if let (Some(map), Some(t)) = (params.as_object_mut(), self.any_selected_part()) {
                    map.insert("id".to_owned(), json!(t));
                }
                self.execute("swimlane.orientation", &params)?;
            }
            "direction" => {
                let word = value.ok_or_else(|| refused(SWIMLANE_DO, "`direction` needs a `value`: left_to_right or right_to_left"))?;
                let mut params = json!({"direction": word, "page": page});
                if let (Some(map), Some(t)) = (params.as_object_mut(), self.any_selected_part()) {
                    map.insert("id".to_owned(), json!(t));
                }
                self.execute("swimlane.direction", &params)?;
            }
            "rotate_label" => self.swimlane_rotate_label(page)?,
            "earlier" | "later" => self.swimlane_earlier_or_later(op, page)?,
            "style" => {
                let word =
                    value.ok_or_else(|| refused(SWIMLANE_DO, "`style` needs a `value`: one of the Style gallery's looks, such as no-fill-1"))?;
                let mut params = json!({"style": word, "page": page});
                if let (Some(map), Some(t)) = (params.as_object_mut(), self.any_selected_part()) {
                    map.insert("id".to_owned(), json!(t));
                }
                self.execute("swimlane.style", &params)?;
            }
            other => {
                return Err(refused(
                    SWIMLANE_DO,
                    &format!("no operation `{other}`: insert, separator, orientation, direction, rotate_label, earlier, later or style"),
                ));
            }
        }
        Ok(())
    }

    /// Insert a lane before or after the lane selected, else after the last.
    fn swimlane_insert(&mut self, value: Option<&str>, page: u32) -> diacraft_engine::Result<()> {
        let place = match value {
            None | Some("after") => "after",
            Some("before") => "before",
            Some(other) => return Err(refused(SWIMLANE_DO, &format!("`value` for `insert` is before or after, not `{other}`"))),
        };
        let target = self.selected_part("lane").or_else(|| self.any_selected_part());
        let mut params = json!({"where": place, "page": page});
        if let (Some(map), Some(t)) = (params.as_object_mut(), target) {
            map.insert("lane".to_owned(), json!(t));
        }
        let answer = self.execute("swimlane.insert", &params)?;
        if let Some(id) = whole(&answer["id"]) {
            self.select(&[id]);
        }
        Ok(())
    }

    /// Insert a separator phase before or after the phase selected, else after the last.
    fn swimlane_separator(&mut self, page: u32) -> diacraft_engine::Result<()> {
        let target = self.selected_part("phase").or_else(|| self.any_selected_part());
        let mut params = json!({"page": page});
        if let (Some(map), Some(t)) = (params.as_object_mut(), target) {
            map.insert("phase".to_owned(), json!(t));
        }
        let answer = self.execute("swimlane.insert_phase", &params)?;
        if let Some(id) = whole(&answer["id"]) {
            self.select(&[id]);
        }
        Ok(())
    }

    /// Turn the labels of the selected lane, lanes or frame, else of the first structure.
    fn swimlane_rotate_label(&mut self, page: u32) -> diacraft_engine::Result<()> {
        let mut ids: Vec<u32> =
            self.ui.swimlane.selected.iter().filter(|(_, r, _)| matches!(r.as_str(), "lane" | "lanes" | "frame")).map(|(id, _, _)| *id).collect();
        if ids.is_empty() {
            ids = self.ui.swimlane.first.map(|(frame, list)| frame.unwrap_or(list)).into_iter().collect();
        }
        self.execute("swimlane.rotate_label", &json!({"ids": ids, "page": page}))?;
        Ok(())
    }

    /// Move the lane selected one place earlier or later in its list.
    fn swimlane_earlier_or_later(&mut self, op: &str, page: u32) -> diacraft_engine::Result<()> {
        let lane = self.selected_part("lane").ok_or_else(|| refused(SWIMLANE_DO, "select a lane to move"))?;
        let (_, order) = self
            .ui
            .swimlane
            .lanes
            .iter()
            .find(|(_, lanes)| lanes.contains(&lane))
            .cloned()
            .ok_or_else(|| refused(SWIMLANE_DO, "the lane is in no list of lanes"))?;
        let at = order.iter().position(|l| *l == lane).unwrap_or(0);
        let to = if op == "earlier" { at.saturating_sub(1) } else { (at + 1).min(order.len().saturating_sub(1)) };
        self.execute("swimlane.move", &json!({"lane": lane, "to": to, "page": page}))?;
        Ok(())
    }

    /// `window.swimlaneDo` from a map of parameters.
    pub(crate) fn swimlane_window_command(&mut self, id: &str, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        let op = optional_text(id, p, "op")?.ok_or_else(|| refused(id, "missing `op`"))?;
        self.swimlane_do(op, optional_text(id, p, "value")?)
    }
}

impl DiacraftApp {
    /// The picture of the tile of style `id` at `width` pixels, drawn when it is not kept.
    fn swimlane_style_picture(&mut self, ctx: &Context, renderer: &mut Option<Renderer>, id: &'static str, width: u32) -> Option<TextureHandle> {
        if let Some(kept) = self.ui.swimlane_pictures.kept.get(&(id, width)) {
            return Some(kept.clone());
        }
        let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), id, width)?;
        self.ui.swimlane_pictures.kept.insert((id, width), made.clone());
        Some(made)
    }
}

impl std::fmt::Debug for StylePictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StylePictures").field("kept", &self.kept.len()).finish()
    }
}

/// The picture of the style `id`, `width` pixels wide, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, id: &str, width: u32) -> Option<TextureHandle> {
    let doc = swimlane_style::sample(id).ok()?;
    let page = doc.first_foreground_page()?.id;
    let view = View::fit_page(&doc, page, f64::from(width) / swimlane_style::SAMPLE_WIDTH)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("swimlane-style-tile-{id}-{width}"), image, TextureOptions::LINEAR))
}

fn refused(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.to_owned() }
}

fn whole(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

/// The inside of the Style menu: the styles, three across, each a picture with its name under it, the structure's own marked.
pub(crate) fn style_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let enabled = app.command_enabled("window.swimlaneDo").is_ok() && app.swimlane_present();
    let current = app.swimlane_style();
    // The pixels a picture takes on this screen, so that it is as sharp as the screen is.
    let pixels = (STYLE_PICTURE.x * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let mut renderer = None;
    ui.label(RichText::new(tc!("ribbon", "Styles")).font(theme::font(size::LABEL)).color(cx.t.text_dim));
    for row in FLOWCHART_STYLES.chunks(STYLE_COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = STYLE_GAP;
            for style in row {
                let picture = app.swimlane_style_picture(ui.ctx(), &mut renderer, style.id, pixels);
                let marked = current.as_deref() == Some(style.id);
                let (rect, resp) = ui.allocate_exact_size(STYLE_TILE, if enabled { Sense::click() } else { Sense::hover() });
                widgets::name_toggle(&resp, enabled, marked, style.name);
                let t = &cx.t;
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::same(3), if marked { t.accent_soft } else { t.input_fill });
                let inner = Rect::from_min_size(pos2(rect.center().x - STYLE_PICTURE.x / 2.0, rect.top() + 4.0), STYLE_PICTURE);
                match picture {
                    // A quiet tile shows no picture, only the quiet fill, as the Themes tiles do.
                    Some(picture) if enabled => {
                        painter.image(picture.id(), inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
                    }
                    _ => {
                        painter.rect_filled(inner, CornerRadius::same(2), t.icon_fill_disabled);
                    }
                }
                // The tile's name under its picture ("each with its name"), on two lines at most.
                let words = painter.layout(
                    style.name.to_owned(),
                    theme::font(size::LABEL),
                    if enabled { t.text } else { t.text_disabled },
                    STYLE_TILE.x - 8.0,
                );
                let at = pos2(rect.center().x - words.size().x / 2.0, inner.bottom() + 3.0);
                painter.galley(at, words, t.text);
                let ring = if marked {
                    Stroke::new(2.0, t.accent)
                } else if resp.hovered() && enabled {
                    Stroke::new(1.5, t.accent_hover)
                } else {
                    Stroke::new(1.0, t.input_border)
                };
                painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
                if enabled && resp.has_focus() {
                    painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(2.0, t.text), StrokeKind::Outside);
                }
                app.note(format!("menu.swimlane.style.{}", style.id), rect, enabled);
                let resp = resp.menu_tip(if enabled {
                    style.name.to_owned()
                } else {
                    tc!("ribbon", "{name} (the page has no swimlanes)").replace("{name}", style.name)
                });
                if resp.clicked() && enabled {
                    app.run_ribbon_params(ui.ctx(), "window.swimlaneDo", &json!({"op": "style", "value": style.id}));
                    chosen(app, ui);
                }
            }
        });
        ui.add_space(STYLE_GAP / 2.0);
    }
}
