//! The masters of the core Flowchart families that are groups: members with their own fill or their own text (`group_master`). Every frame is a formula of the group (`Sheet.5`), guarded when built,
//! and every figure is DiaCraft's own, as each master's M18 words describe it.

use super::draw::text;
use super::{idef0_figures, pin_figures, sdl_figures, step_figures};
use crate::stencil::group_master::{MemberFrame, MemberSpec};
use crate::stencil::{CharRow, Dress, FieldText, Flag, Outline, PathSpec, TextBox, TextSpec};

/// A frame that is the part of the group between the shares `(x0, y0)` and `(x1, y1)` of its box.
macro_rules! frame {
    ($x0:literal, $y0:literal, $x1:literal, $y1:literal) => {
        MemberFrame::Formulas {
            pin_x: concat!("Sheet.5!Width*(", $x0, "+", $x1, ")*0.5"),
            pin_y: concat!("Sheet.5!Height*(", $y0, "+", $y1, ")*0.5"),
            width: concat!("Sheet.5!Width*(", $x1, "-", $x0, ")"),
            height: concat!("Sheet.5!Height*(", $y1, "-", $y0, ")"),
        }
    };
}

// ---- Miscellaneous Flowchart Shapes ----------------------------------------------------------------------------------------------------------

/// Two parts that a level line divides, which the handle moves: the line stands `Controls.Row_1.Y` above the bottom.
macro_rules! divided {
    ($name:ident, $top:expr, $bottom:expr) => {
        pub(super) static $name: [MemberSpec; 2] = [
            member(
                "Upper",
                MemberFrame::Formulas {
                    pin_x: "Sheet.5!Width*0.5",
                    pin_y: "(Sheet.5!Height+Sheet.5!Controls.Row_1.Y)*0.5",
                    width: "Sheet.5!Width",
                    height: "Sheet.5!Height-Sheet.5!Controls.Row_1.Y",
                },
                $top,
                &PART,
            ),
            member(
                "Lower",
                MemberFrame::Formulas {
                    pin_x: "Sheet.5!Width*0.5",
                    pin_y: "Sheet.5!Controls.Row_1.Y*0.5",
                    width: "Sheet.5!Width",
                    height: "Sheet.5!Controls.Row_1.Y",
                },
                $bottom,
                &PART,
            ),
        ];
    };
}

divided!(DIVIDED_PROCESS_2, &sdl_figures::PART, &sdl_figures::PART);
divided!(DIVIDED_PROCESS, &sdl_figures::PART, &sdl_figures::PART);
divided!(DIVIDED_EVENT, &sdl_figures::EVENT_TOP, &sdl_figures::PART);

/// A field of the strip: from `x0` to `x1` of the width, along the bottom, about 6 mm tall at the form's drop size.
macro_rules! strip_field {
    ($x0:literal, $x1:literal) => {
        MemberFrame::Formulas {
            pin_x: concat!("Sheet.5!Width*(", $x0, "+", $x1, ")*0.5"),
            pin_y: "Sheet.5!Height*0.011",
            width: concat!("Sheet.5!Width*(", $x1, "-", $x0, ")"),
            height: "Sheet.5!Height*0.022",
        }
    };
}

// ---- Pin Marking Shapes ----------------------------------------------------------------------------------------------------------------------

/// The dress a marker's number takes, copied so that the number can be added to it.
macro_rules! dress_value {
    (DARK) => {
        Dress { fill: Some("THEMEVAL(\"AccentColor\",RGB(52,101,164))"), chars: REVERSED, ..Dress::NONE }
    };
    (LIGHT) => {
        Dress { chars: MEDIUM, ..Dress::NONE }
    };
}

/// The four members of a marker: the marker holding its number, an empty member, the number the reference holds beside it (hidden: its role is not known) and the label to the right.
macro_rules! pin {
    ($name:ident, $figure:ident, $dress:ident, $number:literal) => {
        pub(super) static $name: [MemberSpec; 4] = {
            static TEXT: Dress = Dress { text: TextSpec::Plain($number), ..dress_value!($dress) };
            [
                member("Marker", WHOLE, &pin_figures::$figure, &TEXT),
                member("Halo", WHOLE, &pin_figures::LABEL, &TEXT_ONLY),
                member("Second number", frame!(0, 0, 1, 1), &pin_figures::LABEL, &HIDDEN_NUMBER),
                beside("Label", WHOLE, &LABEL, text(1.15, 0.0, 4.0, 1.0)),
            ]
        };
    };
}

