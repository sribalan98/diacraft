//! The Quayside Folio template thumbnail frame, its six diagram subjects and the two of the garden and panel templates, drawn as vector shapes at whatever size the picture is shown. The design is DiaCraft's own,
//! and nothing here is a picture file.
//!
//! **Every coordinate below is on a sheet of 400 by 300**, x to the right and y down, with the diagram in the window from (21, 47) that is 358 by 228. A [`Frame`] fits
//! that sheet into an area, keeping its proportion, and scales the coordinates and the line widths alike, except that no line is thinner than a pixel of the screen.
//! The inks are the design's own ([`crate::theme::folio`]): a thumbnail is a picture of a drawing, the same in a light window and a dark one.

mod door;
mod frame;

use door::Door;
use frame::Frame;

use egui::{CornerRadius, Painter, Rect, Stroke, StrokeKind};

use crate::window::theme::folio;

/// The width of the outlines and the connectors of a diagram, on the sheet.
const LINE: f32 = 1.5;

/// The four doors of the plan: between the upper rooms, between the left ones, and out of the two lower rooms.
const DOORS: [Door; 4] = [
    Door { hinge: (203.0, 107.5), radius: 23.0, start: 0.0, leaf: 0.0 },
    Door { hinge: (110.5, 163.0), radius: 23.5, start: 270.0, leaf: 270.0 },
    Door { hinge: (173.5, 249.7), radius: 23.3, start: 180.0, leaf: 270.0 },
    Door { hinge: (276.0, 248.5), radius: 24.0, start: 180.0, leaf: 270.0 },
];

/// The wall faces of the plan, as lines that stop at the openings of the doors.
const WALLS: [&[P]; 7] = [
    // The outer face, open at the two outer doors.
    &[(150.0, 252.5), (77.5, 252.5), (77.5, 69.5), (322.5, 69.5), (322.5, 252.5), (276.0, 252.5)],
    &[(173.5, 252.5), (252.0, 252.5)],
    // The inner faces of the four rooms.
    &[(197.5, 130.5), (197.5, 159.5), (133.5, 159.5)],
    &[(110.5, 159.5), (83.5, 159.5), (83.5, 75.5), (197.5, 75.5), (197.5, 107.5)],
    &[(203.5, 130.5), (203.5, 159.5), (316.5, 159.5), (316.5, 75.5), (203.5, 75.5), (203.5, 107.5)],
    &[(133.5, 165.5), (197.5, 165.5), (197.5, 246.5), (173.5, 246.5)],
    &[(150.0, 246.5), (83.5, 246.5), (83.5, 165.5), (110.5, 165.5)],
];

/// The fourth room's inner face and the ends of the wall at each opening.
const MORE_WALLS: [&[P]; 9] = [
    &[(252.0, 246.5), (203.5, 246.5), (203.5, 165.5), (316.5, 165.5), (316.5, 246.5), (276.0, 246.5)],
    &[(197.5, 107.5), (203.5, 107.5)],
    &[(197.5, 130.5), (203.5, 130.5)],
    &[(110.5, 159.5), (110.5, 165.5)],
    &[(133.5, 159.5), (133.5, 165.5)],
    &[(150.0, 246.5), (150.0, 252.5)],
    &[(173.5, 246.5), (173.5, 252.5)],
    &[(252.0, 246.5), (252.0, 252.5)],
    &[(276.0, 246.5), (276.0, 252.5)],
];

/// One of the diagrams a picture shows: the six of the frame's design, and the two of DiaCraft's own for the garden and panel templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Flowchart,
    Swimlanes,
    Network,
    OrgChart,
    FloorPlan,
    Timeline,
    /// DiaCraft's own, not on the board: a raised bed seen from above with rows of plants, and the planting key beside it.
    RaisedBed,
    /// DiaCraft's own, not on the board: a panel enclosure with its two columns of spaces, a switch symbol and a named load.
    ElectricalPanel,
}

/// What a space of the panel's picture holds.
#[derive(Clone, Copy)]
enum Held {
    Spare,
    Single,
    Double,
}

/// A point of the sheet, as its x and y.
type P = (f32, f32);

