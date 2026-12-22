//! **A row an instance holds of its own carries the type `T` of the master's row it overrides**, in every file DiaCraft saves. An instance holds a
//! row of its own only where a cell of it differs (after a resize, the `X` or `Y` of the rows that name `Width` or `Height`, `F="Inh"` with the new
//! result as `V`); a row the model makes for the write holds the type of the master's row, and the writers write it. A program that reads a row's
//! type from the row itself (draw.io, LibreOffice Draw) takes a row with no `T` for no segment at all; the sample files always write `T` on such a
//! row.
//!
//! **The vector**: the rectangle, 1.5 by 1 inch, made 3 inches tall and saved as `.vsdx`, has rows `IX` 3 and 4 of its `Geometry` `T="LineTo"` with
//! `Y` `F="Inh"` `V="3"` (a width alone changes rows 2 and 3, and both rows 2, 3 and 4). **The sweep**: every master of the built-in stencils,
//! dropped, resized and saved, holds no row without `T` in a typed section, by every route (the model writer, the splice, `.diacraft` and `.odg`
//! saved as `.vsdx`); the file read again holds the rows the drawing held, and a save of it with no edit is the same bytes.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_container::xml::{self, El};
use diacraft_doc::{Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{find_stencil, stencils};
use serde_json::json;

use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// One test for each shipped stencil, so that nextest runs the sweep in parallel and each test stays well under the 120-second limit. The guard below holds the list to the catalogue: a stencil
/// added to the catalogue without a line here fails, and so does an id here that the catalogue does not ship.
macro_rules! sweep_per_stencil {
    ($($test:ident => $stencil:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                sweep($stencil);
            }
        )*

        /// The stencils the sweep covers: today's shipped catalogue, one line (and one test) each.
        const SWEPT_STENCILS: &[&str] = &[$($stencil),*];

        #[test]
        fn the_row_types_sweep_covers_every_shipped_stencil() {
            let listed: BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let shipped: BTreeSet<&str> = stencils().iter().map(|s| s.id).collect();
            let missing: Vec<&str> = shipped.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with no row-types sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&shipped).copied().collect();
            assert!(stale.is_empty(), "the row-types sweep names stencils the catalogue does not ship: {stale:?}");
        }
    };
}

