//! UML Sequence (`uml-sequence`, GUID series 11): the twelve masters of the reference stencil, whose
//! descriptors, facts and figures are the family's (`family_software_notation`), and DiaCraft's extras beside them, drawn here: Destruction,
//! Combined Fragment, Interaction Use, Operand Separator, Note, Create Message and Note Link (UML 2.5.1, clause 17; nothing is traced). A destruction
//! is an X of two strokes over a label. A combined fragment is a container group of its frame (no fill), its tag (a 0.6 by 0.25 inch pentagon at the
//! top left, whose field shows the Shape Data row `Operator`) and its guard `[condition]`, the last member; an interaction use is
//! the same frame, white, with a `ref` tag. An operand separator is a dashed line with `[else]` above it; the create message is dashed with an open
//! head and the note link dashed with no end, both straight.

use crate::stencil::container::Side;
use crate::stencil::family_software_notation::masters;
use crate::stencil::group_master::{MemberFrame, MemberSpec};
use crate::stencil::kit::{self, GRID3, SIDES};
use crate::stencil::{
    CharRow, Co, ConnectorLook, Dress, FieldDef, FieldKind, FieldText, Flag, LineEnd, MasterSpec, More, Outline, OwnedPath, PathSpec, Point, Role,
    Route, Seg, TextBox, TextSpec, fh, fw, pt,
};

/// The series of the stencil's masters in their GUIDs (`D1AC000B-...`).
const SERIES: u16 = 11;

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);

// ---- shapes of the figures -----------------------------------------------------------------------------------------------------------

/// A rectangle that fills the box, as one closed path that takes the fill.
const RECT: &[Seg] = &[Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)];

static RECT_PATH: [PathSpec; 1] = [PathSpec { fill: true, segs: RECT, no_show: Flag::Off, no_line: Flag::Off }];

/// The X of a destruction: two strokes, corner to corner.
static CROSS_PATHS: [PathSpec; 2] = [
    PathSpec { fill: false, segs: &[Seg::Move(Z, Z), Seg::Line(W, H)], no_show: Flag::Off, no_line: Flag::Off },
    PathSpec { fill: false, segs: &[Seg::Move(Z, H), Seg::Line(W, Z)], no_show: Flag::Off, no_line: Flag::Off },
];

/// The line of an operand separator: one stroke across the middle of the box.
static RULE_PATH: [PathSpec; 1] =
    [PathSpec { fill: false, segs: &[Seg::Move(Z, fh(0.5)), Seg::Line(W, fh(0.5))], no_show: Flag::Off, no_line: Flag::Off }];

// ---- the text blocks ------------------------------------------------------------------------------------------------------------------

/// A destruction's label: under the X, three times as wide, from 0.9 of its height below it to 0.1.
const LABEL_WIDE: TextBox = TextBox { x: -1.0, y: -0.9, w: 3.0, h: 0.8 };

/// An operand separator's guard: above the line, in the left half of the box. The block stands from the line to past the top of the box (a line of the default 12 point text is 0.2 inch, and
/// the box is 0.25 inch tall), so that the text is clear of the line.
const GUARD_LEFT: TextBox = TextBox { x: 0.0, y: 0.5, w: 0.5, h: 1.2 };

// ---- the points ---------------------------------------------------------------------------------------------------------------------

/// A destruction's four: the ends of its arms, the corners of its box, each leaving along the horizontal axis (the router knows the four ways out and no more).
static CROSS_POINTS: [Point; 4] = [pt(0.0, 1.0, -1.0, 0.0), pt(1.0, 1.0, 1.0, 0.0), pt(1.0, 0.0, 1.0, 0.0), pt(0.0, 0.0, -1.0, 0.0)];

/// An operand separator's four: the two ends of its line and the middle of it, once up and once down.
static RULE_POINTS: [Point; 4] = [pt(0.0, 0.5, -1.0, 0.0), pt(1.0, 0.5, 1.0, 0.0), pt(0.5, 0.5, 0.0, 1.0), pt(0.5, 0.5, 0.0, -1.0)];

// ---- the dresses --------------------------------------------------------------------------------------------------------------------

