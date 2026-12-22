//! The classes of what a save carries across the formats.

/// A class of data a file of another format carries, in the order of the vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    LineEnds,
    Gradients,
    Hatches,
    GlueDirections,
    LayerSettings,
    StyleNames,
    DocumentProperties,
    Settings,
    MacroProject,
    EmbeddedObjects,
    WindowSettings,
    UnknownParts,
    DashPatterns,
    FillImages,
    PageLayouts,
    PackageDetails,
    DigitalSignatures,
    ShapeData,
    PageData,
    StyleData,
    DocumentData,
}

impl Class {
    /// Every class, in the order of the vocabulary.
    pub(crate) const ALL: [Class; 21] = [
        Class::LineEnds,
        Class::Gradients,
        Class::Hatches,
        Class::GlueDirections,
        Class::LayerSettings,
        Class::StyleNames,
        Class::DocumentProperties,
        Class::Settings,
        Class::MacroProject,
        Class::EmbeddedObjects,
        Class::WindowSettings,
        Class::UnknownParts,
        Class::DashPatterns,
        Class::FillImages,
        Class::PageLayouts,
        Class::PackageDetails,
        Class::DigitalSignatures,
        Class::ShapeData,
        Class::PageData,
        Class::StyleData,
        Class::DocumentData,
    ];

    /// The plain words of the class.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Class::LineEnds => "line ends",
            Class::Gradients => "gradients",
            Class::Hatches => "hatches",
            Class::GlueDirections => "glue directions",
            Class::LayerSettings => "layer settings",
            Class::StyleNames => "style names",
            Class::DocumentProperties => "document properties",
            Class::Settings => "settings",
            Class::MacroProject => "macro project",
            Class::EmbeddedObjects => "embedded objects",
            Class::WindowSettings => "window settings",
            Class::UnknownParts => "unknown parts",
            Class::DashPatterns => "dash patterns",
            Class::FillImages => "fill images",
            Class::PageLayouts => "page layouts",
            Class::PackageDetails => "package details",
            Class::DigitalSignatures => "digital signatures",
            Class::ShapeData => "shape data",
            Class::PageData => "page data",
            Class::StyleData => "style data",
            Class::DocumentData => "document data",
        }
    }
}

impl From<Class> for usize {
    fn from(class: Class) -> usize {
        class as usize
    }
}
