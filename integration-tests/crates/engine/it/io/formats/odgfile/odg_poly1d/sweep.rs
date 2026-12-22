use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, StencilSpec, find_stencil};
use serde_json::json;

use super::{
    OUTLINED_AS_PATH, POLYLINE_MASTERS, REFUSED_GLUED, assert_draws_its_arcs_and_areas, assert_glued_figure_is_a_line_connector, dropped,
    glued_line_figure_reads_back, reopened,
};
use crate::io::formats::odgfile::odg_limits::{LINE_GROUP, LINE_GROUPS, assert_refused_without_loss};
use crate::stencil::families::stencils2_support::assert_reads_back_as_made;
use crate::support::odg_build::{Dir, content_of};

/// One stencil's sweep over its one-dimensional masters.
pub(super) fn sweep(name: &str) {
    let stencil = find_stencil(name).unwrap_or_else(|| panic!("no built-in stencil {name}"));
    let mut fixed: Vec<String> = Vec::new();
    let mut refused: Vec<String> = Vec::new();
    let mut straight: Vec<String> = Vec::new();
    let mut outlined: Vec<String> = Vec::new();
    sweep_masters(stencil, &mut fixed, &mut refused, &mut straight, &mut outlined);
    assert_swept(name, &mut fixed, &mut refused, &mut outlined, &mut straight);
}

/// The expanded timeline follows a timeline and refuses a bare page.
fn sweep_masters(stencil: &StencilSpec, fixed: &mut Vec<String>, refused: &mut Vec<String>, straight: &mut Vec<String>, outlined: &mut Vec<String>) {
    for master in stencil.masters().iter().filter(|m| m.is_connector() && !diacraft_engine::schedule::seams::follows_another(m.id)) {
        sweep_master(stencil, master, fixed, refused, straight, outlined);
    }
}

fn sweep_master(
    stencil: &StencilSpec,
    master: &MasterSpec,
    fixed: &mut Vec<String>,
    refused: &mut Vec<String>,
    straight: &mut Vec<String>,
    outlined: &mut Vec<String>,
) {
    // Fluid Power's Junction dot is a line of no length (`docs/gaps.md` F160): an .odg line of no length draws nothing, so it is not read back as a dot.
    if master.id == "me-fluid-power-valve-assembly.junction-dot" {
        return;
    }
    // A one-dimensional group is refused in words with nothing written and nothing lost (`odg_limits`).
    if LINE_GROUPS.contains(&master.id) {
        assert_refused_without_loss(master.id, LINE_GROUP);
        return;
    }
    let dir = Dir::new();
    let (mut s, _page, _id) = dropped(stencil.id, master.id, (4.0, 3.0));
    let saved = s.execute("file.save_as", &json!({ "path": dir.path("a.odg") }));
    assert!(saved.is_ok(), "{}/{}: {saved:?}", stencil.id, master.id);
    let content = content_of(&dir.read("a.odg"));
    // The Extras links draw figures of arcs, areas and several paths, which no polyline says: here each reads back as it was made; `stencil_extras.rs` holds their glue and their
    // pictures.
    if ["connectors", "callouts"].contains(&stencil.id) {
        let again = reopened(&dir, "a.odg");
        assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &format!("{}/{} as an odg", stencil.id, master.id));
        return;
    }
    if general_line_written_as_a_line(stencil, master, &mut s, &dir, &content, straight) {
        return;
    }
    if general_line_written_as_a_path(stencil, master, &mut s, &dir, &content, outlined) {
        return;
    }
    let line_figure = line_figure_stencil(stencil);
    if master.is_fixed_1d() && line_figure {
        // A figure of arcs or a closed area is the `draw:path` it draws.
        assert!(
            content.contains("<draw:line ") || content.contains("<draw:polyline ") || content.contains("<draw:path "),
            "{}/{}: a line, a polyline or the path it draws: {content}",
            stencil.id,
            master.id
        );
    } else if master.is_fixed_1d() {
        fixed.push(master.id.to_owned());
        assert!(content.contains("<draw:polyline "), "{}/{}: a polyline: {content}", stencil.id, master.id);
        assert!(!content.contains("<draw:line ") && !content.contains("<draw:connector "), "{}/{}: {content}", stencil.id, master.id);
    } else {
        assert!(content.contains("<draw:connector "), "{}/{}: a connector: {content}", stencil.id, master.id);
        assert!(!content.contains("<draw:polyline "), "{}/{}: {content}", stencil.id, master.id);
    }
    let again = reopened(&dir, "a.odg");
    assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &format!("{}/{} as an odg", stencil.id, master.id));
    if master.is_fixed_1d() {
        // Glued between two rectangles: a connector of the type `line` glued to both, which reads back with the connections and the picture the session has.
        if line_figure {
            if !glued_line_figure_reads_back(stencil.id, master.id) {
                refused.push(master.id.to_owned());
            }
        } else {
            assert_glued_figure_is_a_line_connector(stencil.id, master.id, &format!("{}/{} glued", stencil.id, master.id), 4);
        }
    }
}