sweep_per_stencil! {
    sweep_basic => "basic",
    sweep_flowchart => "flowchart",
    sweep_decorative => "decorative",
    sweep_arrows => "arrows",
    sweep_gane_sarson => "gane-sarson",
    sweep_cross_functional => "cross-functional",
    sweep_orgchart => "orgchart",
    sweep_uml_class => "uml-class",
    sweep_uml_usecase => "uml-usecase",
    sweep_uml_sequence => "uml-sequence",
    sweep_bpmn => "bpmn",
    sweep_c4 => "c4",
    sweep_network => "network",
    sweep_computers => "computers",
    sweep_crows_foot => "crows-foot",
    sweep_chen => "chen",
    sweep_embellishments => "embellishments",
    sweep_flowchart_misc => "flowchart-misc",
    sweep_idef0 => "idef0",
    sweep_sdl => "sdl",
    sweep_pin_marking => "pin-marking",
    sweep_process_steps => "process-steps",
    sweep_workflow_departments => "workflow-departments",
    sweep_workflow_departments_3d => "workflow-departments-3d",
    sweep_workflow_objects => "workflow-objects",
    sweep_workflow_objects_3d => "workflow-objects-3d",
    sweep_workflow_steps => "workflow-steps",
    sweep_workflow_steps_3d => "workflow-steps-3d",
    sweep_workflow_actions => "workflow-actions",
    sweep_workflow_actions_classic => "workflow-actions-classic",
    sweep_workflow_conditions => "workflow-conditions",
    sweep_workflow_conditions_classic => "workflow-conditions-classic",
    sweep_workflow_stages_steps => "workflow-stages-steps",
    sweep_workflow_terminators_classic => "workflow-terminators-classic",
    sweep_connectors => "connectors",
    sweep_callouts => "callouts",
    sweep_blocks => "blocks",
    sweep_blocks_raised => "blocks-raised",
    sweep_blocks_perspective => "blocks-perspective",
    sweep_graph_math => "graph-math",
    sweep_venn => "venn",
    sweep_uml_activity => "uml-activity",
    sweep_uml_state => "uml-state",
    sweep_uml_component => "uml-component",
    sweep_compliance => "compliance",
    sweep_epc => "epc",
    sweep_fault_tree => "fault-tree",
    sweep_cause_effect => "cause-effect",
    sweep_audit => "audit",
    sweep_it_service => "it-service",
    sweep_process_improvement => "process-improvement",
    sweep_house_of_quality => "house-of-quality",
    sweep_tqm => "tqm",
    sweep_value_stream => "value-stream",
    sweep_work_flow_diagram => "work-flow-diagram",
    sweep_drill_down => "drill-down",
    sweep_com_ole => "com-ole",
    sweep_enterprise_application => "enterprise-application",
    sweep_language_level => "language-level",
    sweep_memory_objects => "memory-objects",
    sweep_conceptual_web_site => "conceptual-web-site",
    sweep_web_site_map => "web-site-map",
    sweep_uml_deployment => "uml-deployment",
    sweep_uml_communication => "uml-communication",
    sweep_uml_database => "uml-database",
    sweep_idef1x => "idef1x",
    sweep_entity_relationship => "entity-relationship",
    sweep_object_relational => "object-relational",
    sweep_data_flow => "data-flow",
    sweep_yourdon_coad => "yourdon-coad",
    sweep_brainstorming => "brainstorming",
    sweep_legend => "legend",
    sweep_business_frameworks => "business-frameworks",
    sweep_sticky_notes => "sticky-notes",
    sweep_charting => "charting",
    sweep_marketing => "marketing",
    sweep_cycle => "cycle",
    sweep_matrix => "matrix",
    sweep_pyramid => "pyramid",
    sweep_calendar => "calendar",
    sweep_gantt => "gantt",
    sweep_pert => "pert",
    sweep_timeline => "timeline",
    sweep_network_3d => "network-3d",
    sweep_computers_3d => "computers-3d",
    sweep_network_symbols => "network-symbols",
    sweep_network_symbols_3d => "network-symbols-3d",
    sweep_network_locations => "network-locations",
    sweep_network_locations_3d => "network-locations-3d",
    sweep_servers => "servers",
    sweep_servers_3d => "servers-3d",
    sweep_detailed_network => "detailed-network",
    sweep_detailed_network_3d => "detailed-network-3d",
    sweep_rack_servers => "rack-servers",
    sweep_rack_servers_3d => "rack-servers-3d",
    sweep_rack_equipment => "rack-equipment",
    sweep_free_standing_equipment => "free-standing-equipment",
    sweep_network_room => "network-room",
    sweep_ldap => "ldap",
    sweep_space_plan_resources => "space-plan-resources",
    sweep_walls_doors_windows => "walls-doors-windows",
    sweep_walls_shell_structure => "walls-shell-structure",
    sweep_building_core => "building-core",
    sweep_electrical_telecom => "electrical-telecom",
    sweep_office_furniture => "office-furniture",
    sweep_office_accessories => "office-accessories",
    sweep_office_equipment => "office-equipment",
    sweep_cubicles => "cubicles",
    sweep_furniture => "furniture",
    sweep_appliances => "appliances",
    sweep_bath_kitchen => "bath-kitchen",
    sweep_cabinets => "cabinets",
    sweep_crime_scene_evidence => "crime-scene-evidence",
    sweep_crime_scene_indoor => "crime-scene-indoor",
    sweep_crime_scene_outdoor => "crime-scene-outdoor",
    sweep_building_core_classic => "building-core-classic",
    sweep_office_furniture_classic => "office-furniture-classic",
    sweep_office_accessories_classic => "office-accessories-classic",
    sweep_office_equipment_classic => "office-equipment-classic",
    sweep_cubicles_classic => "cubicles-classic",
    sweep_furniture_classic => "furniture-classic",
    sweep_appliances_classic => "appliances-classic",
    sweep_bath_kitchen_classic => "bath-kitchen-classic",
    sweep_cabinets_classic => "cabinets-classic",
    sweep_me_fluid_power_valve_assembly => "me-fluid-power-valve-assembly",
    sweep_me_fluid_power_equipment => "me-fluid-power-equipment",
    sweep_me_fluid_power_valves => "me-fluid-power-valves",
    sweep_me_fasteners_1 => "me-fasteners-1",
    sweep_me_fasteners_2 => "me-fasteners-2",
    sweep_me_springs_bearings => "me-springs-bearings",
    sweep_me_welding_symbols => "me-welding-symbols",
    sweep_me_gdt => "me-gdt",
    sweep_pe_equipment_general => "pe-equipment-general",
    sweep_pe_heat_exchangers => "pe-heat-exchangers",
    sweep_pe_pumps => "pe-pumps",
    sweep_pe_vessels => "pe-vessels",
    sweep_pe_instruments => "pe-instruments",
    sweep_pe_pipelines => "pe-pipelines",
    sweep_pe_valves_fittings => "pe-valves-fittings",
    sweep_pe_annotations => "pe-annotations",
    sweep_ee_fundamental_items => "ee-fundamental-items",
    sweep_ee_fundamental_items_classic => "ee-fundamental-items-classic",
    sweep_ee_semiconductors => "ee-semiconductors",
    sweep_ee_semiconductors_classic => "ee-semiconductors-classic",
    sweep_ee_switches_relays => "ee-switches-relays",
    sweep_ee_switches_relays_classic => "ee-switches-relays-classic",
    sweep_ee_transmission_paths => "ee-transmission-paths",
    sweep_ee_transmission_paths_classic => "ee-transmission-paths-classic",
    sweep_ee_qualifying_symbols => "ee-qualifying-symbols",
    sweep_ee_qualifying_symbols_classic => "ee-qualifying-symbols-classic",
    sweep_ee_ic_components => "ee-ic-components",
    sweep_ee_composite_assemblies => "ee-composite-assemblies",
    sweep_ee_analog_digital_logic => "ee-analog-digital-logic",
    sweep_ee_maintenance_symbols => "ee-maintenance-symbols",
    sweep_ee_maps_charts => "ee-maps-charts",
    sweep_ee_rotating_mechanical => "ee-rotating-mechanical",
    sweep_ee_telecom => "ee-telecom",
    sweep_ee_terminals_connectors => "ee-terminals-connectors",
    sweep_ee_transformers_windings => "ee-transformers-windings",
    sweep_ee_vhf_uhf_shf => "ee-vhf-uhf-shf",
    sweep_icons_accessibility => "icons-accessibility",
    sweep_icons_body_parts => "icons-body-parts",
    sweep_icons_bugs => "icons-bugs",
    sweep_icons_holidays => "icons-holidays",
    sweep_icons_landscape => "icons-landscape",
    sweep_icons_process => "icons-process",
    sweep_icons_games => "icons-games",
    sweep_ui_dialogs => "ui-dialogs",
    sweep_ui_toolbars => "ui-toolbars",
    sweep_ui_controls => "ui-controls",
    sweep_wireframe_web_containers => "wireframe-web-containers",
    sweep_wireframe_web_controls => "wireframe-web-controls",
    sweep_wireframe_web_media => "wireframe-web-media",
    sweep_wireframe_web_navigation => "wireframe-web-navigation",
    sweep_wireframe_web_text_and_annotations => "wireframe-web-text-and-annotations",
    sweep_wireframe_mobile_cards_and_containers => "wireframe-mobile-cards-and-containers",
    sweep_wireframe_mobile_controls => "wireframe-mobile-controls",
    sweep_wireframe_mobile_media => "wireframe-mobile-media",
    sweep_wireframe_mobile_navigation => "wireframe-mobile-navigation",
    sweep_wireframe_mobile_text_and_annotations => "wireframe-mobile-text-and-annotations",
    sweep_metro_shapes => "metro-shapes",
    sweep_irrigation => "irrigation",
    sweep_road_shapes => "road-shapes",
    sweep_parking_roads => "parking-roads",
    sweep_vehicles => "vehicles",
    sweep_site_accessories => "site-accessories",
    sweep_planting => "planting",
    sweep_garden_accessories => "garden-accessories",
    sweep_sport_fields_recreation => "sport-fields-recreation",
    sweep_points_of_interest => "points-of-interest",
    sweep_landmark_shapes => "landmark-shapes",
    sweep_recreation_shapes => "recreation-shapes",
    sweep_transportation_shapes => "transportation-shapes",
    sweep_directional_map_3d => "directional-map-3d",
    sweep_parking_roads_classic => "parking-roads-classic",
    sweep_vehicles_classic => "vehicles-classic",
    sweep_site_accessories_classic => "site-accessories-classic",
    sweep_planting_classic => "planting-classic",
    sweep_garden_accessories_classic => "garden-accessories-classic",
    sweep_sport_fields_recreation_classic => "sport-fields-recreation-classic",
    sweep_points_of_interest_classic => "points-of-interest-classic",
    sweep_hvac_ductwork => "hvac-ductwork",
    sweep_hvac_equipment => "hvac-equipment",
    sweep_registers_grills_diffusers => "registers-grills-diffusers",
    sweep_hvac_controls => "hvac-controls",
    sweep_hvac_controls_equipment => "hvac-controls-equipment",
    sweep_plumbing => "plumbing",
    sweep_pipes_1 => "pipes-1",
    sweep_pipes_2 => "pipes-2",
    sweep_valves_1 => "valves-1",
    sweep_valves_2 => "valves-2",
    sweep_shop_floor_machines => "shop-floor-machines",
    sweep_warehouse_shipping => "warehouse-shipping",
    sweep_shop_floor_storage => "shop-floor-storage",
    sweep_alarm_access_control => "alarm-access-control",
    sweep_initiation_annunciation => "initiation-annunciation",
    sweep_video_surveillance => "video-surveillance",
    sweep_data_legend => "data-legend",
    sweep_ui_cursors => "ui-cursors",
    sweep_ui_common_icons => "ui-common-icons",
    sweep_ui_web_media_icons => "ui-web-media-icons",
    sweep_wireframe_common_icons => "wireframe-common-icons",
    sweep_wireframe_web_media_icons => "wireframe-web-media-icons",
    sweep_wireframe_cursors_gestures => "wireframe-cursors-gestures",
    sweep_cloud => "cloud",
    sweep_cloud_ai => "cloud-ai",
    sweep_cloud_analytics => "cloud-analytics",
    sweep_cloud_apps_media => "cloud-apps-media",
    sweep_cloud_compute => "cloud-compute",
    sweep_cloud_containers => "cloud-containers",
    sweep_cloud_databases => "cloud-databases",
    sweep_cloud_devtools => "cloud-devtools",
    sweep_cloud_groups => "cloud-groups",
    sweep_cloud_integration => "cloud-integration",
    sweep_cloud_iot => "cloud-iot",
    sweep_cloud_management => "cloud-management",
    sweep_cloud_migration => "cloud-migration",
    sweep_cloud_networking => "cloud-networking",
    sweep_cloud_security => "cloud-security",
    sweep_cloud_specialised => "cloud-specialised",
    sweep_cloud_status => "cloud-status",
    sweep_cloud_storage => "cloud-storage",
    // The Drawing Aids stencils.
    sweep_annotations => "annotations",
    sweep_banners => "banners",
    sweep_line_patterns => "line-patterns",
    sweep_fill_patterns_scaled => "fill-patterns-scaled",
    sweep_fill_patterns_unscaled => "fill-patterns-unscaled",
    sweep_dimensioning_engineering => "dimensioning-engineering",
    sweep_drawing_tools => "drawing-tools",
    sweep_icon_sets => "icon-sets",
    sweep_symbols => "symbols",
    sweep_title_blocks => "title-blocks",
    sweep_dimensioning_architectural => "dimensioning-architectural",
    sweep_pictogram => "pictogram",
    sweep_statistical_infographic => "statistical-infographic",
    sweep_step_infographic => "step-infographic",
    sweep_todo_list => "todo-list",
    sweep_kubernetes => "kubernetes",
    sweep_residential_equipment => "residential-equipment",
    // The org chart family stencils.
    sweep_orgchart_compact => "orgchart-compact",
    sweep_orgchart_raised => "orgchart-raised",
    sweep_orgchart_round => "orgchart-round",
    sweep_orgchart_shaded => "orgchart-shaded",
    sweep_orgchart_side_bar => "orgchart-side-bar",
    sweep_orgchart_spacious => "orgchart-spacious",
    sweep_orgchart_split => "orgchart-split",
    sweep_orgchart_stack => "orgchart-stack",
    sweep_orgchart_tab => "orgchart-tab",
    sweep_orgchart_underline => "orgchart-underline",
    sweep_garden_planning => "garden-planning",
}