/// One column of the multi-level process: a chevron over three levels.
macro_rules! column {
    ($x0:literal, $x1:literal) => {
        [
            member("Chevron Step", frame!($x0, 0.853, $x1, 1), &MEMBER_CHEVRON, &ACCENT),
            member("Process Level", frame!($x0, 0.58, $x1, 0.84), &step_figures::PROCESS_LEVEL, &LIGHT),
            member("Process Level", frame!($x0, 0.29, $x1, 0.55), &step_figures::PROCESS_LEVEL, &LIGHT),
            member("Process Level", frame!($x0, 0, $x1, 0.26), &step_figures::PROCESS_LEVEL, &LIGHT),
        ]
    };
}

/// A numbered arrow block as one member of the list.
macro_rules! row_of_list {
    ($y0:literal, $y1:literal) => {
        member("Numbered Arrow Block", frame!(0, $y0, 1, $y1), &step_figures::POINTED_BOX, &LIGHT)
    };
}

/// The whole of a member.
const FULL: TextBox = TextBox::FULL;

const WHOLE: MemberFrame = frame!(0, 0, 1, 1);

// ---- dresses -------------------------------------------------------------------------------------------------------------------------------

const SMALL: &[CharRow] = &[CharRow { size_pt: 8.0, style: 0, color: None }];
const MEDIUM: &[CharRow] = &[CharRow { size_pt: 12.0, style: 0, color: None }];
/// White text on a dark fill.
const REVERSED: &[CharRow] = &[CharRow { size_pt: 12.0, style: 1, color: Some("RGB(255,255,255)") }];

/// A plain part that takes the master's fill and line, with text in 8 pt.
static PART: Dress = Dress { chars: SMALL, ..Dress::NONE };
/// Nothing drawn: a box that only holds a text.
static TEXT_ONLY: Dress = Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: SMALL, ..Dress::NONE };
/// A soft grey band.
static SHADE: Dress = Dress { fill: Some("RGB(217,217,217)"), chars: SMALL, ..Dress::NONE };
/// A part with no line, shaded or black as its group's `User.Shading` says (1 line only, 2 grey, 3 black).
static CHOICE_BAND: Dress = Dress { fill: Some("IF(Sheet.5!User.Shading=3,RGB(0,0,0),RGB(191,191,191))"), chars: SMALL, ..Dress::NONE };
/// A part filled with the theme's accent colour.
static ACCENT: Dress = Dress { fill: Some("THEMEVAL(\"AccentColor\",RGB(52,101,164))"), chars: MEDIUM, ..Dress::NONE };
/// A dark marker with a white number.
static DARK: Dress = Dress { fill: Some("THEMEVAL(\"AccentColor\",RGB(52,101,164))"), chars: REVERSED, ..Dress::NONE };
/// An outlined marker with a dark number.
static LIGHT: Dress = Dress { chars: MEDIUM, ..Dress::NONE };

/// The label beside a marker.
static LABEL: Dress =
    Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: MEDIUM, text: TextSpec::Plain("Add your text here"), ..Dress::NONE };

/// A caption under or beside a step.
static CAPTION: Dress =
    Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: MEDIUM, text: TextSpec::Plain("Add your text here"), ..Dress::NONE };

/// A box with a band down its left, divided by a line at the handle; the band's fill is the menu's choice.
pub(super) static LINED_SHADED: [MemberSpec; 2] = [
    member("Body", WHOLE, &sdl_figures::PART, &PART),
    member(
        "Band",
        MemberFrame::Formulas {
            pin_x: "Sheet.5!Controls.Row_1.X*0.5",
            pin_y: "Sheet.5!Height*0.5",
            width: "Sheet.5!Controls.Row_1.X",
            height: "Sheet.5!Height",
        },
        &sdl_figures::PART,
        &CHOICE_BAND,
    ),
];