/// The diagram a template's picture shows: by its id (`template.list`), and for a template that has no row here by its category, a flowchart for one filed under
/// Flowchart. `None` is a template with none of the six, which shows the plain picture of its category.
pub fn subject_for(id: &str, category: &str) -> Option<Subject> {
    match id {
        "cross_functional_flowchart" => Some(Subject::Swimlanes),
        "basic_network" | "basic_network_3d" | "detailed_network" | "detailed_network_3d" | "rack_diagram" | "cloud_architecture" => {
            Some(Subject::Network)
        }
        "floor_plan" | "home_plan" | "office_layout" | "space_plan" | "plant_layout" | "social_distancing" => Some(Subject::FloorPlan),
        "timeline" | "gantt_chart" => Some(Subject::Timeline),
        "organization_chart" | "organization_chart_wizard" => Some(Subject::OrgChart),
        "raised_bed_garden" => Some(Subject::RaisedBed),
        "residential_electrical_panel" => Some(Subject::ElectricalPanel),
        _ if category.eq_ignore_ascii_case("flowchart") => Some(Subject::Flowchart),
        _ => None,
    }
}

/// The frame's own marks: the paper and its ink edge, the teal rule under the top, the ink line near the foot, the teal box, link and diamond at the upper left and the
/// ink corner at the upper right.
fn furniture(painter: &Painter, f: Frame) {
    painter.rect(f.rect((0.0, 0.0, 400.0, 300.0)), CornerRadius::ZERO, folio::PAPER, f.ink(2.0), StrokeKind::Inside);
    f.path(painter, &[(12.0, 33.0), (387.0, 33.0)], f.stroke(2.0, folio::TEAL));
    f.path(painter, &[(12.0, 284.0), (387.0, 284.0)], f.ink(1.0));
    painter.rect_filled(f.rect((13.0, 13.0, 32.0, 24.0)), f.corner(2.0), folio::TEAL);
    f.path(painter, &[(32.0, 19.0), (43.0, 19.0)], f.stroke(2.0, folio::TEAL));
    f.polygon(painter, &[(49.0, 13.0), (55.0, 19.0), (49.0, 25.0), (43.0, 19.0)], folio::TEAL);
    f.path(painter, &[(366.0, 12.0), (385.0, 12.0), (385.0, 24.0)], f.ink(2.0));
}

/// Paints the frame, fitted into `area`, with the diagram of `subject` in its window.
pub fn paint(painter: &Painter, area: Rect, subject: Subject) {
    let Some(f) = Frame::fit(area, painter.pixels_per_point()) else { return };
    furniture(painter, f);
    match subject {
        Subject::Flowchart => flowchart(painter, f),
        Subject::Swimlanes => swimlanes(painter, f),
        Subject::Network => network(painter, f),
        Subject::OrgChart => org_chart(painter, f),
        Subject::FloorPlan => floor_plan(painter, f),
        Subject::Timeline => timeline(painter, f),
        Subject::RaisedBed => raised_bed(painter, f),
        Subject::ElectricalPanel => electrical_panel(painter, f),
    }
}

/// Paints the frame with its window left empty, for a template with none of the six subjects. Answers the window, where a plain picture goes, and the ink stroke of its
/// outlines; none when the area has no room for the frame.
pub fn paint_empty(painter: &Painter, area: Rect) -> Option<(Rect, Stroke)> {
    let f = Frame::fit(area, painter.pixels_per_point())?;
    furniture(painter, f);
    Some((f.rect((21.0, 47.0, 379.0, 275.0)), f.ink(LINE)))
}

/// R1 C1: a step, a decision and the two steps it leads to.
fn flowchart(painter: &Painter, f: Frame) {
    f.arrow(painter, &[(200.0, 109.5), (200.0, 142.5)]);
    f.arrow(painter, &[(164.0, 171.0), (119.5, 171.0), (119.5, 216.5)]);
    f.arrow(painter, &[(236.0, 171.0), (280.5, 171.0), (280.5, 216.5)]);
    f.node(painter, (152.5, 69.0, 247.5, 109.5), 8.0, folio::MIST);
    let diamond = [(200.0, 142.5), (236.0, 171.0), (200.0, 199.5), (164.0, 171.0)];
    f.polygon(painter, &diamond, folio::RUST);
    f.path(painter, &[diamond[0], diamond[1], diamond[2], diamond[3], diamond[0]], f.ink(LINE));
    f.node(painter, (75.0, 216.5, 164.0, 252.5), 7.0, folio::TEAL);
    f.node(painter, (236.0, 216.5, 325.0, 252.5), 7.0, folio::TEAL);
}

