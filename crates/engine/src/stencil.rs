//! The built-in stencils and their masters. [`stencils`] is the one list a command, a query or a window reads: the shipped stencils
//! (`StencilSpec::shipped`) of the first batches and of each family (`family.rs`), in the Shapes window's order. A shipped program holds the tables
//! of the basic set alone; the others compile with the feature `stencil-tables`, and their stencils are descriptors of the stencil index
//! (`docs/architecture.md`, "Built-in stencils").
//!
//! A master is data ([`MasterSpec`]): an outline, its connection points and its extras (`dress::More`), drawn in DiaCraft's own plain geometry after
//! and the recipes of `docs/design/decorative-sets/0.2.6/MANIFEST.md`. A
//! vertex is a formula of `Width` and `Height`, a stroke inside a fill a section with `NoFill` 1;
//! a 2-D master has at least four connection points on its outline and the text block. A fixed length follows
//! the drop scale: `Co::formula`, `scaled!` and `dress` write it times `group_master::drop_factor`.

// The helpers of the builders that only the tables of the feature use are unused without it; with it, and in every test build, an unused one is still reported.
#![cfg_attr(
    not(feature = "stencil-tables"),
    allow(dead_code, unused_imports, unused_macros, reason = "the tables of the stencil-tables feature use them")
)]

#[macro_use]
mod scaled_macro {
    /// A length of a member's frame that follows the page's drop scale, as the text of a formula: `scaled!("0.08")` is `0.08*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)`
    /// (a drop beyond the range of eight writes the factor on the group, `Sheet.5`, and no member holds one). A table of frames is `&'static str`, so the
    /// text is made at compile time; `group_master::drop_factor` holds the same text (a test says they are one). Only a length is written so: a share of the group's width or height is not.
    macro_rules! scaled {
        ($length:literal) => {
            concat!($length, "*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)")
        };
    }
}

pub mod store;

pub(crate) mod catalogue;
mod cell_values;
pub(super) mod families;
pub(crate) mod hooks;
#[cfg(feature = "stencil-tables")]
pub(crate) mod icon_data;
mod master_parts;
mod master_spec;
mod model;
mod room;
mod stencil_spec;
mod text_box;

pub use bring::{Identity, Refusal, find_same_master};
pub use callout::{CalloutStyle, STYLES as CALLOUT_STYLES};
pub use catalogue::index;
pub use catalogue::quick;
pub use catalogue::work;
pub use cell_values::number_text;
pub use master_spec::{MasterSpec, ensure_master, ensure_master_in, find_master};
pub use meta::{Size, Units};
pub use model::tree;
pub use names::{FOLDER_NAMES, MASTER_NAMES, STENCIL_NAMES};
#[cfg(feature = "stencil-tables")]
pub use names::{master_names, stencil_names};
pub use opened::{
    AddError, Awaited, MAX_OPEN_ITEMS, MAX_OPEN_MEDIA_BYTES, MAX_OPEN_STENCILS, MAX_OPEN_XML_BYTES, ModelCost, OpenedStencil, OpenedStencils,
    models_parsed,
};
pub use search::{MAX_KEYWORD_BYTES, MAX_LISTED, MAX_QUERY_CHARS, MAX_QUERY_WORDS, MAX_SEARCHED_BYTES, MAX_SEARCHED_MASTERS, MAX_WORD_CHARS};
pub use search::{Outcome as SearchOutcome, Stop as SearchStop};
pub use stencil_spec::{FLOWCHART_NAME, STENCIL_NAME, StencilSpec};
pub use store::MasterError;
pub use store::bundled_rows;
#[cfg(feature = "stencil-tables")]
pub use store::files;
pub use text_box::{text_box_click_offset, text_box_size};
pub use tree::{Folder, MAX_FOLDER_DEPTH};

pub(crate) use bring::{Brought, bring_master};
pub(crate) use cell_values::{length, length_cell, length_formula, plain, share, text_cell};
pub(crate) use editable::NEW_STENCIL_TYPE;
pub(crate) use families::drawn::xfunc;
pub(crate) use instance::{MAX_LISTED_MEMBERS, OpenedDrop, drop_opened, drop_opened_following, drop_own};
pub(crate) use opened::{IconError, MAX_LISTED_MASTERS, MasterEntry};
pub(crate) use search::{Query as SearchQuery, answer as search_answer, search as search_stencils};
use std::sync::Arc;
pub(crate) use stencil_spec::{FLOWCHART_ID, STENCIL_ID};
pub(crate) use text_box::TEXT_BOX_HEIGHT;

