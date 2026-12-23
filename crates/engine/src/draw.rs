//! The drawing core: what the editing commands do to a document, in the page's drawing units.
//!
//! Every function here edits a [`Document`] and nothing else, so a command makes one undo step of it (`Session::edit`), and a test or a tool can
//! build a page without the session. The commands (`crate::cmd`) check their parameters, convert paper inches to drawing units and call these; their
//! rules are in `docs/commands/`.
//!
//! Each area is a folder, and each file's doc says what it holds: `place`, `shapes`, `group`, `copy`, `change` (Change Shape), `connect` (connectors
//! and glue), `route`, `page`, `text`, `data`, `behavior`, `protect` and `sheet` (cell writes, and `settle`: the recalculation after an edit and the
//! routes of the connectors it moved). A command writes the routes of the connectors it moved, and no recalculation hook does, so an undo step holds
//! the rows that were there (`docs/commands/connectors.md`, "The route").

pub mod accessibility;
pub mod callouts;
pub mod comments;
pub mod container;
pub mod data_graphic;
pub mod decor;
pub mod find;
pub mod pen;
pub mod pictures;
pub mod protect;
pub mod relayout;
pub mod route;
pub mod sheet;

mod behavior;
mod change;
mod connect;
mod copy;
mod data;
mod group;
mod page;
mod place;
mod shapeops;
pub(crate) mod shapes;
mod text;

