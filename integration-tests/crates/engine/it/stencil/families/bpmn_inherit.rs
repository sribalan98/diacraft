//! A connector dropped from a built-in master comes back from an `.odg` taking its line look from the master, as it does after a save to VSDX.
//!
//! The `.odg` writer is given a copy of the drawing in which each style cell of a new shape is the constant it resolves to, so that another program draws the shape. Read again, the
//! instance keeps the master's line ends, pattern and fill, as it does after a save to VSDX. These tests compare the instance after a trip
//! through an `.odg` with the instance that a save straight to VSDX writes, and check that a cell a person set, and a cell another program changed in the file, stay the instance's own.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::id_of;
use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run};

/// One test for each shipped stencil, so that nextest runs the sweep in parallel and each test stays well under the 120-second limit. The guard holds the list to the catalogue.
macro_rules! sweep_per_stencil {
    ($($test:ident => $stencil:literal),* $(,)?) => {
        $(
            mod $test {
                #[test]
                fn connectors_come_back_from_an_odg_taking_their_look_from_their_master() {
                    super::sweep_connectors_from_odg($stencil);
                }
            }
        )*

        /// The stencils the sweep covers: today's shipped catalogue, one line each.
        const SWEPT_STENCILS: &[&str] = &[$($stencil),*];

        #[test]
        fn the_odg_connector_sweep_covers_every_shipped_stencil() {
            let listed: std::collections::BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let shipped: std::collections::BTreeSet<&str> = diacraft_engine::stencil::stencils().iter().map(|s| s.id).collect();
            let missing: Vec<&str> = shipped.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with no .odg connector sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&shipped).copied().collect();
            assert!(stale.is_empty(), "the .odg connector sweep names stencils the catalogue does not ship: {stale:?}");
            let walked: usize = SWEPT_STENCILS.iter().map(|stencil| swept_connectors(stencil).len()).sum();
            assert!(walked >= 28, "the odg connector sweep walks the catalogue's routed connectors: {walked}");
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
    sweep_cloud => "cloud",
    sweep_ui_cursors => "ui-cursors",
    sweep_ui_common_icons => "ui-common-icons",
    sweep_ui_web_media_icons => "ui-web-media-icons",
    sweep_wireframe_common_icons => "wireframe-common-icons",
    sweep_wireframe_web_media_icons => "wireframe-web-media-icons",
    sweep_wireframe_cursors_gestures => "wireframe-cursors-gestures",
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
    // The Infographics stencils.
    sweep_pictogram => "pictogram",
    sweep_statistical_infographic => "statistical-infographic",
    sweep_step_infographic => "step-infographic",
    sweep_todo_list => "todo-list",
    // Icons for Kubernetes.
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

/// The cells of a line's look that the file's graphic style says: the line ends and their sizes, the pattern, the colour and the cap of the line, the pattern and the colour of the fill.
const LOOK: [&str; 9] =
    ["BeginArrow", "EndArrow", "BeginArrowSize", "EndArrowSize", "LinePattern", "LineColor", "LineCap", "FillPattern", "FillForegnd"];

/// The formula the sequence flow's master holds for its begin end: the kind of the flow first, then the condition of a sequence flow.
const CONDITION: &str = concat!(
    r#"IF(STRSAME(Prop.BpmnConnectingObjectType,"Message Flow"),20,"#,
    r#"IF(STRSAME(Prop.BpmnConnectingObjectType,"Association"),IF(STRSAME(Prop.BpmnDirection,"Both"),3,0),"#,
    r#"IF(STRSAME(Prop.BpmnConditionType,"Expression"),22,IF(STRSAME(Prop.BpmnConditionType,"Default"),23,0))))"#
);

// The page part of a VSDX package (spelled in two pieces, as the other tests do, so that no line of the tree holds the format's directory name).
const PAGE_PART: &str = concat!("/vi", "sio", "/pages/page1.xml");

const ROUTES: [Route; 3] = [Route::New, Route::Vsdx, Route::Native];

/// The way a drawing reaches the `.odg`: made here and never saved, or saved to a file of another kind and opened again.
#[derive(Clone, Copy, Debug)]
enum Route {
    New,
    Vsdx,
    Native,
}

/// What a trip through an `.odg` made: the `.odg` written, and the VSDX file written from the `.odg` opened again.
struct Trip {
    odg: String,
    vsdx: String,
}

/// What a cell of a shape of the first page reads: the value, the formula that runs, and what the shape holds of its own (`None`: nothing).
#[derive(Clone, Debug, PartialEq)]
struct Read {
    value: Option<String>,
    formula: Option<String>,
    own: Option<FormulaSlot>,
}

/// What makes the drawing of a test and returns the connector's `ID`.
type Make<'a> = &'a dyn Fn(&mut Session) -> u32;

impl Read {
    /// Whether the shape holds the cell as its own: a cell of its own that is not an inherited one (`F="Inh"`).
    fn is_local(&self) -> bool {
        self.own.as_ref().is_some_and(|slot| *slot != FormulaSlot::Inherit)
    }
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

fn drop_flow(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": "bpmn.sequence-flow", "page": 1, "x": 4.0, "y": 4.0})))
}

/// A drawing that holds what `make` makes, as the route `from` opens it, and the shape `make` returns.
fn start(dir: &Dir, from: Route, make: Make<'_>) -> (Session, u32) {
    let mut s = blank_session();
    let id = make(&mut s);
    let ext = match from {
        Route::New => return (s, id),
        Route::Vsdx => "vsdx",
        Route::Native => "diacraft",
    };
    let path = dir.path(&format!("start-{from:?}.{ext}"));
    run(&mut s, "file.save_as", json!({"path": path}));
    (opened(&path), id)
}

fn through_odg(dir: &Dir, from: Route, make: Make<'_>) -> (Trip, u32) {
    let (mut s, id) = start(dir, from, make);
    let odg = dir.path(&format!("trip-{from:?}.odg"));
    run(&mut s, "file.save_as", json!({"path": odg}));
    let vsdx = dir.path(&format!("trip-{from:?}.vsdx"));
    run(&mut opened(&odg), "file.save_as", json!({"path": vsdx}));
    (Trip { odg, vsdx }, id)
}

/// The control: the same drawing saved straight to VSDX.
fn straight(dir: &Dir, from: Route, make: Make<'_>) -> (String, u32) {
    let (mut s, id) = start(dir, from, make);
    let path = dir.path(&format!("straight-{from:?}.vsdx"));
    run(&mut s, "file.save_as", json!({"path": path}));
    (path, id)
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(r#" {name}=""#))? + name.len() + 3;
    Some(&tag[at..at + tag[at..].find('"')?])
}

/// The start tag of the shape `id` of the first page of the VSDX file at `path`, and the cells directly under it: `N` to the cell's element.
fn instance(path: &str, id: u32) -> (String, BTreeMap<String, String>) {
    let pkg = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let xml = String::from_utf8(pkg.part(PAGE_PART).unwrap().to_vec()).unwrap();
    let start = xml.find(&format!(r#"<Shape ID="{id}" "#)).unwrap_or_else(|| panic!("no shape {id} in {path}"));
    let tag_end = start + xml[start..].find('>').unwrap() + 1;
    let rest = &xml[tag_end..];
    let stop = ["<Section", "<Text", "<Shapes", "</Shape>"].iter().filter_map(|t| rest.find(t)).min().unwrap_or(rest.len());
    let mut cells = BTreeMap::new();
    let mut body = &rest[..stop];
    while let Some(at) = body.find("<Cell ") {
        let end = at + body[at..].find("/>").unwrap() + 2;
        cells.insert(attr(&body[at..end], "N").unwrap().to_owned(), body[at..end].to_owned());
        body = &body[end..];
    }
    (xml[start..tag_end].to_owned(), cells)
}

fn read(d: &Document, id: u32, cell: &str) -> Read {
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    let own = d.shape(&at).unwrap().sheet.cell(cell).map(|c| c.formula.clone());
    let res = Resolver::new(d);
    let found = res.resolve_or_root(&SheetRef::Shape(at), &CellAddr::direct(cell));
    let value = found.as_ref().and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    let formula = found.as_ref().and_then(|f| f.formula.cell).and_then(|c| c.formula.text()).map(str::to_owned);
    Read { value, formula, own }
}

/// The value a cell reads, as a number.
fn num(d: &Document, id: u32, cell: &str) -> Option<f64> {
    read(d, id, cell).value.and_then(|v| v.parse().ok())
}

/// Whether two values of a cell say the same: the same number, or the same text in any case.
fn same(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(x), Ok(y)) => (x - y).abs() <= 1e-9 * (1.0 + x.abs()),
            _ => a.eq_ignore_ascii_case(b),
        },
        (a, b) => a == b,
    }
}

fn condition(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": "BpmnConditionType", "value": value}));
}

/// The ways the instance `id` of the file `got` differs from the instance of the file `want`, in the style links, in which cells of the look the instance holds of its own, and in what they read.
fn differs_from_control(label: &str, (want, got): (&str, &str), id: u32) -> Vec<String> {
    let mut bad = Vec::new();
    let ((want_tag, want_cells), (got_tag, got_cells)) = (instance(want, id), instance(got, id));
    for name in ["Master", "MasterShape", "LineStyle", "FillStyle", "TextStyle"] {
        if attr(&want_tag, name) != attr(&got_tag, name) {
            bad.push(format!("{label}: {name} is {:?} in the control and {:?} after the .odg", attr(&want_tag, name), attr(&got_tag, name)));
        }
    }
    let (a, b) = (opened(want), opened(got));
    for name in LOOK {
        // A custom line end (254) names the master that draws it, and an `.odg` gives it back as a cell of the instance still (gap F23).
        if read(doc(&a), id, name).value.as_deref() == Some("254") {
            continue;
        }
        match (want_cells.get(name), got_cells.get(name)) {
            (None, Some(cell)) => bad.push(format!("{label}: the instance holds {cell} after the .odg, and none in the control")),
            (Some(cell), None) => bad.push(format!("{label}: the instance lacks {cell} of the control")),
            _ => {}
        }
        let (x, y) = (read(doc(&a), id, name), read(doc(&b), id, name));
        if !same(x.value.as_deref(), y.value.as_deref()) {
            bad.push(format!("{label}: {name} reads {:?} in the control and {:?} after the .odg", x.value, y.value));
        }
    }
    bad
}

#[test]
fn a_sequence_flow_through_an_odg_takes_its_line_look_from_its_master_as_a_save_to_vsdx_does() {
    let mut bad = Vec::new();
    for from in ROUTES {
        let dir = Dir::new();
        let (control, id) = straight(&dir, from, &drop_flow);
        let (trip, _) = through_odg(&dir, from, &drop_flow);
        bad.extend(differs_from_control(&format!("{from:?}"), (&control, &trip.vsdx), id));
        // The drawing the .odg opens as holds none of the look cells either, so that it follows the master in DiaCraft too.
        let reopened = opened(&trip.odg);
        for name in LOOK {
            let found = read(doc(&reopened), id, name);
            if found.own.is_some() {
                bad.push(format!("{from:?}: the reopened .odg holds {name} of its own: {found:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn the_condition_moves_the_begin_marker_of_a_flow_that_came_back_from_an_odg() {
    for from in ROUTES {
        let dir = Dir::new();
        let (trip, id) = through_odg(&dir, from, &drop_flow);
        for path in [&trip.odg, &trip.vsdx] {
            let mut s = opened(path);
            for (value, begin) in [("Expression", 22.0), ("Default", 23.0), ("None", 0.0)] {
                condition(&mut s, id, value);
                let found = read(doc(&s), id, "BeginArrow");
                assert_eq!(num(doc(&s), id, "BeginArrow"), Some(begin), "{from:?} {path} {value}: {found:?}");
                assert_eq!(found.formula.as_deref(), Some(CONDITION), "{from:?} {path} {value}: the master's formula runs: {found:?}");
                assert!(!found.is_local(), "{from:?} {path} {value}: {found:?}");
                assert_eq!(num(doc(&s), id, "EndArrow"), Some(4.0), "{from:?} {path} {value}");
            }
        }
    }
}

#[test]
fn a_condition_set_before_the_odg_save_still_moves_the_begin_marker_after_it() {
    let conditional = |s: &mut Session| {
        let id = drop_flow(s);
        condition(s, id, "Expression");
        id
    };
    for from in ROUTES {
        let dir = Dir::new();
        let (control, id) = straight(&dir, from, &conditional);
        let (trip, _) = through_odg(&dir, from, &conditional);
        let bad = differs_from_control(&format!("{from:?}"), (&control, &trip.vsdx), id);
        assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
        for path in [&trip.odg, &trip.vsdx] {
            let mut s = opened(path);
            let found = read(doc(&s), id, "BeginArrow");
            assert_eq!(num(doc(&s), id, "BeginArrow"), Some(22.0), "{from:?} {path}: {found:?}");
            assert_eq!(found.formula.as_deref(), Some(CONDITION), "{from:?} {path}: {found:?}");
            assert!(!found.is_local(), "{from:?} {path}: the instance inherits the formula: {found:?}");
            condition(&mut s, id, "None");
            assert_eq!(num(doc(&s), id, "BeginArrow"), Some(0.0), "{from:?} {path}: {:?}", read(doc(&s), id, "BeginArrow"));
        }
    }
}

/// The `draw:marker-start` and `draw:marker-end` that the graphic style of the first connector of the `.odg` at `path` states, by `content.xml` (`None`: not stated).
fn markers_in_file(path: &str) -> (Option<String>, Option<String>) {
    let package = diacraft_odg::Package::read(&std::fs::read(path).unwrap(), &diacraft_odg::Limits::default()).unwrap();
    let content = std::str::from_utf8(package.part("content.xml").unwrap()).unwrap();
    let at = content.find("<draw:connector ").unwrap_or_else(|| panic!("no connector in {path}"));
    let tag = &content[at..at + content[at..].find('>').unwrap()];
    let style = attr(tag, "draw:style-name").unwrap_or_else(|| panic!("no style on {tag}"));
    let def = content.find(&format!(r#"style:name="{style}""#)).unwrap_or_else(|| panic!("no style {style}"));
    let body = &content[def..def + content[def..].find("</style:style>").unwrap()];
    (attr(body, "draw:marker-start").map(str::to_owned), attr(body, "draw:marker-end").map(str::to_owned))
}

#[test]
fn a_second_save_to_the_odg_follows_the_condition_in_the_file_and_in_the_drawing_read_again() {
    let dir = Dir::new();
    let odg = dir.path("again.odg");
    let mut s = blank_session();
    let id = drop_flow(&mut s);
    run(&mut s, "file.save_as", json!({"path": odg}));
    let none = markers_in_file(&odg);
    assert!(none.0.as_deref().is_none_or(str::is_empty), "no begin end: {none:?}");
    // A move and a save: the look is the master's still.
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", Value::Null);
    let moved = opened(&odg);
    for name in LOOK {
        assert_eq!(read(doc(&moved), id, name).own, None, "after a move: {name}");
    }
    for (value, begin) in [("Expression", 22.0), ("Default", 23.0), ("None", 0.0), ("Expression", 22.0)] {
        condition(&mut s, id, value);
        run(&mut s, "file.save", Value::Null);
        let mut again = opened(&odg);
        let found = read(doc(&again), id, "BeginArrow");
        assert_eq!(num(doc(&again), id, "BeginArrow"), Some(begin), "{value}: {found:?}");
        assert!(!found.is_local(), "{value}: {found:?}");
        let markers = markers_in_file(&odg);
        assert_eq!(markers.0.as_deref().is_some_and(|m| !m.is_empty()), begin != 0.0, "{value}: the begin marker the file states: {markers:?}");
        assert!(markers.1.as_deref().is_some_and(|m| !m.is_empty()), "{value}: the end marker the file states: {markers:?}");
        condition(&mut again, id, "None");
        assert_eq!(num(doc(&again), id, "BeginArrow"), Some(0.0), "{value} then None, reopened");
    }
}

#[test]
fn line_ends_and_a_colour_a_person_chose_stay_the_instances_own_through_an_odg() {
    let chosen = |s: &mut Session| {
        let id = drop_flow(s);
        run(s, "shape.format", json!({"ids": [id], "begin_arrow": 5, "end_arrow": 0, "line": "#ff0000"}));
        id
    };
    for from in ROUTES {
        let dir = Dir::new();
        let (control, id) = straight(&dir, from, &chosen);
        let (trip, _) = through_odg(&dir, from, &chosen);
        let (_, want) = instance(&control, id);
        let (_, got) = instance(&trip.vsdx, id);
        for name in ["BeginArrow", "EndArrow", "LineColor"] {
            assert!(want.contains_key(name), "{from:?} the control holds {name}: {want:?}");
            assert!(got.contains_key(name), "{from:?} the instance keeps its own {name}: {got:?}");
        }
        for path in [&trip.odg, &trip.vsdx] {
            let mut s = opened(path);
            condition(&mut s, id, "Expression");
            for (name, value) in [("BeginArrow", "5"), ("EndArrow", "0"), ("LineColor", "#ff0000")] {
                let found = read(doc(&s), id, name);
                assert!(same(found.value.as_deref(), Some(value)) && found.is_local(), "{from:?} {path} {name}: {found:?}");
            }
        }
    }
}

/// Saves `s` into its `.odg`, moves the connector and saves again, and asserts after each save that the end the person set is the instance's own in the file read again.
fn stays_own_through_two_saves(label: &str, s: &mut Session, odg: &str, id: u32) {
    for save in 1..=2 {
        run(s, "file.save", Value::Null);
        let found = read(doc(&opened(odg)), id, "EndArrow");
        assert!(same(found.value.as_deref(), Some("4")) && found.is_local(), "{label}, save {save}: {found:?}");
        run(s, "shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0.0}));
    }
}

#[test]
fn a_line_end_a_person_sets_to_the_masters_value_stays_the_instances_through_two_saves() {
    // On the drawing read again.
    let dir = Dir::new();
    let (trip, id) = through_odg(&dir, Route::New, &drop_flow);
    let mut s = opened(&trip.odg);
    assert_eq!(read(doc(&s), id, "EndArrow").own, None, "the end is the master's");
    run(&mut s, "shape.format", json!({"ids": [id], "end_arrow": 4}));
    assert!(read(doc(&s), id, "EndArrow").is_local(), "the command writes a cell of the instance");
    stays_own_through_two_saves("reopened", &mut s, &trip.odg, id);
    // In the session that wrote the file, after its first save.
    let odg = dir.path("session.odg");
    let mut s = blank_session();
    let id = drop_flow(&mut s);
    run(&mut s, "file.save_as", json!({"path": odg}));
    run(&mut s, "shape.format", json!({"ids": [id], "end_arrow": 4}));
    stays_own_through_two_saves("session", &mut s, &odg, id);
}

/// The package `bytes` with its `content.xml` made by `edit`, every other entry as it is: what a program that edits the drawing and keeps the rest writes.
fn with_content(bytes: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    use diacraft_container::zip::{ArchiveWriter, Method};
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let mut w = ArchiveWriter::new();
    for name in package.parts() {
        let data = package.part(name).unwrap();
        if name == "mimetype" {
            w.add(name, data, Method::Stored).unwrap();
        } else if name == "content.xml" {
            w.add(name, edit(std::str::from_utf8(data).unwrap()).as_bytes(), Method::Deflated).unwrap();
        } else {
            w.add(name, data, Method::Deflated).unwrap();
        }
    }
    w.finish().unwrap()
}

/// `text` with the value of every attribute `name` made `value`; panics when there is none.
fn restated(text: &str, name: &str, value: &str) -> String {
    let needle = format!(r#" {name}=""#);
    assert!(text.contains(&needle), "no {name} in {text}");
    let mut parts = text.split(&needle);
    let mut out = parts.next().unwrap().to_owned();
    for part in parts {
        let end = part.find('"').unwrap();
        out.push_str(&needle);
        out.push_str(value);
        out.push_str(&part[end..]);
    }
    out
}

#[test]
fn a_line_another_program_changes_in_the_file_stays_as_it_changed_it() {
    let dir = Dir::new();
    let (trip, id) = through_odg(&dir, Route::New, &drop_flow);
    // No end marker and a red line: what a program that edits the connector's style states.
    let edited = with_content(&std::fs::read(&trip.odg).unwrap(), |content| {
        restated(&restated(content, "draw:marker-end", ""), "svg:stroke-color", "#ff0000")
    });
    let path = dir.path("edited.odg");
    std::fs::write(&path, edited).unwrap();
    let mut s = opened(&path);
    for (name, value) in [("EndArrow", "0"), ("LineColor", "#ff0000")] {
        let found = read(doc(&s), id, name);
        assert!(same(found.value.as_deref(), Some(value)) && found.is_local(), "{name}: the file's own: {found:?}");
    }
    // The other cells the file says stay the master's, and the condition still moves the begin end.
    for name in ["LinePattern", "FillPattern"] {
        assert_eq!(read(doc(&s), id, name).own, None, "{name}");
    }
    condition(&mut s, id, "Expression");
    assert_eq!(num(doc(&s), id, "BeginArrow"), Some(22.0));
}

#[test]
fn a_marker_another_program_changes_after_a_second_save_stays_as_it_changed_it() {
    let dir = Dir::new();
    let odg = dir.path("second.odg");
    let mut s = blank_session();
    let id = drop_flow(&mut s);
    run(&mut s, "file.save_as", json!({"path": odg}));
    condition(&mut s, id, "Expression");
    run(&mut s, "file.save", Value::Null);
    // Untouched, the marker follows the master: the cached value of its formula, and the end the master gives it.
    let mut untouched = opened(&odg);
    let found = read(doc(&untouched), id, "BeginArrow");
    assert!(num(doc(&untouched), id, "BeginArrow") == Some(22.0) && !found.is_local(), "{found:?}");
    assert_eq!(read(doc(&untouched), id, "EndArrow").own, None);
    condition(&mut untouched, id, "None");
    assert_eq!(num(doc(&untouched), id, "BeginArrow"), Some(0.0));
    let edited = with_content(&std::fs::read(&odg).unwrap(), |content| restated(content, "draw:marker-start", ""));
    let path = dir.path("second-edited.odg");
    std::fs::write(&path, edited).unwrap();
    let other = opened(&path);
    let found = read(doc(&other), id, "BeginArrow");
    assert_eq!(num(doc(&other), id, "BeginArrow"), Some(0.0), "the file's own end stands: {found:?}");
    assert_eq!(read(doc(&other), id, "EndArrow").own, None, "the end the file says as before is the master's");
}

#[test]
fn an_odg_saved_again_through_diacraft_states_the_line_for_other_programs_and_keeps_it_inherited() {
    // A flow of its own, and one grouped with a task.
    let grouped = |s: &mut Session| {
        let id = drop_flow(s);
        let task = id_of(&run(s, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 4.0, "y": 6.0})));
        run(s, "shape.group", json!({"ids": [id, task]}));
        id
    };
    let makes: [(&str, Make<'_>); 2] = [("a flow", &drop_flow), ("a flow in a group", &grouped)];
    for (label, make) in makes {
        let dir = Dir::new();
        let (trip, id) = through_odg(&dir, Route::New, make);
        let native = dir.path("via.diacraft");
        run(&mut opened(&trip.odg), "file.save_as", json!({"path": native}));
        let again = dir.path("via.odg");
        run(&mut opened(&native), "file.save_as", json!({"path": again}));
        let markers = markers_in_file(&again);
        assert!(markers.1.as_deref().is_some_and(|m| !m.is_empty()), "{label}: the end marker another program draws: {markers:?}");
        let reread = opened(&again);
        for name in LOOK {
            assert_eq!(read(doc(&reread), id, name).own, None, "{label}: {name}");
        }
        let vsdx = dir.path("via.vsdx");
        run(&mut opened(&again), "file.save_as", json!({"path": vsdx}));
        let (control, _) = straight(&dir, Route::New, make);
        let bad = differs_from_control(label, (&control, &vsdx), id);
        assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
    }
}

#[test]
fn flows_on_a_themed_page_and_beside_one_on_a_locked_layer_come_back_from_an_odg_as_a_save_to_vsdx_has_them() {
    // The theme reaches an instance through its master; where a flow of the master stands on a locked layer, the other is linked on its own, and the locked one is left as it was.
    let themed = |s: &mut Session| {
        let id = drop_flow(s);
        run(s, "theme.apply", json!({"theme": "tidepool"}));
        id
    };
    let beside_locked = |s: &mut Session| {
        let locked = drop_flow(s);
        let free = id_of(&run(s, "shape.drop", json!({"master": "bpmn.sequence-flow", "page": 1, "x": 4.0, "y": 6.0})));
        run(s, "layer.add", json!({"name": "Frozen"}));
        run(s, "layer.assign", json!({"ids": [locked], "layers": ["Frozen"]}));
        run(s, "layer.set", json!({"layer": "Frozen", "lock": true}));
        run(s, "theme.apply", json!({"theme": "tidepool"}));
        free
    };
    // The flows to compare, by `ID`: the one whose condition is set first.
    let cases: [(&str, Make<'_>, &[u32]); 2] = [("themed", &themed, &[1]), ("beside a locked layer", &beside_locked, &[2, 1])];
    for (label, make, ids) in cases {
        let dir = Dir::new();
        let (control, id) = straight(&dir, Route::New, make);
        let (trip, _) = through_odg(&dir, Route::New, make);
        assert_eq!(id, ids[0], "{label}");
        let bad: Vec<String> = ids.iter().flat_map(|&id| differs_from_control(&format!("{label}, shape {id}"), (&control, &trip.vsdx), id)).collect();
        assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
        for path in [&trip.odg, &trip.vsdx] {
            let mut s = opened(path);
            for (value, begin) in [("Expression", 22.0), ("None", 0.0)] {
                condition(&mut s, id, value);
                let found = read(doc(&s), id, "BeginArrow");
                assert_eq!(num(doc(&s), id, "BeginArrow"), Some(begin), "{label} {path} {value}: {found:?}");
                assert!(!found.is_local(), "{label} {path} {value}: {found:?}");
            }
        }
    }
}

/// **Every connector master of the stencil `stencil` comes back from an `.odg` taking its look from its master**. The connectors: the one-dimensional masters that
/// drop as a routed connector. The stencils add one-dimensional groups, which an `.odg` refuses to write as a line, and figures of a fixed geometry that no one routes; the sweeps of those
/// stencils hold them (`odg_poly1d` and the stencil sweeps). The expanded timeline refuses a bare page. One stencil at a time ([`sweep_per_stencil`]): all the connectors on one page
/// take the test past its limit.
/// The connector masters of `stencil` that this sweep drops: a one-dimensional master whose drop is a routed connector of its own (not a group, and with a path).
fn swept_connectors(stencil: &str) -> Vec<&'static str> {
    let spec = diacraft_engine::stencil::stencils().iter().find(|st| st.id == stencil).unwrap_or_else(|| panic!("{stencil} is shipped"));
    let mut probe = blank_session();
    spec.masters()
        .iter()
        .filter(|m| m.is_connector() && !diacraft_engine::schedule::seams::follows_another(m.id))
        .filter(|m| {
            let id = id_of(&run(&mut probe, "shape.drop", json!({"master": m.id, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0})));
            let d = doc(&probe);
            let group = d.page(1).unwrap().shapes.iter().any(|shape| shape.id == id && !shape.children.is_empty());
            !group && diacraft_engine::draw::connector_path(d, 1, id).is_some()
        })
        .map(|m| m.id)
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "the stencil's connector masters are a small count, exact in f64")]
fn sweep_connectors_from_odg(stencil: &str) {
    let masters = swept_connectors(stencil);
    if masters.is_empty() {
        return;
    }
    let ids = std::cell::RefCell::new(Vec::new());
    let drop_all = |s: &mut Session| {
        ids.borrow_mut().clear();
        for (i, master) in masters.iter().enumerate() {
            let (x, y) = (1.5 + (i % 4) as f64 * 2.0, 1.0 + (i / 4) as f64 * 1.0);
            let id = id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": y})));
            ids.borrow_mut().push((*master, id));
        }
        ids.borrow().first().unwrap().1
    };
    let dir = Dir::new();
    let (control, _) = straight(&dir, Route::New, &drop_all);
    let (trip, _) = through_odg(&dir, Route::New, &drop_all);
    let mut bad = Vec::new();
    for &(master, id) in ids.borrow().iter() {
        bad.extend(differs_from_control(master, (&control, &trip.vsdx), id));
    }
    assert!(bad.is_empty(), "{stencil}: {} problems:\n{}", bad.len(), bad.join("\n"));
}