// ------------------------------------------------------------------------------------------------------------------------------- the file

/// The parts of a VSDX package this file reads (spelled in two pieces, as the other tests do, so that no line of the tree holds the format's directory name).
const PAGES_DIR: &str = concat!("/vi", "sio", "/pages/");
const MASTERS_DIR: &str = concat!("/vi", "sio", "/masters/");
const MASTERS_INDEX: &str = concat!("/vi", "sio", "/masters/masters.xml");
const MASTERS_RELS: &str = concat!("/vi", "sio", "/masters/_rels/masters.xml.rels");
const PAGE_1: &str = concat!("/vi", "sio", "/pages/page1.xml");

/// The sections whose rows have a type.
const TYPED: [&str; 2] = ["Geometry", "Connection"];

const HOWS: [How; 2] = [How::Size, How::Resize];

/// One row of a typed section (`Geometry` or `Connection`) as a saved part holds it.
#[derive(Clone, Debug)]
struct Saved {
    /// The part the row is in: the first page's (`PAGE_1`) or a master's.
    part: String,
    /// The `ID` of the shape the section is in.
    shape: String,
    /// How deep the shape is in its part: 0 for a shape of the page or of the master, which a top-level instance stands for by its master's one shape.
    depth: usize,
    /// The part of the master the shape is an instance of, or the shape's nearest ancestor that is.
    master: Option<String>,
    section: String,
    section_ix: Option<String>,
    ix: Option<String>,
    name: Option<String>,
    t: Option<String>,
    del: bool,
    /// The cells by name: `(V, F)`.
    cells: BTreeMap<String, (Option<String>, Option<String>)>,
}

/// How a test makes a shape taller or wider: `shape.size`, or `shape.resize` with the frame of the shape dropped at (3, 3).
#[derive(Clone, Copy, Debug)]
enum How {
    Size,
    Resize,
}

// ------------------------------------------------------------------------------------------------------------------------- the vector

/// A row of an instance's `Geometry` as `(IX, T, V of a cell, F of the cell)`.
type GeometryRow = (String, Option<String>, Option<String>, Option<String>);

// ------------------------------------------------------------------------------------------------------------------------- round trips

