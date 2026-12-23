//! What the `.odg` model writer does with the drawings the engine makes, by class (`diacraft_odg::write_with(doc, None, ..)`). Each case is a new drawing with one construct in it, made by the engine's own commands and handed to the writer **as the model holds it** (the copy a splice save
//! flattens is not the model writer's input). The outcome of a case is one of: `written`; `written, said: <class>` (the save wrote it and a note says what a new shape held that was
//! not written); `refused: <words>`.
//!
//! The suite checks only that no case ends as a fault of the writer (a self-check, a mismatch or a panic): what is refused is the list of constructs the writer does not write yet, and it is printed by
//! the ignored `measure` test (`cargo test -p diacraft-engine --test it -- --ignored --nocapture odg_model_measure::measure`).

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, StencilSpec, find_stencil, stencils};
use diacraft_odg::{WriteError, WriteOptions, write_with};
use serde_json::json;

use crate::run;

/// One test for each shipped stencil, so that nextest runs the sweep in parallel and each test stays well under the 120-second limit. The guard below holds the list to the
/// catalogue: a stencil added to the catalogue without a line here fails, and so does an id here that the catalogue does not ship. A stencil's hidden masters are in its
/// `masters()`, so its test covers them as the one sweep did.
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
        fn the_odg_measure_sweep_covers_every_shipped_stencil() {
            let listed: BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let shipped: BTreeSet<&str> = stencils().iter().map(|s| s.id).collect();
            let missing: Vec<&str> = shipped.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with no `.odg` measure sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&shipped).copied().collect();
            assert!(stale.is_empty(), "the `.odg` measure sweep names stencils the catalogue does not ship: {stale:?}");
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
    sweep_uml_activity => "uml-activity",
    sweep_uml_state => "uml-state",
    sweep_uml_component => "uml-component",
    sweep_bpmn => "bpmn",
    sweep_c4 => "c4",
    sweep_network => "network",
    sweep_computers => "computers",
    sweep_crows_foot => "crows-foot",
    sweep_chen => "chen",
    sweep_embellishments => "embellishments",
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
    sweep_brainstorming => "brainstorming",
    sweep_legend => "legend",
    sweep_business_frameworks => "business-frameworks",
    sweep_sticky_notes => "sticky-notes",
    sweep_charting => "charting",
    sweep_marketing => "marketing",
    sweep_cycle => "cycle",
    sweep_matrix => "matrix",
    sweep_pyramid => "pyramid",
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
    sweep_calendar => "calendar",
    sweep_gantt => "gantt",
    sweep_pert => "pert",
    sweep_timeline => "timeline",
    sweep_blocks => "blocks",
    sweep_blocks_raised => "blocks-raised",
    sweep_blocks_perspective => "blocks-perspective",
    sweep_graph_math => "graph-math",
    sweep_venn => "venn",
    sweep_flowchart_misc => "flowchart-misc",
    sweep_idef0 => "idef0",
    sweep_sdl => "sdl",
    sweep_pin_marking => "pin-marking",
    sweep_process_steps => "process-steps",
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
    sweep_uml_deployment => "uml-deployment",
    sweep_uml_communication => "uml-communication",
    sweep_uml_database => "uml-database",
    sweep_idef1x => "idef1x",
    sweep_entity_relationship => "entity-relationship",
    sweep_object_relational => "object-relational",
    sweep_data_flow => "data-flow",
    sweep_yourdon_coad => "yourdon-coad",
    sweep_com_ole => "com-ole",
    sweep_enterprise_application => "enterprise-application",
    sweep_language_level => "language-level",
    sweep_memory_objects => "memory-objects",
    sweep_conceptual_web_site => "conceptual-web-site",
    sweep_web_site_map => "web-site-map",
    sweep_connectors => "connectors",
    sweep_callouts => "callouts",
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