use basic::MASTERS;
pub(crate) use bring::{Copying, bring_shapes, guid_key, left_out_words, used_by};
pub(crate) use callout::find_style as find_callout_style;
pub(crate) use callout::{CALLOUT_HEIGHT, CALLOUT_TEXT, CALLOUT_WIDTH, CalloutFrame, callout_shape, free_tip_cells, tied_tip_cells};
use catalogue::records;
use catalogue::search;
use catalogue::subject_words;
use diacraft_doc::{Cell, CellName, Document, Links, Master, Row, Section, Shape, Sheet, Value};
pub(crate) use drawn::{DrawnFrame, drawn_line_shape, drawn_shape};
pub(crate) use dress::{CharRow, Dress, FieldDef, FieldKind, FieldText, More, PartKind, Role, TextSpec, join_page_data};
#[cfg(feature = "stencil-tables")]
use families::drawn::arrows;
use families::drawn::basic;
#[cfg(feature = "stencil-tables")]
use families::drawn::bpmn;
#[cfg(feature = "stencil-tables")]
use families::drawn::c4;
use families::drawn::callout;
#[cfg(feature = "stencil-tables")]
use families::drawn::chen;
#[cfg(feature = "stencil-tables")]
use families::drawn::cloud;
#[cfg(feature = "stencil-tables")]
use families::drawn::computers;
pub(crate) use families::drawn::container;
#[cfg(feature = "stencil-tables")]
use families::drawn::crows_foot;
#[cfg(feature = "stencil-tables")]
use families::drawn::decorative;
#[cfg(feature = "stencil-tables")]
use families::drawn::embellishments;
#[cfg(feature = "stencil-tables")]
use families::drawn::family_galleries;
#[cfg(feature = "stencil-tables")]
use families::drawn::family_garden;
#[cfg(feature = "stencil-tables")]
use families::drawn::family_residential;
#[cfg(feature = "stencil-tables")]
use families::drawn::family_workflow;
use families::drawn::flowchart;
#[cfg(feature = "stencil-tables")]
use families::drawn::gane_sarson;
#[cfg(feature = "stencil-tables")]
use families::drawn::network;
pub(crate) use families::drawn::orgchart;
pub(crate) use families::drawn::swimlane;
#[cfg(feature = "stencil-tables")]
use families::drawn::uml::uml_activity;
#[cfg(feature = "stencil-tables")]
pub(crate) use families::drawn::uml::uml_class;
#[cfg(feature = "stencil-tables")]
use families::drawn::uml::uml_component;
#[cfg(feature = "stencil-tables")]
use families::drawn::uml::uml_sequence;
#[cfg(feature = "stencil-tables")]
use families::drawn::uml::uml_state;
#[cfg(feature = "stencil-tables")]
use families::drawn::uml::uml_usecase;
#[cfg(feature = "stencil-tables")]
use families::tables::family_business_org;
#[cfg(feature = "stencil-tables")]
use families::tables::family_business_process;
#[cfg(feature = "stencil-tables")]
use families::tables::family_business_visual;
#[cfg(feature = "stencil-tables")]
use families::tables::family_cloud;
#[cfg(feature = "stencil-tables")]
use families::tables::family_drawing_aids;
#[cfg(feature = "stencil-tables")]
use families::tables::family_engineering_electrical;
#[cfg(feature = "stencil-tables")]
use families::tables::family_engineering_process;
#[cfg(feature = "stencil-tables")]
use families::tables::family_extras;
use families::tables::family_flowchart;
use families::tables::family_general;
#[cfg(feature = "stencil-tables")]
use families::tables::family_icons;
#[cfg(feature = "stencil-tables")]
use families::tables::family_infographics;
#[cfg(feature = "stencil-tables")]
use families::tables::family_kubernetes;
#[cfg(feature = "stencil-tables")]
use families::tables::family_maps_building;
#[cfg(feature = "stencil-tables")]
use families::tables::family_maps_services;
#[cfg(feature = "stencil-tables")]
use families::tables::family_maps_site;
#[cfg(feature = "stencil-tables")]
use families::tables::family_network;
#[cfg(feature = "stencil-tables")]
use families::tables::family_schedule;
#[cfg(feature = "stencil-tables")]
use families::tables::family_software_icons;
#[cfg(feature = "stencil-tables")]
use families::tables::family_software_notation;
#[cfg(feature = "stencil-tables")]
pub(crate) use families::tables::family_software_systems;
#[cfg(feature = "stencil-tables")]
use families::tables::family_wireframe;
pub(crate) use family::{Alias, Built, BuiltGroup, Context, Family, Member, ShapeChange};
use group_master::{Factor, MemberSpec, drop_factor};
pub(crate) use instance::{attach_members, drop_group_master, share_with_the_last};
use kit::SIDES;
pub(crate) use look::{ConnectorLook, Flag, LineEnd, Route};
use master_spec::MAX_BRING_DEPTH;
pub(crate) use master_spec::{
    builtin_master_id, builtin_of_master, builtin_of_shape, drops_as_group, drops_filled, find_any, is_builtin_guid, stencil_of_guid,
    stencil_of_imported,
};
pub(crate) use meta::{ActionRow, Catalog, Points, Sizes, UserRow, UserValue, mm};
use model::{bands, drawn, line_ends, maths, meta, names, picture, pool_data, unique};
pub(crate) use model::{dress, family, group_master, kit, look, refs, scale};
pub(crate) use names::master as master_name;
pub(crate) use opened::{Listing, Remade, note_model_parse};
pub(crate) use picture::picture_shape;
use room::Room;
use stencil_spec::{ARROWS_ID, BASIC_STENCIL, FLOWCHART_STENCIL, shipped_stencils};
use store::bring;
use store::cloud_import;
pub(crate) use store::document_stencil;
pub(crate) use store::editable;
use store::icon;
use store::instance;
pub(crate) use store::link_frame;
pub(crate) use store::master_add;
use store::opened;
use text_box::TextBox;
pub(crate) use text_box::{text_box_shape, text_transform_cells};
pub(crate) use unique::{prefix_key, renewed, unique_id_for};

/// The `ID` of the one shape in each master's part. Shapes in master parts have an `ID` of at least 4 in
/// every sample, so ours is 5.
pub const MASTER_SHAPE_ID: u32 = 5;

/// The most `Geometry` sections, rows and connection points one master may hold (the catalogue test holds every master to them, and a build never goes past them).
pub(crate) const MAX_SECTIONS: usize = 64;
pub(crate) const MAX_ROWS: usize = 1_024;
pub(crate) const MAX_POINTS: usize = 128;

/// The stencils of the first batches that a shipped program has tables of: the basic set. Every other stencil is a descriptor of the stencil index (`records.rs`).
#[cfg(not(feature = "stencil-tables"))]
static LEGACY_STENCILS: [StencilSpec; 2] = [BASIC_STENCIL, FLOWCHART_STENCIL];

/// The stencils of the first batches, in the order the Shapes window lists them: the seven open in a new session, the thirteen of the second batch (UML, BPMN, C4, network,
/// cloud, crow's foot and Chen), registered with no masters and closed by default, which a family task fills, and the Embellishments, closed by default.
#[cfg(feature = "stencil-tables")]
static LEGACY_STENCILS: [StencilSpec; 21] = [
    BASIC_STENCIL,
    FLOWCHART_STENCIL,
    StencilSpec::new("decorative", names::stencil("decorative"), &tree::GENERAL, &decorative::MASTERS, true)
        .quick(&["decorative.folded-corner", "decorative.smiling-face"]),
    // The reference lists Arrow Shapes in Flowchart and in Business > Business Process.
    StencilSpec::new(ARROWS_ID, names::stencil("arrows"), &tree::FLOWCHART, &arrows::MASTERS, true)
        .also(&[&tree::BUSINESS_PROCESS])
        .quick(&["arrows.simple-double", "arrows.simple"]),
    StencilSpec::new("gane-sarson", names::stencil("gane-sarson"), &tree::SOFTWARE_SOFTWARE, &gane_sarson::MASTERS, true),
    StencilSpec::new(xfunc::ID, names::stencil("cross-functional"), &tree::FLOWCHART, &xfunc::MASTERS, true),
    // Business > Organization Chart; the first six masters above the divider, as the reference shows them.
    StencilSpec::new(orgchart::ID, orgchart::NAME, &tree::ORG_CHART, &orgchart::MASTERS, true).quick(&[
        "orgchart.executive",
        "orgchart.manager",
        "orgchart.position",
        "orgchart.assistant",
        "orgchart.consultant",
        "orgchart.vacancy",
    ]),
    // The reference's Quick Shapes.
    StencilSpec::closed("uml-class", names::stencil("uml-class"), &tree::SOFTWARE_SOFTWARE, &uml_class::MASTERS).quick(&[
        "uml-class.class",
        "uml-class.member",
        "uml-class.separator",
        "uml-class.interface",
    ]),
    StencilSpec::closed("uml-usecase", names::stencil("uml-usecase"), &tree::SOFTWARE_SOFTWARE, &uml_usecase::MASTERS)
        .quick(&["uml-usecase.actor", "uml-usecase.use-case"]),
    StencilSpec::closed("uml-sequence", names::stencil("uml-sequence"), &tree::SOFTWARE_SOFTWARE, &uml_sequence::MASTERS).quick(&[
        "uml-sequence.activation",
        "uml-sequence.lifeline",
        "uml-sequence.actor-lifeline",
        "uml-sequence.loop-fragment",
    ]),
    StencilSpec::closed("uml-activity", names::stencil("uml-activity"), &tree::SOFTWARE_SOFTWARE, &uml_activity::MASTERS).quick(&[
        "uml-activity.action",
        "uml-activity.decision",
        "uml-activity.merge-node",
        "uml-activity.initial-node",
        "uml-activity.final-node",
    ]),
    StencilSpec::closed("uml-state", names::stencil("uml-state"), &tree::SOFTWARE_SOFTWARE, &uml_state::MASTERS)
        .quick(&["uml-state.state", "uml-state.state-with-internal-behavior"]),
    StencilSpec::closed("uml-component", names::stencil("uml-component"), &tree::SOFTWARE_SOFTWARE, &uml_component::MASTERS).quick(&[
        "uml-component.component",
        "uml-component.provided-interface",
        "uml-component.required-interface",
        "uml-component.association",
    ]),
    // BPMN Shapes' Quick Shapes are the reference's.
    StencilSpec::closed("bpmn", names::stencil("bpmn"), &tree::FLOWCHART, &bpmn::MASTERS).quick(&[
        "bpmn.task",
        "bpmn.gateway",
        "bpmn.intermediate-event",
        "bpmn.end-event",
    ]),
    StencilSpec::closed("c4", names::stencil("c4"), &tree::SOFTWARE, &c4::MASTERS),
    StencilSpec::closed("network", names::stencil("network"), &tree::NETWORK, &network::MASTERS).quick(&[
        "network.wireless-access-point",
        "network.ring-network",
        "network.ethernet",
        "network.server",
        "network.mainframe",
        "network.router",
        "network.switch",
        "network.firewall",
    ]),
    StencilSpec::closed("computers", names::stencil("computers"), &tree::NETWORK, &computers::MASTERS).quick(&[
        "computers.pc",
        "computers.virtual-pc",
        "computers.terminal",
        "computers.wdm",
    ]),
    StencilSpec::closed("cloud", names::stencil("cloud"), &tree::NETWORK, &cloud::MASTERS),
    // The Quick Shapes are not observed; Entity and Relationship stay first.
    StencilSpec::closed("crows-foot", names::stencil("crows-foot"), &tree::DATABASE, &crows_foot::MASTERS)
        .quick(&["crows-foot.entity", "crows-foot.relationship"]),
    StencilSpec::closed("chen", names::stencil("chen"), &tree::DATABASE, &chen::MASTERS).quick(&["chen.entity", "chen.weak-entity"]),
    StencilSpec::closed("embellishments", names::stencil("embellishments"), &tree::GENERAL, &embellishments::MASTERS).quick(embellishments::QUICK),
];

