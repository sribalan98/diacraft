//! The gallery of master tiles and its phases.

use std::collections::HashMap;

use diacraft_engine::stencil::store::LoadState;
use egui::{Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::scrollbar;
use super::{GUTTER, PAD, Section, TILE_GAP, TILE_SIDE, fold_results, gallery_message, name_counts, sections, single_line, tile_grid};
use crate::app::DiacraftApp;
use crate::stencils::{Kind, MasterInfo, StencilInfo};
use crate::window::theme::{self, Tokens};

#[derive(Clone, Copy)]
struct TileGrid {
    width: f32,
    inset: f32,
    side: f32,
    columns: usize,
}

#[derive(Default)]
struct QuickMark {
    end: Option<f32>,
    tiles: Vec<(usize, Rect)>,
}

/// The parts of the gallery for one frame.
pub(super) struct GalleryLayout<'a> {
    parts: Vec<Section<'a>>,
    total: usize,
    names: HashMap<&'a str, usize>,
    area: Rect,
    scroll: egui::ScrollArea,
}

impl DiacraftApp {
    /// A stencil whose file is on its way, or could not be had, shows its title and no tile: there is nothing to drag. → whether it showed it.
    pub(super) fn waiting_for_stencil_file(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo) -> bool {
        let file = self.stencil_file_of_pane(stencil);
        if file == LoadState::Ready {
            return false;
        }
        self.ui.stencils.zones = None;
        self.waiting_gallery(ui, t, width, stencil, &file);
        true
    }

