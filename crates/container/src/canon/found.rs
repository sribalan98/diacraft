//! What kind of difference was found.

/// What kind of difference was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Found {
    /// A part of the first package that the second does not have.
    MissingPart,
    /// A part of the second package that the first does not have.
    ExtraPart,
    /// Two parts that are not XML (or are XML that does not parse) with different bytes.
    Bytes,
    /// An element on one side only, or two elements or other items in one place that are not the same kind or name.
    Element,
    /// An attribute on one side only.
    Attribute,
    /// An attribute whose value differs.
    Value,
    /// Text that differs, or is on one side only.
    Text,
    /// A processing instruction that differs, or is on one side only.
    Instruction,
    /// The same children in another order (reported once, at the parent).
    Order,
}

impl Found {
    /// The word for the kind, for a report.
    pub fn word(self) -> &'static str {
        match self {
            Found::MissingPart => "missing_part",
            Found::ExtraPart => "extra_part",
            Found::Bytes => "bytes",
            Found::Element => "element",
            Found::Attribute => "attribute",
            Found::Value => "value",
            Found::Text => "text",
            Found::Instruction => "instruction",
            Found::Order => "order",
        }
    }
}
