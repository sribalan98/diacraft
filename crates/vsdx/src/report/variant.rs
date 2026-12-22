//! One of the six variants: a kind, with or without macros allowed.

const VARIANTS: [(Kind, bool, &str, &str); 6] = [
    (Kind::Drawing, false, "vsdx", "application/vnd.ms-visio.drawing.main+xml"), // brand-ok: a content type the format defines
    (Kind::Drawing, true, "vsdm", "application/vnd.ms-visio.drawing.macroEnabled.main+xml"), // brand-ok: a content type the format defines
    (Kind::Stencil, false, "vssx", "application/vnd.ms-visio.stencil.main+xml"), // brand-ok: a content type the format defines
    (Kind::Stencil, true, "vssm", "application/vnd.ms-visio.stencil.macroEnabled.main+xml"), // brand-ok: a content type the format defines
    (Kind::Template, false, "vstx", "application/vnd.ms-visio.template.main+xml"), // brand-ok: a content type the format defines
    (Kind::Template, true, "vstm", "application/vnd.ms-visio.template.macroEnabled.main+xml"), // brand-ok: a content type the format defines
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

impl Variant {
    /// The variant a document part's content type names, or `None` for any other.
    pub fn from_content_type(content_type: &str) -> Option<Variant> {
        VARIANTS.iter().find(|row| row.3 == content_type).map(|row| Variant { kind: row.0, macro_enabled: row.1 })
    }

    /// The content type of the document part of this variant: the inverse of [`Variant::from_content_type`].
    pub fn content_type(self) -> &'static str {
        VARIANTS.iter().find(|row| row.0 == self.kind && row.1 == self.macro_enabled).map_or("", |row| row.3)
    }

    /// The file extension of the variant, without its dot: `vsdx`, `vsdm`, `vssx`, `vssm`, `vstx`, `vstm`.
    pub fn extension(self) -> &'static str {
        VARIANTS.iter().find(|row| row.0 == self.kind && row.1 == self.macro_enabled).map_or("", |row| row.2)
    }

    /// The variant an extension names (any ASCII case, no dot), or `None`.
    pub fn from_extension(extension: &str) -> Option<Variant> {
        let kind_and_macro = match extension.to_ascii_lowercase().as_str() {
            "vsdx" => (Kind::Drawing, false),
            "vsdm" => (Kind::Drawing, true),
            "vssx" => (Kind::Stencil, false),
            "vssm" => (Kind::Stencil, true),
            "vstx" => (Kind::Template, false),
            "vstm" => (Kind::Template, true),
            _ => return None,
        };
        Some(Variant { kind: kind_and_macro.0, macro_enabled: kind_and_macro.1 })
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