pub use crate::solutions::garden;
pub use crate::solutions::panel;
pub use accessibility::alt_text;
pub use align_box::{Skipped as UnfittedShape, Updated as BoxesUpdated, update as update_alignment_box};
pub use arrange::{Turn, Turned, turn_shapes};
pub use autoconnect::{AutoConnected, autoconnect, autoconnect_centre, neighbour};
pub use behavior::actions;
pub use behavior::controls;
pub use behavior::double_click;
pub use behavior::{Behavior, BehaviorChange, Placement as PlacementBehavior, Plow, set_behavior};
pub use behavior_tab::{Change as TabChange, Content, Field as TabField, Resize, Select, Values as TabValues};
pub use callouts::callout_fields;
pub use callouts::callout_preview;
pub use change::{Changed, Glued, MAX_CHANGED_SHAPES, MAX_DATA_ROWS, Reglued, Replacement, Skipped, change_shapes};
pub use clipboard::{
    Clipboard, ClipboardPicture, MAX_COPY_SHAPES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, PICTURE_PPI, PasteRoute, Pasted, PictureBudget, PictureError,
    Placement, Raster, copy_shapes, cut_takes, page_shapes, paste_shapes,
};
pub use connect::conn_marker;
pub use connect::conn_points;
pub use connect::conn_refs;
pub use connectors::{ConnectorInfo, End, EndGlue, Which, add_connector, attach_connector, connector_info};
pub use data::fields;
pub use data::links;
pub use data::shapedata;
pub use data::shapedata_sets;
pub use diacraft_doc::MAX_SHAPES_NAMED;
pub use diagram_copy::{
    DiagramCopy, DrawingBudgets, DrawioOptions, DrawioSave, SceneMade, SceneRequest, copy_diagram, make_scene, save_drawio_within,
    save_drawio_within_budgets,
};
pub use distribute::{LEAST as DISTRIBUTE_LEAST, distribute_count};
pub use drop_scale::{Class as DropClass, Follow, RANGE as DROP_RANGE, class_of as drop_class_of, scale_of, usable_length};
pub use external::paper_step as paste_step_on_paper;
pub use fit_drawing::{FitPlan, Fitted, Margins as FitMargins, PaperBox, fit_to_drawing, plan_fit};
pub use group::convert_group;
pub use group::group_drop;
pub use group::{Grouped, MAX_GROUP_DEPTH, MAX_UNGROUP_MEMBERS};
pub use hand::edit_leg;
pub use hand::{ConnectorPath, LegSubject, MAX_HAND_POINTS, connector_path, leg_subject, moved_route};
pub use jump_settings::LineJumpSettings;
pub use jump_settings::{JumpChange, line_jump_settings};
pub use jumps::MAX_JUMP_ROWS;
pub use jumps::MAX_PARTICIPANTS as MAX_JUMP_PARTICIPANTS;
pub use line_ends::{set_end, set_length};
pub use members::{Member, Removed, add_to_group, remove_from_group};
pub use page::layers;
pub use page::paper;
pub use page::ruler_grid;
pub use page_fit::{MAX_SHIFT_SHAPES, enlarge_page, fit_page};
pub use page_setup::{
    MAX_PAGE_INCHES, MIN_PAGE_INCHES, PageSetup, PaperChoice, PaperSetup, ScaleSetup, SizeChoice, length_unit, read_setup, set_orientation,
    set_paper, set_size, set_units,
};
pub use pages::{Deleted, Duplicated, Moved, Retyped, duplicate_page, set_page_type};
pub use place::overlap;
pub use place::{Placed, place_shapes};
pub use placement::ShapePlacement;
pub use placement::{Place, placements};
pub use protect::move_lock;
pub use protect::protection;
pub use read::{ConnectionPoint, Frame, Pose, connection_points, connection_points_within, shape_corners, shape_frame, units_per_inch};
pub use refit::{Left, MAX_REROUTED};
pub use rename::is_built_in_style;
pub use reroute::{MAX_CROSSING_ROWS, Reroute, agreed_reroute, connector_reroute};
pub use reverse::{NotReversed, Reversal, reverse_ends};
pub use route::routing;
pub use rows::cubic::curved_line;
pub use scale::{Scaled, left_alone, resize_shapes, set_factors};
pub use scan::{find_named, page_holding};
pub use select::{
    Kind as SelectKind, MAX_SELECT_POINTS, MAX_SELECT_REGION_SHAPES, MAX_SELECT_TYPE_SHAPES, MAX_SELECT_WORK, MAX_SHAPE_POINTS, Role as SelectRole,
};
pub use settle::{MAX_ROUTED_PER_EDIT, settle};
pub use shapeops::Args as ShapeOpsArgs;
pub use shapeops::{Made, Op, check as check_shape_ops, run as shape_ops, run_with as shape_ops_with};
pub use shapes::{DropInfo, delete_shapes, drop_shape, drop_shape_above, move_shapes};
pub use sheet::sheet_rows;
pub use sheet::worked;
pub use style::ConnectorStyle;
pub use style::{Flow, PathStyle, RouteStyle, StyleChoice, connector_style, lean_of, page_style, route_style_of};
pub use text::screen_tip;
pub use text_block::BlockPlace;
pub use text_block::{text_block_in_frame, text_block_place};
pub use text_edit::{TextField, TextView, set_text, set_text_range, shown_parts_with, shown_text_view, text_edit_refusal, text_view};

pub(crate) use crate::solutions::floorplan;
pub(crate) use arrange::{Align, FlipAxis, Stack, align_shapes, flip_shapes, order_shapes};
pub(crate) use array::{ArrayGrid, Between, array_shapes};
pub(crate) use autoconnect::autoconnect_join;
pub(crate) use behavior::shape_behavior;
pub(crate) use change::swapping_locked;
pub(crate) use clipboard::{copy_page, duplicate_shapes};
pub(crate) use connectors::{add_connector_above, attach_connector_above, reconnect_connector};
pub(crate) use diagram_copy::save_drawio_in_picture;
pub(crate) use distribute::{Along, Way, distribute_shapes, distribute_with_guides};
pub(crate) use group::{group_shapes, ungroup_shapes};
pub(crate) use hand::reset_connectors;
pub(crate) use jump_settings::set_line_jumps;
pub(crate) use members::{direct_members, join_beside};
pub(crate) use page_setup::{ScaleChoice, copy_setup, drawing_length_code, set_auto_size, set_scale};
pub(crate) use pages::{add_background_page, delete_page, move_page, put_page_after, set_background};
pub(crate) use placement::{LineEnd, PinAt, pin_shapes, size_shapes};
pub(crate) use refit::{MAX_LEFT_LISTED, MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS, refit_groups};
pub(crate) use reroute::set_reroute;
pub(crate) use select::{LayerPick, Picked, TypeQuery, by_region, by_type, choices as select_choices};
pub(crate) use settle::settle_pages;
pub(crate) use shapeops::only_path;
pub(crate) use shapes::{ShapesMoved, drop_shape_following, glued_connectors, move_shapes_leaving, resize_shape};
use std::sync::Arc;
pub(crate) use style::{set_connector_route_style, set_connector_style, set_page_route_style, set_page_style};
pub(crate) use text_block::{move_text_block, resize_text_block, rotate_text_block};
pub(crate) use text_box::add_text_box_above;
pub(crate) use text_edit::unfit_char;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, DocError, Document, Owner, Shape, ShapeRef, SheetRef, WriteOrigin, WriteOutcome};