/// The General figures of arcs and areas written as a straight `draw:line`: each is held to read back as it was made, and named at the
/// end, where the test is red while another program draws a straight line for them.
fn general_line_written_as_a_line(
    stencil: &StencilSpec,
    master: &MasterSpec,
    s: &mut Session,
    dir: &Dir,
    content: &str,
    straight: &mut Vec<String>,
) -> bool {
    if master.is_fixed_1d() && stencil.folder.id == "general" && content.contains("<draw:line ") {
        let again = reopened(dir, "a.odg");
        assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &format!("{}/{} as an odg", stencil.id, master.id));
        straight.push(format!("{}/{}", stencil.id, master.id));
        return true;
    }
    false
}

/// The General figures of arcs and areas written as the path they draw.
fn general_line_written_as_a_path(
    stencil: &StencilSpec,
    master: &MasterSpec,
    s: &mut Session,
    dir: &Dir,
    content: &str,
    outlined: &mut Vec<String>,
) -> bool {
    // UML Sequence's Activation is a bar along its line: an area, written as the path it draws.
    let area = master.id == "uml-sequence.activation";
    if master.is_fixed_1d() && (stencil.folder.id == "general" || area) && content.contains("<draw:path ") {
        let what = format!("{}/{}", stencil.id, master.id);
        assert_draws_its_arcs_and_areas(s, &dir.read("a.odg"), &what);
        let again = reopened(dir, "a.odg");
        assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &format!("{what} as an odg"));
        assert_glued_figure_is_a_line_connector(stencil.id, master.id, &format!("{what} glued"), 1);
        outlined.push(what);
        return true;
    }
    false
}

/// The line figures of the core Flowchart stencils (arrows with a thickness, arcs, several lines, captioned steps) hold geometry no polyline says: other programs are given
/// a line (or the polyline some of them are), and each reads back as it was made, free and glued. The universal markup rule holds for the figures that are polylines.
/// So do the Business Process lines (causes, process-chart lines, value stream arrows) and the system and website lines
/// (bends, hops, brackets, couples, curves).
/// The Charting Shapes' lines (a pie slice's wedge, a scale's ticks, the word balloons and callouts) are figures of the same kind.
/// The Schedule stencils' lines (a link with its arrowhead, leaders, bends, timelines of several forms) are such figures too, and so are
/// Rack Equipment's; the Building Plan's walls, panels, wires, dimension lines and fences are figures drawn along their line too.
/// The electrical lines (paths, buses, marks, plugs and contacts) too.
/// The wireframes' separators too.
/// The site plans' and the maps' roads, fences, metro lines and smart roads too.
fn line_figure_stencil(stencil: &StencilSpec) -> bool {
    [
        "arrows",
        "flowchart-misc",
        "idef0",
        "sdl",
        "process-steps",
        "cause-effect",
        "audit",
        "tqm",
        "value-stream",
        "work-flow-diagram",
        "com-ole",
        "enterprise-application",
        "language-level",
        "memory-objects",
        "conceptual-web-site",
        "web-site-map",
        "charting",
        "gantt",
        "pert",
        "timeline",
        "rack-equipment",
        // The mechanical and process engineering lines (actuators, springs, symbols on a line, trays).
        "me-fluid-power-valve-assembly",
        "me-fluid-power-equipment",
        "me-fluid-power-valves",
        "me-springs-bearings",
        "me-welding-symbols",
        "me-gdt",
        "pe-equipment-general",
        "pe-vessels",
        "ee-transmission-paths-classic",
        "ee-qualifying-symbols-classic",
        "ee-ic-components",
        "ee-telecom",
        "ee-maps-charts",
        "ee-terminals-connectors",
        // The Drawing Aids lines (leaders, section marks, dimensions, constructions by their ends).
        "annotations",
        "dimensioning-engineering",
        "dimensioning-architectural",
        "drawing-tools",
        // The Pie Slice of the Statistical Infographic: a wedge drawn along its line.
        "statistical-infographic",
        "wireframe-web-text-and-annotations",
        "wireframe-mobile-text-and-annotations",
    ]
    .contains(&stencil.id)
        || stencil.folder.id == "building-plan"
        || stencil.folder.id == "map"
}

fn assert_swept(name: &str, fixed: &mut Vec<String>, refused: &mut Vec<String>, outlined: &mut Vec<String>, straight: &mut Vec<String>) {
    let dotted = format!("{name}.");
    let slashed = format!("{name}/");
    fixed.sort();
    let want_fixed: Vec<String> = POLYLINE_MASTERS.iter().filter(|id| id.starts_with(dotted.as_str())).map(|id| (*id).to_owned()).collect();
    assert_eq!(&*fixed, &want_fixed, "{name}: the built-in masters written as their own polylines");
    refused.sort();
    let want_refused: Vec<String> = REFUSED_GLUED.iter().filter(|id| id.starts_with(dotted.as_str())).map(|id| (*id).to_owned()).collect();
    assert_eq!(&*refused, &want_refused, "{name}: the glued line figures an .odg save refuses in words");
    outlined.sort();
    let want_outlined: Vec<String> = OUTLINED_AS_PATH.iter().filter(|id| id.starts_with(slashed.as_str())).map(|id| (*id).to_owned()).collect();
    assert_eq!(&*outlined, &want_outlined, "{name}: the General lines of arcs or areas, and the Activation, written as the path they draw");
    straight.sort();
    assert_eq!(&*straight, &Vec::<String>::new(), "{name}: the General lines of arcs or areas written as a straight draw:line");
}