/// An outline or connection coordinate, written as a formula: shares of width, height and their minimum, a fixed length in inches, and a corner radius that gives way when the box is small.
///
/// The value is `w * Width + h * Height + min * MIN(Width,Height) + k + rs * MIN(rad, MIN(Width,Height) * 0.25)`. The last term is **the corner radius**: a rounded box keeps a corner of
/// `rad` inches until the box is smaller than four of them, and then the corner follows the box (`kit::rounded_box`). A coordinate holds at most one radius.
///
/// **The two lengths follow the page's drop scale**: the value is the one at the master's own scale, and the formula writes `k` and `rad` as
/// `k*<factor>` and `MIN(rad*<factor>,...)`, the factor being the `DropOnPageScale` that a drop beyond the range of eight writes (`group_master::drop_factor`), so that a fixed length is as long
/// on paper at every scale as it is on the master's. A share of the box already follows the box, and is written as it was.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Co {
    w: f64,
    h: f64,
    min: f64,
    /// A fixed length, in inches.
    k: f64,
    /// The radius of the corner term, in inches, and its coefficient: 0 for no such term.
    rad: f64,
    rs: f64,
}

/// A connection point of a master: where it sits, and the way a connector leaves it.
#[derive(Clone, Copy, Debug)]
struct Point {
    x: Co,
    y: Co,
    dx: f64,
    dy: f64,
}

/// One piece of a path. The path starts with a `Move`, and a filled one returns to where it started.
#[derive(Clone, Copy, Debug)]
enum Seg {
    /// `MoveTo`: lifts the pen.
    Move(Co, Co),
    /// `LineTo`.
    Line(Co, Co),
    /// An arc of a circle from the pen to `to` through `via` (an `EllipticalArcTo` of ratio 1, which three points fix and which needs no sign
    /// convention for a bow).
    Arc { to: Xy, via: Xy },
    /// An arc of an ellipse whose axes are along the box's, with semi-axes `rx` and `ry`, from the pen to `to` through `via` (an
    /// `EllipticalArcTo` of ratio `rx / ry`).
    Half { to: Xy, via: Xy, rx: Co, ry: Co },
    /// A cubic Bézier with both controls and the endpoint in shares of the box.
    RelativeCubic { first: (f64, f64), second: (f64, f64), end: (f64, f64) },
    /// The ellipse that fills the box; it is the whole path.
    Ellipse,
}

/// A `Geometry` section of a master: one path.
struct PathSpec {
    /// Whether it takes the fill (`NoFill` 0). A path that only draws a stroke inside another's fill has `NoFill` 1.
    fill: bool,
    segs: &'static [Seg],
    /// `NoShow`: the path is not drawn (a marker a variant of Shape Data hides). A formula of the Shape Data, or a constant.
    no_show: Flag,
    /// `NoLine`: the path takes the fill and draws no line.
    no_line: Flag,
}

/// A `Geometry` section made by a function when the master is built ([`Outline::Code`]): the same as a [`PathSpec`], with its segments held.
struct OwnedPath {
    fill: bool,
    segs: Vec<Seg>,
    no_show: Flag,
    no_line: Flag,
}

