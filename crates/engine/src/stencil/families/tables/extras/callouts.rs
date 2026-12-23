//! The Callouts stencil (`callouts`, GUID series 353): its thirty-eight masters in DiaCraft's own order, drawn by DiaCraft. It is a
//! stencil of its own beside the callout gallery, which stays (S-R2).
//!
//! **What the table says.** Sizes, drop vectors, handle places, connection points, locks, text blocks, styles and menus are the observed ones (M5 to M14); the figures are our drawings of the
//! spec's words about each look (M18). A drop shows our own short hint where the reference shows an instruction sentence, and our own word where it shows an exclamation.
//!
//! **Choices of ours**, where the spec says nothing: a leader callout's **begin is the leader's tip** (the end a person glues to the shape described) and its **end holds the text**; the
//! text's box turns its side or its lower edge to the tip as the tip moves. A box callout, an oval callout and an annotation, which the reference makes of two members, are one shape each.

use super::plan::{Align, Block, Effect, Frame, GLUING, Item, Look, PLAIN, Path, Plan, Seg, Setting, WHOLE, area, handle, item, line, solid};
use crate::formatting::Rgb;

/// A curly brace whose point is `Controls.Point` on the left, mirrored on the right.
macro_rules! brace {
    ($x:literal, $tip:literal) => {
        line(&[
            Seg::M($x, "Height"),
            Seg::A { to: (concat!($tip, "*0.5"), "Height*0.85"), via: (concat!($tip, "*0.4"), "Height*0.96") },
            Seg::L(concat!($tip, "*0.5"), "Height*0.62"),
            Seg::A { to: ($tip, "Height*0.5"), via: (concat!($tip, "*0.6"), "Height*0.53") },
            Seg::A { to: (concat!($tip, "*0.5"), "Height*0.38"), via: (concat!($tip, "*0.6"), "Height*0.47") },
            Seg::L(concat!($tip, "*0.5"), "Height*0.15"),
            Seg::A { to: ($x, "0"), via: (concat!($tip, "*0.4"), "Height*0.04") },
        ])
    };
}

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);
/// Our yellow of a note and a burst, and our warm red of a stamp.
const NOTE: Rgb = Rgb(250, 227, 122);
/// The theme colours and effects locked (M13).
const THEMED: &[&str] = &["LockThemeColors", "LockThemeEffects"];
const STAMP_RED: Rgb = Rgb(176, 57, 46);
/// The blue the dimension line is drawn in.
const DIMENSION: Rgb = Rgb(31, 71, 125);

/// A callout's common style (S-R4 (S)): a black hairline, white where filled.
const INK: Look = Look { weight_pt: 0.24, fill_pattern: 1, fill: Some(WHITE), ink: Some(BLACK), begin: 0, end: 0 };
/// The same with nothing filled.
const OPEN: Look = Look { fill_pattern: 0, fill: None, ..INK };

/// The words a callout shows when it is dropped.
const WORDS: &str = "Text";

// ---- the leader callouts --------------------------------------------------------------------------------------------------------------------------

/// The text block of a callout whose frame is turned a quarter: it fills the frame and reads level (S-R4 (T)).
const LEVEL: Block = Block {
    pt: 8.0,
    align: Align::Left,
    pin: ("Width*0.5", "0"),
    size: ("Height", "Width"),
    loc: Some(("TxtWidth", "TxtHeight*0.5")),
    angle: "-90 deg",
    margin_pt: 4.0,
    words: WORDS,
};

const LEVEL_CENTRED: Block = Block { align: Align::Centre, ..LEVEL };

/// Where the tip stands in the turned frame: the begin seen from the pin, a quarter turn back.
const TIP: &[(&str, &str)] = &[("TipX", "LocPinX+(BeginY-EndY)"), ("TipY", "LocPinY-(BeginX-EndX)")];