/// A construct: a name for the table, and what makes it in a new drawing.
type Case = (&'static str, Box<dyn Fn(&mut Session)>);

/// The `ID` of the page at `place`.
fn page(s: &Session, place: usize) -> u32 {
    s.document().expect("a drawing").pages.get(place).expect("a page").id
}

fn rectangle(s: &mut Session, x: f64, y: f64) -> serde_json::Value {
    let page = page(s, 0);
    run(s, "shape.drop", json!({ "master": "legacy.rectangle", "page": page, "x": x, "y": y }))
}

/// The constructs, in the order of the table: every leaving of a stencil master is in [`cases`], not here.
#[expect(clippy::too_many_lines, reason = "table of test cases: one row per construct")]
fn construct_cases() -> Vec<Case> {
    vec![
        ("an empty drawing", Box::new(|_| {})),
        ("a rectangle", Box::new(|s| drop(rectangle(s, 4.0, 4.0)))),
        (
            "a rectangle with a fill",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.format", json!({ "ids": [r["id"]], "fill": "#123456" }));
            }),
        ),
        (
            "a rectangle with a heavy line",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.format", json!({ "ids": [r["id"]], "weight": 3.0 }));
            }),
        ),
        (
            "a rectangle with a text",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.set_text", json!({ "id": r["id"], "text": "Hello" }));
            }),
        ),
        (
            "a rectangle with a text of two lines",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.set_text", json!({ "id": r["id"], "text": "One\nTwo" }));
            }),
        ),
        (
            "a turned rectangle",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.rotate", json!({ "ids": [r["id"]], "angle": 30 }));
            }),
        ),
        (
            "a flipped rectangle",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.flip", json!({ "ids": [r["id"]], "axis": "horizontal" }));
            }),
        ),
        (
            "a resized rectangle",
            Box::new(|s| {
                let r = rectangle(s, 4.0, 4.0);
                run(s, "shape.resize", json!({ "id": r["id"], "x": 3.0, "y": 3.0, "width": 2.5, "height": 1.0 }));
            }),
        ),
        (
            "a text box",
            Box::new(|s| {
                let page = page(s, 0);
                drop(run(s, "text.box", json!({ "page": page, "x": 4.0, "y": 4.0, "text": "Hi" })));
            }),
        ),
        (
            "two rectangles and a straight connector",
            Box::new(|s| {
                let (a, b) = (rectangle(s, 3.0, 2.0), rectangle(s, 8.0, 2.0));
                run(s, "connector.add", json!({ "from": { "id": a["id"] }, "to": { "id": b["id"] } }));
            }),
        ),
        (
            "two rectangles and a curved connector",
            Box::new(|s| {
                let (a, b) = (rectangle(s, 3.0, 2.0), rectangle(s, 8.0, 4.0));
                let c = run(s, "connector.add", json!({ "from": { "id": a["id"] }, "to": { "id": b["id"] } }));
                run(s, "connector.style", json!({ "style": "curved", "ids": [c["id"]] }));
            }),
        ),
        (
            "two rectangles grouped",
            Box::new(|s| {
                let (a, b) = (rectangle(s, 3.0, 2.0), rectangle(s, 8.0, 2.0));
                run(s, "shape.group", json!({ "ids": [a["id"], b["id"]] }));
            }),
        ),
        (
            "a second page with a rectangle",
            Box::new(|s| {
                run(s, "page.add", json!({ "name": "Second" }));
                let page = page(s, 1);
                drop(run(s, "shape.drop", json!({ "master": "legacy.rectangle", "page": page, "x": 4.0, "y": 4.0 })));
            }),
        ),
        (
            "a page of another size",
            Box::new(|s| {
                run(s, "page.size", json!({ "width": 8.27, "height": 11.69 }));
                drop(rectangle(s, 4.0, 4.0));
            }),
        ),
    ]
}

/// Whether the sweep drops the master alone: not a Separator on a bare page (refused), not a report master (a report's table), not one that follows
/// another, and not a pattern-only master (a garden tile, refused as a drop).
fn is_swept(master: &MasterSpec) -> bool {
    !master.id.starts_with("xfunc.separator")
        && master.report().is_none()
        && master.built().is_none()
        && !master.is_pattern_only()
        && !diacraft_engine::schedule::seams::follows_another(master.id)
}

/// The masters of `stencil` that the sweep drops alone, in catalogue order.
fn swept_masters(stencil: &StencilSpec) -> impl Iterator<Item = &'static MasterSpec> {
    stencil.masters().iter().filter(|m| is_swept(m))
}

/// The case that drops `id` alone on a bare page.
fn master_case(id: &'static str) -> Case {
    (
        id,
        Box::new(move |s| {
            let page = page(s, 0);
            drop(run(s, "shape.drop", json!({ "master": id, "page": page, "x": 4.0, "y": 4.0 })));
        }),
    )
}

/// The constructs, and then every master of every built-in stencil.
fn cases() -> Vec<Case> {
    let mut cases = construct_cases();
    for master in diacraft_engine::stencil::all_masters().filter(|m| is_swept(m)) {
        cases.push(master_case(master.id));
    }
    cases
}

/// A new drawing with the case's construct in it.
fn drawing(case: &Case) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    (case.1)(&mut s);
    s
}