/// A shaded band round a white box: the handle sets the band's width.
pub(super) static FRAMED: [MemberSpec; 2] = [
    member("Frame", WHOLE, &sdl_figures::PART, &SHADE),
    member(
        "Body",
        MemberFrame::Formulas {
            pin_x: "Sheet.5!Width*0.5",
            pin_y: "Sheet.5!Height*0.5",
            width: "Sheet.5!Width-2*Sheet.5!Controls.Row_1.X",
            height: "Sheet.5!Height*0.8",
        },
        &sdl_figures::PART,
        &PART,
    ),
];

// ---- SDL -----------------------------------------------------------------------------------------------------------------------------------

/// Three wavy sheets stepped up and to the right; the front one (the last) holds the text.
pub(super) static MULTI_DOCUMENT: [MemberSpec; 3] = [
    member("Back", frame!(0.2, 0.4, 1.0, 1.0), &sdl_figures::SHEET, &PART),
    member("Middle", frame!(0.1, 0.2, 0.9, 0.8), &sdl_figures::SHEET, &PART),
    member("Front", frame!(0.0, 0.0, 0.8, 0.6), &sdl_figures::SHEET, &PART),
];

// ---- IDEF0 ---------------------------------------------------------------------------------------------------------------------------------

static NAME_FIELD: [FieldText; 1] = [FieldText { formula: "Sheet.5!Prop.Name", shown: "Process Name", char_row: 0, line_after: false }];
static ID_FIELD: [FieldText; 1] = [FieldText { formula: "Sheet.5!Prop.ID", shown: "A0", char_row: 0, line_after: false }];

static NAME_TEXT: Dress =
    Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: SMALL, text: TextSpec::Fields(&NAME_FIELD), ..Dress::NONE };

static ID_TEXT: Dress =
    Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: SMALL, text: TextSpec::Fields(&ID_FIELD), ..Dress::NONE };

/// The box, its name in the middle and its number in the lower right corner.
pub(super) static ACTIVITY_BOX: [MemberSpec; 3] = [
    member("Box", WHOLE, &idef0_figures::BOX_ONLY, &PART),
    member("Name", frame!(0.05, 0.15, 0.95, 0.85), &idef0_figures::NO_PATHS, &NAME_TEXT),
    member("Number", frame!(0.75, 0.0, 1.0, 0.2), &idef0_figures::NO_PATHS, &ID_TEXT),
];

static NODE_FIELD: [FieldText; 1] = [FieldText { formula: "Sheet.5!Prop.Number", shown: "", char_row: 0, line_after: false }];

static NODE_TEXT: Dress =
    Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), chars: SMALL, text: TextSpec::Fields(&NODE_FIELD), ..Dress::NONE };

static NODE_DOT: Dress = Dress { fill: Some("LineColor"), ..Dress::NONE };

/// A small filled dot with its number beside it on the right.
pub(super) static NODE: [MemberSpec; 2] =
    [member("Dot", WHOLE, &idef0_figures::DOT, &NODE_DOT), beside("Number", WHOLE, &NODE_TEXT, text(1.1, 0.0, 3.0, 1.0))];

static TITLE_FIELD: [FieldText; 1] = [FieldText { formula: "\"TITLE: \"&Sheet.5!Prop.Title", shown: "TITLE: ", char_row: 0, line_after: false }];
static NODE_BOX_FIELD: [FieldText; 1] = [FieldText { formula: "\"NODE: \"&Sheet.5!Prop.Node", shown: "NODE: ", char_row: 0, line_after: false }];
static NUMBER_FIELD: [FieldText; 1] = [FieldText { formula: "\"NO.: \"&Sheet.5!Prop.Number", shown: "NO.: ", char_row: 0, line_after: false }];
static TITLE_TEXT: Dress = Dress { chars: SMALL, text: TextSpec::Fields(&TITLE_FIELD), ..Dress::NONE };
static NODE_BOX_TEXT: Dress = Dress { chars: SMALL, text: TextSpec::Fields(&NODE_BOX_FIELD), ..Dress::NONE };
static NUMBER_TEXT: Dress = Dress { chars: SMALL, text: TextSpec::Fields(&NUMBER_FIELD), ..Dress::NONE };
static NO_FILL: Dress = Dress { fill_pattern: Some(0), ..Dress::NONE };

