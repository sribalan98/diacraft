//! The formulas by which a BPMN event, flow, message and expanded sub-process look like the kind their Shape Data says (each menu item writes its row, and the figure follows the row).
//!
//! An event's rings and markers read `BpmnEventType`, a flow's line and ends `BpmnConnectingObjectType` with its condition and direction, a message's fill `BpmnInitiating`. The menu items
//! and Shape Data rows that only one kind has are left off the others by formulas of the same row.

/// `NOT(OR(STRSAME(Prop.BpmnEventType,"<kind>"),...))`: true, so left off, unless the event is one of the kinds.
macro_rules! not_an_event {
    ($first:literal $(, $kind:literal)*) => {
        concat!(
            "NOT(OR(STRSAME(Prop.BpmnEventType,\"", $first, "\")",
            $(",STRSAME(Prop.BpmnEventType,\"", $kind, "\")",)*
            "))"
        )
    };
}

// ---- the expanded sub-process -----------------------------------------------------------------------------------------------------------

/// A loop or multi-instance marker is shown on the shape's own cells.
macro_rules! own_loop {
    () => {
        "OR(STRSAME(Prop.BpmnLoopType,\"Standard\"),STRSAME(Prop.BpmnLoopType,\"Parallel MultiInstance\"),STRSAME(Prop.BpmnLoopType,\"Sequential MultiInstance\"))"
    };
}

/// How many markers stand along the bottom: the loop, the compensation and the ad hoc tilde.
macro_rules! shown_markers {
    () => {
        concat!("(IF(", own_loop!(), ",1,0)+IF(Prop.BpmnIsForCompensation,1,0)+IF(Prop.BpmnAdHoc,1,0))")
    };
}

/// The pattern of the thin ring and of the second ring: dashed (2) for a non-interrupting event, else solid (1).
pub(super) const EVENT_PATTERN: &str = "IF(OR(STRSAME(Sheet.5!Prop.BpmnEventType,\"Start (Non-Interrupting)\"),STRSAME(Sheet.5!Prop.BpmnEventType,\"Intermediate (Non-Interrupting)\")),2,1)";
/// What hides the thin ring: an end event's ring is the thick one.
pub(super) const THIN_RING_HIDDEN: &str = "STRSAME(Sheet.5!Prop.BpmnEventType,\"End\")";
/// What hides the thick ring.
pub(super) const THICK_RING_HIDDEN: &str = "NOT(STRSAME(Sheet.5!Prop.BpmnEventType,\"End\"))";
/// What hides the second ring: only the intermediate kinds are double.
pub(super) const INNER_RING_HIDDEN: &str = "NOT(OR(STRSAME(Sheet.5!Prop.BpmnEventType,\"Intermediate\"),STRSAME(Sheet.5!Prop.BpmnEventType,\"Intermediate (Non-Interrupting)\"),STRSAME(Sheet.5!Prop.BpmnEventType,\"Intermediate (Throwing)\")))";

/// The trigger items of an event that its type does not allow (the sets of M11 of for Start, Intermediate and End; the others follow the triggers the notation allows them).
pub(super) const EVENT_MENU: &[(&str, &str)] = &[
    ("Timer", not_an_event!("Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)")),
    ("Conditional", not_an_event!("Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)")),
    ("ParallelMultiple", not_an_event!("Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)")),
    ("Error", not_an_event!("Start", "Intermediate", "End")),
    ("Compensation", not_an_event!("Start", "Intermediate", "Intermediate (Throwing)", "End")),
    ("Cancel", not_an_event!("Intermediate", "End")),
    ("Link", not_an_event!("Intermediate", "Intermediate (Throwing)")),
    ("Terminate", not_an_event!("End")),
];

/// The trigger row the Shape Data window shows for an event: the one of its type.
pub(super) const EVENT_ROWS: &[(&str, &str)] = &[
    ("BpmnTriggerOrResult_Start", not_an_event!("Start", "Start (Non-Interrupting)")),
    ("BpmnTriggerOrResult_Intermediate", not_an_event!("Intermediate", "Intermediate (Non-Interrupting)")),
    ("BpmnTriggerOrResult_End_Throwing", not_an_event!("Intermediate (Throwing)")),
    ("BpmnTriggerOrResult_End", not_an_event!("End")),
];

// ---- the flows ------------------------------------------------------------------------------------------------------------------------