/// The twelve operators of a combined fragment, in the design's order.
const OPERATOR: FieldDef = FieldDef {
    row: "Operator",
    label: "Operator",
    kind: FieldKind::FixedList("alt;opt;loop;par;break;critical;neg;assert;strict;seq;ignore;consider"),
    value: "alt",
    prompt: "The interaction operator",
};

/// A combined fragment: a container whose heading is its tag, and whose text is its guard's.
static FRAGMENT_DRESS: Dress = Dress {
    data: &[OPERATOR],
    select_mode: Some(1),
    text_edit_target: Some(false),
    obj_type: Some(1),
    role: Role::Container { heading: Side::Top, margin_in: 0.2 },
    ..Dress::NONE
};

/// A group of members whose text is the last member's, selected as a group first (an interaction use).
static GROUP_DRESS: Dress = Dress { obj_type: Some(1), select_mode: Some(1), text_edit_target: Some(false), ..Dress::NONE };

/// An operand separator: a shape people join, dashed, with the guard `[else]`.
static RULE_DRESS: Dress = Dress { line_pattern: Some(Flag::Formula("2")), text: TextSpec::Plain("[else]"), obj_type: Some(1), ..Dress::NONE };

static GUARD_DRESS: Dress = Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), text: TextSpec::Plain("[condition]"), ..Dress::NONE };
static INTERACTION_DRESS: Dress = Dress { fill_pattern: Some(0), line_pattern: Some(Flag::Off), text: TextSpec::Plain("Interaction"), ..Dress::NONE };

/// A frame with no fill: what lies under it shows.
static OPEN_FRAME: Dress = Dress { fill_pattern: Some(0), ..Dress::NONE };

/// An operator's tag shows the group's `Operator` as a field, in bold.
static TAG_FIELDS: [FieldText; 1] = [FieldText { formula: "Sheet.5!Prop.Operator", shown: "alt", char_row: 0, line_after: false }];
static TAG_DRESS: Dress = Dress { text: TextSpec::Fields(&TAG_FIELDS), chars: &[CharRow { size_pt: 8.0, style: 1, color: None }], ..Dress::NONE };

/// The tag of an interaction use says `ref`, in bold.
static REF_DRESS: Dress = Dress { text: TextSpec::Plain("ref"), chars: &[CharRow { size_pt: 8.0, style: 1, color: None }], ..Dress::NONE };

/// A destruction's X is a little heavier than a line.
static CROSS_DRESS: Dress = Dress { obj_type: Some(1), line_weight_pt: Some(1.5), ..Dress::NONE };

static CREATE_DRESS: Dress = Dress { text: TextSpec::Plain("\u{ab}create\u{bb}"), ..Dress::NONE };

static FRAGMENT_MORE: More = More { dress: Some(&FRAGMENT_DRESS), hidden: false, brings: &[] };
static INTERACTION_MORE: More = More { dress: Some(&GROUP_DRESS), hidden: false, brings: &[] };
static RULE_MORE: More = More { dress: Some(&RULE_DRESS), hidden: false, brings: &[] };
static CROSS_MORE: More = More { dress: Some(&CROSS_DRESS), hidden: false, brings: &[] };
static CREATE_MORE: More = More { dress: Some(&CREATE_DRESS), hidden: false, brings: &[] };

// ---- the groups' members --------------------------------------------------------------------------------------------------------------

/// A member of the group's own size.
const WHOLE: MemberFrame =
    MemberFrame::Formulas { pin_x: "Sheet.5!Width*0.5", pin_y: "Sheet.5!Height*0.5", width: "Sheet.5!Width", height: "Sheet.5!Height" };