/// The framed box of the whole text.
const FRAME_BOX: Path = solid(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height"), Seg::L("0", "Height"), Seg::L("0", "0")]);
/// The leader from where the text is met to the tip.
const STRAIGHT: Path = line(&[Seg::M("LocPinX", "LocPinY"), Seg::L("User.TipX", "User.TipY")]);
/// A leader that leaves the side level and turns to the tip.
const ELBOW_SIDE: Path = line(&[Seg::M("LocPinX", "LocPinY"), Seg::L("LocPinX", "(LocPinY+User.TipY)*0.5"), Seg::L("User.TipX", "User.TipY")]);
/// A leader that drops from the lower edge and turns to the tip.
const ELBOW_UNDER: Path = line(&[Seg::M("LocPinX", "LocPinY"), Seg::L("(LocPinX+User.TipX)*0.5", "LocPinY"), Seg::L("User.TipX", "User.TipY")]);
/// The rule along the side the leader leaves, and under the text.
const RULE_SIDE: Path = line(&[Seg::M("0", "LocPinY"), Seg::L("Width", "LocPinY")]);
const RULE_UNDER: Path = line(&[Seg::M("LocPinX", "0"), Seg::L("LocPinX", "Height")]);

const SIDE_BOX: Plan = Plan { filled_body: true, ..leader((10.0, 15.0), Meets::Side, &[FRAME_BOX, STRAIGHT]) };
const SIDE_LINE: Plan = Plan { look: OPEN, ..leader((10.0, 15.0), Meets::Side, &[RULE_SIDE, STRAIGHT]) };
const SIDE_TEXT: Plan = Plan { look: OPEN, ..leader((10.0, 15.0), Meets::Side, &[STRAIGHT]) };
const MID_BOX: Plan = Plan { filled_body: true, ..leader((15.0, 15.0), Meets::Under, &[FRAME_BOX, STRAIGHT]) };
const MID_LINE: Plan = Plan { look: OPEN, ..leader((15.0, 15.0), Meets::Under, &[RULE_UNDER, STRAIGHT]) };
const MID_TEXT: Plan = Plan { look: OPEN, ..leader((15.0, 15.0), Meets::Under, &[STRAIGHT]) };

const CENTRE_TEXT: Plan = Plan {
    frame: Frame::Upright { width: "{16.37}", height: "{25}", x: "Width*0.5", y: "Height*0.5" },
    // The leader starts where the line from the middle to the tip leaves the text's box.
    paths: &[line(&[Seg::M("Width*0.5+User.T*(User.TipX-Width*0.5)", "Height*0.5+User.T*(User.TipY-Height*0.5)"), Seg::L("User.TipX", "User.TipY")])],
    user: &[
        ("TipX", "LocPinX+(BeginY-EndY)"),
        ("TipY", "LocPinY-(BeginX-EndX)"),
        ("T", "MIN(1,Width*0.5/MAX(ABS(User.TipX-Width*0.5),1E-6),Height*0.5/MAX(ABS(User.TipY-Height*0.5),1E-6))"),
    ],
    block: LEVEL_CENTRED,
    ..leader((25.0, 20.0), Meets::Side, &[])
};

const BEND: Plan = Plan {
    frame: upright("{16.37}", "{25}", Meets::Side),
    paths: &[line(&[Seg::M("LocPinX", "LocPinY"), Seg::L("Controls.Bend", "Controls.Bend.Y"), Seg::L("User.TipX", "User.TipY")])],
    handles: &[handle("Bend", "Width*0.5", "IF(BeginX<=EndX,Height+{6.35},-{6.35})", (1, 4), "Move the bend").glues()],
    ..leader((15.0, 15.0), Meets::Side, &[])
};

const SIDE_ELBOW_BOX: Plan = Plan { filled_body: true, ..leader((10.0, 15.0), Meets::Side, &[FRAME_BOX, ELBOW_SIDE]) };
const SIDE_LINE_ELBOW: Plan = Plan { look: OPEN, ..leader((10.0, 15.0), Meets::Side, &[RULE_SIDE, ELBOW_SIDE]) };
const SIDE_ELBOW_TEXT: Plan = Plan { look: OPEN, ..leader((10.0, 15.0), Meets::Side, &[ELBOW_SIDE]) };
const MID_ELBOW_BOX: Plan = Plan { filled_body: true, ..leader((10.0, 10.0), Meets::Under, &[FRAME_BOX, ELBOW_UNDER]) };
const MID_LINE_ELBOW: Plan = Plan { look: OPEN, ..leader((10.0, 10.0), Meets::Under, &[RULE_UNDER, ELBOW_UNDER]) };
const MID_ELBOW_TEXT: Plan = Plan { look: OPEN, ..leader((10.0, 10.0), Meets::Under, &[ELBOW_UNDER]) };

const BOX_CALLOUT: Plan = Plan {
    frame: Frame::Point,
    vector: (20.0, 20.0),
    paths: &[
        line(&[
            Seg::M("-User.HW", "-User.HH"),
            Seg::L("User.HW", "-User.HH"),
            Seg::L("User.HW", "User.HH"),
            Seg::L("-User.HW", "User.HH"),
            Seg::L("-User.HW", "-User.HH"),
        ]),
        line(&[Seg::M("User.DX*User.T", "User.DY*User.T"), Seg::L("User.DX", "User.DY")]),
    ],
    handles: &[handle("Side", "-{12}", "0", (3, 1), "Set the box's width"), handle("Rise", "0", "{12.5}", (1, 3), "Set the box's height")],
    user: &[
        ("DX", "EndX-BeginX"),
        ("DY", "EndY-BeginY"),
        ("HW", "MAX({1},ABS(Controls.Side))"),
        ("HH", "MAX({1},ABS(Controls.Rise.Y))"),
        ("T", "MIN(1,User.HW/MAX(ABS(User.DX),1E-6),User.HH/MAX(ABS(User.DY),1E-6))"),
    ],
    locks: &["LockHeight", "LockGroup", "LockRotate"],
    block: at_end("{24}", "{25}"),
    look: OPEN,
    ..GLUING
};

const OVAL_CALLOUT: Plan = Plan {
    paths: &[
        line(&[Seg::Oval { centre: ("0", "0"), right: ("User.HW", "0"), top: ("0", "User.HH") }]),
        line(&[Seg::M("User.DX*User.T", "User.DY*User.T"), Seg::L("User.DX", "User.DY")]),
    ],
    handles: &[handle("Side", "-{15.5}", "0", (3, 1), "Set the oval's width"), handle("Rise", "0", "{12}", (1, 3), "Set the oval's height")],
    user: &[
        ("DX", "EndX-BeginX"),
        ("DY", "EndY-BeginY"),
        ("HW", "MAX({1},ABS(Controls.Side))"),
        ("HH", "MAX({1},ABS(Controls.Rise.Y))"),
        ("T", "MIN(1,1/MAX(SQRT((User.DX/User.HW)^2+(User.DY/User.HH)^2),1E-6))"),
    ],
    block: at_end("{31}", "{24}"),
    ..BOX_CALLOUT
};

const ANNOTATION: Plan = Plan {
    frame: Frame::Upright { width: "{16.37}", height: "{25}", x: "0", y: "Controls.Span.Y*0.5" },
    vector: (15.0, 15.0),
    paths: &[
        line(&[Seg::M("{3}", "0"), Seg::L("0", "0"), Seg::L("0", "Controls.Span.Y"), Seg::L("{3}", "Controls.Span.Y")]),
        line(&[Seg::M("0", "Controls.Span.Y*0.5"), Seg::L("User.TipX", "User.TipY")]),
    ],
    handles: &[handle("Span", "0", "{20.83}", (1, 0), "Set the bracket's length")],
    user: TIP,
    locks: &["LockGroup", "LockVtxEdit", "LockRotate"],
    block: Block { margin_pt: 4.0, ..LEVEL },
    look: OPEN,
    ..GLUING
};

const GROWING: F = "GUARD(MAX({23.14},TEXTHEIGHT(TheText,Width)))";
const GROWING_BRACES: F = "GUARD(MAX({24.39},TEXTHEIGHT(TheText,Width)))";

const LINE_WITH_TEXT: Plan = grows(GROWING, &[line(&[Seg::M("0", "0"), Seg::L("0", "Height")])], &[("0", "Height*0.5")]);

const PARTIAL_BRACKET: Plan = Plan {
    handles: &[handle("Arm", "{4.78}", "0", (2, 1), "Set the bracket's length")],
    locks: &["LockHeight", "LockCalcWH"],
    ..grows(
        GROWING,
        &[line(&[Seg::M("Controls.Arm", "Height"), Seg::L("0", "Height"), Seg::L("0", "0"), Seg::L("Controls.Arm", "0")])],
        &[("0", "Height*0.5")],
    )
};

const FULL_BRACKET: Plan =
    grows(GROWING, &[line(&[Seg::M("{3}", "Height"), Seg::L("0", "Height"), Seg::L("0", "0"), Seg::L("{3}", "0")])], &[("0", "Height*0.5")]);

const BRACES: Plan = Plan {
    handles: &[handle("Point", "-{2.5}", "Height*0.5", (2, 1), "Set the point of the brace")],
    user: &[("Mirror", "Width-Controls.Point")],
    locks: &["LockHeight", "LockCalcWH"],
    block: Block { align: Align::Left, words: WORDS, size: ("Width*0.969", "Height*0.949"), ..WHOLE },
    ..grows(
        GROWING_BRACES,
        &[
            brace!("0", "Controls.Point"),
            line(&[
                Seg::M("Width", "Height"),
                Seg::A { to: ("Width-Controls.Point*0.5", "Height*0.85"), via: ("Width-Controls.Point*0.4", "Height*0.96") },
                Seg::L("Width-Controls.Point*0.5", "Height*0.62"),
                Seg::A { to: ("User.Mirror", "Height*0.5"), via: ("Width-Controls.Point*0.6", "Height*0.53") },
                Seg::A { to: ("Width-Controls.Point*0.5", "Height*0.38"), via: ("Width-Controls.Point*0.6", "Height*0.47") },
                Seg::L("Width-Controls.Point*0.5", "Height*0.15"),
                Seg::A { to: ("Width", "0"), via: ("Width-Controls.Point*0.4", "Height*0.04") },
            ]),
        ],
        &[("Width*-0.0625", "Height*0.5"), ("Width*1.063", "Height*0.5"), ("Width*0.5", "0"), ("Width*0.5", "Height")],
    )
};

// ---- brackets with a short text -------------------------------------------------------------------------------------------------------------------

const TEXT_WAYS: &[Item] = &[
    item("Perpendicular", "Text Perpendicular", Effect::Choose { cell: "TextDir", value: 0.0 }).marked(),
    item("Parallel", "Text Parallel", Effect::Choose { cell: "TextDir", value: 1.0 }),
    item("Narrow", "_Narrow Paragraph", Effect::Choose { cell: "Paragraph", value: 0.0 }).marked(),
    item("Medium", "Medium Paragraph", Effect::Choose { cell: "Paragraph", value: 1.0 }),
    item("Unlimited", "Unlimited Paragraph", Effect::Choose { cell: "Paragraph", value: 2.0 }),
];

const TEXT_SETTINGS: &[(&str, Setting)] = &[("TextDir", Setting::Number(0.0)), ("Paragraph", Setting::Number(0.0))];

/// Where the text handle of a bracket stands, and the brace's, which moves its point too.
const AT_TEXT: super::plan::Xy = ("Controls.Text", "Controls.Text.Y");
const AT_MOVE: super::plan::Xy = ("Controls.Move", "Controls.Move.Y");

const TEXT_USER: &[(&str, &str)] = &[("TextWidth", "IF(User.Paragraph=0,{14.11},IF(User.Paragraph=1,{25.4},TEXTWIDTH(TheText)))")];

const SIDE_BRACKET: Plan = Plan {
    paths: &[line(&[Seg::M("0", "Height"), Seg::L("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height")])],
    handles: &[handle("Text", "Width*0.5", "-{7.06}", (0, 1), "Move the text")],
    block: beside(AT_TEXT),
    ..bracket_box("{10}")
};

const SIDE_BRACE: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "Height"),
        Seg::A { to: ("Width*0.12", "User.Spine"), via: ("Width*0.03", "(Height+User.Spine)*0.5") },
        Seg::L("Controls.Point-Width*0.12", "User.Spine"),
        Seg::A { to: ("Controls.Point", "Controls.Point.Y"), via: ("Controls.Point-Width*0.03", "(User.Spine+Controls.Point.Y)*0.5") },
        Seg::A { to: ("Controls.Point+Width*0.12", "User.Spine"), via: ("Controls.Point+Width*0.03", "(User.Spine+Controls.Point.Y)*0.5") },
        Seg::L("Width*0.88", "User.Spine"),
        Seg::A { to: ("Width", "Height"), via: ("Width*0.97", "(Height+User.Spine)*0.5") },
    ])],
    handles: &[
        handle("Move", "Width*0.5", "-{9.55}", (3, 1), "Move the text and the point"),
        handle("Point", "Controls.Move", "-{2.5}", (1, 2), "Set the point of the brace"),
    ],
    user: &[("TextWidth", "IF(User.Paragraph=0,{14.11},IF(User.Paragraph=1,{25.4},TEXTWIDTH(TheText)))"), ("Spine", "(Height+Controls.Point.Y)*0.5")],
    locks: &["LockCalcWH"],
    block: beside(AT_MOVE),
    ..bracket_box("{5}")
};

