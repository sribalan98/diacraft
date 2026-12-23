//! The parts of the theme the tests compose.

use super::*;

pub(super) fn gradient() -> FillEntry {
    FillEntry::Gradient(GradientEntry {
        stops: vec![
            ThemeStop { pos: 0.0, colour: ph(vec![ColorTransform::Tint(70000)]) },
            ThemeStop { pos: 1.0, colour: ph(vec![ColorTransform::Shade(85000)]) },
        ],
        kind: GradientKind::Linear { degrees: 90.0 },
        rotate_with_shape: Some(true),
    })
}

pub(super) fn fills(gradient: &FillEntry) -> Vec<FillEntry> {
    vec![
        solid(vec![]),
        solid(vec![ColorTransform::Tint(50000)]),
        gradient.clone(),
        FillEntry::NoFill,
        solid(vec![ColorTransform::Shade(70000)]),
        FillEntry::Solid(ThemeColour { base: ThemeBase::Slot(SchemeSlot::Lt1), modifiers: Vec::new() }),
    ]
}

pub(super) fn lines() -> Vec<LineEntry> {
    vec![
        line(12700, "solid", solid(vec![ColorTransform::Shade(80000)])),
        line(19050, "solid", solid(vec![ColorTransform::Shade(70000)])),
        line(28575, "solid", solid(vec![])),
        line(12700, "dash", solid(vec![])),
        line(6350, "solid", solid(vec![])),
        line(9525, "solid", FillEntry::NoFill),
    ]
}

pub(super) fn effects() -> Vec<EffectEntry> {
    vec![
        EffectEntry::default(),
        EffectEntry::default(),
        shadow(50800, 25400, 35000),
        shadow(76200, 38100, 45000),
        shadow(12700, 12700, 30000),
        EffectEntry::default(),
    ]
}

pub(super) fn colour_variants() -> Vec<Option<ColourVariant>> {
    let accents = ["204060", "608020", "a04020", "2080c0", "c0a020", "806080"];
    let variant = |first: usize, monotone: bool| {
        let mut colours = [None; 7];
        for (i, slot) in colours.iter_mut().enumerate() {
            *slot = Some(rgb(accents[(first + i) % 6]));
        }
        Some(ColourVariant { monotone, colours })
    };
    vec![variant(0, false), variant(1, true), variant(2, false), variant(3, false)]
}

fn style(fill: u32, line: u32, effect: u32, font: u32) -> VarStyle {
    VarStyle { fill_idx: Some(fill), line_idx: Some(line), effect_idx: Some(effect), font_idx: Some(font) }
}

pub(super) fn style_variants() -> Vec<Option<StyleVariant>> {
    let style_variant = |embellishment: u32, n: u32| {
        Some(StyleVariant {
            embellishment: Some(embellishment),
            styles: vec![style(1 + n, 1, 1, 1), style(5, 2, 3, 4), style(2, 1, 1, 1), style(6, 3 + n % 2, 1, 1)],
        })
    };
    vec![style_variant(0, 0), style_variant(1, 1), style_variant(2, 2), style_variant(3, 3)]
}

pub(super) fn entries(
    fills: Vec<FillEntry>,
    lines: Vec<LineEntry>,
    effects: Vec<EffectEntry>,
    colour_variants: Vec<Option<ColourVariant>>,
    style_variants: Vec<Option<StyleVariant>>,
) -> ThemeEntries {
    ThemeEntries {
        background: Some(rgb("f4f4f0")),
        colour_variants,
        style_variants,
        effect: StyleLists {
            fills: fills.into_iter().map(Some).collect(),
            lines: lines.into_iter().map(Some).collect(),
            effects: effects.into_iter().map(Some).collect(),
        },
        connector: StyleLists {
            fills: vec![Some(solid(vec![])); 3],
            lines: vec![
                Some(line(12700, "solid", solid(vec![]))),
                Some(line(19050, "solid", solid(vec![]))),
                Some(line(28575, "solid", solid(vec![]))),
            ],
            effects: vec![Some(EffectEntry::default()); 3],
        },
        line_ex: (0..7).map(|i| ex(1 + i % 3, 0)).collect(),
        connector_line_ex: (0..4).map(|i| ex(1, if i == 2 { 4 } else { 0 })).collect(),
        fill_props: vec![Some(FillProps { pattern: Some(1) }); 6],
        fonts: vec![
            font(0, SchemeSlot::PhClr),
            font(0, SchemeSlot::PhClr),
            font(0, SchemeSlot::PhClr),
            font(0, SchemeSlot::Lt1),
            font(0, SchemeSlot::Lt1),
            font(1, SchemeSlot::Lt1),
        ],
        connector_fonts: vec![font(0, SchemeSlot::PhClr); 3],
    }
}

pub(super) fn theme_def(name: &str, scheme: u32, entries: ThemeEntries, fills: &[FillEntry]) -> ThemeDef {
    ThemeDef {
        name: name.to_owned(),
        scheme: SchemeId { scheme_enum: scheme, scheme_guid: Some(Arc::from("{11111111-2222-3333-4444-555555555555}")) },
        colours: [
            rgb("101820"),
            rgb("ffffff"),
            rgb("304050"),
            rgb("e8eef4"),
            rgb("204060"),
            rgb("608020"),
            rgb("a04020"),
            rgb("2080c0"),
            rgb("c0a020"),
            rgb("806080"),
            rgb("0a60b0"),
            rgb("704090"),
        ],
        major_font: "Heading Face".to_owned(),
        minor_font: "Body Face".to_owned(),
        entries,
        effect_background_fills: fills.iter().take(3).cloned().collect(),
        connector_background_fills: vec![solid(vec![]); 3],
    }
}