/// The outline of a master.
enum Outline {
    /// A real one-dimensional directed connector, constructed by the existing connector path, with its look: the Data Flow's is [`ConnectorLook::DATA_FLOW`].
    Connector(ConnectorLook),
    /// A one-dimensional shape that draws its own geometry and is **not routed**: its ends glue as a connector's do, and a move of a shape it is glued to stretches it and does not route it.
    /// The geometry is in the line's own frame: x along it, y across it.
    Fixed1D { look: ConnectorLook, paths: &'static [PathSpec] },
    /// Vertices as shares of the box, in order; the path returns to the first.
    Polygon(&'static [(f64, f64)]),
    /// The ellipse that fills the box.
    #[cfg_attr(not(feature = "test-support"), expect(dead_code, reason = "read by the synthetic catalogue of `test-support`"))]
    Ellipse,
    /// One or more paths, one `Geometry` section each, and where the text goes.
    Paths { paths: &'static [PathSpec], text: TextBox },
    /// Paths made by a function when the master is built, for figures with repeats. **Capped**: [`MAX_SECTIONS`] sections of [`MAX_ROWS`] rows in all ([`caps_problem`]).
    Code { build: fn() -> Vec<OwnedPath>, text: TextBox },
    /// A group of members (the top-level shape is a `Group`; `group_master` builds its members).
    Group { members: &'static [MemberSpec], text: TextBox },
    /// No outline in the program: the master is a record of the stencil index (`records.rs`), which answers what is asked of it. Its drawing is in its stencil's file.
    Record(&'static index::Master),
}

/// A point of an outline.
type Xy = (Co, Co);

impl Co {
    /// The sum of two coordinates. Both may not hold a corner radius: the first one's is kept.
    const fn plus(self, o: Co) -> Co {
        let (rad, rs) = if self.rs != 0.0 { (self.rad, self.rs + if o.rad == self.rad { o.rs } else { 0.0 }) } else { (o.rad, o.rs) };
        Co { w: self.w + o.w, h: self.h + o.h, min: self.min + o.min, k: self.k + o.k, rad, rs }
    }

    /// The value at a box of `width` by `height`.
    fn value(self, width: f64, height: f64) -> f64 {
        let least = width.min(height);
        let corner = if self.rs == 0.0 { 0.0 } else { self.rs * self.rad.min(least * 0.25) };
        self.w * width + self.h * height + self.min * least + self.k + corner
    }

    /// The formula, or `None` when there is no length at all: the plain constant 0. A share of 1 is the bare name: `Width`, `Width-Height*0.5`. **A fixed length or a corner radius is written
    /// times the factor of the drop scale** (`of`): `Width-0.2*IF(DropOnPageScale>0,DropOnPageScale,1)`, `0.4*IF(...)` for a length alone.
    fn formula(self, of: Factor) -> Option<String> {
        let factor = drop_factor(of);
        let mut text = String::new();
        for (k, name) in [(self.w, "Width"), (self.h, "Height"), (self.min, "MIN(Width,Height)")] {
            if k == 0.0 {
                continue;
            }
            if text.is_empty() {
                if k < 0.0 {
                    text.push('-');
                }
            } else {
                text.push(if k < 0.0 { '-' } else { '+' });
            }
            text.push_str(name);
            if k.abs() != 1.0 {
                text.push('*');
                text.push_str(&number_text(k.abs()));
            }
        }
        if self.rs != 0.0 {
            if text.is_empty() {
                if self.rs < 0.0 {
                    text.push('-');
                }
            } else {
                text.push(if self.rs < 0.0 { '-' } else { '+' });
            }
            if self.rs.abs() != 1.0 {
                text.push_str(&number_text(self.rs.abs()));
                text.push('*');
            }
            text.push_str(&format!("MIN({}*{factor},MIN(Width,Height)*0.25)", number_text(self.rad)));
        }
        if self.k != 0.0 {
            if text.is_empty() {
                text.push_str(&number_text(self.k));
            } else {
                text.push(if self.k < 0.0 { '-' } else { '+' });
                text.push_str(&number_text(self.k.abs()));
            }
            text.push('*');
            text.push_str(factor);
        }
        (!text.is_empty()).then_some(text)
    }

    /// Whether the coordinate is a fixed length and nothing else: no share of the box and no corner radius.
    fn is_fixed(self) -> bool {
        self.w == 0.0 && self.h == 0.0 && self.min == 0.0 && self.rs == 0.0
    }

    /// The cell: a length formula with the value it gives at the default size, or the constant 0.
    fn cell(self, width: f64, height: f64, of: Factor) -> Cell {
        self.formula(of).map_or_else(|| length(self.k), |f| length_formula(&f, self.value(width, height)))
    }
}

/// [`drops_filled`] as the tables answer it: what the generator writes into the index. No master of the basic set is one.
#[cfg(feature = "stencil-tables")]
fn tables_drop_filled(spec: &MasterSpec) -> bool {
    family_extras::drops_filled(spec)
        || family_network::drops_filled(spec)
        || family_maps_site::drops_filled(spec)
        || family_infographics::drops_filled(spec)
}

#[cfg(not(feature = "stencil-tables"))]
fn tables_drop_filled(_: &MasterSpec) -> bool {
    false
}

/// A share `w` of `Width`.
const fn fw(w: f64) -> Co {
    Co { w, h: 0.0, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// A share `h` of `Height`.
const fn fh(h: f64) -> Co {
    Co { w: 0.0, h, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// `Width*w + Height*h`.
const fn mix(w: f64, h: f64) -> Co {
    Co { w, h, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// A fixed length of `k` inches.
const fn fk(k: f64) -> Co {
    Co { w: 0.0, h: 0.0, min: 0.0, k, rad: 0.0, rs: 0.0 }
}

/// `coeff` times the corner radius `rad` inches (`MIN(rad, MIN(Width,Height)*0.25)`).
const fn fr(rad: f64, coeff: f64) -> Co {
    Co { w: 0.0, h: 0.0, min: 0.0, k: 0.0, rad, rs: coeff }
}

const fn pt(fx: f64, fy: f64, dx: f64, dy: f64) -> Point {
    Point { x: fw(fx), y: fh(fy), dx, dy }
}

/// A connection point at (`x`, `y`) in the general form.
const fn pc(x: Co, y: Co, dx: f64, dy: f64) -> Point {
    Point { x, y, dx, dy }
}

/// The masters of Basic Shapes, in the order the Shapes window lists them. The other stencils are in [`stencils`].
pub fn masters() -> &'static [MasterSpec] {
    &MASTERS
}

/// The stencils among `all` that are shipped, in the order given.
fn shipped_among(all: &[StencilSpec]) -> Vec<StencilSpec> {
    all.iter().filter(|s| s.shipped()).copied().collect()
}

/// The ids among `all` of the stencils a new session has open: the shipped ones that are open by default, in the order given.
fn default_open_among(all: &[StencilSpec]) -> Vec<&'static str> {
    all.iter().filter(|s| s.shipped() && s.default_open).map(|s| s.id).collect()
}

/// The built-in stencils that are shipped, in the order the Shapes window lists them. **The one list a command, a query or a window reads** (`catalogue`).
pub fn stencils() -> &'static [StencilSpec] {
    catalogue::current().stencils()
}

/// The ids of the stencils a new session has open, in catalogue order: the shipped ones that are open by default.
pub(crate) fn default_open_ids() -> Vec<&'static str> {
    default_open_among(stencils())
}

/// Every master of every shipped stencil. A hidden master (the custom line ends) is in no stencil and so is not here (`find_any` finds it).
pub fn all_masters() -> impl Iterator<Item = &'static MasterSpec> {
    catalogue::current().masters()
}

/// What `stencil.list` answers about the built-in stencils: `{stencils: [{id, name, builtin: true, masters: [{id, name, width, height,
/// connection_points}]}]}`, the sizes in inches. The stencils a session has opened come after them: [`list_with`].
pub fn list() -> serde_json::Value {
    list_with(&OpenedStencils::new())
}

/// What `stencil.list` answers: the built-in stencils that are open (a new session has the seven of the first batches, a template names the ones it opens) and then the stencils the session
/// has opened from files, each as [`OpenedStencil::to_json`] has it (`builtin: false`), and `available`, the built-in stencils that are offered and not open (`{id, name, builtin: true, category,
/// category_path, masters_total}`: the masters a person sees), which `stencil.open {id}` opens. A stencil that is not shipped, or that holds no master to see, is not in `available` ([`StencilSpec::offered`]). Each built-in
/// stencil names its `category` and `category_path`, the folders from the category down to the one it stands in; a stencil file names neither.
pub fn list_with(opened: &OpenedStencils) -> serde_json::Value {
    let open = opened.open_builtins();
    let mut stencils: Vec<serde_json::Value> = open
        .iter()
        .filter_map(|id| match builtin_stencil(id) {
            Some(s) => Some(open_builtin_json(s)),
            // A bundled stencil is listed as built in, in the place it was opened in.
            None => opened.bundled_open(id).map(|s| s.to_json()),
        })
        .collect();
    stencils.extend(opened.iter().filter(|s| s.bundled().is_none()).map(|s| s.to_json()));
    let mut available: Vec<serde_json::Value> = stencils_not_in(open)
        .filter(|s| s.offered())
        .map(|s| {
            let mut entry = builtin_json(s);
            if let Some(map) = entry.as_object_mut() {
                map.insert("masters_total".to_owned(), serde_json::json!(s.shown_masters()));
            }
            entry
        })
        .collect();
    available.extend(bundled_rows::rows().iter().filter(|row| opened.bundled_open(row.id).is_none()).map(|row| {
        let mut entry = bundled_rows::listing_json(row);
        if let Some(map) = entry.as_object_mut() {
            map.insert("masters_total".to_owned(), serde_json::json!(row.masters));
        }
        entry
    }));
    serde_json::json!({ "stencils": stencils, "available": available })
}

/// An open built-in stencil as `stencil.list` answers it, with its masters.
fn open_builtin_json(s: &StencilSpec) -> serde_json::Value {
    let masters: Vec<serde_json::Value> = s.listed().inspect(|_| work::examined()).filter(|m| !m.is_hidden()).map(|m| master_json_in(s, m)).collect();
    // A hidden pattern master is no shape to drop: the fill and line pattern lists offer it while its stencil is open.
    let patterns: Vec<serde_json::Value> = s.listed().filter(|m| m.is_pattern_only()).map(|m| master_json_in(s, m)).collect();
    let mut entry = builtin_json(s);
    if let Some(map) = entry.as_object_mut() {
        map.insert("masters".to_owned(), serde_json::Value::Array(masters));
        if !patterns.is_empty() {
            map.insert("patterns".to_owned(), serde_json::Value::Array(patterns));
        }
        // An open stencil is listed with no folder.
        map.insert("name".to_owned(), serde_json::json!(title_in_list(s)));
    }
    entry
}

/// The title a list that shows no folder gives a built-in stencil (the open stencils of `stencil.list`, the groups of a search):
/// its own, and where another shipped stencil has the same title, the name of the folder it stands in, in brackets after it (Common Icons (Software) and Common
/// Icons (Wireframe)). The More Shapes menu shows the folders and keeps the title as it is.
pub(crate) fn title_in_list(s: &StencilSpec) -> String {
    if stencils().iter().any(|other| other.id != s.id && other.name == s.name) {
        format!("{} ({})", s.name, s.folder.name)
    } else {
        s.name.to_owned()
    }
}

/// What a listing says of a built-in stencil whether or not it is open: `{id, name, builtin: true, category, category_path}`, and `also_paths`, the paths of the other folders it is listed in,
/// where it has some.
fn builtin_json(s: &StencilSpec) -> serde_json::Value {
    let mut value =
        serde_json::json!({ "id": s.id, "name": s.name, "builtin": true, "category": s.category(), "category_path": tree::path_json(s.folder) });
    if let (false, Some(map)) = (s.also_in().is_empty(), value.as_object_mut()) {
        map.insert("also_paths".to_owned(), s.also_in().iter().map(|f| tree::path_json(f)).collect());
    }
    value
}

/// Makes the entry `value` of a built-in master, as `stencil.list`, `stencil.quick` and `stencil.search` list one, say the size a drop on a page of `units` has: only a master
/// with a US and a metric size changes, which its entry says (`variants`, both sizes: [`master_json`]), so that sizing a list looks no master up.
pub(crate) fn size_for(value: &mut serde_json::Value, units: Units) {
    let Some(map) = value.as_object_mut() else { return };
    let Some(size) = map.get("variants").and_then(|v| v.get(units.word())) else { return };
    let (Some(width), Some(height)) = (size.get("width").cloned(), size.get("height").cloned()) else { return };
    map.insert("width".into(), width);
    map.insert("height".into(), height);
    map.insert("units".into(), serde_json::json!(units.word()));
}

/// [`master_json`] for the listing of `stencil`: a member with something that differs there says `member_of` (the stencil a drop must name, so that the drop is this stencil's) and that stencil's
/// observed sizes.
fn master_json_in(stencil: &StencilSpec, m: &MasterSpec) -> serde_json::Value {
    let mut value = master_json(m);
    if stencil.members.is_empty() {
        return value;
    }
    let membership = catalogue::current().membership(stencil.id, m.id);
    if let (Some(membership), Some(map)) = (membership, value.as_object_mut()) {
        map.insert("member_of".to_owned(), serde_json::json!(stencil.id));
        if let Some(observed) = membership.sizes.and_then(observed_json) {
            map.insert("observed".to_owned(), observed);
        }
    }
    value
}

/// The sizes a source gives that make no variant: `{us?: {width, height}, metric?: {..}}`; `None` for none and for variants, which a listing says as `variants`.
fn observed_json(sizes: Sizes) -> Option<serde_json::Value> {
    let Sizes::Observed { us, metric } = sizes else { return None };
    let size = |s: Size| serde_json::json!({ "width": s.width, "height": s.height });
    let mut map = serde_json::Map::new();
    for (word, held) in [(Units::Us.word(), us), (Units::Metric.word(), metric)] {
        if let Some(held) = held {
            map.insert(word.to_owned(), size(held));
        }
    }
    (!map.is_empty()).then_some(serde_json::Value::Object(map))
}

/// A built-in master as `stencil.list` and `stencil.search` list it: `{id, name, width, height, connection_points}`; `one_d` for a connector or a one-dimensional figure, with `ends:
/// {begin, end, pattern}` (the line-end numbers and the pattern its cells resolve to: the window draws a tile from them); `part` for one whose drop is put in a structure (a Swimlane, a
/// Separator), `report` (the report's id) for a report master, and `autoconnect: false` for one that is no connector and that the AutoConnect strip never offers (a part, or a master of a stencil that does not feed the strip).
fn master_json(m: &MasterSpec) -> serde_json::Value {
    work::entry();
    // A master of a stencil the scale table holds is listed at the size a drop makes, in drawing units; every other at its own, as before.
    let (width, height) = if m.is_scaled() { m.size_in(Units::Us) } else { (m.width, m.height) };
    let mut value = serde_json::json!({ "id": m.id, "name": m.name, "width": width, "height": height, "connection_points": m.point_count() });
    if let Some(map) = value.as_object_mut() {
        if m.has_unit_sizes() {
            let size = |units| {
                let (width, height) = m.size_in(units);
                serde_json::json!({ "width": width, "height": height })
            };
            // The master's own size is the US one; a listing for a metric page rewrites it (`size_for`).
            map.insert("units".into(), serde_json::json!(Units::Us.word()));
            map.insert("variants".into(), serde_json::json!({ "us": size(Units::Us), "metric": size(Units::Metric) }));
        }
        if let Some(observed) = m.observed_sizes().and_then(observed_json) {
            map.insert("observed".into(), observed);
        }
        if m.is_connector() {
            map.insert("one_d".into(), serde_json::json!(true));
        }
        if let Some((begin, end, pattern)) = m.ends() {
            map.insert("ends".into(), serde_json::json!({ "begin": begin, "end": end, "pattern": pattern }));
        }
        if m.is_part() {
            map.insert("part".into(), serde_json::json!(true));
        }
        // A report master's drop runs its report and places no shape of its own: the window draws its tile from its figure and never runs the report.
        if let Some(report) = m.report() {
            map.insert("report".into(), serde_json::json!(report.id));
        }
        // A master whose drop places a group a rule builds: its tile too is drawn from its own figure.
        if let Some(built) = m.built() {
            map.insert("built".into(), serde_json::json!(built));
        }
        // A pattern master says what it patterns, so that a window lists it without building it.
        if let Some(pattern) = m.pattern() {
            map.insert("pattern".into(), serde_json::json!(pattern.word()));
        }
        if !m.is_connector() && !m.on_strip() {
            map.insert("autoconnect".into(), serde_json::json!(false));
        }
    }
    value
}

/// The shipped built-in stencils whose id is not in `open`, in the order of the catalogue.
fn stencils_not_in<'a>(open: &'a [&'static str]) -> impl Iterator<Item = &'static StencilSpec> + 'a {
    stencils().iter().filter(move |s| !open.contains(&s.id))
}

/// The shipped built-in stencil with this exact id (a stencil that is registered and has no masters is no stencil to any caller).
pub fn builtin_stencil(id: &str) -> Option<&'static StencilSpec> {
    catalogue::current().stencil(id)
}

/// The shipped built-in stencil a person or a program means by `key`: its id, in any case, with white space round it, else a title a family keeps for one. A key longer
/// than [`quick::MAX_KEY_BYTES`] bytes is not looked at.
pub fn find_stencil(key: &str) -> Option<&'static StencilSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    let wanted = key.trim().to_ascii_lowercase();
    stencils().iter().find(|s| s.id == wanted).or_else(|| catalogue::current().titled(key))
}

/// The shipped built-in stencil a command's `stencil` parameter names: its exact id, else a title a family keeps for one.
pub(crate) fn named_stencil(key: &str) -> Option<&'static StencilSpec> {
    builtin_stencil(key).or_else(|| if key.len() > quick::MAX_KEY_BYTES { None } else { catalogue::current().titled(key) })
}

/// The id of the stencil a template's or a drawing's list names by `key`: a shipped built-in stencil's or a bundled one's. A name is never a path.
pub(crate) fn listed_id(key: &str) -> Option<&'static str> {
    find_stencil(key).map(|s| s.id).or_else(|| bundled_rows::find(key).map(|row| row.id))
}

/// The master a person or a program means by `key` in one built-in stencil: as [`find_master`], but only what that stencil lists is looked at, and the aliases held in it.
pub fn find_master_in(stencil: &StencilSpec, key: &str) -> Option<&'static MasterSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    // One stencil is walked, and no string is made for a descriptor it passes.
    catalogue::current().find_in(stencil, &catalogue::simple(key))
}

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// A row of a section keyed by `IX`.
pub(crate) fn row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// A row of a text section (`Character`, `Paragraph`) keyed by `IX`, holding `cells`; **a row past the first is whole**: it holds every cell
/// `diacraft_doc::root_text::row_cells` names for its section, those `cells` leaves out with the value the renderer assumes. A style holds row 0 alone, so a reader of the file takes nothing for a
/// cell such a row lacks from anywhere else, and reads it as 0: a `FontScale` of 0 piles the letters of a run on one another. Row 0 leans on the
/// styles, as the rows of files do.
pub(crate) fn text_row(section: &str, ix: u32, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut made = row(ix, None, cells);
    if ix >= 1 {
        diacraft_doc::root_text::complete_row_cells(section, &mut Arc::make_mut(&mut made).cells);
    }
    made
}

/// A `Geometry` section with its five flags: `NoFill` is 1 for a path that only strokes, and the others are 0.
pub(crate) fn flagged_section(ix: u32, fill: bool) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        put(&mut section.cells, flag, plain(if flag == "NoFill" && !fill { 1.0 } else { 0.0 }));
    }
    section
}

