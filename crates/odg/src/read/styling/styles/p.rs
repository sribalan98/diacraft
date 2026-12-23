//! A property the model has a cell for.

/// A property the model has a cell for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum P {
    // `style:graphic-properties`: fill, line, shadow, text area.
    Fill,
    FillColor,
    Opacity,
    FillGradientName,
    FillHatchSolid,
    Stroke,
    StrokeDash,
    StrokeWidth,
    StrokeColor,
    StrokeOpacity,
    StrokeLinecap,
    MarkerStart,
    MarkerEnd,
    MarkerStartWidth,
    MarkerEndWidth,
    Shadow,
    ShadowColor,
    ShadowOpacity,
    ShadowOffsetX,
    ShadowOffsetY,
    TextareaVerticalAlign,
    Padding,
    PaddingTop,
    PaddingBottom,
    PaddingLeft,
    PaddingRight,
    WritingMode,
    // `style:paragraph-properties`.
    TextAlign,
    TextAlignLast,
    MarginLeft,
    MarginRight,
    TextIndent,
    MarginTop,
    MarginBottom,
    LineHeight,
    TabStopDistance,
    // `style:text-properties`.
    FontSize,
    FontWeight,
    FontWeightComplex,
    FontStyle,
    FontStyleComplex,
    UnderlineStyle,
    UnderlineType,
    LineThroughStyle,
    LineThroughType,
    OverlineStyle,
    FontVariant,
    TextTransform,
    TextPosition,
    Color,
    LetterSpacing,
    TextScale,
    FontName,
    FontFamily,
    FontNameAsian,
    FontFamilyAsian,
    FontNameComplex,
    FontFamilyComplex,
    // The languages: the three triplets of a run's three script types, the Latin one, the Asian one and the complex one, each a language, a script, a country and
    // a full tag. A `LangID` is read from them (`props::language_of`), and they are held beside it with the attributes no cell reads.
    Language,
    Script,
    Country,
    RfcTag,
    LanguageAsian,
    ScriptAsian,
    CountryAsian,
    RfcTagAsian,
    LanguageComplex,
    ScriptComplex,
    CountryComplex,
    RfcTagComplex,
}

impl P {
    /// The four properties of the triplet of a script type, as language, script, country and full tag.
    pub(crate) fn triplet(slot: diacraft_fonts::script::FontSlot) -> [P; 4] {
        use diacraft_fonts::script::FontSlot;
        match slot {
            FontSlot::Latin => [P::Language, P::Script, P::Country, P::RfcTag],
            FontSlot::Asian => [P::LanguageAsian, P::ScriptAsian, P::CountryAsian, P::RfcTagAsian],
            FontSlot::Complex => [P::LanguageComplex, P::ScriptComplex, P::CountryComplex, P::RfcTagComplex],
        }
    }

    /// Whether the property is one of the twelve of the language triplets.
    pub(crate) fn is_language(self) -> bool {
        matches!(
            self,
            P::Language
                | P::Script
                | P::Country
                | P::RfcTag
                | P::LanguageAsian
                | P::ScriptAsian
                | P::CountryAsian
                | P::RfcTagAsian
                | P::LanguageComplex
                | P::ScriptComplex
                | P::CountryComplex
                | P::RfcTagComplex
        )
    }
}

impl PartialOrd for P {
    fn partial_cmp(&self, other: &P) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for P {
    fn cmp(&self, other: &P) -> std::cmp::Ordering {
        (*self as usize).cmp(&(*other as usize))
    }
}