/// R1 C2: three lanes with a narrow header column, and five steps joined across them.
fn swimlanes(painter: &Painter, f: Frame) {
    painter.rect_filled(f.rect((41.5, 69.5, 73.0, 253.0)), CornerRadius::ZERO, folio::MIST);
    painter.rect_stroke(f.rect((41.5, 69.5, 357.5, 253.0)), CornerRadius::ZERO, f.ink(1.0), StrokeKind::Middle);
    for (from, to) in [((73.0, 69.5), (73.0, 253.0)), ((41.5, 129.0), (357.5, 129.0)), ((41.5, 191.5), (357.5, 191.5))] {
        f.path(painter, &[from, to], f.ink(1.0));
    }
    f.arrow(painter, &[(138.0, 98.5), (167.0, 98.5)]);
    f.arrow(painter, &[(216.5, 98.5), (238.25, 98.5), (238.25, 146.0)]);
    f.arrow(painter, &[(263.5, 160.75), (293.5, 160.75)]);
    f.arrow(painter, &[(319.0, 175.5), (319.0, 210.0)]);
    for (rect, fill) in [
        ((88.5, 84.0, 138.0, 113.0), folio::TEAL),
        ((167.0, 84.0, 216.5, 113.0), folio::MIST),
        ((213.0, 146.0, 263.5, 175.5), folio::RUST),
        ((293.5, 146.0, 344.5, 175.5), folio::TEAL),
        ((293.5, 210.0, 345.0, 240.0), folio::MIST),
    ] {
        f.node(painter, rect, 6.0, fill);
    }
}

/// R1 C3: a hub with five devices on straight spokes.
fn network(painter: &Painter, f: Frame) {
    const HUB: P = (200.0, 169.0);
    const DEVICES: [P; 5] = [(200.0, 89.5), (116.5, 152.5), (283.5, 152.5), (147.0, 232.0), (253.0, 232.0)];
    for device in DEVICES {
        f.path(painter, &[HUB, device], f.ink(LINE));
    }
    for device in DEVICES {
        f.disc(painter, device, 21.0, folio::MIST);
    }
    f.disc(painter, HUB, 28.5, folio::TEAL);
}

/// R2 C1: three levels of seven cards joined by a square-cornered bus.
fn org_chart(painter: &Painter, f: Frame) {
    let line = f.ink(LINE);
    f.path(painter, &[(200.0, 102.5), (200.0, 127.5)], line);
    f.path(painter, &[(120.0, 150.0), (120.0, 127.5), (280.0, 127.5), (280.0, 150.0)], line);
    for middle in [120.0, 280.0] {
        f.path(painter, &[(middle, 183.5), (middle, 205.5)], line);
        f.path(painter, &[(middle - 37.0, 225.5), (middle - 37.0, 205.5), (middle + 37.0, 205.5), (middle + 37.0, 225.5)], line);
    }
    f.node(painter, (153.5, 68.5, 246.5, 102.5), 0.0, folio::TEAL);
    for left in [79.0, 239.0] {
        f.node(painter, (left, 150.0, left + 82.0, 183.5), 0.0, folio::MIST);
    }
    for left in [54.5, 128.5, 214.5, 288.5] {
        f.node(painter, (left, 225.5, left + 57.0, 252.5), 0.0, folio::TEAL);
    }
}

/// R2 C2: four rooms behind double-lined walls, with an opening and a quarter-circle swing at each door.
fn floor_plan(painter: &Painter, f: Frame) {
    for door in &DOORS {
        door.sweep(painter, f);
    }
    for wall in WALLS.iter().chain(MORE_WALLS.iter()) {
        f.path(painter, wall, f.ink(LINE));
    }
    for door in &DOORS {
        door.swing(painter, f);
    }
}

/// R2 C3: an axis with five milestones on stems that alternate up and down to blank labels.
fn timeline(painter: &Painter, f: Frame) {
    const AXIS: f32 = 159.0;
    const BEAD: f32 = 9.5;
    let line = f.ink(LINE);
    f.path(painter, &[(61.5, AXIS), (338.5, AXIS)], line);
    for (n, x) in [61.5, 130.75, 200.0, 269.25, 338.5].into_iter().enumerate() {
        if n % 2 == 0 {
            f.path(painter, &[(x, 107.5), (x, AXIS - BEAD)], line);
            f.node(painter, (x - 29.0, 81.5, x + 29.0, 107.5), 0.0, folio::TEAL);
        } else {
            f.path(painter, &[(x, AXIS + BEAD), (x, 211.5)], line);
            f.node(painter, (x - 34.0, 211.5, x + 34.0, 238.5), 0.0, folio::MIST);
        }
        f.disc(painter, (x, AXIS), BEAD, folio::MIST);
    }
}