use crate::error::{EngineError, NotMade};
pub(crate) use arrange::angle_text;
pub(crate) use arrange::{Kind as WriteKind, SAME_PLACE, Write};
use behavior::behavior_tab;
pub(crate) use beside::{Beside, set_beside};
use change::change_copy;
use change::change_ids;
pub(crate) use clipboard::{carry_layers, check_cut, cut_copy, cut_remove, paste_step, transfer_shapes};
use connect::autoconnect;
use connect::beside;
use connect::carried;
pub(crate) use connect::connector_glue;
pub(crate) use connect::connector_split;
use connect::connectors;
use connect::glue;
use connect::line_glue;
use connect::odg_glue;
pub(crate) use connect::one_point;
use connect::reverse;
use connect::slant_glue;
pub(crate) use connect::walkglue;
pub(crate) use connectors::frame_cells as line_frame_cells;
pub(crate) use connectors::glue_place;
pub(crate) use connectors::{ImportedEnd, imported_connector, imported_line};
pub(crate) use container::ties;
use copy::clipboard;
use copy::diagram_copy;
use copy::external;
pub(crate) use copy::remap;
pub(crate) use data::component_tags;
pub(crate) use data::data_linking;
pub(crate) use data::data_refresh;
use data::entry_names;
use data::link_page_ref;
pub(crate) use data::names;
use data::rename;
use data::row_names;
pub(crate) use diagram_copy::{line_thickness, scene_refused};
pub(crate) use external::insert_link;
pub(crate) use external::{external_centre, insert as insert_external};
pub(crate) use fit_drawing::drawn_extent;
pub(crate) use fit_drawing::{fit_around, plan_around};
pub(crate) use forget::{Leaving, forget_members, take_out_found};
pub(crate) use glue::{AT_POINT, place_moved_ends};
pub(crate) use group::is_memberless_group;
use group::lift;
use group::local;
use group::members;
use group::nested;
use group::refit;
pub(crate) use group::{ungroup_names_a_graphic, ungroup_takes_nothing_apart};
pub(crate) use jumps::refresh as refresh_jumps;
pub(crate) use label::{Anchored as LabelAnchor, LABEL_BACKGROUND, UPRIGHT};
pub(crate) use label_line::{TurnedLabel, lay_along};
pub(crate) use landing::route_landed;
pub(crate) use local::{below, charge_all, localise_geometry, unlink_master};
pub(crate) use nested::tie_to_group;
pub(crate) use page::drop_scale;
use page::fit_drawing;
use page::page_fit;
pub(crate) use page::page_index;
use page::page_setup;
pub(crate) use page::page_sized;
use page::pages;
pub(crate) use page_setup::set_size_with_origin;
use place::align_box;
use place::arrange;
use place::array;
use place::distribute;
use place::line_ends;
use place::placement;
use place::scale;
use place::scan;
use place::select;
pub(crate) use read::Reader;
pub(crate) use remap::{freeze_refs_of, may_name_by_id, rewrite_refs, sheet_refs};
pub(crate) use rename::{Renames, Renaming, checked_name, held_by_a_peer, reads_as_another, reads_style, same_name};
use route::hand;
use route::jump_settings;
use route::jumps;
use route::landing;
use route::obstacle;
use route::obstacle_detour;
use route::reroute;
pub(crate) use route::routable;
use route::route_clear;
pub(crate) use route::route_scene;
use route::rows;
use route::style;
pub(crate) use scan::{Named, scan};
pub(crate) use settle::{EditRoutes, follow_imported, route_imported};
pub(crate) use settle::{route_recalculated, route_recalculated_on_within, route_recalculated_pages, settle_cells_on_pages, settle_part_names};
use shapes::forget;
pub(crate) use shapes::{apply_membership, drop_shape_from, left_words, page_stats};
use sheet::read;
pub(crate) use sheet::settle;
use sheet::sheet_copy;
use sheet::sheet_follow;
use sheet::unpaged;
pub(crate) use style::path_style;
use text::label;
use text::label_line;
use text::text_block;
use text::text_box;
pub(crate) use text::text_edit;
pub(crate) use text_block::reading_direction;
pub(crate) use text_block::{TextExtent, texts_box};
pub(crate) use text_edit::{kept_over, master_text, replaced, shown_parts, shows_something};