/// The line of a flow: dashed for a message flow, dotted for an association, else solid. Guarded, so that a format command does not take the notation's pattern away.
pub(super) const FLOW_PATTERN: &str =
    "GUARD(IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),2,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),3,1)))";

/// The begin end: a message flow's open circle (20), an association's open arrowhead (3) when it points both ways, a sequence flow's diamond (22) or slash (23) by its condition.
pub(super) const FLOW_BEGIN: &str = "IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),20,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),IF(STRSAME(Prop.BpmnDirection,\"Both\"),3,0),IF(STRSAME(Prop.BpmnConditionType,\"Expression\"),22,IF(STRSAME(Prop.BpmnConditionType,\"Default\"),23,0))))";
/// The end: a message flow's open arrowhead (16), an association's by its direction, a sequence flow's solid arrowhead (4).
pub(super) const FLOW_END: &str = "IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),16,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),IF(OR(STRSAME(Prop.BpmnDirection,\"One\"),STRSAME(Prop.BpmnDirection,\"Both\")),3,0),4))";

const NOT_A_SEQUENCE_FLOW: &str = "NOT(STRSAME(Prop.BpmnConnectingObjectType,\"Sequence Flow\"))";
const NOT_AN_ASSOCIATION: &str = "NOT(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"))";

/// The items of a flow's menu that belong to one kind: the condition to a sequence flow, the direction to an association.
pub(super) const FLOW_MENU: &[(&str, &str)] = &[
    ("ConditionType", NOT_A_SEQUENCE_FLOW),
    ("ConditionNone", NOT_A_SEQUENCE_FLOW),
    ("ConditionExpression", NOT_A_SEQUENCE_FLOW),
    ("ConditionDefault", NOT_A_SEQUENCE_FLOW),
    ("Direction", NOT_AN_ASSOCIATION),
    ("DirectionNone", NOT_AN_ASSOCIATION),
    ("DirectionOne", NOT_AN_ASSOCIATION),
    ("DirectionBoth", NOT_AN_ASSOCIATION),
];

/// The Shape Data rows that belong to one kind of flow.
pub(super) const FLOW_ROWS: &[(&str, &str)] = &[("BpmnConditionType", NOT_A_SEQUENCE_FLOW), ("BpmnDirection", NOT_AN_ASSOCIATION)];

// ---- the message ------------------------------------------------------------------------------------------------------------------------

/// The `NoShow` of the light envelope: shown while `BpmnInitiating` is ticked.
pub(super) const LIGHT_ENVELOPE_HIDDEN: &str = "NOT(Prop.BpmnInitiating)";
/// The `NoShow` of the dark envelope.
pub(super) const DARK_ENVELOPE_HIDDEN: &str = "Prop.BpmnInitiating";
/// The fill of a message: the theme's light one while it is initiating, held in a `User` row (a format that writes this cell replaces it), else its own line colour.
pub(super) const MESSAGE_FILL: &str = "IF(Prop.BpmnInitiating,User.DiaCraftLightFill,LineColor)";

const LOOP_SHIFT: &str = concat!("0-(", shown_markers!(), "-1)/2");
const COMPENSATION_SHIFT: &str = concat!("IF(", own_loop!(), ",1,0)-(", shown_markers!(), "-1)/2");
const AD_HOC_SHIFT: &str = concat!(shown_markers!(), "-1-(", shown_markers!(), "-1)/2");

/// Where the markers along the bottom of the expanded sub-process stand: each marker section, picked by its `NoShow`, moves along x by so many steps of 0.2 inch, so that the markers shown are
/// centred together in the order loop, compensation, ad hoc.
pub(super) const EXPANDED_MARKERS: &[(&str, &str)] = &[
    ("NOT(STRSAME(Prop.BpmnLoopType,\"Standard\"))", LOOP_SHIFT),
    ("NOT(STRSAME(Prop.BpmnLoopType,\"Parallel MultiInstance\"))", LOOP_SHIFT),
    ("NOT(STRSAME(Prop.BpmnLoopType,\"Sequential MultiInstance\"))", LOOP_SHIFT),
    ("NOT(Prop.BpmnIsForCompensation)", COMPENSATION_SHIFT),
    ("NOT(Prop.BpmnAdHoc)", AD_HOC_SHIFT),
];