/// The row of an ellipse that fills the box: the centre, a point on the right and a point on top.
pub(crate) fn ellipse_row(ix: u32, w: f64, h: f64) -> Arc<Row> {
    row(
        ix,
        Some("Ellipse"),
        vec![
            ("X", share("Width", 0.5, w)),
            ("Y", share("Height", 0.5, h)),
            ("A", share("Width", 1.0, w)),
            ("B", share("Height", 0.5, h)),
            ("C", share("Width", 0.5, w)),
            ("D", share("Height", 1.0, h)),
        ],
    )
}

/// The ratio `D` of an elliptical arc whose semi-axes are `rx` along the box's x and `ry` along its y (`D` is the length of the
/// axis the angle `C` points along over the other's). A formula of the two, so that the arc stays a half-ellipse as the box is resized.
fn ratio_cell(rx: Co, ry: Co, w: f64, h: f64, of: Factor) -> Cell {
    let (a, b) = (rx.value(w, h), ry.value(w, h));
    let value = if b == 0.0 { 1.0 } else { a / b };
    // Two fixed lengths are in a ratio that the factor of the drop scale leaves as it is: a plain number.
    if rx.is_fixed() && ry.is_fixed() {
        return plain(value);
    }
    match (rx.formula(of), ry.formula(of)) {
        (Some(top), Some(bottom)) => Cell::with_formula(&format!("({top})/({bottom})"), Some(Value::from_text(&number_text(value)))),
        _ => plain(value),
    }
}