/// The farthest a coordinate or a size may be from the page's origin, in drawing units: past any page, short of overflowing arithmetic.
pub const MAX_COORD: f64 = 1.0e6;

/// The most characters of text one shape holds through `shape.set_text`.
pub const MAX_TEXT_CHARS: usize = 100_000;

/// Why an edit could not be made. Whatever the reason, the document is as it was (the caller edits a copy).
#[derive(Clone, PartialEq, Eq)]
pub struct Problem {
    /// Whether the fault is in what the caller asked (bad parameters), and not in the document's state.
    pub bad_params: bool,
    pub message: String,
    /// The built-in stencil whose master could not be had, which makes the error the one with the code `stencil_unavailable`.
    pub stencil_unavailable: Option<&'static str>,
    /// The built-in stencil whose file has not come yet, which makes the error the one with the code `not_loaded`.
    pub not_loaded: Option<&'static str>,
    /// Whether a recalculation passed its steps of the evaluator (`Problem::past_steps`), which makes the error [`EngineError::PastSteps`]: a preview says the page is too large to preview.
    pub past_steps: bool,
    /// Whether the drawing is too large for the type of file it was to be written as (`Problem::too_large`): a save then names a type that takes it.
    pub too_large: bool,
}

impl Problem {
    pub(crate) fn bad(message: impl Into<String>) -> Problem {
        Problem { bad_params: true, message: message.into(), stencil_unavailable: None, not_loaded: None, past_steps: false, too_large: false }
    }

    pub(crate) fn failed(message: impl Into<String>) -> Problem {
        Problem { bad_params: false, message: message.into(), stencil_unavailable: None, not_loaded: None, past_steps: false, too_large: false }
    }

    /// The refusal of a recalculation that passed its steps of the evaluator. A change of the words changes what a person reads and nothing else: the kind tells it apart.
    pub(crate) fn past_steps() -> Problem {
        Problem { past_steps: true, ..Problem::failed("the page is too large to recalculate") }
    }

    /// The refusal of a drawing that is too large for a type of file: the kind tells it apart, as [`Problem::past_steps`]'s does.
    pub(crate) fn too_large(message: impl Into<String>) -> Problem {
        Problem { too_large: true, ..Problem::failed(message) }
    }

    /// Why the save `cmd` made no file, for it.
    pub(crate) fn into_not_made(self, cmd: &str) -> NotMade {
        let too_large = self.too_large;
        NotMade::of(self.into_engine(cmd), too_large)
    }

    /// The error a command `cmd` reports for it.
    pub fn into_engine(self, cmd: &str) -> EngineError {
        if let Some(stencil) = self.not_loaded {
            return crate::error::not_loaded(cmd, stencil, self.message);
        }
        match self.stencil_unavailable {
            Some(stencil) => crate::error::stencil_unavailable(cmd, stencil, self.message),
            None if self.bad_params => crate::error::bad(cmd, self.message),
            None if self.past_steps => crate::error::past_steps(cmd, self.message),
            None => crate::error::failed(cmd, self.message),
        }
    }
}

