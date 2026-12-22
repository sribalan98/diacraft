//! Row 10's window half: the places a master brings with it when it is dropped, which the window's drop preview passes as the subject's own
//! places so that the ghost lands where `shape.drop` puts the shape. `MasterSpec::connection_offsets`, `snap::dropped_points` and `snap::drop_preview`: the
//! shape a drop would make, found by dropping on a copy of the document (U49).

use std::collections::BTreeSet;

use diacraft_engine::snap::{DropMaster, MAX_OWN_POINTS, counts, drop_preview, dropped_points, own_points, reset_counts};
use diacraft_engine::stencil::{all_masters, find_master, find_stencil, stencils};
use serde_json::json;

use crate::{blank_session, run};

/// One test for each shipped stencil, so that nextest runs the sweep in parallel and each test stays well under the 120-second limit. The guard below holds the list to the catalogue: a
/// stencil added to the catalogue without a line here fails, and so does an id here that the catalogue does not ship.
macro_rules! sweep_per_stencil {
    ($($test:ident => $stencil:literal),* $(,)?) => {
        $(
            mod $test {
                #[test]
                fn the_places_a_master_brings_are_the_places_its_drop_makes() {
                    super::sweep_drop_points($stencil);
                }
            }
        )*

        /// The stencils the sweep covers: today's shipped catalogue, one line (and one test) each.
        const SWEPT_STENCILS: &[&str] = &[$($stencil),*];

        #[test]
        fn the_snap_drop_sweep_covers_every_shipped_stencil() {
            let listed: BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let shipped: BTreeSet<&str> = stencils().iter().map(|s| s.id).collect();
            let missing: Vec<&str> = shipped.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with no snap drop points sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&shipped).copied().collect();
            assert!(stale.is_empty(), "the snap drop points sweep names stencils the catalogue does not ship: {stale:?}");
            // The sweep covers the catalogue's masters: the drop filter leaves most of them, not a handful.
            let walked = stencils()
                .iter()
                .flat_map(|s| s.masters())
                .filter(|m| {
                    !m.id.starts_with("xfunc.separator")
                        && m.id != "crows-foot.entity-with-keys"
                        && m.report().is_none()
                        && m.built().is_none()
                        && !m.is_pattern_only()
                        && !diacraft_engine::schedule::seams::follows_another(m.id)
                })
                .count();
            assert!(walked > 100, "the snap drop points sweep walks the catalogue's masters: {walked}");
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

/// Every master of `stencil`, dropped by `shape.drop` centred at (5.3, 4.1) on a page of the scale `k`, has the connection points
/// `dropped_points` said it would have: the same places, in the same order, and no more than the snap pulls, **at every scale and for every master** (U49: a group of compartments that
/// follow their text, beyond the range of eight of the page's scale, is not let off the height, because the places are worked out from the drop on a copy of
/// the document, which is the shape the command makes). The preview says the box of the drop too, in paper inches, as the command answers it, and moved to another place it is the preview made there.
fn sweep_drop_points(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    // 100 is beyond the range of eight of the masters' own scale: the shape keeps the master's size on paper, and its places with it.
    for k in [1.0, 2.0, 100.0] {
        let mut s = blank_session();
        if k != 1.0 {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": k}));
        }
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let scale = diacraft_engine::draw::units_per_inch(s.document().unwrap(), page);
        assert!((scale - k).abs() < 1e-9, "the page is drawn at {k} to 1: {scale}");
        // A Separator on a bare page is refused, so it has no drop to compare. Crow's Foot's Entity with Keys is folded into Entity: its id drops an
        // Entity, and its hidden master only stays for the drawings that hold it.
        // A report master places no shape of its own but a report's table.
        for master in spec.masters().iter().filter(|master| {
            !master.id.starts_with("xfunc.separator")
                && master.id != "crows-foot.entity-with-keys"
                && master.report().is_none()
                && master.built().is_none()
                && !master.is_pattern_only()
                && !diacraft_engine::schedule::seams::follows_another(master.id)
        }) {
            // What the drop would make, asked before it is made: the preview drops on a copy and changes nothing.
            let before = s.document().cloned();
            let preview = drop_preview(s.document().unwrap(), page, DropMaster::Stock(master), (5.3, 4.1)).expect("a preview");
            let said = dropped_points(s.document().unwrap(), page, master, (5.3, 4.1));
            assert_eq!(s.document().cloned(), before, "{} at scale {k}: the preview changes nothing", master.name);
            let r = run(&mut s, "shape.drop", json!({"master": master.id, "page": page, "x": 5.3, "y": 4.1}));
            let id = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
            let made = own_points(s.document().unwrap(), page, &[id], (0.0, 0.0));
            assert_eq!(said.len(), made.len().min(MAX_OWN_POINTS), "{} at scale {k}: how many", master.name);
            // The box the drop answers is the box the preview has: a Pool's drop makes a structure and answers its own, so it is left out.
            if !master.makes_structure() {
                let (w, h) = (r["width"].as_f64().unwrap(), r["height"].as_f64().unwrap());
                assert!(
                    (preview.width() - w).abs() < 1e-9 && (preview.height() - h).abs() < 1e-9,
                    "{} at scale {k}: the preview is {} by {} inches, the drop {w} by {h}",
                    master.name,
                    preview.width(),
                    preview.height()
                );
            }
            // Moved to another place the preview is the one made there: the box and the places, which a window works out once for a drag and moves with the pointer.
            let there = (9.1, 2.2);
            let again = drop_preview(&before.clone().unwrap(), page, DropMaster::Stock(master), there).expect("a preview there");
            let (a, b) = (preview.rect_at(there), again.rect_at(there));
            assert!(
                (a.x0 - b.x0).abs() < 1e-9 && (a.y0 - b.y0).abs() < 1e-9 && (a.x1 - b.x1).abs() < 1e-9 && (a.y1 - b.y1).abs() < 1e-9,
                "{} at scale {k}: the box moved is the box made there",
                master.name
            );
            for (p, q) in preview.points_at(there).iter().zip(again.points_at(there)) {
                assert!(
                    (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9,
                    "{} at scale {k}: the places moved are the places made there",
                    master.name
                );
            }
            for (i, (a, b)) in said.iter().zip(&made).enumerate() {
                assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9, "{} at scale {k}, point {i}: said {a:?}, made {b:?}", master.name);
            }
            // The one drop is undone, so that the next lands on the same bare paper in a drawing that holds nothing of it: a position dropped inside another would become its report, a
            // Lane dropped over a Pool would be put into it, and a drawing that kept every shape and master would make each later drop and preview dearer with each master of the catalogue.
            run(&mut s, "edit.undo", json!({}));
            assert!(s.document().cloned() == before, "{} at scale {k}: undone, the drawing is as it was", master.name);
        }
    }
}

/// A rectangle has the middles of its four sides and its centre, from the corner of its box at its size (1.5 by 1 on a US page); a one-dimensional master has none; a master's points
/// never come out as more than the snap pulls.
#[test]
fn a_masters_places_are_the_middles_of_a_rectangles_sides_and_none_for_a_connector() {
    let rectangle = find_master("rectangle").unwrap();
    let offsets = rectangle.connection_offsets();
    assert_eq!(offsets.len(), 5);
    for want in [(0.75, 0.0), (1.5, 0.5), (0.75, 1.0), (0.0, 0.5), (0.75, 0.5)] {
        assert!(offsets.iter().any(|o| (o.0 - want.0).abs() < 1e-12 && (o.1 - want.1).abs() < 1e-12), "{want:?} in {offsets:?}");
    }
    let s = blank_session();
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    assert_eq!(dropped_points(doc, page, rectangle, (10.0, 10.0)).len(), 5);
    let flow = find_master("gane-sarson.data-flow").unwrap();
    assert!(flow.is_connector());
    assert!(flow.connection_offsets().is_empty() && dropped_points(doc, page, flow, (1.0, 1.0)).is_empty());
    // Not a number the snap can use, and a page that is not there: nothing.
    assert!(dropped_points(doc, page, rectangle, (f64::NAN, 1.0)).is_empty());
    assert!(dropped_points(doc, 99, rectangle, (1.0, 1.0)).is_empty());
}

/// What a preview costs, counted and not timed (U49): a window asks for one **for a drag**, so what it costs is one drop on a copy of the document. Each is counted
/// (`snap::counts().drops`); the places and the box moved to another place make none; a master whose drop is a structure made by code (BPMN's Pool) and a page that is not there make none;
/// and the calculation it makes (the cells the drop writes and what reads them) is the same on a page of 800 shapes as on a blank one: the copy of the document costs a few reference counts and
/// the drop's own recalculation does not grow with the page.
#[test]
fn a_preview_is_one_drop_on_a_copy_and_costs_no_more_on_a_crowded_page() {
    let s = blank_session();
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let class = find_master("uml-class.class").unwrap();
    reset_counts();
    let preview = drop_preview(doc, page, DropMaster::Stock(class), (5.3, 4.1)).expect("a preview");
    assert_eq!(counts().drops, 1);
    let _ = (preview.points_at((1.0, 1.0)), preview.rect_at((1.0, 1.0)), preview.width(), preview.height());
    assert_eq!(counts().drops, 1, "moving a preview drops nothing");
    assert!(
        drop_preview(doc, 99, DropMaster::Stock(class), (5.3, 4.1)).is_none()
            && drop_preview(doc, page, DropMaster::Stock(class), (f64::NAN, 4.1)).is_none()
    );
    assert_eq!(counts().drops, 1, "a place or a page that is not there makes no drop");
    let pool = all_masters().find(|m| m.id == "bpmn.pool").expect("a master whose drop makes a structure");
    assert!(drop_preview(doc, page, DropMaster::Stock(pool), (5.3, 4.1)).is_some());
    assert_eq!(counts().drops, 1, "a structure made by code has no shape to drop on a copy");

    // The recalculation of a preview of a group at 100 to 1 (it writes `DropOnPageScale`, `Width` and `Height`): the same on a blank page and a page of 500 shapes and 300 connectors.
    let steps = |s: &mut diacraft_engine::Session| {
        run(s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 100.0}));
        diacraft_calc::work::reset();
        drop_preview(s.document().unwrap(), 1, DropMaster::Stock(class), (5.3, 4.1)).expect("a preview");
        (diacraft_calc::work::commits(), diacraft_calc::work::steps())
    };
    let blank = steps(&mut blank_session());
    let crowded = steps(&mut crate::draw::shapes::edit_cost::big_page());
    assert!(blank.0 >= 1 && blank.1 > 0, "the drop beyond the range works its cells out: {blank:?}");
    // The same commits, and the steps differ by a few (3), which a cost that grew with the page's 800 shapes could not be: the calculation of a commit looks
    // at what the document's other pages and masters name, a constant of what the document holds beside the drop's own cells. It is a constant
    // for each commit, so the bound is per commit: the preview of a classifier makes more commits (its items are dropped on the copy).
    assert_eq!(crowded.0, blank.0, "commits of a preview on a crowded page and a blank one");
    assert!(crowded.1.abs_diff(blank.1) <= 4 * blank.0, "steps of a preview on a crowded page and a blank one: {crowded:?} and {blank:?}");
}