/// DiaCraft's own, for Raised Bed Garden: a bed of timber and soil seen from above, with a row of small plants, a row of large ones and a row of the smallest, and beside it a planting
/// key with a picture and two lines for each entry.
fn raised_bed(painter: &Painter, f: Frame) {
    // The bed: the timber frame round the soil.
    f.node(painter, (40.0, 79.0, 262.0, 243.0), 6.0, folio::RUST);
    f.node(painter, (56.0, 95.0, 246.0, 227.0), 3.0, folio::MIST);
    for x in [76.0, 112.0, 148.0, 184.0, 220.0] {
        f.disc(painter, (x, 118.0), 11.0, folio::TEAL);
    }
    for x in [86.0, 151.0, 216.0] {
        f.disc(painter, (x, 160.0), 19.0, folio::TEAL);
        f.disc(painter, (x, 160.0), 7.0, folio::MIST);
    }
    for x in [72.0, 105.0, 138.0, 171.0, 204.0, 231.0] {
        f.disc(painter, (x, 208.0), 9.0, folio::TEAL);
    }
    // The planting key: a card with three entries.
    f.outline(painter, (280.0, 91.0, 360.0, 231.0), 3.0, LINE);
    for y in [112.0, 160.0, 208.0] {
        f.disc(painter, (296.0, y), 8.0, folio::TEAL);
        f.path(painter, &[(310.0, y - 4.0), (348.0, y - 4.0)], f.ink(1.0));
        f.path(painter, &[(310.0, y + 5.0), (340.0, y + 5.0)], f.ink(1.0));
    }
}

/// DiaCraft's own, for Residential Electrical Panel: an enclosure with a main breaker over two columns of seven spaces, some holding a single breaker, one pair a double one and some
/// spare; a switch symbol joined to it on the left and a named load on the right.
fn electrical_panel(painter: &Painter, f: Frame) {
    const LEFT: f32 = 134.0;
    const RIGHT: f32 = 182.0;
    const WIDE: f32 = 44.0;
    const TOP: f32 = 100.0;
    const PITCH: f32 = 21.0;
    const HIGH: f32 = 17.0;
    // The wires first, under the enclosure and the load.
    f.arrow(painter, &[(232.0, 108.0), (272.0, 108.0), (272.0, 150.0), (312.0, 150.0)]);
    f.node(painter, (118.0, 70.0, 242.0, 252.0), 6.0, folio::MIST);
    f.node(painter, (150.0, 78.0, 210.0, 92.0), 2.0, folio::TEAL);
    f.path(painter, &[(180.0, TOP), (180.0, TOP + PITCH * 7.0 - 4.0)], f.ink(1.0));
    // Each column's spaces from the top: a single breaker, a double one (which takes the space under it as well, left out here) or a spare.
    use Held::{Double, Single, Spare};
    let left: [(u8, Held); 6] = [(0, Single), (1, Single), (2, Double), (4, Spare), (5, Single), (6, Spare)];
    let right: [(u8, Held); 7] = [(0, Single), (1, Spare), (2, Single), (3, Single), (4, Spare), (5, Spare), (6, Spare)];
    for (x, column) in [(LEFT, left.as_slice()), (RIGHT, right.as_slice())] {
        for &(row, held) in column {
            let y = TOP + PITCH * f32::from(row);
            let space = |height| (x, y, x + WIDE, y + height);
            match held {
                Spare => f.outline(painter, space(HIGH), 2.0, 1.0),
                Single => f.node(painter, space(HIGH), 2.0, folio::TEAL),
                Double => f.node(painter, space(HIGH + PITCH), 2.0, folio::RUST),
            }
        }
    }
    // The switch of a circuit symbol on the left, and the named load on the right.
    f.path(painter, &[(40.0, 200.0), (64.0, 200.0), (88.0, 182.0)], f.ink(LINE));
    f.path(painter, &[(92.0, 200.0), (118.0, 200.0)], f.ink(LINE));
    f.disc(painter, (64.0, 200.0), 3.0, folio::MIST);
    f.disc(painter, (92.0, 200.0), 3.0, folio::MIST);
    f.disc(painter, (336.0, 150.0), 24.0, folio::TEAL);
}