/// What the writer from nothing does with `doc`: the outcome, in words that group alike.
fn writer_outcome(doc: &Document) -> (String, Option<WriteError>) {
    match write_with(doc, None, &WriteOptions::default()) {
        Ok(written) => {
            let said: Vec<&'static str> = written.notes.iter().map(diacraft_odg::SaveNote::class).collect();
            let mut said = said;
            said.sort_unstable();
            said.dedup();
            (if said.is_empty() { "written".to_owned() } else { format!("written, said: {}", said.join(", ")) }, None)
        }
        Err(e) => (format!("refused: {}", e.to_string().chars().take(110).collect::<String>()), Some(e)),
    }
}

/// Whether `error` is a fault of the writer itself (its own check fails, or it cannot make the package), not a refusal of what it is asked to write.
fn is_fault(error: &WriteError) -> bool {
    matches!(error, WriteError::SelfCheck(_) | WriteError::Mismatch(_) | WriteError::Package(_) | WriteError::Original(_))
}

/// What the writer does with the drawing a case makes.
fn outcome(case: &Case) -> (String, Option<WriteError>) {
    writer_outcome(drawing(case).document().expect("a drawing"))
}

/// No construct ends as a fault of the writer, and the plain ones are written: the writer from nothing takes what the engine makes. The masters of the built-in stencils,
/// one dropped alone on each drawing, are held to the same law by the sweep of their stencil.
#[test]
fn no_drawing_the_engine_makes_ends_as_a_fault_of_the_model_writer() {
    let mut faults = Vec::new();
    for case in construct_cases() {
        let (outcome, error) = outcome(&case);
        if error.as_ref().is_some_and(is_fault) {
            faults.push(format!("{}: {outcome}", case.0));
        }
        if matches!(case.0, "an empty drawing" | "a rectangle" | "a rectangle with a fill") {
            assert!(outcome.starts_with("written"), "{}: {outcome}", case.0);
        }
    }
    assert!(faults.is_empty(), "faults of the writer: {faults:#?}");
}

/// The sweeps drop the masters each stencil lists as its own. They are every built-in master that the constructs are not about, so no master is left to no sweep.
#[test]
fn the_sweeps_hold_every_built_in_master() {
    let swept: BTreeSet<&str> = stencils().iter().flat_map(swept_masters).map(|m| m.id).collect();
    let all: BTreeSet<&str> = diacraft_engine::stencil::all_masters().filter(|m| is_swept(m)).map(|m| m.id).collect();
    assert!(all.len() > 50, "the masters of the built-in stencils are among the cases: {}", all.len());
    let missing: Vec<&&str> = all.difference(&swept).collect();
    assert!(missing.is_empty(), "masters no stencil sweep drops: {missing:?}");
    let extra: Vec<&&str> = swept.difference(&all).collect();
    assert!(extra.is_empty(), "masters the sweeps drop that are not built in: {extra:?}");
}

/// **What the engine does with each drawing** (the engine's own Save As `.odg`, which hands the writer the model with the engine's shapes flattened as a save into a file flattens
/// its new ones): a case is written and read again, and the file is the same picture; or it is refused in words, with nothing written. The outcome of a case is its words.
fn engine_outcome(case: &Case) -> (String, bool) {
    engine_save(drawing(case))
}

/// [`engine_outcome`] of a drawing already made.
fn engine_save(mut s: Session) -> (String, bool) {
    let dir = crate::support::native_common::Dir::new();
    match s.execute("file.save_as", &json!({ "path": dir.path("x.odg") })) {
        Err(e) => {
            // A fault of the writer, not a refusal of what it is asked to write: a panic, a comparison of the file on record, a check that the bytes read back, or a package that cannot be made.
            let words = e.to_string();
            let fault = matches!(e, diacraft_engine::EngineError::Internal { .. })
                || (matches!(e, diacraft_engine::EngineError::Failed { .. })
                    && ["does not read back", "the file on record is not the one", "the file cannot be made", "cannot be read again"]
                        .iter()
                        .any(|phrase| words.contains(phrase)));
            (format!("refused: {}", words.chars().take(110).collect::<String>()), fault)
        }
        Ok(saved) => {
            let mut file = Session::isolated();
            run(&mut file, "file.open", json!({ "path": dir.path("x.odg") }));
            let apart =
                crate::io::formats::nativefile::native_odg::pixels_apart(s.document().expect("a drawing"), file.document().expect("a drawing"));
            let first: String = saved["warnings"][0].as_str().unwrap_or("").chars().take(60).collect();
            (
                format!(
                    "written{}{}",
                    if first.is_empty() { String::new() } else { format!(", said: {first}") },
                    if apart > 0 { ", NOT the same picture" } else { "" }
                ),
                false,
            )
        }
    }
}

