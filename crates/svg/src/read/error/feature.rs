//! Visible content of an SVG that has no editable mapping.

/// Visible content of an SVG that has no editable mapping. The read refuses when it finds any, so that a paste never holds part of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feature {
    /// An `image` element (a picture, or another SVG).
    Image,
    /// A `foreignObject` element: content of another language.
    ForeignContent,
    /// Text along a path (`textPath`).
    TextPath,
    /// A clip path that cuts what it clips.
    ClipPath,
    /// A mask.
    Mask,
    /// A filter (blur, shadow, colour change).
    Filter,
    /// A pattern paint.
    Pattern,
    /// A gradient this read cannot give a shape.
    Gradient,
    /// An arrow or other marker on a line.
    Marker,
    /// A link to something outside the SVG: a file or a web address in `use`, a paint or a style sheet.
    ExternalReference,
    /// A reference inside the SVG to an element that is not there or cannot be drawn.
    BrokenReference,
    /// A `transform` written as a style property.
    StyleTransform,
    /// A style sheet selector other than names, classes and ids and their descendant and child combinations.
    StyleSelector,
    /// Text laid out down the page.
    VerticalText,
    /// Letters turned one by one.
    TurnedLetters,
    /// A blend mode other than normal.
    BlendMode,
    /// An element the SVG language does not define.
    UnknownElement,
}

impl Feature {
    /// The feature in plain words.
    pub fn words(self) -> &'static str {
        match self {
            Feature::Image => "pictures",
            Feature::ForeignContent => "embedded web content",
            Feature::TextPath => "text along a path",
            Feature::ClipPath => "clipping",
            Feature::Mask => "masks",
            Feature::Filter => "filter effects",
            Feature::Pattern => "pattern fills",
            Feature::Gradient => "this kind of gradient",
            Feature::Marker => "line markers",
            Feature::ExternalReference => "links to outside files",
            Feature::BrokenReference => "references to missing parts",
            Feature::StyleTransform => "style sheet transforms",
            Feature::StyleSelector => "complex style rules",
            Feature::VerticalText => "vertical text",
            Feature::TurnedLetters => "turned letters",
            Feature::BlendMode => "blend modes",
            Feature::UnknownElement => "unknown drawing elements",
        }
    }
}