/// The rows a shape has after merging, by section: `(section, Geometry IX, row key, T, cells as (name, V))`.
type Effective = Vec<(&'static str, Option<u32>, RowKey, Option<String>, Vec<(String, Option<String>)>)>;

impl Saved {
    /// Where the row is, to name it in a failure.
    fn at(&self) -> String {
        format!(
            "{} shape {} {}{} row {}",
            self.part,
            self.shape,
            self.section,
            self.section_ix.as_ref().map(|i| format!(" IX {i}")).unwrap_or_default(),
            self.ix.clone().or_else(|| self.name.clone()).unwrap_or_else(|| "?".to_owned())
        )
    }

    /// The cell `name` as `(V, F)`.
    fn cell(&self, name: &str) -> (Option<&str>, Option<&str>) {
        self.cells.get(name).map_or((None, None), |(v, f)| (v.as_deref(), f.as_deref()))
    }
}

/// The part of each master of a package, by the master's `ID`.
fn master_parts(pkg: &diacraft_opc::Package) -> BTreeMap<String, String> {
    let (Some(index), Some(rels)) = (pkg.part(MASTERS_INDEX), pkg.part(MASTERS_RELS)) else {
        return BTreeMap::new();
    };
    let (index, rels) = (xml::parse(index).unwrap(), xml::parse(rels).unwrap());
    let targets: BTreeMap<&str, &str> = rels.elements().filter_map(|r| Some((r.attr("Id")?, r.attr("Target")?))).collect();
    index
        .elements()
        .filter_map(|m| {
            let target = targets.get(m.child("Rel")?.attr("r:id")?)?;
            Some((m.attr("ID")?.to_owned(), format!("{MASTERS_DIR}{target}")))
        })
        .collect()
}

fn walk(el: &El, part: &str, shape: &str, depth: usize, master: Option<&String>, masters: &BTreeMap<String, String>, out: &mut Vec<Saved>) {
    for child in el.elements() {
        if child.is("Shape") {
            let own = child.attr("Master").and_then(|m| masters.get(m));
            let below = if shape.is_empty() { 0 } else { depth + 1 };
            walk(child, part, child.attr("ID").unwrap_or("?"), below, own.or(master), masters, out);
        } else if child.is("Section") && TYPED.contains(&child.attr("N").unwrap_or("")) {
            for row in child.children_named("Row") {
                let cells = row
                    .children_named("Cell")
                    .map(|c| (c.attr("N").unwrap_or("?").to_owned(), (c.attr("V").map(str::to_owned), c.attr("F").map(str::to_owned))))
                    .collect();
                out.push(Saved {
                    part: part.to_owned(),
                    shape: shape.to_owned(),
                    depth,
                    master: master.cloned(),
                    section: child.attr("N").unwrap_or("").to_owned(),
                    section_ix: child.attr("IX").map(str::to_owned),
                    ix: row.attr("IX").map(str::to_owned),
                    name: row.attr("N").map(str::to_owned),
                    t: row.attr("T").map(str::to_owned),
                    del: row.attr("Del") == Some("1"),
                    cells,
                });
            }
        } else {
            walk(child, part, shape, depth, master, masters, out);
        }
    }
}

/// Every row of a typed section in the pages and the masters of the package `bytes`.
fn saved_rows(bytes: &[u8]) -> Vec<Saved> {
    let pkg = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let masters = master_parts(&pkg);
    let mut out = Vec::new();
    let names: Vec<String> = pkg
        .parts()
        .filter(|p| (p.starts_with(&format!("{PAGES_DIR}page")) || p.starts_with(&format!("{MASTERS_DIR}master"))) && p.ends_with(".xml"))
        .map(str::to_owned)
        .collect();
    for name in names {
        let root = xml::parse(pkg.part(&name).unwrap()).unwrap();
        walk(&root, &name, "", 0, None, &masters, &mut out);
    }
    out
}

/// The rows of a `Geometry` section that have no `T` (a row deleted here holds none): every one of them in the files of the sample-file run has one. A `Connection` row may have none, and
/// the row of an instance has none where the master's has none.
fn untyped(rows: &[Saved]) -> Vec<&Saved> {
    rows.iter().filter(|r| r.section == "Geometry" && r.t.is_none() && !r.del).collect()
}

/// The rows of the shape `id` of page 1, of the section `name`.
fn of_shape<'a>(rows: &'a [Saved], id: u32, name: &str) -> Vec<&'a Saved> {
    rows.iter().filter(|r| r.part == PAGE_1 && r.shape == id.to_string() && r.section == name).collect()
}

/// The `T` of the master's row that a row of an instance overrides: found in the part of the master by the section's `IX` and the row's key, among the rows of the master's top-level shapes, for the row of
/// a top-level shape of the page (a member of a group is made to stand for a shape of the master by `MasterShape`, which this does not follow).
fn masters_type<'a>(rows: &'a [Saved], own: &Saved) -> Option<&'a str> {
    let part = own.master.as_deref().filter(|_| own.depth == 0)?;
    rows.iter()
        .find(|m| {
            m.part == part && m.depth == 0 && m.section == own.section && m.section_ix == own.section_ix && m.ix == own.ix && m.name == own.name
        })?
        .t
        .as_deref()
}

// ------------------------------------------------------------------------------------------------------------------------- the drawing

/// A blank drawing with the master `master` dropped on it: its `ID`.
fn dropped(master: &str) -> (Session, u32) {
    let mut s = pinned();
    // A US page: a blank drawing takes the system's measurement region, and the masters' US variants are the ones these vectors give.
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 3.0, "y": 3.0})));
    (s, id)
}

/// The drawing saved as `name` (the file `dir` holds): the model writer of a new drawing, or the splice into the file it was read from when that is its name.
fn saved_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({"path": dir.path(name)}));
    dir.read(name)
}

/// Gives the shape `id`, which is `from` inches, the size `to` (a side that is `None` is left): by the command `how` says.
fn resize(s: &mut Session, how: How, id: u32, from: (f64, f64), to: (Option<f64>, Option<f64>)) {
    let (width, height) = (to.0.unwrap_or(from.0), to.1.unwrap_or(from.1));
    match how {
        How::Size => {
            let mut params = json!({"ids": [id]});
            if let Some(w) = to.0 {
                params["width"] = json!(w);
            }
            if let Some(h) = to.1 {
                params["height"] = json!(h);
            }
            run(s, "shape.size", params);
        }
        // The frame of a shape dropped at (3, 3): the pin is the centre.
        How::Resize => {
            run(s, "shape.resize", json!({"id": id, "x": 3.0 - from.0 / 2.0, "y": 3.0 - from.1 / 2.0, "width": width, "height": height}));
        }
    }
}