/// A combined fragment: the frame (no fill), the tag at its top left and the guard in a strip right of the tag, the guard last because typing goes to it.
static FRAGMENT_MEMBERS: [MemberSpec; 3] = [
    MemberSpec {
        name: "Frame",
        frame: WHOLE,
        outline: Outline::Paths { paths: &RECT_PATH, text: TextBox::FULL },
        points: &[],
        dress: Some(&OPEN_FRAME),
    },
    MemberSpec {
        name: "Tag",
        frame: MemberFrame::Formulas {
            pin_x: scaled!("0.3"),
            pin_y: concat!("Sheet.5!Height-", scaled!("0.125")),
            width: scaled!("0.6"),
            height: scaled!("0.25"),
        },
        outline: Outline::Code { build: tag, text: TextBox::FULL },
        points: &[],
        dress: Some(&TAG_DRESS),
    },
    MemberSpec {
        name: "Guard",
        frame: MemberFrame::Formulas {
            pin_x: concat!(scaled!("0.65"), "+Width*0.5"),
            pin_y: concat!("Sheet.5!Height-", scaled!("0.125")),
            width: concat!("MAX(", scaled!("0.1"), ",MIN(", scaled!("1"), ",Sheet.5!Width-", scaled!("0.7"), "))"),
            height: scaled!("0.25"),
        },
        outline: Outline::Paths { paths: &RECT_PATH, text: TextBox::FULL },
        points: &[],
        dress: Some(&GUARD_DRESS),
    },
];

/// An interaction use: the frame (filled), the `ref` tag at its top left (0.4 by 0.25 inch) and the name over the whole box, the name last because typing goes to it.
static INTERACTION_MEMBERS: [MemberSpec; 3] = [
    MemberSpec { name: "Frame", frame: WHOLE, outline: Outline::Paths { paths: &RECT_PATH, text: TextBox::FULL }, points: &[], dress: None },
    MemberSpec {
        name: "Tag",
        frame: MemberFrame::Formulas {
            pin_x: scaled!("0.2"),
            pin_y: concat!("Sheet.5!Height-", scaled!("0.125")),
            width: scaled!("0.4"),
            height: scaled!("0.25"),
        },
        outline: Outline::Code { build: tag, text: TextBox::FULL },
        points: &[],
        dress: Some(&REF_DRESS),
    },
    MemberSpec {
        name: "Name",
        frame: WHOLE,
        outline: Outline::Paths { paths: &RECT_PATH, text: TextBox::FULL },
        points: &[],
        dress: Some(&INTERACTION_DRESS),
    },
];

const DASHED_OPEN: ConnectorLook = straight(LineEnd::Number(3), 2);
const NOTE_LINK: ConnectorLook = straight(LineEnd::None, 2);