/// The diagram form: the frame, and along its bottom the NODE, TITLE and NO. fields.
pub(super) static TITLE_BLOCK: [MemberSpec; 4] = [
    member("Frame", WHOLE, &idef0_figures::FRAME, &NO_FILL),
    member("Node", strip_field!(0, 0.2), &idef0_figures::FIELD, &NODE_BOX_TEXT),
    member("Title", strip_field!(0.2, 0.8), &idef0_figures::FIELD, &TITLE_TEXT),
    member("Number", strip_field!(0.8, 1), &idef0_figures::FIELD, &NUMBER_TEXT),
];

static HIDDEN_NUMBER: Dress = Dress {
    fill_pattern: Some(0),
    line_pattern: Some(Flag::Off),
    chars: SMALL,
    text: TextSpec::Plain("15"),
    locks: &[("HideText", 1.0)],
    ..Dress::NONE
};

pin!(DOT_1, DOT_1, DARK, "1");
pin!(DOT_2, DOT_2, LIGHT, "2");
pin!(DOT_3, DOT_3, DARK, "3");
pin!(DOT_4, DOT_4, DARK, "4");
pin!(DIAMOND_1, DIAMOND_1, DARK, "5");
pin!(DIAMOND_2, DIAMOND_2, LIGHT, "6");
pin!(DIAMOND_3, DIAMOND_3, DARK, "7");
pin!(DIAMOND_4, DIAMOND_4, DARK, "8");
pin!(TRIANGLE_1, TRIANGLE_1, DARK, "10");
pin!(TRIANGLE_2, TRIANGLE_2, LIGHT, "11");
pin!(ROUNDED_TRIANGLE_1, ROUNDED_TRIANGLE_1, DARK, "12");
pin!(ROUNDED_TRIANGLE_2, ROUNDED_TRIANGLE_2, LIGHT, "13");
pin!(ARROW_1, ARROW_1, DARK, "14");
pin!(ARROW_2, ARROW_2, DARK, "9");
pin!(ARROW_3, ARROW_3, DARK, "16");
pin!(ARROW_4, ARROW_4, DARK, "17");
pin!(ARROW_5, ARROW_5, DARK, "18");
pin!(ARROW_6, ARROW_6, DARK, "19");
pin!(ARROW_7, ARROW_7, DARK, "20");
pin!(ARROW_8, ARROW_8, DARK, "21");
pin!(ARROW_9, ARROW_9, DARK, "22");
pin!(ARROW_10, ARROW_10, DARK, "23");
pin!(ARROW_11, ARROW_11, DARK, "24");
pin!(PIN_1, PIN_1, DARK, "25");
pin!(PIN_2, PIN_2, LIGHT, "26");
pin!(PIN_3, PIN_3, DARK, "27");
pin!(PIN_4, PIN_4, DARK, "28");
pin!(PIN_5, PIN_5, DARK, "29");
pin!(PIN_6, PIN_6, DARK, "30");
pin!(FLAG, FLAG, DARK, "31");
pin!(CROSS, CROSS, DARK, "32");
pin!(TICK, TICK, DARK, "33");
pin!(STAR_1, STAR_1, DARK, "34");
pin!(STAR_2, STAR_2, LIGHT, "35");
pin!(STAR_3, STAR_3, DARK, "36");
pin!(STAR_4, STAR_4, DARK, "37");

/// A tall outlined diamond holding a small filled dot.
pub(super) static DIAMOND_5: [MemberSpec; 2] =
    [member("Diamond", WHOLE, &pin_figures::DIAMOND_5, &PART), member("Dot", frame!(0.35, 0.37, 0.65, 0.63), &pin_figures::SMALL_DOT, &NODE_DOT)];

// ---- Process Steps -------------------------------------------------------------------------------------------------------------------------

/// A flat chevron as a member of a list (the stand-alone master keeps its handles; a member is a plain copy).
static MEMBER_CHEVRON: [PathSpec; 1] =
    [crate::stencil::family_flowchart::draw::poly![(0.0, 0.0), (0.84, 0.0), (1.0, 0.5), (0.84, 1.0), (0.0, 1.0), (0.16, 0.5)]];