/// The rows of the rectangle's `Geometry` that its instance holds, as `(IX, T, V of the cell, F of the cell)` for the cell `cell`.
fn geometry_of(rows: &[Saved], id: u32, cell: &str) -> Vec<GeometryRow> {
    of_shape(rows, id, "Geometry")
        .into_iter()
        .map(|r| {
            let (v, f) = r.cell(cell);
            (r.ix.clone().unwrap_or_default(), r.t.clone(), v.map(str::to_owned), f.map(str::to_owned))
        })
        .collect()
}

fn row(ix: &str, t: &str, v: &str) -> GeometryRow {
    (ix.to_owned(), Some(t.to_owned()), Some(v.to_owned()), Some("Inh".to_owned()))
}

/// **The composed vector.** The rectangle (1.5 by 1 inch) made 3 inches tall and saved as `.vsdx`: rows `IX` 3 and 4 of the instance's `Geometry` are `LineTo` and their `Y` is `Inh` with
/// the result 3.
#[test]
fn a_rectangle_made_taller_saves_the_two_rows_it_changes_as_line_to_with_the_new_y() {
    for how in HOWS {
        let dir = Dir::new();
        let (mut s, id) = dropped("rectangle");
        resize(&mut s, how, id, (1.5, 1.0), (None, Some(3.0)));
        let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
        assert_eq!(geometry_of(&rows, id, "Y"), [row("3", "LineTo", "3"), row("4", "LineTo", "3")], "{how:?}");
    }
}

#[test]
fn a_rectangle_made_wider_saves_the_two_rows_it_changes_as_line_to_with_the_new_x() {
    for how in HOWS {
        let dir = Dir::new();
        let (mut s, id) = dropped("rectangle");
        resize(&mut s, how, id, (1.5, 1.0), (Some(4.0), None));
        let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
        assert_eq!(geometry_of(&rows, id, "X"), [row("2", "LineTo", "4"), row("3", "LineTo", "4")], "{how:?}");
    }
}

#[test]
fn a_rectangle_made_wider_and_taller_saves_the_three_rows_it_changes_as_line_to() {
    for how in HOWS {
        let dir = Dir::new();
        let (mut s, id) = dropped("rectangle");
        resize(&mut s, how, id, (1.5, 1.0), (Some(4.0), Some(3.0)));
        let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
        let held: Vec<(String, Option<String>)> = geometry_of(&rows, id, "X").into_iter().map(|(ix, t, ..)| (ix, t)).collect();
        let want: Vec<(String, Option<String>)> = ["2", "3", "4"].iter().map(|ix| ((*ix).to_owned(), Some("LineTo".to_owned()))).collect();
        assert_eq!(held, want, "{how:?}");
        assert_eq!(geometry_of(&rows, id, "Y")[1..], [row("3", "LineTo", "3"), row("4", "LineTo", "3")], "{how:?}");
    }
}

/// The connection points of the rectangle that follow the size are rows of their own, and **hold no `T` where the master's rows hold none**: a row of that section is "absent on a partial local row"
/// in the files of the sample-file run, and a viewer draws nothing from them. The row keeps its `IX`.
#[test]
fn the_connection_rows_a_resize_changes_are_left_as_the_masters_are() {
    for how in HOWS {
        let dir = Dir::new();
        let (mut s, id) = dropped("rectangle");
        resize(&mut s, how, id, (1.5, 1.0), (Some(4.0), Some(3.0)));
        let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
        let own = of_shape(&rows, id, "Connection");
        assert!(!own.is_empty(), "{how:?}: the resize changes some connection point");
        for r in own {
            assert!(r.ix.is_some(), "{how:?}: {} has no IX", r.at());
            assert_eq!(r.t.as_deref(), masters_type(&rows, r), "{how:?}: {}", r.at());
        }
    }
}

