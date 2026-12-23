//! The table of the six variants of a package, and the type that names one.

/// Every variant of R17, for the lookups by what a file says.
const ALL: [Variant; 6] = [
    Variant { kind: Kind::Drawing, macro_enabled: false },
    Variant { kind: Kind::Drawing, macro_enabled: true },
    Variant { kind: Kind::Stencil, macro_enabled: false },
    Variant { kind: Kind::Stencil, macro_enabled: true },
    Variant { kind: Kind::Template, macro_enabled: false },
    Variant { kind: Kind::Template, macro_enabled: true },
];

/// One of the six variants: a kind, with or without macros allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Variant {
    pub kind: Kind,
    pub macro_enabled: bool,
}

/// What a package is, by its document part's content type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Drawing,
    Stencil,
    Template,
}

/// What names a variant in a file's name and in its content types stream.
struct Row {
    extension: &'static str,
    content_type: &'static str,
}

impl Variant {
    /// The variant a document part's content type names, or `None` for any other.
    pub fn from_content_type(content_type: &str) -> Option<Variant> {
        ALL.into_iter().find(|variant| variant.row().content_type == content_type)
    }

    /// The content type of the document part of this variant: the inverse of [`Variant::from_content_type`].
    pub fn content_type(self) -> &'static str {
        self.row().content_type
    }

    /// The file extension of the variant, without its dot: `vsdx`, `vsdm`, `vssx`, `vssm`, `vstx`, `vstm`.
    pub fn extension(self) -> &'static str {
        self.row().extension
    }

    /// The variant an extension names (any ASCII case, no dot), or `None`.
    pub fn from_extension(extension: &str) -> Option<Variant> {
        ALL.into_iter().find(|variant| variant.row().extension.eq_ignore_ascii_case(extension))
    }

    /// The extension and the content type of the variant.
    fn row(self) -> &'static Row {
        match (self.kind, self.macro_enabled) {
            (Kind::Drawing, false) => &Row {
                extension: "vsdx",
                content_type: "application/vnd.ms-visio.drawing.main+xml", // brand-ok: a content type the format defines
            },
            (Kind::Drawing, true) => &Row {
                extension: "vsdm",
                content_type: "application/vnd.ms-visio.drawing.macroEnabled.main+xml", // brand-ok: a content type the format defines
            },
            (Kind::Stencil, false) => &Row {
                extension: "vssx",
                content_type: "application/vnd.ms-visio.stencil.main+xml", // brand-ok: a content type the format defines
            },
            (Kind::Stencil, true) => &Row {
                extension: "vssm",
                content_type: "application/vnd.ms-visio.stencil.macroEnabled.main+xml", // brand-ok: a content type the format defines
            },
            (Kind::Template, false) => &Row {
                extension: "vstx",
                content_type: "application/vnd.ms-visio.template.main+xml", // brand-ok: a content type the format defines
            },
            (Kind::Template, true) => &Row {
                extension: "vstm",
                content_type: "application/vnd.ms-visio.template.macroEnabled.main+xml", // brand-ok: a content type the format defines
            },
        }
    }

    /// The words for a variant in a sentence: `drawing`, `drawing that allows macros`.
    pub fn kind_word_macros(self) -> String {
        if self.macro_enabled { format!("{} that allows macros", self.kind_word()) } else { self.kind_word().to_owned() }
    }

    /// The words for a kind: `drawing`, `stencil`, `template`.
    pub fn kind_word(self) -> &'static str {
        match self.kind {
            Kind::Drawing => "drawing",
            Kind::Stencil => "stencil",
            Kind::Template => "template",
        }
    }
}
