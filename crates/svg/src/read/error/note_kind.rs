//! Something drawn differently from the SVG, or ignored because it shows nothing.

/// Something drawn differently from the SVG, or ignored because it shows nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoteKind {
    /// Scripts and event handlers are never run.
    ScriptIgnored,
    /// Animations are not kept: the drawing is as it stands first.
    AnimationIgnored,
    /// Links are not kept.
    LinkIgnored,
    /// A line join differs: a shape's cells hold the cap, and the join goes with it.
    LineJoin,
    /// A dash pattern is the nearest of the program's own.
    Dashes,
    /// A radial gradient is the nearest of the program's own.
    RadialGradient,
    /// A gradient had more stops than a shape holds.
    GradientStops,
    /// A line was stretched unevenly by a transform.
    UnevenLine,
    /// A shape filled by the nonzero rule is filled by the even-odd rule, and the two differ.
    FillRule,
    /// A group's own transparency applies to each of its members.
    GroupOpacity,
    /// Text keeps the font's own spacing: per-letter positions are dropped.
    LetterPositions,
    /// Text stretched or skewed by a transform is drawn upright at its size.
    TextTransform,
    /// A text baseline setting is approximated.
    Baseline,
    /// Letter or word spacing is not kept.
    TextSpacing,
    /// An outline around letters is not kept.
    TextOutline,
    /// A viewport inside the drawing no longer clips what goes past it.
    ViewportClip,
    /// A style sheet rule that applies only sometimes (`@media`, `@supports`) is not applied.
    ConditionalStyle,
    /// The order of fill and line differs.
    PaintOrder,
}

/// One kind of note, with how often it applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// What differs.
    pub kind: NoteKind,
    /// How many times.
    pub count: u32,
}

impl NoteKind {
    /// The note in plain words.
    pub fn words(self) -> &'static str {
        match self {
            NoteKind::ScriptIgnored => "scripts are not run",
            NoteKind::AnimationIgnored => "animations are not kept",
            NoteKind::LinkIgnored => "links are not kept",
            NoteKind::LineJoin => "some line corners are drawn differently",
            NoteKind::Dashes => "some dashed lines use the nearest dash pattern",
            NoteKind::RadialGradient => "round gradients are approximated",
            NoteKind::GradientStops => "some gradients keep fewer colours",
            NoteKind::UnevenLine => "some stretched lines have one width",
            NoteKind::FillRule => "some overlapping fills leave holes",
            NoteKind::GroupOpacity => "group transparency applies to each shape",
            NoteKind::LetterPositions => "letters keep the font's own spacing",
            NoteKind::TextTransform => "stretched text is drawn upright",
            NoteKind::Baseline => "some text baselines are approximated",
            NoteKind::TextSpacing => "letter spacing is not kept",
            NoteKind::TextOutline => "outlines around letters are not kept",
            NoteKind::ViewportClip => "an inner frame no longer clips",
            NoteKind::ConditionalStyle => "conditional style rules are not applied",
            NoteKind::PaintOrder => "the order of fill and line differs",
        }
    }
}