/// The Process and the Decision, whose outlines `draw.io` drew as one edge or nothing: each row of the instance holds the type of the master's row of the same `IX`.
#[test]
fn a_process_and_a_decision_made_taller_and_wider_hold_the_types_of_their_masters_rows() {
    for master in ["process", "decision"] {
        for how in HOWS {
            let dir = Dir::new();
            let (mut s, id) = dropped(master);
            let spec = diacraft_engine::stencil::find_master(master).unwrap();
            resize(&mut s, how, id, (spec.width, spec.height), (Some(spec.width * 2.0), Some(spec.height * 3.0)));
            let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
            let own: Vec<&Saved> = rows.iter().filter(|r| r.part == PAGE_1 && r.section == "Geometry" && !r.del).collect();
            assert!(!own.is_empty(), "{master} {how:?}: a resize changes the rows of the outline");
            for r in own {
                assert!(r.t.is_some(), "{master} {how:?}: {} has no T", r.at());
                assert_eq!(r.t.as_deref(), masters_type(&rows, r), "{master} {how:?}: {} is not the master's type", r.at());
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------- the sweep

/// A drawing of every master of the stencil `stencil` dropped and **not** resized, and how big each is: `(ID, spec width, spec height)`.
fn every_master_of(stencil: &str) -> (Session, Vec<(&'static str, u32, f64, f64)>) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let mut s = pinned();
    // Every master is dropped at one point, on the ones before it: the page splits no connector a shape lands on, so that each master's rows are its drop's.
    run(&mut s, "page.set_routing", json!({ "page": 1, "split": false }));
    let mut dropped = Vec::new();
    for master in spec.masters() {
        // The Pool and the Swimlane are structures made by code, no instance of a master; a pattern-only master (a garden tile) is no shape to drop.
        if master.makes_structure() || master.is_pattern_only() {
            continue;
        }
        let answer = run(&mut s, "shape.drop", json!({"master": master.id, "page": 1, "x": 3.0, "y": 3.0}));
        if !answer["master"].is_null() {
            dropped.push((master.id, id_of(&answer), master.width, master.height));
        }
    }
    (s, dropped)
}

/// Makes each shape of `dropped` wider and taller, on the axes its size locks leave free: how many it made so, and how many its locks
/// keep at their whole size, which are checked without a resize: the attempt leaves their size as it was.
fn resize_all(s: &mut Session, dropped: &[(&str, u32, f64, f64)]) -> (usize, usize) {
    let (mut resized, mut kept) = (0, 0);
    for (master, id, w, h) in dropped {
        let (width_free, height_free) = free_axes(s, *id);
        let before = size_of(s, *id);
        if !width_free && !height_free {
            let _refused = s.execute("shape.size", &json!({"ids": [id], "width": w * 1.7, "height": h * 2.3}));
            assert_eq!(size_of(s, *id), before, "{master}: its size locks keep its size");
            kept += 1;
            continue;
        }
        let mut ask = json!({"ids": [id]});
        if width_free {
            ask["width"] = json!(w * 1.7);
        }
        if height_free {
            ask["height"] = json!(h * 2.3);
        }
        if s.execute("shape.size", &ask).is_ok() {
            resized += 1;
        }
    }
    (resized, kept)
}

/// Whether every shape dropped sizes itself from its Shape Data (the Raised Bed of Garden Planning): its width and its height are both guarded, so no resize changes them and the sweep
/// has nothing of it to resize. **A list of nothing is not**: it exempts no stencil. A list with one free master is not either, so that master is still resized and checked.
fn data_sized(s: &Session, dropped: &[(&str, u32, f64, f64)]) -> bool {
    !dropped.is_empty() && dropped.iter().all(|(_, id, ..)| guarded_size(s, *id))
}

/// Whether the width and the height of the shape `id` on the first page are formulas a `GUARD` protects.
fn guarded_size(s: &Session, id: u32) -> bool {
    let Some(doc) = s.document() else { return false };
    let Some(page) = doc.pages.get(0) else { return false };
    let Some(at) = doc.find_shape(Owner::Page(page.id), id) else { return false };
    ["Width", "Height"].iter().all(|name| {
        Resolver::new(doc)
            .resolve(&SheetRef::Shape(at.clone()), &diacraft_doc::CellAddr::direct(name))
            .and_then(|found| found.formula.cell.map(diacraft_doc::Cell::is_guarded))
            .unwrap_or(false)
    })
}

/// The width and height of the shape `id` on the first page.
fn size_of(s: &Session, id: u32) -> Option<(f64, f64)> {
    let doc = s.document()?;
    let page = doc.pages.get(0)?;
    let at = doc.find_shape(Owner::Page(page.id), id)?;
    let sheet = &doc.shape(&at)?.sheet;
    let value = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    Some((value("Width")?, value("Height")?))
}

/// The axes the size locks of the shape `id` leave free: width and height, neither when its proportion is locked with one of them.
fn free_axes(s: &Session, id: u32) -> (bool, bool) {
    let Some(doc) = s.document() else { return (true, true) };
    let Some(page) = doc.pages.get(0) else { return (true, true) };
    let Some(at) = doc.find_shape(Owner::Page(page.id), id) else { return (true, true) };
    // A lock the master sets and the instance inherits counts as the instance's own.
    let locked = |name: &str| {
        Resolver::new(doc)
            .resolve(&SheetRef::Shape(at.clone()), &diacraft_doc::CellAddr::direct(name))
            .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.number())))
            .is_some_and(|v| v != 0.0)
    };
    let (width, height, aspect) = (locked("LockWidth"), locked("LockHeight"), locked("LockAspect"));
    if aspect && (width || height) { (false, false) } else { (!width, !height) }
}

/// The rows with no `T`, named, by master: what the sweep says when it fails.
fn report(rows: &[Saved], dropped: &[(&str, u32, f64, f64)]) -> String {
    let mut by_master: BTreeMap<String, usize> = BTreeMap::new();
    for r in untyped(rows) {
        let who = dropped.iter().find(|(_, id, ..)| r.part == PAGE_1 && r.shape == id.to_string()).map_or(r.part.clone(), |(m, ..)| (*m).to_owned());
        *by_master.entry(who).or_default() += 1;
    }
    format!("{} rows with no T, by master: {by_master:?}", untyped(rows).len())
}

/// **The sweep of one stencil.** Every master of the stencil, dropped, made wider and taller and saved: no row of a typed section is written without its `T`, in the file the model writer makes
/// of the drawing and in the file the resize was spliced into.
fn sweep(stencil: &str) {
    let dir = Dir::new();
    let (mut s, dropped) = every_master_of(stencil);
    assert!(!dropped.is_empty(), "{stencil}: the sweep covers the stencil: {} masters dropped", dropped.len());
    // The file the drawing is saved as first, then the resize spliced into it (a save into the file it came from).
    saved_as(&mut s, &dir, "a.vsdx");
    let (resized, kept) = resize_all(&mut s, &dropped);
    // A stencil of lines only (Pipelines) has no width and height to change: its rows are checked as dropped and saved. So are the masters whose size locks keep
    // their whole size: checked without a resize.
    let lines_only = dropped.iter().all(|(m, ..)| diacraft_engine::stencil::find_master(m).is_some_and(|spec| spec.is_connector()));
    assert!(
        resized > 0 || lines_only || data_sized(&s, &dropped) || kept > 0,
        "{stencil}: the sweep resizes the stencil: {resized} of {} masters ({kept} kept at their size by their locks)",
        dropped.len()
    );
    run(&mut s, "file.save", json!({}));
    let spliced = saved_rows(&dir.read("a.vsdx"));
    assert!(!spliced.is_empty(), "{stencil}: the file holds the rows of the stencil: {}", spliced.len());
    assert!(untyped(&spliced).is_empty(), "{stencil} spliced: {}", report(&spliced, &dropped));
    // The model writer, from the same drawing.
    let made = saved_rows(&saved_as(&mut s, &dir, "b.vsdx"));
    assert!(untyped(&made).is_empty(), "{stencil} made: {}", report(&made, &dropped));
    // And the rows of an instance have the type of the master's row they override (a member of a group master is another scope).
    let wrong: Vec<String> = made
        .iter()
        .filter(|r| r.part == PAGE_1 && !r.del)
        .filter(|r| masters_type(&made, r).is_some_and(|t| Some(t) != r.t.as_deref()))
        .map(|r| {
            let who = dropped.iter().find(|(_, id, ..)| r.shape == id.to_string()).map_or("?", |(m, ..)| *m);
            format!("{} ({who}) holds {:?}, the master's is {:?}", r.at(), r.t, masters_type(&made, r))
        })
        .collect();
    assert!(wrong.is_empty(), "{stencil}: rows that differ from their master's type: {:?}", &wrong[..wrong.len().min(8)]);
}

/// A data-sized master beside a free one is no exemption: the list is not data-sized, the free one is resized, and the guarded one is left as it is.
#[test]
fn a_data_sized_master_beside_a_free_one_is_still_resized() {
    let mut s = pinned();
    run(&mut s, "page.set_routing", json!({ "page": 1, "split": false }));
    let dropped: Vec<(&str, u32, f64, f64)> = ["garden-planning.raised-bed", "rectangle"]
        .into_iter()
        .map(|master| {
            let spec = diacraft_engine::stencil::find_master(master).unwrap();
            let answer = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 3.0, "y": 3.0}));
            (master, id_of(&answer), spec.width, spec.height)
        })
        .collect();
    let (bed, free) = (&dropped[..1], &dropped[1..]);
    assert!(data_sized(&s, bed), "the bed is sized by its data");
    assert!(!data_sized(&s, free) && !data_sized(&s, &dropped), "one free master takes the exemption away");
    assert!(!data_sized(&s, &[]), "a list of nothing is exempt from nothing");
    let (bed_before, free_before) = (size_of(&s, bed[0].1), size_of(&s, free[0].1));
    assert_eq!(resize_all(&mut s, &dropped), (1, 0), "the free one is resized");
    assert_eq!(size_of(&s, bed[0].1), bed_before, "the guarded size does not change");
    assert_ne!(size_of(&s, free[0].1), free_before, "the free size does");
}