/// The row of a segment. The axis angle `C` of an arc is 0 (the box's x axis); its ratio `D` is 1 for a circle. A fixed length in it follows the drop scale through the factor `of` reads.
fn seg_row(ix: u32, seg: &Seg, w: f64, h: f64, of: Factor) -> Arc<Row> {
    let at = |x: &Co, y: &Co| [("X", x.cell(w, h, of)), ("Y", y.cell(w, h, of))];
    let arc = |kind: &str, to: &Xy, via: &Xy, ratio: Cell| {
        let [x, y] = at(&to.0, &to.1);
        row(ix, Some(kind), vec![x, y, ("A", via.0.cell(w, h, of)), ("B", via.1.cell(w, h, of)), ("C", plain(0.0)), ("D", ratio)])
    };
    match seg {
        Seg::Move(x, y) => row(ix, Some("MoveTo"), at(x, y).into()),
        Seg::Line(x, y) => row(ix, Some("LineTo"), at(x, y).into()),
        Seg::Arc { to, via } => arc("EllipticalArcTo", to, via, plain(1.0)),
        Seg::Half { to, via, rx, ry } => arc("EllipticalArcTo", to, via, ratio_cell(*rx, *ry, w, h, of)),
        Seg::RelativeCubic { first, second, end } => row(
            ix,
            Some("RelCubBezTo"),
            vec![
                ("X", plain(end.0)),
                ("Y", plain(end.1)),
                ("A", plain(first.0)),
                ("B", plain(first.1)),
                ("C", plain(second.0)),
                ("D", plain(second.1)),
            ],
        ),
        Seg::Ellipse => ellipse_row(ix, w, h),
    }
}

/// One `Geometry` section from a path: `IX` `ix`, the flags it says, and its rows (at most `rows_left`, the rest of the master's [`MAX_ROWS`]). → the section.
fn path_section(ix: u32, path: (bool, &[Seg], &Flag, &Flag), (w, h): (f64, f64), of: Factor, rows_left: &mut usize) -> Section {
    let (fill, segs, no_show, no_line) = path;
    let mut section = flagged_section(ix, fill);
    if !matches!(no_show, Flag::Off) {
        put(&mut section.cells, "NoShow", no_show.cell());
    }
    if !matches!(no_line, Flag::Off) {
        put(&mut section.cells, "NoLine", no_line.cell());
    }
    for (i, seg) in segs.iter().enumerate() {
        if *rows_left == 0 {
            break;
        }
        *rows_left -= 1;
        section.rows.push(seg_row(u32::try_from(i + 1).unwrap_or(u32::MAX), seg, w, h, of));
    }
    section
}

/// The sections of paths in a list, `IX` 0 up, within the caps of one master.
fn path_sections(paths: &[(bool, &[Seg], &Flag, &Flag)], size: (f64, f64), of: Factor) -> Vec<Section> {
    let mut rows_left = MAX_ROWS;
    paths
        .iter()
        .take(MAX_SECTIONS)
        .enumerate()
        .map(|(n, path)| path_section(u32::try_from(n).unwrap_or(u32::MAX), *path, size, of, &mut rows_left))
        .collect()
}

/// The paths a `Paths` or `Fixed1D` outline holds, in the form [`path_sections`] takes.
fn spec_paths(paths: &'static [PathSpec]) -> Vec<(bool, &'static [Seg], &'static Flag, &'static Flag)> {
    paths.iter().map(|p| (p.fill, p.segs, &p.no_show, &p.no_line)).collect()
}