/// `past_steps` is written only when it is set: the Page Setup window writes a refusal out whole in its error.
impl std::fmt::Debug for Problem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut shown = out.debug_struct("Problem");
        shown.field("bad_params", &self.bad_params).field("message", &self.message);
        shown.field("stencil_unavailable", &self.stencil_unavailable).field("not_loaded", &self.not_loaded);
        if self.past_steps {
            shown.field("past_steps", &self.past_steps);
        }
        shown.finish()
    }
}

impl From<DocError> for Problem {
    fn from(error: DocError) -> Problem {
        Problem::failed(error.to_string())
    }
}

/// A coordinate or size that is a number and within [`MAX_COORD`].
pub(crate) fn checked(name: &str, value: f64) -> Result<f64, Problem> {
    if value.is_finite() && value.abs() <= MAX_COORD {
        Ok(value)
    } else {
        Err(Problem::bad(format!("`{name}` must be a number within {MAX_COORD} of the page's origin")))
    }
}

/// The page, which must be there.
pub(crate) fn require_page(doc: &Document, page: u32) -> Result<(), Problem> {
    doc.page(page).map(|_| ()).ok_or_else(|| Problem::bad(format!("there is no page {page}")))
}

/// The path of the shape `id` on a page, which must be there.
pub(crate) fn require_shape(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// [`require_shape`] asked of the session's index of the page ([`page_index`]), which reads the chunks an edit replaced and not the whole list: for the shape a command has just made.
pub(crate) fn require_shape_indexed(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    page_index::find_shape(doc, page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// The shape with this `ID` on a page, or why there is none: for the commands that ask the engine about a shape before they edit it.
pub(super) fn require_shape_ref(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_shape(doc, page, id)
}

/// The page, to change.
pub(crate) fn page_mut(doc: &mut Document, page: u32) -> Option<&mut diacraft_doc::Page> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    doc.pages.get_mut(at).map(Arc::make_mut)
}

/// The shape at `path` on a page, to change: every `Arc` on the way is made unique first, so older copies of the document keep what they had.
pub(crate) fn shape_mut<'a>(doc: &'a mut Document, page: u32, path: &[u32]) -> Option<&'a mut Shape> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    let page = Arc::make_mut(doc.pages.get_mut(at)?);
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(*first).ok()?)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
    }
    Some(shape)
}

/// Writes cells as a drag in the window does (`WriteOrigin::Drawing`): all or nothing, and a cell a `GUARD` protects is an error and not a
/// silent skip (reports it to the caller).
pub(crate) fn write_cells(doc: &mut Document, writes: Vec<(SheetRef, CellAddr, CellEdit)>) -> Result<(), Problem> {
    let batch = writes.into_iter().map(|(sheet, addr, edit)| (sheet, CellWrite { addr, edit, origin: WriteOrigin::Drawing })).collect();
    let outcomes = doc.write_batch(batch)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of the shape is protected by GUARD and cannot be changed by a drag"));
    }
    Ok(())
}

/// Sets a length cell directly under `sheet`, the way a drag does: a cell whose formula is `BOUND(...)` or `SETATREF(...)` keeps it and
/// passes the number on, any other becomes a value of its own. A guarded cell is an error.
pub(crate) fn write_length(doc: &mut Document, sheet: &SheetRef, name: &str, value: f64) -> Result<(), Problem> {
    write_quantity(doc, sheet, name, &diacraft_units::Quantity::new(value, diacraft_units::Unit::Inch))
}

/// [`write_length`] for any quantity (an angle in radians, a flip's 0 or 1).
pub(crate) fn write_quantity(doc: &mut Document, sheet: &SheetRef, name: &str, quantity: &diacraft_units::Quantity) -> Result<(), Problem> {
    match diacraft_calc::write_value(doc, sheet, &CellAddr::direct(name), quantity, WriteOrigin::Drawing)? {
        WriteOutcome::Written => Ok(()),
        WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
            Err(Problem::failed(format!("`{name}` is protected by GUARD and cannot be changed by a drag")))
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/draw/loops_cost.rs"]
mod loops_cost;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/draw/route_cost.rs"]
mod route_cost;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/engine/src/draw/kani_proofs.rs"]
mod kani_proofs;