// ------------------------------------------------------------------------------------------------------------------------- the routes

/// A drawing of a rectangle, a process and a decision, each made wider and taller.
#[expect(clippy::cast_precision_loss, reason = "the drawing's three shapes are a small index, exact in f64")]
fn drawing() -> Session {
    let mut s = pinned();
    for (i, master) in ["rectangle", "process", "decision"].into_iter().enumerate() {
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 3.0 + 3.0 * i as f64, "y": 3.0})));
        let spec = diacraft_engine::stencil::find_master(master).unwrap();
        run(&mut s, "shape.size", json!({"ids": [id], "width": spec.width * 2.0, "height": spec.height * 3.0}));
    }
    s
}

/// **The splice.** A file the drawing was saved as before the resize, read, resized and saved into: the rows the edit adds to the instances it spliced in carry their types.
#[test]
fn a_resize_spliced_into_a_file_that_was_read_saves_its_rows_with_their_type() {
    let dir = Dir::new();
    let (mut s, id) = dropped("rectangle");
    saved_as(&mut s, &dir, "a.vsdx");
    let mut read = opened(&dir.path("a.vsdx"));
    assert!(of_shape(&saved_rows(&dir.read("a.vsdx")), id, "Geometry").is_empty(), "before the edit the instance holds no row of its own");
    resize(&mut read, How::Size, id, (1.5, 1.0), (Some(4.0), Some(3.0)));
    run(&mut read, "file.save", json!({}));
    let rows = saved_rows(&dir.read("a.vsdx"));
    assert_eq!(geometry_of(&rows, id, "Y")[1..], [row("3", "LineTo", "3"), row("4", "LineTo", "3")]);
    assert!(untyped(&rows).is_empty(), "{:?}", untyped(&rows).iter().map(|r| r.at()).collect::<Vec<_>>());
}

/// **`.diacraft` saved as `.vsdx`.** The drawing is saved in DiaCraft's own format, read, and saved as a VSDX type: the model writer writes the rows the `.diacraft` held.
#[test]
fn a_diacraft_file_saved_as_vsdx_holds_the_types_of_the_rows_of_the_instances() {
    let dir = Dir::new();
    let mut s = drawing();
    saved_as(&mut s, &dir, "a.diacraft");
    let mut read = opened(&dir.path("a.diacraft"));
    let rows = saved_rows(&saved_as(&mut read, &dir, "b.vsdx"));
    assert!(rows.len() > 20, "the file holds the rows of the three shapes: {}", rows.len());
    assert!(untyped(&rows).is_empty(), "{:?}", untyped(&rows).iter().map(|r| r.at()).collect::<Vec<_>>());
    // The rows a resize of the rectangle made are in it, with their type.
    assert!(of_shape(&rows, 1, "Geometry").iter().all(|r| r.t.as_deref() == Some("LineTo") || r.t.as_deref() == Some("MoveTo")));
}

/// **`.odg` saved as `.vsdx`.** The drawing is saved as an OpenDocument drawing, read, and saved as a VSDX type: the shapes the `.odg` reader makes hold their rows with types.
#[test]
fn an_odg_file_saved_as_vsdx_holds_a_type_on_every_row() {
    let dir = Dir::new();
    let mut s = drawing();
    saved_as(&mut s, &dir, "a.odg");
    let mut read = opened(&dir.path("a.odg"));
    let rows = saved_rows(&saved_as(&mut read, &dir, "b.vsdx"));
    assert!(rows.len() > 20, "the file holds the rows of the three shapes: {}", rows.len());
    assert!(untyped(&rows).is_empty(), "{:?}", untyped(&rows).iter().map(|r| r.at()).collect::<Vec<_>>());
}

fn effective(d: &Document, page: u32, id: u32) -> Effective {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let mut out = Vec::new();
    for name in TYPED {
        for key in res.effective_sections(&sheet, name).unwrap_or_default() {
            for row in res.effective_rows(&sheet, &SectionKey::new(name, key.ix)).unwrap_or_default() {
                let cells = row
                    .cells
                    .iter()
                    .map(|(n, c)| (n.as_str().to_owned(), c.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())))
                    .collect();
                out.push((name, key.ix, row.key.clone(), row.row_type.as_deref().map(str::to_owned), cells));
            }
        }
    }
    out
}

/// The shapes of page 1 of a drawing, by `ID`.
fn ids_of(s: &Session) -> Vec<u32> {
    doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect()
}

/// **Reopened it is the same.** The file read again holds, for each shape, the rows the drawing held, with the same types and values.
#[test]
fn the_file_read_again_holds_the_rows_the_drawing_held() {
    let dir = Dir::new();
    let mut s = drawing();
    saved_as(&mut s, &dir, "a.vsdx");
    let read = opened(&dir.path("a.vsdx"));
    assert_eq!(ids_of(&s), ids_of(&read));
    for id in ids_of(&s) {
        let (before, after) = (effective(doc(&s), 1, id), effective(doc(&read), 1, id));
        assert!(!before.is_empty());
        assert!(before.iter().filter(|r| r.0 == "Geometry").all(|r| r.3.is_some()), "shape {id}: every row of the drawing's outline has a type");
        assert_eq!(before, after, "shape {id}");
    }
}

/// **An unedited save is the same bytes.** A file read and saved with no edit is not changed by the save (no row is given a type, no row is written again).
#[test]
fn a_file_read_and_saved_with_no_edit_is_the_same_bytes() {
    let dir = Dir::new();
    let mut s = drawing();
    let first = saved_as(&mut s, &dir, "a.vsdx");
    let mut read = opened(&dir.path("a.vsdx"));
    run(&mut read, "file.save", json!({}));
    assert_eq!(dir.read("a.vsdx"), first);
}