const SIDE_PARENTHESIS: Plan = Plan {
    paths: &[line(&[Seg::M("0", "Height"), Seg::A { to: ("Width", "Height"), via: ("Width*0.5", "Height-Controls.Curve.Y*2") }])],
    handles: &[handle("Text", "Width*0.51", "-{7.05}", (0, 1), "Move the text"), handle("Curve", "Width*0.5", "Height*0.5", (1, 0), "Set the curve")],
    locks: &["LockCalcWH"],
    block: beside(AT_TEXT),
    ..bracket_box("{5}")
};

const YELLOW_NOTE: Plan = Plan {
    points: &[("Width*0.5", "0"), ("Width*0.5", "Height"), ("0", "Height*0.5"), ("Width", "Height*0.5")],
    look: Look { weight_pt: 0.75, fill: Some(NOTE), ink: None, ..INK },
    locks: THEMED,
    ..shape(
        "{40}",
        "{40}",
        &[area(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height"), Seg::L("0", "Height"), Seg::L("0", "0")])],
        Block { pt: 12.0, words: "Note", ..WHOLE },
    )
};

const FILE: Plan = shape(
    "{40}",
    "{25}",
    &[solid(&[
        Seg::M("0", "0"),
        Seg::L("Width", "0"),
        Seg::L("Width", "Height*0.86"),
        Seg::L("Width*0.46", "Height*0.86"),
        Seg::L("Width*0.40", "Height"),
        Seg::L("0", "Height"),
        Seg::L("0", "0"),
    ])],
    Block { align: Align::Left, words: "", ..WHOLE },
);

const TAG: Plan = Plan {
    frame: Frame::Box { width: "{15}", height: "{25}", angle: "-90 deg" },
    handles: &[handle("String", "Width*0.5", "Height-{0.8}", (3, 4), "Move the end of the string").glues()],
    points: &[("Width*0.5", "Height*0.95")],
    block: Block {
        pt: 8.0,
        align: Align::Centre,
        pin: ("0", "0"),
        size: ("Height*0.7", "Width"),
        loc: Some(("0", "TxtHeight")),
        angle: "90 deg",
        margin_pt: 4.0,
        words: "Tag",
    },
    ..shape(
        "",
        "",
        &[
            solid(&[
                Seg::M("0", "0"),
                Seg::L("Width", "0"),
                Seg::L("Width", "Height*0.72"),
                Seg::L("Width*0.7", "Height*0.86"),
                Seg::L("Width*0.3", "Height*0.86"),
                Seg::L("0", "Height*0.72"),
                Seg::L("0", "0"),
            ]),
            line(&[Seg::Oval { centre: ("Width*0.5", "Height*0.77"), right: ("Width*0.58", "Height*0.77"), top: ("Width*0.5", "Height*0.818") }]),
            line(&[Seg::M("Width*0.5", "Height*0.77"), Seg::L("Controls.String", "Controls.String.Y")]),
        ],
        WHOLE,
    )
};

const WORD_BALLOON: Plan = Plan {
    handles: &[handle("Tip", "-{10}", "-{5}", (2, 2), "Move the pointer's tip").glues()],
    locks: &["LockVtxEdit"],
    ..shape(
        "{30}",
        "{25}",
        &[
            solid(&[
                Seg::M("{5}", "0"),
                Seg::L("Width-{5}", "0"),
                Seg::A { to: ("Width", "{5}"), via: ("Width-{1.46}", "{1.46}") },
                Seg::L("Width", "Height-{5}"),
                Seg::A { to: ("Width-{5}", "Height"), via: ("Width-{1.46}", "Height-{1.46}") },
                Seg::L("{5}", "Height"),
                Seg::A { to: ("0", "Height-{5}"), via: ("{1.46}", "Height-{1.46}") },
                Seg::L("0", "{5}"),
                Seg::A { to: ("{5}", "0"), via: ("{1.46}", "{1.46}") },
            ]),
            solid(&[Seg::M("Width*0.18", "0"), Seg::L("Controls.Tip", "Controls.Tip.Y"), Seg::L("Width*0.38", "0"), Seg::L("Width*0.18", "0")]),
        ],
        Block { align: Align::Left, words: WORDS, ..WHOLE },
    )
};

const BALLOON_BOX: Path = solid(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height"), Seg::L("0", "Height"), Seg::L("0", "0")]);

const BALLOON_HORIZONTAL: Plan = balloon(
    Meets::Side,
    &[
        BALLOON_BOX,
        solid(&[
            Seg::M("LocPinX-ABS(Controls.Wedge-Width*0.5)", "LocPinY"),
            Seg::L("User.TipX", "User.TipY"),
            Seg::L("LocPinX+ABS(Controls.Wedge-Width*0.5)", "LocPinY"),
            Seg::L("LocPinX-ABS(Controls.Wedge-Width*0.5)", "LocPinY"),
        ]),
    ],
    &[handle("Wedge", "Width*0.5+{2.5}", "Height", (3, 1), "Set the pointer's width")],
    "",
);

const BALLOON_VERTICAL: Plan = balloon(
    Meets::Under,
    &[
        BALLOON_BOX,
        solid(&[
            Seg::M("LocPinX", "LocPinY-ABS(Controls.Wedge.Y-Height*0.5)"),
            Seg::L("User.TipX", "User.TipY"),
            Seg::L("LocPinX", "LocPinY+ABS(Controls.Wedge.Y-Height*0.5)"),
            Seg::L("LocPinX", "LocPinY-ABS(Controls.Wedge.Y-Height*0.5)"),
        ]),
    ],
    &[handle("Wedge", "0", "Height*0.5+{2.5}", (1, 3), "Set the pointer's width")],
    "",
);

// ---- stamps and bursts ------------------------------------------------------------------------------------------------------------------------------

const STAMP_TEXT: Block = Block { pt: 18.0, size: ("Width*0.818", "Height*0.648"), words: "NOTICE", ..WHOLE };
const STAMP: Look = Look { weight_pt: 0.75, fill_pattern: 1, fill: Some(STAMP_RED), ink: None, begin: 0, end: 0 };

const ANGLED_STAMP: Plan = stamp(
    &[
        area(&[
            Seg::M("{3}", "0"),
            Seg::L("Width-{3}", "0"),
            Seg::L("Width", "{3}"),
            Seg::L("Width", "Height-{3}"),
            Seg::L("Width-{3}", "Height"),
            Seg::L("{3}", "Height"),
            Seg::L("0", "Height-{3}"),
            Seg::L("0", "{3}"),
            Seg::L("{3}", "0"),
        ]),
        area(&[
            Seg::M("{4}", "{1.5}"),
            Seg::L("Width-{4}", "{1.5}"),
            Seg::L("Width-{1.5}", "{4}"),
            Seg::L("Width-{1.5}", "Height-{4}"),
            Seg::L("Width-{4}", "Height-{1.5}"),
            Seg::L("{4}", "Height-{1.5}"),
            Seg::L("{1.5}", "Height-{4}"),
            Seg::L("{1.5}", "{4}"),
            Seg::L("{4}", "{1.5}"),
        ]),
    ],
    &["LockWidth", "LockHeight", "LockVtxEdit", "LockThemeColors", "LockThemeEffects"],
);

const ROUNDED_STAMP: Plan = stamp(
    &[
        area(&[
            Seg::M("{4}", "0"),
            Seg::L("Width-{4}", "0"),
            Seg::A { to: ("Width", "{4}"), via: ("Width-{1.17}", "{1.17}") },
            Seg::L("Width", "Height-{4}"),
            Seg::A { to: ("Width-{4}", "Height"), via: ("Width-{1.17}", "Height-{1.17}") },
            Seg::L("{4}", "Height"),
            Seg::A { to: ("0", "Height-{4}"), via: ("{1.17}", "Height-{1.17}") },
            Seg::L("0", "{4}"),
            Seg::A { to: ("{4}", "0"), via: ("{1.17}", "{1.17}") },
        ]),
        area(&[
            Seg::M("{4}", "{1.5}"),
            Seg::L("Width-{4}", "{1.5}"),
            Seg::A { to: ("Width-{1.5}", "{4}"), via: ("Width-{2.23}", "{2.23}") },
            Seg::L("Width-{1.5}", "Height-{4}"),
            Seg::A { to: ("Width-{4}", "Height-{1.5}"), via: ("Width-{2.23}", "Height-{2.23}") },
            Seg::L("{4}", "Height-{1.5}"),
            Seg::A { to: ("{1.5}", "Height-{4}"), via: ("{2.23}", "Height-{2.23}") },
            Seg::L("{1.5}", "{4}"),
            Seg::A { to: ("{4}", "{1.5}"), via: ("{2.23}", "{2.23}") },
        ]),
    ],
    &["LockWidth", "LockHeight", "LockCalcWH", "LockThemeColors", "LockThemeEffects"],
);

const BURST: Look = Look { weight_pt: 0.24, fill_pattern: 1, fill: Some(NOTE), ink: None, begin: 0, end: 0 };

const BLUNT_BURST: Plan = Plan {
    look: BURST,
    locks: THEMED,
    ..shape(
        "{50}",
        "{40}",
        &[solid(&[
            Seg::M("Width*0.8864", "Height*0.3965"),
            Seg::A { to: ("Width*0.8864", "Height*0.6035"), via: ("Width*1", "Height*0.5") },
            Seg::A { to: ("Width*0.7828", "Height*0.7828"), via: ("Width*0.933", "Height*0.75") },
            Seg::A { to: ("Width*0.6035", "Height*0.8864"), via: ("Width*0.75", "Height*0.933") },
            Seg::A { to: ("Width*0.3965", "Height*0.8864"), via: ("Width*0.5", "Height*1") },
            Seg::A { to: ("Width*0.2172", "Height*0.7828"), via: ("Width*0.25", "Height*0.933") },
            Seg::A { to: ("Width*0.1136", "Height*0.6035"), via: ("Width*0.067", "Height*0.75") },
            Seg::A { to: ("Width*0.1136", "Height*0.3965"), via: ("Width*0", "Height*0.5") },
            Seg::A { to: ("Width*0.2172", "Height*0.2172"), via: ("Width*0.067", "Height*0.25") },
            Seg::A { to: ("Width*0.3965", "Height*0.1136"), via: ("Width*0.25", "Height*0.067") },
            Seg::A { to: ("Width*0.6035", "Height*0.1136"), via: ("Width*0.5", "Height*0") },
            Seg::A { to: ("Width*0.7828", "Height*0.2172"), via: ("Width*0.75", "Height*0.067") },
            Seg::A { to: ("Width*0.8864", "Height*0.3965"), via: ("Width*0.933", "Height*0.25") },
        ])],
        Block { pt: 12.0, pin: ("Width*0.516", "Height*0.5"), size: ("Width*0.781", "Height*0.75"), words: "NEW", ..WHOLE },
    )
};

const SHARP_BURST: Plan = Plan {
    look: BURST,
    locks: THEMED,
    ..shape(
        "{50}",
        "{40}",
        &[solid(&[
            Seg::M("Width*1", "Height*0.5"),
            Seg::L("Width*0.7827", "Height*0.5645"),
            Seg::L("Width*0.8964", "Height*0.6909"),
            Seg::L("Width*0.7502", "Height*0.6995"),
            Seg::L("Width*0.7993", "Height*0.8753"),
            Seg::L("Width*0.6519", "Height*0.8153"),
            Seg::L("Width*0.589", "Height*0.89"),
            Seg::L("Width*0.5", "Height*0.79"),
            Seg::L("Width*0.3887", "Height*0.9875"),
            Seg::L("Width*0.3612", "Height*0.7883"),
            Seg::L("Width*0.2132", "Height*0.8596"),
            Seg::L("Width*0.2264", "Height*0.7182"),
            Seg::L("Width*0.1216", "Height*0.6822"),
            Seg::L("Width*0.2173", "Height*0.5645"),
            Seg::L("Width*0", "Height*0.5"),
            Seg::L("Width*0.188", "Height*0.4288"),
            Seg::L("Width*0.0946", "Height*0.3048"),
            Seg::L("Width*0.2264", "Height*0.2818"),
            Seg::L("Width*0.1945", "Height*0.1169"),
            Seg::L("Width*0.3742", "Height*0.2387"),
            Seg::L("Width*0.4088", "Height*0.1003"),
            Seg::L("Width*0.5", "Height*0.18"),
            Seg::L("Width*0.6113", "Height*0.0125"),
            Seg::L("Width*0.6519", "Height*0.1847"),
            Seg::L("Width*0.7681", "Height*0.1638"),
            Seg::L("Width*0.7267", "Height*0.3192"),
            Seg::L("Width*0.9235", "Height*0.2961"),
            Seg::L("Width*0.812", "Height*0.4288"),
            Seg::L("Width*1", "Height*0.5"),
        ])],
        Block { pt: 12.0, size: ("Width*0.5", "Height*0.667"), words: "NEW", ..WHOLE },
    )
};

// ---- the dimension -----------------------------------------------------------------------------------------------------------------------------------

const DIMENSION_MENU: &[Item] = &[
    item("LeftOnly", "Left Extension Only", Effect::Choose { cell: "Extensions", value: 1.0 }),
    item("RightOnly", "Right Extension Only", Effect::Choose { cell: "Extensions", value: 2.0 }),
    item("NoExtensions", "No Extensions", Effect::Choose { cell: "Extensions", value: 3.0 }),
    item("BothExtensions", "Both Extensions", Effect::Choose { cell: "Extensions", value: 0.0 }).marked(),
    item("Even", "_Set to Even Extensions", Effect::EvenExtensions),
];

/// A dimension line with arrowheads at both ends, extension lines down to the measured points and the measured length for its text. The line is two paths from its middle, so that each ends
/// in the line's end arrow.
const DIMENSION_LINE: Plan = Plan {
    frame: Frame::Rotating { height: "MAX({0.5},Controls.Line.Y)", base: "0" },
    vector: (20.0, 0.0),
    paths: &[
        // The two halves of the dimension line stop short of the text while it stands on the line and the span is longer than the text and its padding. A shorter span is drawn whole, and the text
        // stands above it (the block's pin below). Each half starts between the measured points, wherever the text is moved.
        line(&[
            Seg::M(
                "IF(AND(ABS(Controls.Place.Y-Height)<{2},Width>TxtWidth+{2}),MIN(Width,MAX(0,Controls.Place-TxtWidth*0.5-{1})),Width*0.5)",
                "Height",
            ),
            Seg::L("0", "Height"),
        ]),
        line(&[
            Seg::M(
                "IF(AND(ABS(Controls.Place.Y-Height)<{2},Width>TxtWidth+{2}),MAX(0,MIN(Width,Controls.Place+TxtWidth*0.5+{1})),Width*0.5)",
                "Height",
            ),
            Seg::L("Width", "Height"),
        ]),
        line(&[Seg::M("0", "0"), Seg::L("0", "Height+{1}")]).hidden_while("OR(User.Extensions=2,User.Extensions=3)"),
        line(&[Seg::M("Controls.Extension", "Controls.Extension.Y"), Seg::L("Width", "Height+{1}")])
            .hidden_while("OR(User.Extensions=1,User.Extensions=3)"),
    ],
    handles: &[
        handle("Extension", "Width", "0", (2, 2), "Move an extension line").glues(),
        handle("Line", "Width", "{5}", (1, 2), "Set the height of the dimension line"),
        handle("Place", "Width*0.5", "Height", (3, 4), "Move the text"),
    ],
    settings: &[("Extensions", Setting::Number(0.0))],
    items: DIMENSION_MENU,
    points: &[("Width*0.5", "Height")],
    locks: &["LockHeight", "LockVtxEdit", "LockCalcWH"],
    block: Block {
        pt: 8.0,
        align: Align::Centre,
        // On a span too short to hold it, a text that stands on the line is lifted above it.
        pin: ("Controls.Place", "IF(AND(ABS(Controls.Place.Y-Height)<{2},Width<=TxtWidth+{2}),Height+TxtHeight*0.5+{0.5},Controls.Place.Y)"),
        size: ("{9.07}", "{3.39}"),
        loc: None,
        angle: "0",
        margin_pt: 0.0,
        words: "",
    },
    look: Look { weight_pt: 0.24, fill_pattern: 0, fill: None, ink: Some(DIMENSION), begin: 0, end: 4 },
    measure: true,
    ..PLAIN
};

// ---- data callouts -----------------------------------------------------------------------------------------------------------------------------------

const DATA_MENU: &[Item] =
    &[item("Configure", "Configure Callout...", Effect::CalloutFields), item("HideLeader", "Hide Leader", Effect::Toggle { cell: "HideLeader" })];

/// A leader from the middle of a data callout to the end of its leader (`Scratch` row 0: the shape it is tied to, or the place its handle was put), not drawn while the end is inside the box.
const DATA_LEADER: Path = line(&[Seg::M("Width*0.5", "Height*0.5"), Seg::L("Scratch.X1", "Scratch.Y1")])
    .hidden_while("OR(User.HideLeader,AND(ABS(Scratch.X1-Width*0.5)<=Width*0.5,ABS(Scratch.Y1-Height*0.5)<=Height*0.5))");

const TIE_HANDLE: &[super::plan::Handle] =
    &[handle("Tie", "Width*0.5", "Height*0.5", (0, 0), "Where the leader ends until the callout is tied to a shape").glues()];

const DATA_BOX: Path = solid(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height"), Seg::L("0", "Height"), Seg::L("0", "0")]);
const DATA_TEXT: Block = Block { pt: 8.0, align: Align::Centre, words: "", ..WHOLE };

const CUSTOM_1: Plan = data_callout("{25}", "{7.4}", &[DATA_LEADER, DATA_BOX], DATA_TEXT, 0.75);
const CUSTOM_2: Plan = data_callout("{19}", "{19}", &[DATA_LEADER, DATA_BOX], DATA_TEXT, 0.24);

const CUSTOM_3: Plan = data_callout(
    "{25.4}",
    "{19.05}",
    &[DATA_LEADER, DATA_BOX, line(&[Seg::M("0", "Height*0.667"), Seg::L("Width", "Height*0.667")])],
    Block { pin: ("Width*0.5", "Height*0.333"), size: ("Width", "Height*0.667"), ..DATA_TEXT },
    0.24,
);

// ---- the table -----------------------------------------------------------------------------------------------------------------------------------

// The thirty-eight masters in DiaCraft's order (S-R6). The reference writes two names with two spaces; DiaCraft shows one, and keeps the reference's as the import key.
family_stencil!(
    ROWS,
    NAMES,
    MASTERS,
    ACTIONS,
    CATALOGS,
    ENTRIES,
    353,
    38,
    "callouts",
    super::observed::CALLOUTS,
    [
        (1, "side-box-callout", "Side box callout", "Side box callout", 1, "callout leader box note", (18.03, 0.0), SIDE_BOX),
        (2, "side-line-callout", "Side line callout", "Side line callout", 2, "callout leader line note", (18.03, 0.0), SIDE_LINE),
        (3, "side-text-callout", "Side text callout", "Side text callout", 3, "callout leader text note", (18.03, 0.0), SIDE_TEXT),
        (4, "mid-box-callout", "Mid box callout", "Mid box callout", 4, "callout leader box note", (21.21, 0.0), MID_BOX),
        (5, "mid-line-callout", "Mid line callout", "Mid line callout", 5, "callout leader line note", (21.21, 0.0), MID_LINE),
        (6, "mid-text-callout", "Mid text callout", "Mid text callout", 6, "callout leader text note", (21.21, 0.0), MID_TEXT),
        (7, "centre-text-callout", "Centre text callout", "Centre text callout", 14, "callout leader centre note", (32.02, 0.0), CENTRE_TEXT),
        (8, "bend-callout", "Bend callout", "Bend callout", 15, "callout leader bend note", (21.21, 0.0), BEND),
        (9, "side-elbow-box", "Side elbow box", "Side elbow box", 7, "callout elbow box note", (18.03, 0.0), SIDE_ELBOW_BOX),
        (10, "side-line-elbow", "Side line elbow", "Side line elbow", 8, "callout elbow line note", (18.03, 0.0), SIDE_LINE_ELBOW),
        (11, "side-elbow-callout", "Side elbow callout", "Side elbow callout", 9, "callout elbow text note", (18.03, 0.0), SIDE_ELBOW_TEXT),
        (12, "mid-elbow-box", "Mid elbow box", "Mid elbow box", 10, "callout elbow box note", (14.14, 0.0), MID_ELBOW_BOX),
        (13, "mid-line-elbow", "Mid line elbow", "Mid line elbow", 11, "callout elbow line note", (14.14, 0.0), MID_LINE_ELBOW),
        (14, "mid-elbow-callout", "Mid elbow callout", "Mid elbow callout", 12, "callout elbow text note", (14.14, 0.0), MID_ELBOW_TEXT),
        (15, "box-callout", "Box callout", "Box  callout", 18, "callout area box leader", (28.28, 0.0), BOX_CALLOUT),
        (16, "oval-callout", "Oval callout", "Oval  callout", 17, "callout area oval leader", (28.28, 0.0), OVAL_CALLOUT),
        (17, "annotation", "Annotation", "Annotation", 13, "annotation bracket span", (21.21, 0.0), ANNOTATION),
        (18, "line-with-text", "Line with text", "Line with text", 19, "text rule note", (40.0, 23.14), LINE_WITH_TEXT),
        (19, "partial-bracket-text", "Partial bracket text", "Partial bracket text", 20, "text bracket note", (40.0, 23.14), PARTIAL_BRACKET),
        (20, "full-bracket-text", "Full bracket text", "Full bracket text", 21, "text bracket note", (40.0, 23.14), FULL_BRACKET),
        (21, "braces-with-text", "Braces with text", "Braces with text", 16, "text braces note", (40.0, 24.39), BRACES),
        (22, "side-bracket", "Side bracket", "Side bracket", 22, "bracket label span", (20.0, 10.0), SIDE_BRACKET),
        (23, "side-brace", "Side brace", "Side brace", 23, "brace label span", (20.0, 5.0), SIDE_BRACE),
        (24, "side-parenthesis", "Side parenthesis", "Side parenthesis", 24, "parenthesis label span", (20.0, 5.0), SIDE_PARENTHESIS),
        (25, "yellow-note", "Yellow note", "Yellow note", 26, "note sticky", (40.0, 40.0), YELLOW_NOTE),
        (26, "file", "File", "File", 25, "file card folder note", (40.0, 25.0), FILE),
        (27, "tag", "Tag", "Tag", 27, "tag label string", (15.0, 25.0), TAG),
        (28, "2d-word-balloon", "2-D word balloon", "2-D word balloon", 28, "balloon speech", (30.0, 25.0), WORD_BALLOON),
        (29, "balloon-horizontal", "Balloon horizontal", "Balloon horizontal", 29, "balloon speech wedge", (21.21, 0.0), BALLOON_HORIZONTAL),
        (30, "balloon-vertical", "Balloon vertical", "Balloon vertical", 30, "balloon speech wedge", (21.21, 0.0), BALLOON_VERTICAL),
        (31, "angled-stamp", "Angled stamp", "Angled stamp", 31, "stamp mark", (34.87, 18.06), ANGLED_STAMP),
        (32, "rounded-stamp", "Rounded stamp", "Rounded stamp", 32, "stamp mark rounded", (34.87, 18.06), ROUNDED_STAMP),
        (33, "blunt-starburst", "Blunt starburst", "Blunt starburst", 33, "burst star attention", (50.0, 40.0), BLUNT_BURST),
        (34, "sharp-starburst", "Sharp starburst", "Sharp starburst", 34, "burst star attention", (50.0, 40.0), SHARP_BURST),
        (35, "automatic-dimension", "Automatic dimension", "Automatic dimension", 35, "dimension measure length", (20.0, 0.0), DIMENSION_LINE),
        (36, "custom-callout-1", "Custom callout 1", "Custom callout 1", 36, "data callout shape data", (25.0, 7.4), CUSTOM_1),
        (37, "custom-callout-2", "Custom callout 2", "Custom callout 2", 37, "data callout shape data", (19.0, 19.0), CUSTOM_2),
        (38, "custom-callout-3", "Custom callout 3", "Custom callout 3", 38, "data callout shape data", (25.4, 19.05), CUSTOM_3),
    ]
);

/// How the text meets the leader.
#[derive(Clone, Copy)]
enum Meets {
    /// By the nearer side of the box.
    Side,
    /// By the middle of the lower edge (the upper one when the tip is above).
    Under,
}

type F = super::plan::F;

const fn upright(width: F, height: F, meets: Meets) -> Frame {
    match meets {
        Meets::Side => Frame::Upright { width, height, x: "Width*0.5", y: "IF(BeginX<=EndX,Height,0)" },
        Meets::Under => Frame::Upright { width, height, x: "IF(BeginY<=EndY,0,Width)", y: "Height*0.5" },
    }
}

const fn leader(vector: (f64, f64), meets: Meets, paths: &'static [Path]) -> Plan {
    Plan {
        frame: upright("{12.98}", "{30}", meets),
        vector,
        paths,
        user: TIP,
        locks: &["LockVtxEdit", "LockCalcWH", "LockRotate"],
        block: LEVEL,
        look: INK,
        ..GLUING
    }
}

// ---- shapes with a leader -------------------------------------------------------------------------------------------------------------------------

/// The text of a box or oval callout: at the end, away from the area.
const fn at_end(width: F, height: F) -> Block {
    Block {
        pt: 8.0,
        align: Align::Left,
        pin: ("User.DX", "User.DY"),
        size: (width, height),
        loc: Some(("IF(User.DX>=0,0,TxtWidth)", "TxtHeight*0.5")),
        angle: "0",
        margin_pt: 0.0,
        words: WORDS,
    }
}

// ---- text with marks ------------------------------------------------------------------------------------------------------------------------------

/// A 40 mm wide block of text that grows in height with its text, never under `least`.
const fn grows(height: F, paths: &'static [Path], points: &'static [super::plan::Xy]) -> Plan {
    Plan {
        frame: Frame::Box { width: "{40}", height, angle: "0" },
        paths,
        points,
        locks: &["LockHeight"],
        block: Block { align: Align::Left, words: WORDS, ..WHOLE },
        look: OPEN,
        ..PLAIN
    }
}

/// The short text of a bracket, standing at its handle `pin`.
const fn beside(pin: super::plan::Xy) -> Block {
    Block {
        pt: 8.0,
        align: Align::Centre,
        pin,
        size: ("User.TextWidth", "{6.21}"),
        loc: None,
        angle: "IF(User.TextDir=0,-90 deg,0 deg)",
        margin_pt: 4.0,
        words: WORDS,
    }
}

const fn bracket_box(height: F) -> Plan {
    Plan {
        frame: Frame::Box { width: "{20}", height, angle: "90 deg" },
        user: TEXT_USER,
        settings: TEXT_SETTINGS,
        items: TEXT_WAYS,
        look: OPEN,
        ..PLAIN
    }
}

// ---- notes, tags, balloons ------------------------------------------------------------------------------------------------------------------------

const fn shape(width: F, height: F, paths: &'static [Path], block: Block) -> Plan {
    Plan { frame: Frame::Box { width, height, angle: "0" }, paths, block, look: INK, ..PLAIN }
}

/// A text balloon with a wedge to the tip: its width follows the handle.
const fn balloon(meets: Meets, wedge: &'static [Path], handles: &'static [super::plan::Handle], half: F) -> Plan {
    let _ = half;
    Plan { filled_body: true, paths: wedge, handles, block: LEVEL, ..leader((15.0, 15.0), meets, &[]) }
}

/// A stamp: a band of colour round a white middle (two filled paths of one shape leave the middle open), as wide and as high as its text needs, never under 34.87 by 18.06 mm.
const fn stamp(paths: &'static [Path], locks: &'static [&'static str]) -> Plan {
    Plan {
        frame: Frame::Box {
            width: "GUARD(MAX({34.87},TEXTWIDTH(TheText)+{6}))",
            height: "GUARD(MAX({18.06},TEXTHEIGHT(TheText,Width*0.818)+{5}))",
            angle: "0",
        },
        paths,
        locks,
        block: STAMP_TEXT,
        look: STAMP,
        ..PLAIN
    }
}

const fn data_callout(width: F, height: F, paths: &'static [Path], block: Block, weight_pt: f64) -> Plan {
    Plan {
        frame: Frame::Box { width, height, angle: "0" },
        paths,
        handles: TIE_HANDLE,
        settings: &[("HideLeader", Setting::Bool(false))],
        items: DATA_MENU,
        block,
        look: Look { weight_pt, fill_pattern: 1, fill: Some(WHITE), ink: None, begin: 0, end: 0 },
        tie: true,
        ..PLAIN
    }
}