static MEMBER_DOWN_CHEVRON: [PathSpec; 1] =
    [crate::stencil::family_flowchart::draw::poly![(0.0, 1.0), (0.5, 0.75), (1.0, 1.0), (1.0, 0.25), (0.5, 0.0), (0.0, 0.25)]];

pub(super) static CHEVRON_LIST: [MemberSpec; 2] = [
    member("Chevron Step", frame!(0, 0.656, 1, 1), &MEMBER_CHEVRON, &ACCENT),
    member("Process Level", frame!(0.05, 0, 0.95, 0.64), &step_figures::PROCESS_LEVEL, &LIGHT),
];

pub(super) static MULTI_LEVEL_CHEVRON_PROCESS: [MemberSpec; 12] = {
    const A: [MemberSpec; 4] = column!(0, 0.315);
    const B: [MemberSpec; 4] = column!(0.3425, 0.6575);
    const C: [MemberSpec; 4] = column!(0.685, 1);
    let [a0, a1, a2, a3] = A;
    let [b0, b1, b2, b3] = B;
    let [c0, c1, c2, c3] = C;
    [a0, a1, a2, a3, b0, b1, b2, b3, c0, c1, c2, c3]
};

pub(super) static VERTICAL_CHEVRON_LIST_WITH_CAPTION: [MemberSpec; 6] = [
    member("Vertical Chevron Step", frame!(0, 0.667, 1, 1), &MEMBER_DOWN_CHEVRON, &ACCENT),
    member("Vertical Chevron Step", frame!(0, 0.333, 1, 0.667), &MEMBER_DOWN_CHEVRON, &ACCENT),
    member("Vertical Chevron Step", frame!(0, 0, 1, 0.333), &MEMBER_DOWN_CHEVRON, &ACCENT),
    beside("Caption", frame!(0, 0.75, 1, 0.9), &CAPTION, text(1.05, 0.0, 2.0, 1.0)),
    beside("Caption", frame!(0, 0.42, 1, 0.57), &CAPTION, text(1.05, 0.0, 2.0, 1.0)),
    beside("Caption", frame!(0, 0.09, 1, 0.24), &CAPTION, text(1.05, 0.0, 2.0, 1.0)),
];

/// A long arrow with three numbered captions spaced along it.
pub(super) static CONTINUOUS_PROCESS_WITH_CAPTIONS: [MemberSpec; 4] = [
    member("Continuous Process Arrow", frame!(0, 0.2, 1, 0.8), &step_figures::POINTED_BOX, &ACCENT),
    member("Numbered Caption", frame!(0.05, 0, 0.28, 1), &step_figures::DISC, &DARK),
    member("Numbered Caption", frame!(0.38, 0, 0.61, 1), &step_figures::DISC, &DARK),
    member("Numbered Caption", frame!(0.71, 0, 0.94, 1), &step_figures::DISC, &DARK),
];

static ARCH: [PathSpec; 1] = [crate::stencil::family_flowchart::draw::solid(&[
    crate::stencil::family_flowchart::draw::to(0.0, 0.0),
    crate::stencil::family_flowchart::draw::bow((1.0, 0.0), (0.5, 1.0)),
    crate::stencil::family_flowchart::draw::on(0.8, 0.0),
    crate::stencil::family_flowchart::draw::bow((0.2, 0.0), (0.5, 0.65)),
    crate::stencil::family_flowchart::draw::on(0.0, 0.0),
])];

pub(super) static BENDING_ARCH_WITH_CAPTION: [MemberSpec; 6] = [
    member("Bending Arch", frame!(0, 0, 0.3, 0.7), &ARCH, &ACCENT),
    member("Bending Arch", frame!(0.35, 0, 0.65, 0.7), &ARCH, &ACCENT),
    member("Bending Arch", frame!(0.7, 0, 1, 0.7), &ARCH, &ACCENT),
    member("Caption", frame!(0, 0.75, 0.3, 1), &pin_figures::LABEL, &CAPTION),
    member("Caption", frame!(0.35, 0.75, 0.65, 1), &pin_figures::LABEL, &CAPTION),
    member("Caption", frame!(0.7, 0.75, 1, 1), &pin_figures::LABEL, &CAPTION),
];