// -------------------------------------------------------------------------------------------------------------- a file whose rows have no type

/// The bytes of one part of a package.
fn part(bytes: &[u8], name: &str) -> Vec<u8> {
    diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap().part(name).unwrap_or_else(|| panic!("no part {name}")).to_vec()
}

/// A master of a box 2 by 1 inches, and an instance of it made 3 inches tall **in the older form of the file**: the rows `IX` 3 and 4 of its `Geometry` hold the new `Y` as `Inh` and no `T`. Written by hand.
fn older_file() -> Vec<u8> {
    let master = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/>"#,
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
        r#"<Row T="LineTo" IX="2"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="0"/></Row>"#,
        r#"<Row T="LineTo" IX="3"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="1" F="Height"/></Row>"#,
        r#"<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1" F="Height"/></Row>"#,
        r#"<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section></Shape>"#
    );
    let instance = concat!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3" U="IN"/><Cell N="PinY" V="3" U="IN"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="3" U="IN"/>"#,
        r#"<Section N="Geometry" IX="0"><Row IX="3"><Cell N="Y" V="3" F="Inh"/></Row><Row IX="4"><Cell N="Y" V="3" F="Inh"/></Row></Section></Shape>"#
    );
    VsdxBuilder::new().master(MasterSpec::new(1, "Box").shapes(master)).page(PageSpec::new(1, "Page-1").shapes(instance)).build()
}

/// **A row saved with no `T` is kept as it is by a save with no edit**: the page part is the bytes it was, since a row is given its type where
/// a write reaches it, and not on the way out.
#[test]
fn a_row_an_older_file_holds_with_no_type_is_kept_as_it_is_by_a_save_with_no_edit() {
    let dir = Dir::new();
    let bytes = older_file();
    let mut s = opened(&dir.write("old.vsdx", &bytes));
    run(&mut s, "file.save", json!({}));
    assert_eq!(part(&dir.read("old.vsdx"), PAGE_1), part(&bytes, PAGE_1));
    let rows = saved_rows(&dir.read("old.vsdx"));
    let own = of_shape(&rows, 1, "Geometry");
    assert_eq!(own.iter().map(|r| r.t.clone()).collect::<Vec<_>>(), [None, None], "the file's two rows have no type, as the file had them");
}

/// **A write that reaches such a row gives it its type**: the box made taller again, in a file whose rows have no `T`, saves the two rows with
/// the master's `T`.
#[test]
fn a_resize_of_a_box_an_older_file_holds_gives_its_rows_without_a_type_the_masters() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("old.vsdx", &older_file()));
    run(&mut s, "shape.size", json!({"ids": [1], "height": 4.0}));
    run(&mut s, "file.save", json!({}));
    let rows = saved_rows(&dir.read("old.vsdx"));
    assert_eq!(geometry_of(&rows, 1, "Y"), [row("3", "LineTo", "4"), row("4", "LineTo", "4")]);
    assert!(untyped(&rows).is_empty(), "{:?}", untyped(&rows).iter().map(|r| r.at()).collect::<Vec<_>>());
}

// ------------------------------------------------------------------------------------------------------------------------- the other ways a row is made

/// **A cell written by hand.** `sheet.set_cell` on a `Geometry` cell of an instance makes the row for it, and the row has the master's type: the same write as a resize's, by another way in.
#[test]
fn a_geometry_cell_written_by_sheet_set_cell_on_an_instance_is_saved_in_a_row_with_the_masters_type() {
    let dir = Dir::new();
    let (mut s, id) = dropped("rectangle");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Geometry1.Y3", "formula": "Height*2"}));
    let rows = saved_rows(&saved_as(&mut s, &dir, "a.vsdx"));
    let own: Vec<(Option<String>, Option<String>)> = of_shape(&rows, id, "Geometry").iter().map(|r| (r.ix.clone(), r.t.clone())).collect();
    assert_eq!(own, [(Some("3".to_owned()), Some("LineTo".to_owned()))], "one row, the one written, with its IX and its type");
    assert!(untyped(&rows).is_empty());
}

/// **A cell a change of master carries over.** The new master lists `Geometry1.Y3` among the cells a swap carries (`ReplaceCopyCells`): the shape holds that cell of its own, in a row it did not
/// hold, and the row has the type of the new master's.
#[test]
fn a_geometry_cell_a_change_of_master_carries_over_is_in_a_row_with_the_type_of_the_new_masters() {
    use crate::stencil::store::stencil_open::{CT_STENCIL, Dir as StencilDir, LOOK, box_cells, ids, open};
    use diacraft_testkit::package::shape_with;
    let boxed = |id: u32, name: &str, extra: &str| {
        MasterSpec::new(id, name).attrs(&ids(100 + id, 200 + id)).shapes(&shape_with(
            5,
            r#" Type="Shape""#,
            &format!("{LOOK}{extra}{}", box_cells(1.5, 1.0)),
        ))
    };
    let masters = || vec![boxed(1, "Old", ""), boxed(2, "New", r#"<Cell N="ReplaceCopyCells" V="0" F="DEPENDSON(Geometry1.Y3)"/>"#)];
    let page = shape_with(10, r#" Master="1""#, r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="2"/>"#);
    let (mut drawing, mut stencil) =
        (VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&page)), VsdxBuilder::new().document_type(CT_STENCIL));
    for m in masters() {
        drawing = drawing.master(m);
    }
    for m in masters() {
        stencil = stencil.master(m);
    }
    let dir = StencilDir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({"path": dir.write("plan.vsdx", &drawing.build())}));
    open(&mut s, &dir.write("stencil.vssx", &stencil.build()));
    let r = run(&mut s, "shape.change", json!({"ids": [10], "master": "New", "stencil": "file-1"}));
    let id = u32::try_from(r["changed"][0].as_u64().unwrap()).unwrap();
    run(&mut s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
    let rows = saved_rows(&std::fs::read(dir.path("out.vsdx")).unwrap());
    let own: Vec<(Option<String>, Option<String>)> = of_shape(&rows, id, "Geometry").iter().map(|r| (r.ix.clone(), r.t.clone())).collect();
    assert_eq!(
        own,
        [(Some("3".to_owned()), Some("LineTo".to_owned()))],
        "the carried cell is in a row of its own, with the type of the new master's row"
    );
}