/// **Every drawing the engine makes, apart from a master alone, is saved as an `.odg` by the engine and reads back as the same picture**, or is refused in words with nothing
/// written: no case is refused for a reason that is a fault, and the plain ones are written.
#[test]
fn every_construct_the_engine_makes_is_saved_as_an_odg_by_the_engine_and_reads_back_as_the_same_picture() {
    let cases = construct_cases();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut apart: Vec<&str> = Vec::new();
    for case in &cases {
        let (outcome, fault) = engine_outcome(case);
        assert!(!fault, "{}: refused for a reason that is a fault: {outcome}", case.0);
        if outcome.contains("NOT the same picture") {
            apart.push(case.0);
        }
        if matches!(case.0, "an empty drawing" | "a rectangle" | "a rectangle with a fill") {
            assert!(outcome.starts_with("written"), "{}: {outcome}", case.0);
        }
        *tally.entry(outcome).or_insert(0) += 1;
    }
    assert_eq!(tally.values().sum::<usize>(), cases.len());
    assert!(apart.is_empty(), "drawings that do not read back as the picture they were: {apart:?}; tally {tally:#?}");
}

/// **The sweep of one stencil.** Every master of the stencil, dropped alone, is saved as an `.odg` by the engine and reads back as the same picture, or is refused in words
/// with nothing written: no master is refused for a reason that is a fault. The writer from nothing, handed the same drawing as the model holds it, ends in no fault either.
fn sweep(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let cases: Vec<Case> = swept_masters(spec).map(|m| master_case(m.id)).collect();
    assert!(!cases.is_empty(), "{stencil}: the sweep covers the stencil: {} masters", cases.len());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut apart: Vec<&str> = Vec::new();
    let mut faults = Vec::new();
    for case in &cases {
        let s = drawing(case);
        let (written, error) = writer_outcome(s.document().expect("a drawing"));
        if error.as_ref().is_some_and(is_fault) {
            faults.push(format!("{}: {written}", case.0));
        }
        let (outcome, fault) = engine_save(s);
        assert!(!fault, "{}: refused for a reason that is a fault: {outcome}", case.0);
        if outcome.contains("NOT the same picture") {
            apart.push(case.0);
        }
        *tally.entry(outcome).or_insert(0) += 1;
    }
    assert!(faults.is_empty(), "{stencil}: faults of the writer: {faults:#?}");
    assert_eq!(tally.values().sum::<usize>(), cases.len());
    assert!(apart.is_empty(), "{stencil}: drawings that do not read back as the picture they were: {apart:?}; tally {tally:#?}");
}

/// Writes what the engine's Save As makes of each case into the folder `DIACRAFT_LO_DIR` names (`case_NN.odg`), for the black-box check of another program's reader: an `#[ignore]`d helper
/// and no test.
#[test]
#[ignore = "writes files for a black-box check by hand: DIACRAFT_LO_DIR names the folder"]
fn write_the_engines_drawings_for_the_black_box_check() {
    let Ok(folder) = std::env::var("DIACRAFT_LO_DIR") else { return };
    for (n, case) in cases().into_iter().enumerate() {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        (case.1)(&mut s);
        run(&mut s, "file.save_as", json!({ "path": format!("{folder}/case_{n:02}.odg") }));
    }
}

/// Prints the engine's table: every case, and the count of each outcome (`cargo test -p diacraft-engine --test it -- --ignored --nocapture measure_the_engine`).
#[test]
#[ignore = "a measurement: run by hand with --nocapture"]
fn measure_the_engine() {
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for case in cases() {
        let (outcome, fault) = engine_outcome(&case);
        assert!(!fault, "{}: refused for a reason that is a fault: {outcome}", case.0);
        if !outcome.starts_with("written") || outcome.contains("NOT") {
            println!("CASE {:<45} {outcome}", case.0);
        }
        *tally.entry(outcome).or_insert(0) += 1;
        total += 1;
    }
    println!("TOTAL {total} cases");
    for (outcome, n) in &tally {
        println!("TALLY {n:>4}  {outcome}");
    }
}

/// Prints the table: every case, and the count of each outcome.
#[test]
#[ignore = "a measurement: run by hand with --nocapture"]
fn measure() {
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for case in cases() {
        let (outcome, _) = outcome(&case);
        if !case.0.contains('.') && case.0.contains(' ') {
            println!("CASE {:<45} {outcome}", case.0);
        }
        *tally.entry(outcome).or_insert(0) += 1;
        total += 1;
    }
    println!("TOTAL {total} cases");
    for (outcome, n) in &tally {
        println!("TALLY {n:>4}  {outcome}");
    }
}