/// The `Geometry` sections of a master: `IX` 0 up, each one path, `NoFill` 0 for a path that takes the fill. A master made by code is held to [`MAX_SECTIONS`] sections and [`MAX_ROWS`] rows
/// in all (the catalogue test, [`caps_problem`], fails a master that goes past them, and a build never does).
fn geometry(spec: &MasterSpec) -> Vec<Section> {
    geometry_at(spec, (spec.width, spec.height))
}

/// [`geometry`] for a box of `size`: a master with a US and a metric size draws each at its own.
fn geometry_at(spec: &MasterSpec, size: (f64, f64)) -> Vec<Section> {
    outline_sections(&spec.outline, size, Factor::Shape)
}

/// The `Geometry` sections an outline draws in a box of `w` by `h`: a master's own, or a member's of a group master. A fixed length in one is written times the factor of the drop scale that `of`
/// says where to read: the shape's own, or the group's for a member.
fn outline_sections(outline: &Outline, (w, h): (f64, f64), of: Factor) -> Vec<Section> {
    work::geometry();
    match outline {
        Outline::Connector(_) => {
            let mut section = flagged_section(0, false);
            section.rows.push(seg_row(1, &Seg::Move(fw(0.0), fh(0.0)), w, h, of));
            section.rows.push(seg_row(2, &Seg::Line(fw(1.0), fh(0.0)), w, h, of));
            vec![section]
        }
        Outline::Ellipse => {
            // `Ellipse` is the section's only row.
            let mut section = flagged_section(0, true);
            section.rows.push(ellipse_row(1, w, h));
            vec![section]
        }
        Outline::Polygon(vertices) => {
            let mut section = flagged_section(0, true);
            // The path comes back to its first vertex: no row closes a path, the end meets the start.
            let closed = vertices.iter().chain(vertices.first());
            for (i, (fx, fy)) in closed.enumerate() {
                let kind = if i == 0 { "MoveTo" } else { "LineTo" };
                let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
                section.rows.push(row(ix, Some(kind), vec![("X", share("Width", *fx, w)), ("Y", share("Height", *fy, h))]));
            }
            vec![section]
        }
        Outline::Paths { paths, .. } | Outline::Fixed1D { paths, .. } => path_sections(&spec_paths(paths), (w, h), of),
        Outline::Code { build, .. } => {
            let built = build();
            let paths: Vec<(bool, &[Seg], &Flag, &Flag)> = built.iter().map(|p| (p.fill, p.segs.as_slice(), &p.no_show, &p.no_line)).collect();
            path_sections(&paths, (w, h), of)
        }
        // A group has no geometry of its own: its members draw (`group_master`).
        Outline::Group { .. } => Vec::new(),
        // A record has no outline in the program: its drawing is in its stencil's file.
        Outline::Record(_) => Vec::new(),
    }
}

/// How many sections and rows an outline would have, before the caps cut them.
fn outline_size(outline: &Outline) -> (usize, usize) {
    match outline {
        Outline::Connector(_) => (1, 2),
        Outline::Ellipse => (1, 1),
        Outline::Polygon(vertices) => (1, vertices.len().saturating_add(1)),
        Outline::Paths { paths, .. } | Outline::Fixed1D { paths, .. } => {
            (paths.len(), paths.iter().map(|p| p.segs.len()).fold(0, usize::saturating_add))
        }
        Outline::Code { build, .. } => {
            let built = build();
            (built.len(), built.iter().map(|p| p.segs.len()).fold(0, usize::saturating_add))
        }
        Outline::Group { .. } | Outline::Record(_) => (0, 0),
    }
}

/// How many sections, rows and connection points the master would have, before the caps cut them: `(sections, rows, points)`. **A group master's are its members' together** (and its own points).
#[cfg_attr(not(test), expect(dead_code, reason = "read by the catalogue's tests"))]
fn size_of(spec: &MasterSpec) -> (usize, usize, usize) {
    let (sections, rows) = outline_size(&spec.outline);
    match &spec.outline {
        Outline::Group { members, .. } => {
            let (member_sections, member_rows, member_points) = group_master::size_of_members(members, outline_size);
            (sections.saturating_add(member_sections), rows.saturating_add(member_rows), spec.points.len().saturating_add(member_points))
        }
        _ => (sections, rows, spec.points.len()),
    }
}

/// What is wrong with the master's size, in words: more than [`MAX_SECTIONS`] `Geometry` sections, [`MAX_ROWS`] rows or [`MAX_POINTS`] connection points. The catalogue's test calls it for
/// every master, so a master made by code that grows past what the engine reads is found by a test and not by a drawing.
#[cfg_attr(not(test), expect(dead_code, reason = "read by the catalogue's tests"))]
pub(crate) fn caps_problem(spec: &MasterSpec) -> Option<String> {
    let (sections, rows, points) = size_of(spec);
    let mut said = Vec::new();
    for (count, most, what) in [(sections, MAX_SECTIONS, "Geometry sections"), (rows, MAX_ROWS, "rows"), (points, MAX_POINTS, "connection points")] {
        if count > most {
            said.push(format!("{count} {what}, past {most}"));
        }
    }
    if let Outline::Group { members, .. } = &spec.outline
        && members.len() > group_master::MAX_MEMBERS
    {
        said.push(format!("{} members, past {}", members.len(), group_master::MAX_MEMBERS));
    }
    (!said.is_empty()).then(|| format!("{}: {}", spec.id, said.join(", ")))
}

/// The `Connection` section: a row for each point, `IX` 0 up, at most [`MAX_POINTS`].
fn connections(spec: &MasterSpec) -> Section {
    connections_at(spec, (spec.width, spec.height))
}

/// [`connections`] for a box of `size`.
fn connections_at(spec: &MasterSpec, size: (f64, f64)) -> Section {
    connection_section(spec.points, size, Factor::Shape)
}

/// The `Connection` section of `points` in a box of `w` by `h`; a fixed distance in one follows the drop scale by the factor `of` reads.
fn connection_section(points: &[Point], (w, h): (f64, f64), of: Factor) -> Section {
    let mut section = Section::new("Connection", None);
    for (i, p) in points.iter().take(MAX_POINTS).enumerate() {
        let ix = u32::try_from(i).unwrap_or(u32::MAX);
        section.rows.push(row(
            ix,
            None,
            vec![("X", p.x.cell(w, h, of)), ("Y", p.y.cell(w, h, of)), ("DirX", plain(p.dx)), ("DirY", plain(p.dy)), ("Type", plain(0.0))],
        ));
    }
    section
}

/// The one shape of a master, as a drawing of `units` gets it.
fn master_shape(spec: &MasterSpec, units: Units) -> Shape {
    let (w, h) = spec.size_in(units);
    // Linked to the root style, as the shapes of real files are, so that the look is read from it (a shape with no link reads none).
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    master_parts::frame_cells(spec, units, &mut sheet);
    master_parts::connector_cells(spec, &mut sheet);
    sheet.sections.extend(geometry_at(spec, (w, h)).into_iter().map(Arc::new));
    sheet.sections.push(Arc::new(connections_at(spec, (w, h))));
    // A group of compartments is as tall as they are, and holds what that needs; a dress says otherwise below (`group_master`).
    if let Outline::Group { members, .. } = &spec.outline {
        group_master::group_cells(members, &mut sheet);
    }
    // A position of the Organization Chart Shapes also holds its look, its Shape Data, its marker and the text that shows two of the fields. Any other master's dress does the same by data.
    #[cfg(feature = "stencil-tables")]
    let position = orgchart::is_position(spec).then(|| Arc::new(orgchart::decorate(spec, &mut sheet)));
    #[cfg(not(feature = "stencil-tables"))]
    let position: Option<Arc<diacraft_doc::Text>> = None;
    let text = match position {
        Some(text) => Some(text),
        None => spec.dress().and_then(|dress| dress::decorate(dress, &mut sheet, Factor::Shape)).map(Arc::new),
    };
    let (kind, children) = master_parts::members_of(spec);
    let mut shape = Shape {
        id: MASTER_SHAPE_ID,
        name: Some(Arc::from(spec.name)),
        name_u: Some(Arc::from(spec.name)),
        kind,
        sheet: Arc::new(sheet),
        text,
        children,
        ..Shape::new(MASTER_SHAPE_ID)
    };
    master_parts::finish_master(spec, units, &mut shape);
    shape
}