pub(super) static PROCESS_STEP: [MemberSpec; 2] =
    [member("Bar", WHOLE, &step_figures::ROUNDED_BAR, &LIGHT), member("Number", frame!(0.02, 0.1, 0.22, 0.9), &step_figures::DISC, &DARK)];

pub(super) static STEPPED_PROCESS: [MemberSpec; 3] = [
    member("Step Process", frame!(0, 0, 0.333, 0.333), &step_figures::BLOCK, &ACCENT),
    member("Step Process", frame!(0.333, 0, 0.667, 0.667), &step_figures::BLOCK, &ACCENT),
    member("Step Process", frame!(0.667, 0, 1, 1), &step_figures::BLOCK, &ACCENT),
];

pub(super) static NUMBERED_BLOCK: [MemberSpec; 2] =
    [member("Box", frame!(0.18, 0, 1, 1), &step_figures::BLOCK, &LIGHT), member("Badge", frame!(0, 0, 0.18, 1), &step_figures::BLOCK, &DARK)];

pub(super) static NUMBERED_ARROW_BLOCK: [MemberSpec; 2] =
    [member("Box", frame!(0.18, 0, 1, 1), &step_figures::POINTED_BOX, &LIGHT), member("Badge", frame!(0, 0, 0.18, 1), &step_figures::BLOCK, &DARK)];

pub(super) static N4_STEP_ARROW_LIST: [MemberSpec; 4] =
    [row_of_list!(0.76, 1), row_of_list!(0.507, 0.747), row_of_list!(0.253, 0.493), row_of_list!(0, 0.24)];

pub(super) static NUMBERED_VERTICAL_LIST: [MemberSpec; 2] =
    [member("Badge", frame!(0, 0, 0.25, 1), &step_figures::BLOCK, &DARK), member("Box", frame!(0.28, 0, 1, 1), &step_figures::BLOCK, &LIGHT)];

pub(super) static NUMBERED_HORIZONTAL_LIST: [MemberSpec; 2] =
    [member("Badge", frame!(0, 0.78, 1, 1), &step_figures::BLOCK, &DARK), member("Box", frame!(0, 0, 1, 0.74), &step_figures::BLOCK, &LIGHT)];

pub(super) static NUMBERED_CAPTION: [MemberSpec; 3] = [
    member("Disc", frame!(0.25, 0.5, 0.75, 1), &step_figures::DISC, &DARK),
    member("Ring", frame!(0.2, 0.45, 0.8, 1.0), &pin_figures::LABEL, &TEXT_ONLY),
    member("Caption", frame!(0, 0, 1, 0.42), &pin_figures::LABEL, &CAPTION),
];

static CAPTION_BOX: [PathSpec; 1] =
    [crate::stencil::family_flowchart::draw::poly![(0.0, 0.2), (0.0, 1.0), (1.0, 1.0), (1.0, 0.2), (0.82, 0.2), (0.75, 0.0), (0.68, 0.2)]];

pub(super) static VERTICAL_CAPTION_LIST: [MemberSpec; 3] = [
    member("Caption Step", frame!(0, 0.69, 1, 1), &CAPTION_BOX, &LIGHT),
    member("Caption Step", frame!(0, 0.345, 1, 0.655), &CAPTION_BOX, &LIGHT),
    member("Caption Step", frame!(0, 0, 1, 0.31), &CAPTION_BOX, &LIGHT),
];

const fn member(name: &'static str, frame: MemberFrame, paths: &'static [PathSpec], dress: &'static Dress) -> MemberSpec {
    MemberSpec { name, frame, outline: Outline::Paths { paths, text: FULL }, points: &[], dress: Some(dress) }
}

/// A member that holds only a text, whose block `text` (shares of the member's box) may stand outside it: a group's box is the union of its members' boxes (an `.odg` reads it so), so a
/// label beside the figure is a text block beside a member inside it and never a member outside.
const fn beside(name: &'static str, frame: MemberFrame, dress: &'static Dress, text: TextBox) -> MemberSpec {
    MemberSpec { name, frame, outline: Outline::Paths { paths: &pin_figures::LABEL, text }, points: &[], dress: Some(dress) }
}