/// The masters in the order the Shapes window lists them: the reference's twelve with DiaCraft's extras after the reference's of their kind (Destruction after Activation; Combined
/// Fragment, Interaction Use, Operand Separator and Note after the fragments; Create Message after Self Message; Note Link last).
pub(in crate::stencil) static MASTERS: [MasterSpec; 19] = [
    masters::UML_SEQUENCE_LIFELINE,
    masters::UML_SEQUENCE_ACTOR_LIFELINE,
    masters::UML_SEQUENCE_ACTIVATION,
    MasterSpec {
        identity: (SERIES, 5),
        id: "uml-sequence.destruction",
        name: crate::stencil::names::master("uml-sequence.destruction"),
        width: 0.3,
        height: 0.3,
        outline: Outline::Paths { paths: &CROSS_PATHS, text: LABEL_WIDE },
        points: &CROSS_POINTS,
        more: &CROSS_MORE,
    },
    masters::UML_SEQUENCE_LOOP_FRAGMENT,
    masters::UML_SEQUENCE_OPTIONAL_FRAGMENT,
    masters::UML_SEQUENCE_ALTERNATIVE_FRAGMENT,
    masters::UML_SEQUENCE_INTERACTION_OPERAND,
    masters::UML_SEQUENCE_OTHER_FRAGMENT,
    MasterSpec {
        identity: (SERIES, 4),
        id: "uml-sequence.fragment",
        name: crate::stencil::names::master("uml-sequence.fragment"),
        width: 3.0,
        height: 1.6,
        outline: Outline::Group { members: &FRAGMENT_MEMBERS, text: TextBox::FULL },
        points: &GRID3,
        more: &FRAGMENT_MORE,
    },
    MasterSpec {
        identity: (SERIES, 7),
        id: "uml-sequence.interaction-use",
        name: crate::stencil::names::master("uml-sequence.interaction-use"),
        width: 2.4,
        height: 0.8,
        outline: Outline::Group { members: &INTERACTION_MEMBERS, text: TextBox::FULL },
        points: &GRID3,
        more: &INTERACTION_MORE,
    },
    MasterSpec {
        identity: (SERIES, 6),
        id: "uml-sequence.operand-separator",
        name: crate::stencil::names::master("uml-sequence.operand-separator"),
        width: 3.0,
        height: 0.25,
        outline: Outline::Paths { paths: &RULE_PATH, text: GUARD_LEFT },
        points: &RULE_POINTS,
        more: &RULE_MORE,
    },
    MasterSpec {
        identity: (SERIES, 8),
        id: "uml-sequence.note",
        name: crate::stencil::names::master("uml-sequence.note"),
        width: 1.4,
        height: 0.8,
        outline: Outline::Code { build: kit::note, text: TextBox::FULL },
        points: &SIDES,
        more: &More::PLACEABLE,
    },
    masters::UML_SEQUENCE_MESSAGE,
    masters::UML_SEQUENCE_ASYNC_MESSAGE,
    masters::UML_SEQUENCE_REPLY_MESSAGE,
    masters::UML_SEQUENCE_SELF_MESSAGE,
    MasterSpec {
        identity: (SERIES, 12),
        id: "uml-sequence.create-message",
        name: crate::stencil::names::master("uml-sequence.create-message"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(DASHED_OPEN),
        points: &[],
        more: &CREATE_MORE,
    },
    MasterSpec {
        identity: (SERIES, 14),
        id: "uml-sequence.note-link",
        name: crate::stencil::names::master("uml-sequence.note-link"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(NOTE_LINK),
        points: &[],
        more: &More::NONE,
    },
];

/// The pentagon of an operator tag: a rectangle whose lower right corner is cut, by 0.12 of its width and 0.3 of its height (shares of the box, since an `.odg` writes an outline that is shares of its
/// box as the outline it draws, and writes one with fixed lengths in it as a rectangle). A tag is the same size whatever the frame (its members' frame is fixed), so the cut is too.
fn tag() -> Vec<OwnedPath> {
    vec![OwnedPath {
        fill: true,
        segs: vec![Seg::Move(Z, Z), Seg::Line(fw(0.88), Z), Seg::Line(W, fh(0.3)), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)],
        no_show: Flag::Off,
        no_line: Flag::Off,
    }]
}

// ---- the lines ----------------------------------------------------------------------------------------------------------------------

/// A straight line with these ends and this pattern.
const fn straight(end: LineEnd, pattern: u8) -> ConnectorLook {
    ConnectorLook { pattern, route: Route::Straight, ..ConnectorLook::plain(LineEnd::None, end) }
}

/// The search words of the master with this id, space separated, or `""`. Plain English: what the figure is called elsewhere and what it is for, and the names of the
/// inventory's sample lists (C68, C75) that its purpose serves: an object lifeline, an actor lifeline, an activation bar, an alternative fragment, an interaction operand, a return message.
pub(in crate::stencil) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "uml-sequence.lifeline" => "object lifeline participant instance head timeline dashed stem",
        "uml-sequence.actor-lifeline" => "actor lifeline participant user person stick figure",
        "uml-sequence.activation" => "activation bar execution occurrence focus of control",
        "uml-sequence.fragment" => {
            "alternative fragment combined interaction operator alt opt optional loop par break critical neg assert strict seq ignore consider"
        }
        "uml-sequence.destruction" => "destroy delete terminate end lifeline cross x",
        "uml-sequence.operand-separator" => "interaction operand else guard divider section alternative",
        "uml-sequence.interaction-use" => "reference ref interaction use sd diagram",
        "uml-sequence.note" => "comment annotation remark",
        "uml-sequence.message" => "synchronous call invocation request",
        "uml-sequence.async-message" => "asynchronous signal send event fire forget",
        "uml-sequence.reply-message" => "return message response answer result",
        "uml-sequence.create-message" => "creation new instantiate construct",
        "uml-sequence.self-message" => "reflexive recursive loop self call to itself",
        "uml-sequence.note-link" => "comment link anchor attach connector dashed",
        _ => "",
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/uml/uml_sequence/tests.rs"]
mod tests;