    /// The results are not narrowed by name: they matched on words of the names and of the search words.
    pub(super) fn gallery_layout<'a>(&mut self, ui: &Ui, width: f32, stencil: &'a StencilInfo) -> GalleryLayout<'a> {
        let query = if stencil.kind == Kind::Search { String::new() } else { self.ui.stencils.filter.to_lowercase() };
        let mut parts = sections(stencil, &query);
        if stencil.kind == Kind::Search
            && let Some(found) = &self.ui.stencils.search
        {
            fold_results(&mut parts, &found.more);
        }
        let total: usize = parts.iter().map(|p| p.masters.len()).sum();
        let names = name_counts(&stencil.masters);
        let height = ui.available_height().max(0.0);
        let area = Rect::from_min_size(ui.cursor().min, vec2(width, height));
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("shapes_masters")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .max_height(height)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.gallery_jump.take() {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        if std::mem::take(&mut self.ui.stencils.reset_scroll) {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        GalleryLayout { parts, total, names, area, scroll }
    }

    /// Where the gallery's rows begin: how far it is scrolled.
    pub(super) fn show_gallery<'a>(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo, gallery: GalleryLayout<'a>) {
        let GalleryLayout { parts, total, names, area, scroll } = gallery;
        let mut rows_top = area.top();
        let notes: Vec<String> = match (stencil.kind, self.ui.stencils.search.as_ref()) {
            (Kind::Search, Some(found)) => found.notes.clone(),
            _ => Vec::new(),
        };
        let mut zones: Option<crate::state::Zones> = None;
        let gallery = scroll.show(ui, |ui| {
            rows_top = ui.cursor().top();
            ui.add_space(PAD);
            if self.session.document().is_none() {
                gallery_message(ui, width, "Create or open a drawing to place shapes.", t);
                ui.add_space(GUTTER);
            }
            if parts.iter().all(|p| p.masters.is_empty() && p.hint.is_none()) {
                self.empty_gallery(ui, t, width, stencil, &notes);
                return;
            }
            let inset = PAD.min(width.max(0.0) * 0.5);
            let usable_width = (width - inset * 2.0).max(0.0);
            if !usable_width.is_finite() || usable_width <= 0.0 {
                return;
            }
            // A real panel fits a 72-point square. Even an artificially narrower surface keeps
            // all cards equally square, instead of stretching or sizing them from their labels.
            let (side, columns) = tile_grid(usable_width, total);
            let grid = TileGrid { width, inset, side, columns };
            let top = ui.cursor().top();
            let mut quick = QuickMark::default();
            for part in &parts {
                self.gallery_part_header(ui, t, width, inset, part, &mut quick);
                if part.masters.is_empty() {
                    continue;
                }
                self.gallery_tiles(ui, t, grid, stencil, part, &names, &mut quick);
                if let Some(stencil) = part.more {
                    self.more_results_row(ui, t, width, inset, stencil);
                }
            }
            for note in &notes {
                gallery_message(ui, width, note, t);
                ui.add_space(6.0);
            }
            // Where a master let go inside the window changes its group: above the divider it becomes a Quick Shape, below it is one no more.
            if let Some(divider) = quick.end.filter(|_| stencil.kind == Kind::Normal) {
                let clip = area.intersect(ui.clip_rect());
                zones = Some(crate::state::Zones {
                    stencil: stencil.id.clone(),
                    quick: clip.intersect(clip.with_min_y(top).with_max_y(divider)),
                    rest: clip.intersect(clip.with_min_y(divider)),
                    tiles: quick.tiles,
                });
            }
        });
        self.ui.stencils.zones = zones;
        self.ui.touch.gallery_offset = (area.top() - rows_top).max(0.0);
        self.note("shapes.gallery", gallery.inner_rect, true);
        let shown = scrollbar::Shown { area, content: gallery.content_size.y, offset: area.top() - rows_top, step: TILE_SIDE + TILE_GAP };
        if let Some((bar, asked)) = scrollbar::scroll_bar(ui, t, shown, "shapes.gallery.scrollbar") {
            self.note("shapes.gallery.scrollbar", bar, true);
            if asked.is_some() {
                self.ui.stencils.pane.gallery_jump = asked;
                ui.ctx().request_repaint();
            }
        }
    }

    fn gallery_part_header(&mut self, ui: &mut Ui, t: &Tokens, width: f32, inset: f32, part: &Section<'_>, quick: &mut QuickMark) {
        if part.divider {
            // The divider between the Quick Shapes and the rest: a thin line, with room above and below.
            let (area, _) = ui.allocate_exact_size(vec2(width, 13.0), Sense::hover());
            ui.painter().hline(area.left() + inset..=area.right() - inset, area.center().y, Stroke::new(1.0, t.separator));
            self.note("shapes.quickDivider", area, true);
            quick.end = Some(area.center().y);
        }
        if let Some(heading) = part.heading {
            let (area, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
            single_line(
                ui,
                Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(area.right() - inset, area.bottom() - 1.0)),
                heading,
                theme::font_strong(11.5),
                t.text_dim,
            );
            self.note(format!("shapes.group.{heading}"), area, true);
        }
        if let Some(hint) = part.hint {
            let (area, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
            single_line(
                ui,
                Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(area.right() - inset, area.bottom() - 1.0)),
                hint,
                theme::font(12.0),
                t.text_dim,
            );
            self.note("shapes.quickHint", area, true);
            self.illustration(ui, crate::Asset::EmptyQuickShapes, 64.0, t);
        }
    }

    #[expect(clippy::too_many_arguments, reason = "the run of tiles, the stencil it is in and what the frame keeps of the Quick Shapes")]
    fn gallery_tiles(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        grid: TileGrid,
        stencil: &StencilInfo,
        part: &Section<'_>,
        names: &HashMap<&str, usize>,
        quick: &mut QuickMark,
    ) {
        for row in part.masters.chunks(grid.columns) {
            self.ui.stencils.pane.grid.row(row.iter().map(|m| m.key()));
        }
        let rows = part.masters.len().div_ceil(grid.columns);
        // The room under the tiles: a little before More results, which has its own under it.
        let under = if part.more.is_some() { TILE_GAP } else { PAD };
        let (area, _) = ui.allocate_exact_size(vec2(grid.width, rows as f32 * (grid.side + TILE_GAP) - TILE_GAP + under), Sense::hover());
        // The group of the stencil, and how far into it the walk below has come: the tiles of the Quick Shapes are the group's masters in their order.
        let group = stencil.masters.get(..stencil.quick).unwrap_or(&stencil.masters);
        let mut walked = 0;
        for (i, master) in part.masters.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(
                    area.left() + grid.inset + (i % grid.columns) as f32 * (grid.side + TILE_GAP),
                    area.top() + (i / grid.columns) as f32 * (grid.side + TILE_GAP),
                ),
                vec2(grid.side, grid.side),
            );
            if part.quick
                && let Some(skipped) = group.get(walked..).and_then(|rest| rest.iter().position(|held| std::ptr::eq(held, *master)))
            {
                let place = walked.saturating_add(skipped);
                quick.tiles.push((place, r));
                walked = place.saturating_add(1);
            }
            let unique_name = names.get(master.name.as_str()) == Some(&1);
            self.master_tile(ui, t, r, master, unique_name, part.quick, &stencil.id);
        }
        if part.quick {
            quick.end = Some(area.bottom() - PAD);
        }
    }

    /// A master of the Shapes window let go **inside the gallery** ("a person adds or removes them by dragging across the divider"): let go above the divider
    /// it becomes a Quick Shape of its stencil, at the tile it was let go on (the end when on none), and let go below it, it is one no more. → whether the window took it (the pointer
    /// was in either part), so that it is not dropped on the page.
    pub(crate) fn drop_in_gallery(&mut self, ctx: &egui::Context, master: &MasterInfo) -> bool {
        let Some(pointer) = ctx.input(|i| i.pointer.latest_pos()) else { return false };
        // A window that floats is over the drawing: a master let go on it, outside the gallery, goes nowhere.
        let on_floating = self.ui.panes.floats.covers(pointer);
        let Some(zones) = self.ui.stencils.zones.clone() else { return on_floating };
        let result = if zones.quick.contains(pointer) {
            // The place of the tile it was let go on in the whole group: the tiles drawn may be fewer than the group holds.
            let at = zones.tiles.iter().find(|(_, r)| r.contains(pointer)).map(|(place, _)| *place);
            let mut params = json!({"stencil": zones.stencil, "master": master.id});
            if let (Some(at), Some(map)) = (at, params.as_object_mut()) {
                map.insert("at".to_owned(), json!(at));
            }
            self.execute("stencil.add_quick", &params)
        } else if zones.rest.contains(pointer) {
            self.execute("stencil.remove_quick", &json!({"stencil": zones.stencil, "master": master.id}))
        } else {
            return on_floating;
        };
        if let Err(e) = result {
            self.set_notice(&e.to_string());
        }
        true
    }
}