// ---------------------------------------------------------------------------------------------------------------- the master of a stencil file

/// A stencil of the masters "Offset" (2 by 1, one connection point 0.3 of the width and 0.9 of the height from its lower left corner: where no corner and no middle of its
/// box is), "Process" and "Decision" (the stencil tests' own: points at the middles of the sides).
fn stencil_with_an_off_place_point() -> Vec<u8> {
    use crate::stencil::store::stencil_open::{CT_STENCIL, LOOK, box_cells, decision_master, ids, process_master};
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
    let point = r#"<Section N="Connection"><Row IX="0"><Cell N="X" V="0.6" F="Width*0.3"/><Cell N="Y" V="0.9" F="Height*0.9"/><Cell N="DirX" V="0"/><Cell N="DirY" V="1"/></Row></Section>"#;
    // The shape's box cells carry four points of their own; the master here keeps the geometry and the sizes, and has the one point.
    let cells = box_cells(2.0, 1.0);
    let cells = cells.split("<Section N=\"Connection\">").next().unwrap_or_default().to_owned();
    let offset = MasterSpec::new(7, "Offset").attrs(&ids(107, 207)).shapes(&shape(5, &format!("{LOOK}{cells}{point}")));
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(offset)
        .master(process_master())
        .master(decision_master())
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

/// The places a master of a stencil file is said to bring (`dropped_points_of_file`) are the places its drop makes, in the same order and to the bit, at page scales 1 and 2, for
/// a master whose point lies off every place of its box and for masters with the four middles; the accessor changes nothing (it reads a document, and drops on a copy of it).
#[test]
fn the_places_a_file_master_is_said_to_bring_are_the_places_its_drop_makes() {
    use crate::stencil::store::stencil_open::Dir;
    use diacraft_engine::snap::dropped_points_of_file;
    let dir = Dir::new();
    let path = dir.write("Offset.vssx", &stencil_with_an_off_place_point());
    // At 100 the masters' own scale is beyond the range of eight of the page's: the shape is the master's times the ratio, which is `k`.
    for k in [1.0, 2.0, 100.0] {
        let ratio = if k > 8.0 { k } else { 1.0 };
        let mut s = blank_session();
        if k != 1.0 {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": k}));
        }
        let opened = run(&mut s, "stencil.open", json!({"path": path}));
        let id = opened["id"].as_str().unwrap().to_owned();
        let stencil = s.stencils().get(&id).unwrap().clone();
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        for key in ["Offset", "Process", "Decision"] {
            let before = s.document().cloned();
            let said = dropped_points_of_file(s.document().unwrap(), page, &stencil, key, (5.3, 4.1));
            assert_eq!(s.document().cloned(), before, "{key}: the accessor changes nothing");
            let r = run(&mut s, "shape.drop", json!({"master": key, "stencil": id, "page": page, "x": 5.3, "y": 4.1}));
            let made = own_points(s.document().unwrap(), page, &[u32::try_from(r["id"].as_u64().unwrap()).unwrap()], (0.0, 0.0));
            assert!(!said.is_empty(), "{key} at scale {k}: it has points");
            assert_eq!(said, made, "{key} at scale {k}: the same places in the same order, to the bit");
        }
        // The first master's one point is where its formulas put it, on the page, and is no corner and no middle of its box.
        let said = dropped_points_of_file(s.document().unwrap(), page, &stencil, "Offset", (5.3, 4.1));
        assert_eq!(said.len(), 1);
        let (w, h) = (2.0 * ratio / k, 1.0 * ratio / k);
        let want = (5.3 - w / 2.0 + 0.6 * ratio / k, 4.1 - h / 2.0 + 0.9 * ratio / k);
        assert!((said[0].0 - want.0).abs() < 1e-9 && (said[0].1 - want.1).abs() < 1e-9, "scale {k}: {:?} against {want:?}", said[0]);
        // A master that is not there, a page that is not, a place that is not a number: none.
        assert!(dropped_points_of_file(s.document().unwrap(), page, &stencil, "Nothing like it", (5.3, 4.1)).is_empty());
        assert!(dropped_points_of_file(s.document().unwrap(), 99, &stencil, "Offset", (5.3, 4.1)).is_empty());
        assert!(dropped_points_of_file(s.document().unwrap(), page, &stencil, "Offset", (f64::NAN, 4.1)).is_empty());
    }
}

/// A file master dropped near a target's connection point lands where the preview the window makes puts it: its box at the master's size, its own place from the accessor, and
/// the snap's pull; the point that pulls is the one off every place of the master's box, which a preview with no accessor would not have pulled.
#[test]
fn a_file_master_previews_where_it_drops_by_a_point_off_the_places_of_its_box() {
    use crate::stencil::store::stencil_open::Dir;
    use diacraft_engine::snap::{Extras, Query, Rect, SnapPage, SnapSettings, Subject, Use, box_of, dropped_points_of_file, snap_ext};
    let dir = Dir::new();
    let path = dir.write("Offset.vssx", &stencil_with_an_off_place_point());
    for k in [1.0, 2.0, 0.5] {
        let mut s = blank_session();
        if k != 1.0 {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": k}));
        }
        run(&mut s, "snap.set", json!({"grid": false, "ruler": false}));
        let id = run(&mut s, "stencil.open", json!({"path": path}))["id"].as_str().unwrap().to_owned();
        let stencil = s.stencils().get(&id).unwrap().clone();
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        // The target: a stock rectangle, whose leftmost connection point is the middle of its left side.
        let t = run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": page, "x": 8.0, "y": 4.0}));
        let tid = u32::try_from(t["id"].as_u64().unwrap()).unwrap();
        let target_point =
            own_points(s.document().unwrap(), page, &[tid], (0.0, 0.0)).into_iter().fold((f64::INFINITY, 0.0), |a, p| if p.0 < a.0 { p } else { a });
        // The master's point is 0.6 right of and 0.9 above its lower left corner (drawing inches), and its box's middle is 1.0 and 0.5 from that corner.
        let (w, h) = (2.0 / k, 1.0 / k);
        let off = ((0.6 - 1.0) / k, (0.9 - 0.5) / k);
        let centre = (target_point.0 - off.0 + 0.03, target_point.1 - off.1 - 0.02);
        let centre = ((centre.0 * 1e6).round() / 1e6, (centre.1 * 1e6).round() / 1e6);
        let doc = s.document().unwrap();
        let read = SnapPage::read(doc, page).unwrap();
        let rect = Rect { x0: centre.0 - w / 2.0, y0: centre.1 - h / 2.0, x1: centre.0 + w / 2.0, y1: centre.1 + h / 2.0 };
        let own = dropped_points_of_file(doc, page, &stencil, "Offset", centre);
        let query = Query { subject: Subject::Box(rect), using: Use::Place, moving: &[], zoom: 96.0, own_points: &own };
        let view = Some([0.0, 0.0, 20.0, 20.0]);
        let with = snap_ext(doc, &read, &SnapSettings::of(doc), &query, Extras { view, ..Extras::default() });
        let query = Query { own_points: &[], ..query };
        let without = snap_ext(doc, &read, &SnapSettings::of(doc), &query, Extras { view, ..Extras::default() });
        assert!(
            (with.dx.hypot(with.dy) - 0.036).abs() < 0.01,
            "scale {k}: the point is pulled to the target's, by about the 0.036 it is off: {:?} {:?}",
            (with.dx, with.dy),
            with.hits
        );
        assert!((without.dx, without.dy) != (with.dx, with.dy), "scale {k}: a preview with no places of its own would show another place");
        let ghost = (centre.0 + with.dx, centre.1 + with.dy);
        let snap = json!({"zoom": 96.0, "view": [0.0, 0.0, 20.0, 20.0]});
        let r = run(&mut s, "shape.drop", json!({"master": "Offset", "stencil": id, "page": page, "x": centre.0, "y": centre.1, "snap": snap}));
        let made = box_of(s.document().unwrap(), page, &[u32::try_from(r["id"].as_u64().unwrap()).unwrap()]).unwrap();
        let middle = ((made.x0 + made.x1) / 2.0, (made.y0 + made.y1) / 2.0);
        assert!((middle.0 - ghost.0).abs() < 1e-9 && (middle.1 - ghost.1).abs() < 1e-9, "scale {k}: the drop is the ghost: {middle:?} {ghost:?}");
    }
}

/// A timing for the report and not a check (a time moves with the load on the machine: the counted test above is the check): what one preview takes (the least of five) for each master of the built-in stencils,
/// on a page at 100 to 1 that is blank, holds 1,000 shapes, holds 5,000, and (with the page blank) in a drawing that holds every master of the built-in stencils. Run with `cargo test -p diacraft-engine --test it what_a_preview_takes -- --ignored --nocapture`.
#[test]
#[ignore = "a timing for the report, not a check"]
fn what_a_preview_takes_on_pages_of_different_sizes() {
    use std::time::Instant;
    let rectangle = find_master("rectangle").unwrap();
    for (shapes, every_master) in [(0_u32, false), (1_000, false), (5_000, false), (0, true)] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 100.0}));
        s.edit("build", |doc| {
            for i in 0..shapes {
                let (x, y) = (1.0 + f64::from(i % 100) * 0.8, 1.0 + f64::from(i / 100) * 0.5);
                diacraft_engine::draw::drop_shape(doc, 1, rectangle, x, y)
                    .map_err(|p| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: p.message })?;
            }
            // Every master of the built-in stencils is in the drawing once, and the shapes are taken off the page again: what is left is a drawing that holds them all.
            if every_master {
                for spec in all_masters().filter(|m| !m.makes_structure() && !m.is_pattern_only()) {
                    diacraft_engine::draw::drop_shape(doc, 1, spec, 5.0, 5.0)
                        .map_err(|p| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: p.message })?;
                }
                let ids: Vec<u32> = doc.page(1).map(|p| p.shapes.iter().map(|shape| shape.id).collect()).unwrap_or_default();
                diacraft_engine::draw::delete_shapes(doc, 1, &ids)
                    .map_err(|p| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: p.message })?;
            }
            Ok(())
        })
        .unwrap();
        let doc = s.document().unwrap();
        let mut times: Vec<(std::time::Duration, &str)> = Vec::new();
        for spec in all_masters().filter(|m| !m.makes_structure() && !m.is_pattern_only()) {
            // The least of five, so that another process's burst on a loaded machine is not what is reported.
            let took = (0..5)
                .map(|_| {
                    let from = Instant::now();
                    let preview = drop_preview(doc, 1, DropMaster::Stock(spec), (5.3, 4.1));
                    assert!(preview.is_some(), "{}", spec.name);
                    from.elapsed()
                })
                .min()
                .unwrap_or_default();
            times.push((took, spec.id));
        }
        times.sort();
        let (median, worst) = (times[times.len() / 2], times[times.len() - 1]);
        let class = times.iter().find(|t| t.1 == "uml-class.class").unwrap();
        eprintln!(
            "{shapes} shapes, {} masters in the drawing: {} previews, median {:?}, slowest {:?} ({}), uml-class.class {:?}",
            doc.masters.len(),
            times.len(),
            median.0,
            worst.0,
            worst.1,
            class.0
        );
    }
}