/// What a family's finisher made, cut to the caps of one master: [`MAX_SECTIONS`] `Geometry` sections, [`MAX_ROWS`] rows of them and [`MAX_POINTS`] connection points over the shape and its
/// members, and at most [`group_master::MAX_MEMBERS`] members.
fn cap_shape(shape: &mut Shape) {
    if shape.children.len() > group_master::MAX_MEMBERS {
        shape.children = shape.children.iter().take(group_master::MAX_MEMBERS).cloned().collect();
    }
    let mut room = Room { geometry: MAX_SECTIONS, geometry_rows: MAX_ROWS, points: MAX_POINTS };
    room.cut(shape);
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            room.cut(Arc::make_mut(member));
        }
    }
}

/// Whether a sheet holds a formula that has no value yet: a cell a dress or a flag gave as a formula alone.
fn has_unsettled(sheet: &Sheet) -> bool {
    let bare = |cell: &Cell| matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_)) && cell.value.is_none();
    sheet.cells.values().any(bare) || sheet.sections.iter().any(|s| s.cells.values().any(bare) || s.rows.iter().any(|r| r.cells.values().any(bare)))
}

/// Whether a shape or any member of it holds a formula that has no value yet (a group master's members do).
fn shape_has_unsettled(shape: &Shape) -> bool {
    has_unsettled(&shape.sheet) || shape.children.iter().any(|member| shape_has_unsettled(member))
}

/// A master whose cells that hold a formula and no value are worked out: the master is calculated alone, in a document of its own, so that **a cached value is what its formula gives at the
/// master's default Shape Data and size**, and a table never repeats a number a formula computes. A master that cannot be settled (the budget is spent) is returned as it was.
fn settle_values(master: Master) -> Master {
    let id = master.id;
    let mut scratch = Document::new_blank();
    if scratch.add_master(master.clone()).is_err() {
        return master;
    }
    let report =
        maths::with_same_maths(|| diacraft_calc::commit(&mut scratch, &diacraft_calc::Budget::default(), diacraft_calc::EvalOptions::default()));
    if report.budget_exhausted {
        return master;
    }
    match scratch.master(id) {
        Some(settled) => (**settled).clone(),
        None => master,
    }
}

/// The master `spec` describes, as it is written under `id` into a drawing whose page is of `units`.
fn build_master_in(spec: &MasterSpec, id: u32, units: Units) -> Master {
    // A descriptor made of the index is built from the tables of its master, which only a build with them has (the store asks no other to build one).
    #[cfg(feature = "stencil-tables")]
    if spec.record().is_some()
        && let Some(table) = catalogue::table_spec(spec.id)
    {
        return catalogue::with_tables(|| build_master_in(table, id, units));
    }
    work::master();
    let (width, height) = spec.size_in(units);
    let mut page_sheet = Sheet::default();
    // A size a source gives keeps all its digits, and so does one its scale made.
    let exact = spec.catalog().is_some_and(|c| c.sizes != Sizes::Own) || scale::rescales(spec, units);
    for (name, value) in [("PageWidth", width), ("PageHeight", height)] {
        put(&mut page_sheet.cells, name, if exact { meta::exact_length(value) } else { length(value) });
    }
    // The master's own drawing scale (`scale.rs`): the table's for a master of a stencil it holds, written after the units below so that it shows the units the table
    // gives; 1:1 for every other master, as before.
    let scaled = scale::of(spec, units).is_some();
    if !scaled {
        for name in ["PageScale", "DrawingScale"] {
            put(&mut page_sheet.cells, name, length(1.0));
        }
    }
    if spec.has_unit_sizes() && units == Units::Metric {
        meta::show_in_millimetres(&mut page_sheet);
    }
    if scaled {
        scale::put_page_scale(spec, units, &mut page_sheet);
    }
    let guid = spec.guid_for(units);
    let mut raw = diacraft_doc::RawAttrs::new();
    raw.push("BaseID", &guid);
    if spec.is_hidden() {
        raw.push("Hidden", "1");
    }
    // The `UniqueID` is made last, from what the master holds (`unique.rs`): the `BaseID` is the fixed identity and the `UniqueID` tells the master apart from every other in the first three groups.
    let mut master = Master {
        id,
        name: Some(Arc::from(spec.name)),
        name_u: Some(Arc::from(spec.name)),
        pattern_flags: Some(meta::pattern_flags_of(spec)),
        sheet: Arc::new(page_sheet),
        raw,
        ..Master::default()
    };
    let mut shape = master_shape(spec, units);
    whole_text_rows(&mut shape);
    master.shapes.push(Arc::new(shape));
    if master.shapes.iter().any(|shape| shape_has_unsettled(shape)) {
        master = settle_values(master);
    }
    master.unique_id = Some(Arc::from(unique::unique_id_of(spec, &master).as_str()));
    master
}

/// **For every master the catalogue builds** (each family builds its text rows with [`row`] and not
/// [`text_row`]): each `Character` and `Paragraph` row of `IX` 1 or more of `shape` and of every shape inside it holds every text cell of the root's table, so that a reader of the file takes
/// none of them from the styles, which hold row 0 alone. A cell a row holds is never changed, and a sheet with no such row is not copied.
fn whole_text_rows(shape: &mut Shape) {
    let lacks = |section: &Section| {
        matches!(section.name.as_str(), "Character" | "Paragraph")
            && section.rows.iter().any(|row| {
                row.ix.is_some_and(|ix| ix >= 1)
                    && diacraft_doc::root_text::row_cells(section.name.as_str()).any(|cell| !row.cells.contains_key(cell.name))
            })
    };
    if shape.sheet.sections.iter().any(|section| lacks(section)) {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|section| lacks(section)) {
            let section = Arc::make_mut(section);
            let name = section.name.as_str().to_owned();
            for row in section.rows.iter_mut().filter(|row| row.ix.is_some_and(|ix| ix >= 1)) {
                diacraft_doc::root_text::complete_row_cells(&name, &mut Arc::make_mut(row).cells);
            }
        }
    }
    for at in 0..shape.children.len() {
        if let Some(child) = shape.children.get_mut(at) {
            whole_text_rows(Arc::make_mut(child));
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/batch_tests.rs"]
mod batch_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/catalogue_tests.rs"]
mod catalogue_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/flowchart_tests.rs"]
mod flowchart_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/group_master_tests.rs"]
mod group_master_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/lazy_tests.rs"]
mod lazy_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/registry_tests.rs"]
mod registry_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/series_tests.rs"]
mod series_tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/engine/src/stencil/synthetic/synthetic.rs"]
pub mod synthetic;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/tree_tests.rs"]
mod tree_tests;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/stencil/fixtures.rs"]
pub(crate) mod fixtures;
