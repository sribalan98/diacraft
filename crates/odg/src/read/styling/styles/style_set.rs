//! Every style and common element of a drawing.

mod add_read;
mod props_read;
mod remainder;

use super::super::typed::{Marker, Name, Prop, Size, Typed};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::styles::Collect;
use crate::read::styling::styles::Dia;
use crate::read::styling::styles::Family;
use crate::read::styling::styles::File;
use crate::read::styling::styles::ListLevel;
use crate::read::styling::styles::MAX_CHAIN;
use crate::read::styling::styles::OdfStyle;
use crate::read::styling::styles::P;
use crate::read::styling::styles::PARAGRAPH;
use crate::read::styling::styles::Spelled;
use crate::read::styling::styles::TEXT;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units::{self, Length};
use crate::read::{Tab, cost, document, elements, kept, values};
use diacraft_container::xml::El;
use diacraft_doc::{Kept, RawAttrs, RawElement, RawNode};
use std::collections::{HashMap, HashSet};

/// The properties of `style:graphic-properties` the model maps, by namespace and name.
const GRAPHIC: &[(Ns, &str, P)] = &[
    (Ns::Draw, "fill", P::Fill),
    (Ns::Draw, "fill-color", P::FillColor),
    (Ns::Draw, "opacity", P::Opacity),
    (Ns::Draw, "fill-gradient-name", P::FillGradientName),
    (Ns::Draw, "fill-hatch-solid", P::FillHatchSolid),
    (Ns::Draw, "stroke", P::Stroke),
    (Ns::Draw, "stroke-dash", P::StrokeDash),
    (Ns::Svg, "stroke-width", P::StrokeWidth),
    (Ns::Svg, "stroke-color", P::StrokeColor),
    (Ns::Svg, "stroke-opacity", P::StrokeOpacity),
    (Ns::Svg, "stroke-linecap", P::StrokeLinecap),
    (Ns::Draw, "marker-start", P::MarkerStart),
    (Ns::Draw, "marker-end", P::MarkerEnd),
    (Ns::Draw, "marker-start-width", P::MarkerStartWidth),
    (Ns::Draw, "marker-end-width", P::MarkerEndWidth),
    (Ns::Draw, "shadow", P::Shadow),
    (Ns::Draw, "shadow-color", P::ShadowColor),
    (Ns::Draw, "shadow-opacity", P::ShadowOpacity),
    (Ns::Draw, "shadow-offset-x", P::ShadowOffsetX),
    (Ns::Draw, "shadow-offset-y", P::ShadowOffsetY),
    (Ns::Draw, "textarea-vertical-align", P::TextareaVerticalAlign),
    (Ns::Fo, "padding", P::Padding),
    (Ns::Fo, "padding-top", P::PaddingTop),
    (Ns::Fo, "padding-bottom", P::PaddingBottom),
    (Ns::Fo, "padding-left", P::PaddingLeft),
    (Ns::Fo, "padding-right", P::PaddingRight),
    (Ns::Style, "writing-mode", P::WritingMode),
];

/// The longest text of a kept frame's attribute on a group's own style: eight numbers of the longest decimals a save writes are far shorter.
const MOST_FRAME_TEXT: usize = 256;

/// The tab stops of a `style:tab-stops`.
/// The most tab stops one style holds: two cells each, in one row, which holds `MAX_CELLS_PER_CONTAINER` cells. More are refused here,
/// before any is stored, and not by the model's own check afterwards.
const MOST_TABS: usize = diacraft_doc::MAX_CELLS_PER_CONTAINER / 2;

/// A length or a share of the stroke width: a run of a dash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Run {
    Percent(f64),
    Inches(f64),
}

/// A `draw:stroke-dash`. Each field is `None` when the attribute is absent or unreadable.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Dash {
    /// The pattern and cap form its name says, when its name is one DiaCraft writes (`props::own_dash`), worked out once when it is read.
    pub own: Option<(u8, bool)>,
    pub dots1: Option<u32>,
    pub dots1_length: Option<Run>,
    pub dots2: Option<u32>,
    pub dots2_length: Option<Run>,
    pub distance: Option<Run>,
}

/// A page layout's properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PageLayout {
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub margins: [Option<Length>; 4],
    pub orientation: Option<String>,
    /// The attributes of `style:page-layout-properties` that no page cell reads, as written: the page holds them as `layout_props`.
    pub unmapped: RawAttrs,
    /// The lengths of the layout that no cell spells in the unit they were written in (`px`), by attribute name, as written.
    pub units: RawAttrs,
}

/// What the walk of [`StyleSet::hold_unused`] keeps from one container of automatic styles to the next in a part.
#[derive(Default)]
struct Walk<'t> {
    /// The pairs of family and name met (the names borrowed from the tree, none copied): the first of each is the style a reference finds.
    seen: HashSet<(Family, &'t str)>,
    /// How many repeats of each pair were met.
    repeated: HashMap<(Family, &'t str), usize>,
    /// The next number each name gives its repeats: it only grows, so a repeat looks for a free name from where the last of its name stopped, and the names of a container are looked at
    /// once for all its repeats.
    cursor: HashMap<(Family, &'t str), u64>,
}

/// Every style and common element of a drawing.
#[derive(Default)]
pub(crate) struct StyleSet {
    pub list: Vec<OdfStyle>,
    common: HashMap<(Family, String), usize>,
    auto_styles: HashMap<(Family, String), usize>,
    auto_content: HashMap<(Family, String), usize>,
    defaults: HashMap<Family, usize>,
    /// The places in `list` of the automatic styles that repeat a name their container already holds (the first of a name is the one a reference finds), by part, family and name, in the order
    /// read: no reference ever finds them, so they are held whole as unused styles ([`StyleSet::hold_unused`]).
    repeats: HashMap<(File, Family, String), Vec<usize>>,
    pub page_layouts: HashMap<String, PageLayout>,
    /// The dashes and gradients in the order read, and the index of each by name (the first of a name wins): a style finds one by name
    /// once, when its part is read ([`StyleSet::resolve`]), and keeps the index.
    dash_list: Vec<Dash>,
    dashes: HashMap<String, usize>,
    markers: HashSet<String>,
    gradient_list: Vec<Gradient>,
    gradients: HashMap<String, usize>,
    /// The most rows of `FillGradient` a gradient of the drawing stands in with: a sheet that stands in with fewer deletes the rows past its own up to this many, so that
    /// a style under it with more lends it none.
    most_stop_rows: usize,
    lists_styles: HashMap<String, Vec<ListLevel>>,
    lists_content: HashMap<String, Vec<ListLevel>>,
    fonts_styles: HashMap<String, String>,
    fonts_content: HashMap<String, String>,
    /// `draw:layer-set` of `office:master-styles`.
    pub layers: Option<Vec<document::layers::Layer>>,
    /// The document's own ODF data as it is gathered: the definitions, the layer set and the style elements kept whole (`odfdoc.rs`).
    pub doc: kept::odfdoc::DocData,
}

/// A `draw:gradient`, as the cells that stand in for it: made once, when the definition is read (`gradient.rs`).
pub(crate) type Gradient = super::super::gradient::StandIn;

/// The `style:graphic-properties`, `style:paragraph-properties` and `style:text-properties` elements of a style, in that order.
type Properties<'t> = (Option<&'t El>, Option<&'t El>, Option<&'t El>);

impl StyleSet {
    /// Reads a `style:style` or `style:default-style`, adding it to the set.
    fn add_style<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File, common: bool, default: bool) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let container = kept::odfdoc::Container::of(file, common);
        let Some(family) = attrs.peek(Ns::Style, "family").and_then(Family::of) else {
            r.keep("style_other_family");
            // A style of a family the model has no cells for (a drawing page's, a presentation's, a table's): held whole.
            return self.doc.keep_style(r, names, container, el);
        };
        let name = attrs.peek(Ns::Style, "name").unwrap_or_default().to_owned();
        if name.is_empty() && !default {
            r.keep("style_without_name");
            // An automatic style with no name is named by nothing: it is held whole as an unused one, and its place is no place of a name.
            if !common {
                let kind = match family {
                    Family::Graphic => "graphic",
                    Family::Paragraph => "paragraph",
                    Family::Text => "text",
                };
                return self.doc.keep_unused(r, kept::odfdoc::StylePieces { names, file, kind, name: "", el, replace: None });
            }
            return self.doc.keep_style(r, names, container, el);
        }
        // A common style of the graphic and paragraph families is a style sheet of the model, which holds what no cell reads in its own slot; **an automatic style** of the
        // graphic, paragraph and text families is kept as what no cell reads (the cells and the held values say the rest); every other style is kept whole.
        let is_sheet = common && !default && matches!(family, Family::Graphic | Family::Paragraph);
        let automatic = !common && !default;
        let gather = Collect { style_depth: names.depth(), ..Collect::default() };
        let style = OdfStyle {
            name,
            display: attrs.peek(Ns::Style, "display-name").map(str::to_owned),
            family,
            parent: attrs.peek(Ns::Style, "parent-style-name").filter(|p| !p.is_empty()).map(str::to_owned),
            common: common && !default,
            default,
            file,
            props: [Vec::new(), Vec::new(), Vec::new()],
            tabs: None,
            dia: Dia::default(),
            sheet: None,
            odf: None,
            templates: Vec::new(),
            text_templates: Vec::new(),
            named: std::cell::Cell::new(false),
            remainder_at: None,
            spelled: Vec::new(),
            mirror: None,
            secondary: None,
        };
        let mut build = add_read::StyleBuild {
            style,
            collect: gather,
            tabs: None,
            is_sheet,
            automatic,
            graphic_el: None,
            paragraph_el: None,
            text_el: None,
            container,
        };
        add_read::read_properties(r, names, el, &mut build)?;
        // A default tab distance is read into `DefaultTabStop`, which no copy written from the model writes: the open names it. A default style is kept whole,
        // and comes back with it.
        add_read::default_tab_stop(r, &build, default);
        // The values an automatic graphic or paragraph style's own properties give the text that the cells only approximate have no paragraph or run to be held with (a paragraph
        // style's paragraph properties are held for each paragraph, `held::text_templates`): they stay with the style, as written.
        add_read::keep_text_values(names, &mut build);
        // One item, one for each property and tab stop, and the bytes of its names and values.
        add_read::charge_style(r, &mut build)?;
        // The values a shape's own automatic style gives: made here once, for every shape that names the style.
        add_read::templates_and_rest(r, names, el, &attrs, self, &mut build)?;
        add_read::record_style(r, self, build.style, (default, common, automatic))?;
        Ok(())
    }

    /// Holds `child`, a child of `office:styles` of a definition's kind, as a named definition; one with no `draw:name` is no definition and is held whole as a style element.
    fn hold_definition<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, child: &'t El) -> Result<(), OdgError> {
        if !self.doc.definition(r, names, child)? {
            self.doc.keep_style(r, names, kept::odfdoc::Container::Common, child)?;
        }
        Ok(())
    }

    /// Reads a `draw:stroke-dash`.
    fn add_dash<'t>(&mut self, r: &mut Reader, names: &Names<'t>, el: &'t El) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        // Each style-level thing is charged where it is read: one item, and its strings' bytes.
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        let run =
            |text: Option<&str>| text.and_then(|t| units::percent(t).map(Run::Percent).or_else(|| units::length(t).map(|l| Run::Inches(l.inches))));
        let count = |text: Option<&str>| text.and_then(units::integer).and_then(|n| u32::try_from(n).ok());
        let dash = Dash {
            own: super::super::props::own_dash(name),
            dots1: count(attrs.peek(Ns::Draw, "dots1")),
            dots1_length: run(attrs.peek(Ns::Draw, "dots1-length")),
            dots2: count(attrs.peek(Ns::Draw, "dots2")),
            dots2_length: run(attrs.peek(Ns::Draw, "dots2-length")),
            distance: run(attrs.peek(Ns::Draw, "distance")),
        };
        if let std::collections::hash_map::Entry::Vacant(slot) = self.dashes.entry(name.to_owned()) {
            slot.insert(self.dash_list.len());
            self.dash_list.push(dash);
        }
        Ok(())
    }

    /// Reads a `draw:gradient`, and makes its stand-in (`gradient.rs`).
    fn add_gradient<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        use super::super::gradient::{Definition, Layout};
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        let layout = Layout::of(attrs.peek(Ns::Draw, "style")).unwrap_or_else(|| {
            // A layout the standard does not have is drawn as the one it is when absent.
            r.keep("property_value");
            Layout::Linear
        });
        let percent = |local: &str, absent: f64| attrs.peek(Ns::Draw, local).and_then(units::percent).unwrap_or(absent);
        let mut definition = Definition {
            layout,
            start: attrs.peek(Ns::Draw, "start-color").and_then(units::rgb),
            end: attrs.peek(Ns::Draw, "end-color").and_then(units::rgb),
            start_intensity: percent("start-intensity", 100.0),
            end_intensity: percent("end-intensity", 100.0),
            border: percent("border", 0.0),
            angle: attrs.peek(Ns::Draw, "angle").and_then(units::angle_degrees).unwrap_or(0.0),
            cx: percent("cx", 0.0),
            cy: percent("cy", 0.0),
            stops: Vec::new(),
        };
        definition.stops = super::super::gradient::read_stops(r, names, el)?;
        let gradient = super::super::gradient::stand_in(&definition);
        if let std::collections::hash_map::Entry::Vacant(slot) = self.gradients.entry(name.to_owned()) {
            // The rows it stands in with, each charged as the sheets that show it will be.
            r.take_items(gradient.stops.len())?;
            self.most_stop_rows = self.most_stop_rows.max(gradient.stops.len());
            slot.insert(self.gradient_list.len());
            self.gradient_list.push(gradient);
        }
        Ok(())
    }

    /// Reads a `text:list-style` into `file`'s list styles.
    fn add_list_style<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Style, "name").map(str::to_owned) else { return Ok(()) };
        let mut levels: Vec<ListLevel> = Vec::new();
        for child in el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            let (ns, local) = names.element(child);
            let numbered = (ns, local) == (Ns::Text, "list-level-style-number");
            let bullet = (ns, local) == (Ns::Text, "list-level-style-bullet");
            if numbered || bullet {
                let a = names.attrs(child);
                r.saw_attrs(a.len());
                let mut level = ListLevel {
                    level: a.peek(Ns::Text, "level").and_then(units::integer).and_then(|n| u32::try_from(n).ok()).unwrap_or(1),
                    bullet: if bullet { a.peek(Ns::Text, "bullet-char").map(str::to_owned) } else { None },
                    numbered,
                    font_name: None,
                    font_family: None,
                    font_size: None,
                    font_size_length: None,
                    margin_left: None,
                    text_indent: None,
                };
                read_level_children(r, names, child, &mut level);
                levels.push(level);
            } else {
                r.keep("list_level");
            }
            names.leave(mark);
        }
        r.take_items(1 + levels.len())?;
        let strings =
            |l: &ListLevel| [&l.bullet, &l.font_name, &l.font_family, &l.font_size].iter().map(|s| s.as_ref().map_or(0, String::len)).sum::<usize>();
        r.take_bytes(name.len() + levels.iter().map(strings).sum::<usize>())?;
        // By level number, equal numbers in the order written: a list finds its level by a binary search ([`list_level`]), the first
        // written of any number, as a scan of the levels in order would.
        levels.sort_by_cached_key(|l| l.level);
        let map = match file {
            File::Styles => &mut self.lists_styles,
            File::Content => &mut self.lists_content,
        };
        map.entry(name).or_insert(levels);
        Ok(())
    }

    /// Reads `office:font-face-decls`: each `style:font-face`'s name and family, quotes removed.
    fn add_fonts<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File) -> Result<(), OdgError> {
        for face in el.elements() {
            r.saw_element();
            let mark = names.enter(face);
            if names.is(face, Ns::Style, "font-face") {
                let a = names.attrs(face);
                r.saw_attrs(a.len());
                if let (Some(name), Some(family)) = (a.peek(Ns::Style, "name"), a.peek(Ns::Svg, "font-family")) {
                    let family = family.trim().trim_matches(|c| c == '\'' || c == '"');
                    r.take_items(1)?;
                    r.take_bytes(name.len() + family.len())?;
                    let family = family.to_owned();
                    let map = match file {
                        File::Styles => &mut self.fonts_styles,
                        File::Content => &mut self.fonts_content,
                    };
                    map.entry(name.to_owned()).or_insert(family);
                }
                // The declaration is held as a face of the font table, exactly as written.
                kept::keep::face(r, names, face, file)?;
            }
            names.leave(mark);
        }
        Ok(())
    }

    /// Reads `office:styles` (in `styles.xml`).
    pub(crate) fn read_common<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        for child in el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            match names.element(child) {
                (Ns::Style, "style") => self.add_style(r, names, child, File::Styles, true, false)?,
                (Ns::Style, "default-style") => self.add_style(r, names, child, File::Styles, true, true)?,
                (Ns::Draw, "stroke-dash") => {
                    self.add_dash(r, names, child)?;
                    self.hold_definition(r, names, child)?;
                }
                (Ns::Draw, "marker") => {
                    let a = names.attrs(child);
                    r.saw_attrs(a.len());
                    if let Some(name) = a.peek(Ns::Draw, "name") {
                        r.take_items(1)?;
                        r.take_bytes(name.len())?;
                        self.markers.insert(name.to_owned());
                    }
                    self.hold_definition(r, names, child)?;
                }
                (Ns::Draw, "gradient") => {
                    self.add_gradient(r, names, child)?;
                    self.hold_definition(r, names, child)?;
                }
                (Ns::Text, "list-style") => {
                    self.add_list_style(r, names, child, File::Styles)?;
                    self.doc.keep_style(r, names, kept::odfdoc::Container::Common, child)?;
                }
                (Ns::Draw, "hatch" | "opacity" | "fill-image") => {
                    r.keep("styles_element");
                    self.hold_definition(r, names, child)?;
                }
                _ => {
                    r.keep("styles_element");
                    self.doc.keep_style(r, names, kept::odfdoc::Container::Common, child)?;
                }
            }
            names.leave(mark);
        }
        Ok(())
    }

    /// Reads `office:automatic-styles` of `file`.
    pub(crate) fn read_automatic<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File) -> Result<(), OdgError> {
        // The declarations down to this container are the model's own (the roots); a style's own, and its properties', are local.
        let held = names.hold();
        let done = self.read_automatic_styles(r, names, el, file);
        if held {
            names.release();
        }
        done
    }

    fn read_automatic_styles<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File) -> Result<(), OdgError> {
        for child in el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            match names.element(child) {
                (Ns::Style, "style") => self.add_style(r, names, child, file, false, false)?,
                (Ns::Style, "page-layout") => {
                    self.add_page_layout(r, names, child)?;
                    self.doc.keep_style(r, names, kept::odfdoc::Container::of(file, false), child)?;
                }
                (Ns::Text, "list-style") => {
                    self.add_list_style(r, names, child, file)?;
                    self.doc.keep_style(r, names, kept::odfdoc::Container::of(file, false), child)?;
                }
                _ => {
                    r.keep("styles_element");
                    self.doc.keep_style(r, names, kept::odfdoc::Container::of(file, false), child)?;
                }
            }
            names.leave(mark);
        }
        Ok(())
    }

    /// **Holds whole the automatic styles of the part `root` that nothing names** (a writer would drop an automatic style that
    /// nothing names, which the source holds, and the content check counts it). Run once the part's shapes, paragraphs and runs are read, since a style no reference found is the one to hold:
    /// each style of the graphic, paragraph and text families of the part's `office:automatic-styles` whose `named` flag no reference set, and each that repeats a name its container holds (a
    /// reference finds the first of a name and never the others). The part's tree is walked once more, each style a step; a style is held whole and charged before it is copied
    /// ([`crate::read::kept::odfdoc::DocData::keep_unused`]), and **replaces the remainder it was given when it was read** (the style is held once). A style with no name was held when it was read.
    /// `only` is the one container a flat drawing reads (its first); `None` reads every `office:automatic-styles` the root holds, as the reader of a package does.
    pub(crate) fn hold_unused<'t>(
        &mut self,
        r: &mut Reader,
        names: &mut Names<'t>,
        root: &'t El,
        file: File,
        only: Option<&El>,
    ) -> Result<(), OdgError> {
        // The same walk the reader made: the places of what it read are the places of this walk.
        let mut walk = Walk::default();
        for container in root.elements() {
            let mark = names.enter(container);
            if names.is(container, Ns::Office, "automatic-styles") && only.is_none_or(|first| std::ptr::eq(first, container)) {
                r.saw_element();
                // The declarations down to this container are the model's own, a style's own are local, as when the container was read.
                let held = names.hold();
                let done = self.hold_unused_in(r, names, container, file, &mut walk);
                if held {
                    names.release();
                }
                if let Err(error) = done {
                    names.leave(mark);
                    return Err(error);
                }
            }
            names.leave(mark);
        }
        Ok(())
    }

    /// The styles of one `office:automatic-styles` that [`StyleSet::hold_unused`] holds.
    fn hold_unused_in<'t>(
        &mut self,
        r: &mut Reader,
        names: &mut Names<'t>,
        container: &'t El,
        file: File,
        walk: &mut Walk<'t>,
    ) -> Result<(), OdgError> {
        for child in container.elements() {
            r.saw_element();
            let mark = names.enter(child);
            let attrs = names.attrs(child);
            let family = if names.is(child, Ns::Style, "style") { attrs.peek(Ns::Style, "family").and_then(Family::of) } else { None };
            let name = attrs.peek(Ns::Style, "name").unwrap_or_default();
            let (Some(family), false) = (family, name.is_empty()) else {
                names.leave(mark);
                continue;
            };
            let kind = match family {
                Family::Graphic => "graphic",
                Family::Paragraph => "paragraph",
                Family::Text => "text",
            };
            let outcome = if walk.seen.insert((family, name)) {
                // The first of its name: the one a reference finds, unused when none did.
                let map = if file == File::Styles { &self.auto_styles } else { &self.auto_content };
                match map.get(&(family, name.to_owned())).and_then(|&at| self.list.get(at)) {
                    Some(style) if !style.named.get() => {
                        let replace = style.remainder_at;
                        self.doc.keep_unused(r, kept::odfdoc::StylePieces { names, file, kind, name, el: child, replace })
                    }
                    _ => Ok(()),
                }
            } else {
                // A repeat of a name: found by no reference. It is given a name of its own, so that the part it is written in holds each name once.
                let taken = walk.repeated.entry((family, name)).or_insert(0);
                let replace = self
                    .repeats
                    .get(&(file, family, name.to_owned()))
                    .and_then(|list| list.get(*taken))
                    .and_then(|&at| self.list.get(at))
                    .and_then(|s| s.remainder_at);
                *taken = taken.saturating_add(1);
                let free = self.free_name(r, file, family, name, &mut walk.cursor);
                self.doc.keep_unused(r, kept::odfdoc::StylePieces { names, file, kind, name: &free, el: child, replace })
            };
            names.leave(mark);
            outcome?;
        }
        Ok(())
    }

    /// A name for the repeat of `name` among the automatic styles of `family` of `file`: `name`, `_`, and the least number from `cursor` on that no automatic style of the family has in the
    /// part. The cursor of a name only grows, so the repeats of one name cost one look at each number, whatever their count. Each look is a step.
    fn free_name<'t>(&self, r: &mut Reader, file: File, family: Family, name: &'t str, cursor: &mut HashMap<(Family, &'t str), u64>) -> String {
        let map = if file == File::Styles { &self.auto_styles } else { &self.auto_content };
        let next = cursor.entry((family, name)).or_insert(2);
        loop {
            let candidate = format!("{name}_{next}");
            *next = next.saturating_add(1);
            r.style_step();
            if !map.contains_key(&(family, candidate.clone())) {
                return candidate;
            }
        }
    }

    /// Reads `office:font-face-decls` of `file`.
    pub(crate) fn read_fonts<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File) -> Result<(), OdgError> {
        self.add_fonts(r, names, el, file)
    }

    /// Reads a `style:page-layout`.
    fn add_page_layout<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Style, "name").map(str::to_owned) else { return Ok(()) };
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        let mut layout = PageLayout::default();
        for child in el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            if names.is(child, Ns::Style, "page-layout-properties") {
                let a = names.attrs(child);
                r.saw_attrs(a.len());
                let len = |local: &str| a.peek(Ns::Fo, local).and_then(units::length);
                layout.width = len("page-width");
                layout.height = len("page-height");
                layout.margins = [len("margin-left"), len("margin-right"), len("margin-top"), len("margin-bottom")];
                let orientation = a.peek(Ns::Style, "print-orientation");
                r.take_bytes(orientation.map_or(0, str::len))?;
                layout.orientation = orientation.map(str::to_owned);
                // What no page cell reads is held as written, and a length in `px` (no cell spells it) keeps its unit; both are charged before they are made.
                let mapped = |a: &values::names::Attr<'_>| {
                    (a.ns == Ns::Fo
                        && matches!(a.local, "page-width" | "page-height" | "margin-left" | "margin-right" | "margin-top" | "margin-bottom"))
                        || (a.ns == Ns::Style && a.local == "print-orientation")
                };
                let (mut items, mut bytes) = (0usize, 0usize);
                for attr in a.iter().filter(|attr| !mapped(attr)) {
                    items = items.saturating_add(2);
                    bytes = bytes.saturating_add(attr.name.len() + attr.value.len());
                }
                for attr in a.iter().filter(|attr| mapped(attr) && units::length(attr.value).is_some_and(|l| l.unit == units::LenUnit::Px)) {
                    items = items.saturating_add(2);
                    bytes = bytes.saturating_add(attr.name.len() + 2);
                }
                r.take_items(items)?;
                r.take_bytes(bytes)?;
                for attr in a.iter() {
                    if !mapped(attr) {
                        layout.unmapped.push(attr.name, attr.value);
                    } else if units::length(attr.value).is_some_and(|l| l.unit == units::LenUnit::Px) {
                        layout.units.push(attr.name, "px");
                    }
                }
            } else {
                r.keep("styles_element");
            }
            names.leave(mark);
        }
        r.take_items(1)?;
        self.page_layouts.entry(name).or_insert(layout);
        Ok(())
    }

    /// The style a reference from `file` names, with one warning per name that finds none.
    pub(crate) fn find(&self, r: &mut Reader, family: Family, name: &str, file: File) -> Option<usize> {
        let key = (family, name.to_owned());
        let auto = match file {
            File::Styles => &self.auto_styles,
            File::Content => &self.auto_content,
        };
        let found = auto.get(&key).or_else(|| self.common.get(&key)).copied();
        if found.is_none() && r.first_missing(name) {
            r.warn("style_not_found", || "a reference names a style the drawing does not have; it reads as no style".to_owned());
        }
        // A style a reference found is named: the ones none finds are held whole once the part is read.
        if let Some(style) = found.and_then(|at| self.list.get(at)) {
            style.named.set(true);
        }
        found
    }

    /// The parent of the style at `at`.
    pub(super) fn parent(&self, r: &mut Reader, at: usize) -> Option<usize> {
        let style = self.list.get(at)?;
        let parent = style.parent.as_deref()?;
        let key = (style.family, parent.to_owned());
        if let Some(&found) = self.common.get(&key) {
            return Some(found);
        }
        let auto = match style.file {
            File::Styles => &self.auto_styles,
            File::Content => &self.auto_content,
        };
        if let Some(&found) = auto.get(&key) {
            r.warn("style_parent_automatic", || "a style's parent is an automatic style, which the standard forbids; it is followed".to_owned());
            if let Some(parent) = self.list.get(found) {
                parent.named.set(true);
            }
            return Some(found);
        }
        if r.first_missing(parent) {
            r.warn("style_not_found", || "a style's parent names no style; the chain ends there".to_owned());
        }
        None
    }

    /// The mirrors the graphic style at `at` gives a picture (`style:mirror`), from it or the nearest parent that says any: none when none does. The walk is at most
    /// [`MAX_CHAIN`] styles.
    pub(crate) fn mirror_of(&self, r: &mut Reader, at: usize) -> (bool, bool) {
        let mut next = Some(at);
        for _ in 0..MAX_CHAIN {
            let Some(at) = next else { break };
            r.style_step();
            if let Some(mirrors) = self.list.get(at).and_then(|s| s.mirror) {
                return mirrors;
            }
            next = self.parent(r, at);
        }
        (false, false)
    }

    /// The `draw:secondary-fill-color` the graphic style at `at` gives, from it or the nearest parent that says one. The walk is at most [`MAX_CHAIN`] styles.
    pub(crate) fn secondary_of(&self, r: &mut Reader, at: usize) -> Option<String> {
        let mut next = Some(at);
        for _ in 0..MAX_CHAIN {
            let at = next?;
            r.style_step();
            if let Some(colour) = self.list.get(at).and_then(|s| s.secondary.as_deref()) {
                return Some(colour.to_owned());
            }
            next = self.parent(r, at);
        }
        None
    }

    /// The default style of `family`.
    pub(crate) fn default_of(&self, family: Family) -> Option<usize> {
        self.defaults.get(&family).copied()
    }

    /// The style at `at`.
    pub(crate) fn get(&self, at: usize) -> Option<&OdfStyle> {
        self.list.get(at)
    }

    /// The family of the face `name` declares in `file`'s `office:font-face-decls`, then in the other file's.
    pub(crate) fn font_family(&self, name: &str, file: File) -> Option<&str> {
        let (first, second) = match file {
            File::Styles => (&self.fonts_styles, &self.fonts_content),
            File::Content => (&self.fonts_content, &self.fonts_styles),
        };
        first.get(name).or_else(|| second.get(name)).map(String::as_str)
    }

    /// The levels of the list style `name`, looked for in `file`'s automatic list styles and then in `styles.xml`'s, sorted by level
    /// number (`add_list_style`). Borrowed, not copied: a list style of many levels named by many lists is not cloned for each.
    pub(crate) fn list_style(&self, name: &str, file: File) -> Option<&[ListLevel]> {
        let first = match file {
            File::Styles => None,
            File::Content => self.lists_content.get(name),
        };
        first.or_else(|| self.lists_styles.get(name)).map(Vec::as_slice)
    }

    /// The common styles of the families style sheets are made of, in document order.
    pub(crate) fn sheet_styles(&self) -> Vec<usize> {
        self.list.iter().enumerate().filter(|(_, s)| s.common && matches!(s.family, Family::Graphic | Family::Paragraph)).map(|(i, _)| i).collect()
    }

    /// The dash at `index` in the order read, as a style's property found it.
    pub(crate) fn dash(&self, index: usize) -> Option<&Dash> {
        self.dash_list.get(index)
    }

    /// The gradient at `index` in the order read, as a style's property found it.
    pub(crate) fn gradient(&self, index: usize) -> Option<&Gradient> {
        self.gradient_list.get(index)
    }

    /// The most rows of `FillGradient` any gradient of the drawing stands in with.
    pub(crate) fn most_stop_rows(&self) -> usize {
        self.most_stop_rows
    }

    /// Looks up, once for each style from the one at `from` on, the names its properties and its DiaCraft links hold: a dash, a gradient, a
    /// marker, and the common styles the links name. Each style keeps what its name found (an index, or that there is none), so that a
    /// shape or a run that shows the style never hashes the name. The dashes, gradients and markers are all `styles.xml`'s common ones, so
    /// this runs when the part that holds the styles has been read, which is when every one a name may mean is known. The bytes of each
    /// name hashed are counted ([`crate::ReadWork::name_bytes`]).
    pub(crate) fn resolve(&mut self, r: &mut Reader, from: usize) {
        for at in from..self.list.len() {
            let Some(style) = self.list.get(at) else { break };
            let mut found: Vec<(usize, usize, Typed)> = Vec::new();
            for (kind, list) in style.props.iter().enumerate() {
                for (place, (_, prop)) in list.iter().enumerate() {
                    let name = prop.text.as_str();
                    let by_name = |map: &HashMap<String, usize>| map.get(name).map_or(Name::Missing, |&index| Name::Found(index));
                    let typed = match prop.typed {
                        Typed::Dash(Name::Unresolved) => Typed::Dash(by_name(&self.dashes)),
                        Typed::Gradient(Name::Unresolved) => Typed::Gradient(by_name(&self.gradients)),
                        Typed::Marker(Marker::Unresolved) => Typed::Marker(if name.is_empty() {
                            Marker::Empty
                        } else if !self.markers.contains(name) {
                            Marker::Missing
                        } else {
                            super::super::props::own_marker(name).map_or(Marker::Other, Marker::Own)
                        }),
                        _ => continue,
                    };
                    r.name_bytes(name.len());
                    found.push((kind, place, typed));
                }
            }
            let linked = style.dia.links.as_ref().map(|links| {
                let mut find = |name: &str| {
                    r.name_bytes(name.len());
                    self.common_named(Family::Graphic, name).or_else(|| {
                        r.name_bytes(name.len());
                        self.common_named(Family::Paragraph, name)
                    })
                };
                match (find(&links[0]), find(&links[1]), find(&links[2])) {
                    (Some(line), Some(fill), Some(text)) => Some([line, fill, text]),
                    _ => None,
                }
            });
            if let Some(style) = self.list.get_mut(at) {
                for (kind, place, typed) in found {
                    if let Some((_, prop)) = style.props.get_mut(kind).and_then(|list| list.get_mut(place)) {
                        prop.typed = typed;
                    }
                }
                if let Some(linked) = linked {
                    style.dia.linked = Some(linked);
                    style.dia.links = None;
                }
            }
        }
    }

    /// The common style of `family` named `name`, if any.
    pub(crate) fn common_named(&self, family: Family, name: &str) -> Option<usize> {
        self.common.get(&(family, name.to_owned())).copied()
    }

    /// Gives the style at `at` the style sheet `id`.
    pub(crate) fn set_sheet(&mut self, at: usize, id: u32) {
        if let Some(style) = self.list.get_mut(at) {
            style.sheet = Some(id);
        }
    }
}

/// The attributes of the `Style` group that the text properties element `el` spells, the first of each name and in the order written (`names` has `el` entered).
fn spelled_style_group<'t>(names: &Names<'t>, el: &'t El) -> Vec<Spelled> {
    let mut out: Vec<Spelled> = Vec::new();
    let attrs = names.attrs(el);
    for a in attrs.iter() {
        let local = match (a.ns, a.local) {
            (Ns::Fo, "font-weight") => "font-weight",
            (Ns::Fo, "font-style") => "font-style",
            (Ns::Fo, "font-variant") => "font-variant",
            (Ns::Style, "font-weight-complex") => "font-weight-complex",
            (Ns::Style, "font-style-complex") => "font-style-complex",
            _ => continue,
        };
        if !out.iter().any(|s| s.ns == a.ns && s.local == local) {
            out.push(Spelled { ns: a.ns, local, name: a.name.to_owned(), value: exact_value(&attrs, "text-properties", a).to_owned() });
        }
    }
    out
}

/// What a `style:mirror` value says as (`FlipX`, `FlipY`) (ODF 1.4 Part 3 §20.321): `horizontal` and `vertical`, alone or together; `none`, `horizontal-on-odd` and
/// `horizontal-on-even` are no flip.
pub(crate) fn mirrors_said(value: &str) -> (bool, bool) {
    let has = |word: &str| value.split_ascii_whitespace().any(|t| t == word);
    (has("horizontal"), has("vertical"))
}

/// Whether a value read as a length was written in `px`.
fn is_px(typed: &Typed) -> bool {
    use super::super::typed::{LineHeight, Size, Spacing};
    let length = match typed {
        Typed::Length(l) => *l,
        Typed::Size(Size::Length(l)) | Typed::LineHeight(LineHeight::Length(l)) | Typed::Spacing(Spacing::Length(l)) => Some(*l),
        _ => None,
    };
    length.is_some_and(|l| l.unit == units::LenUnit::Px)
}

/// Whether the value a mapped property was written with is one the conversion to cells reads nothing from (the standard does not define it): a length, a
/// percentage, a colour or a share that does not read, a keyword the property does not take. **Such an attribute is held with the ones no cell reads**, since
/// the cell of a property it does not set has nothing to say of it. The keywords are those `props.rs` reads (`property_value` there counts the same ones).
fn unread_value(p: P, prop: &Prop) -> bool {
    use super::super::typed::{LineHeight, Spacing};
    // **The languages are read into a cell and held all the same**: a run's `LangID` is made of one of three triplets, so the
    // other two have no cell, a tag the three cannot say rides beside them, and a file writes back as it was read while the cell is unchanged.
    if p.is_language() {
        return true;
    }
    match &prop.typed {
        Typed::Length(None)
        | Typed::Percent(None)
        | Typed::Colour(None)
        | Typed::Share(None)
        | Typed::LineHeight(LineHeight::Other)
        | Typed::Size(Size::Other)
        | Typed::Spacing(Spacing::Other)
        | Typed::Position { pos: None, .. } => true,
        Typed::Word => {
            let text = prop.text.as_str();
            match p {
                P::Fill => !matches!(text, "none" | "solid" | "gradient" | "hatch" | "bitmap"),
                P::Stroke => !matches!(text, "none" | "solid" | "dash"),
                P::StrokeLinecap => !matches!(text, "round" | "butt" | "square"),
                P::Shadow => !matches!(text, "visible" | "hidden"),
                P::TextareaVerticalAlign => !matches!(text, "top" | "middle" | "bottom" | "justify"),
                P::TextAlign => !matches!(text, "left" | "start" | "center" | "right" | "end" | "justify"),
                P::TextTransform => !matches!(text, "uppercase" | "capitalize" | "none" | "lowercase"),
                P::FillHatchSolid => units::boolean(text).is_none(),
                P::FontWeight | P::FontWeightComplex => super::super::props::bold(text).is_none(),
                _ => false,
            }
        }
        _ => false,
    }
}

/// **The exact value of the attribute `a` of the properties element `holder`** whose attributes are `attrs`: the value the file's writer carried in an attribute of DiaCraft's own beside it
/// when `a` is one of the five attributes of the group `Style` of a text's properties and the carrier is still the value `a` stands for (`ext::odf14`: the writer wrote the value
/// ODF 1.4 lists nearest to the exact one, and a file whose attribute another program changed is the program's); else the value written.
fn exact_value<'t>(attrs: &values::names::Attrs<'t>, holder: &str, a: &values::names::Attr<'t>) -> &'t str {
    use crate::ext::odf14::{Space, carried_still, listed};
    let space = match a.ns {
        Ns::Fo => Space::Fo,
        Ns::Style => Space::Style,
        _ => return a.value,
    };
    if holder != "text-properties" {
        return a.value;
    }
    let Some((kind, carrier)) = listed(space, a.local) else { return a.value };
    attrs.peek(Ns::Diacraft, carrier).and_then(|carried| carried_still(kind, carried, a.value)).unwrap_or(a.value)
}

/// One step of the walk of a properties element: the attributes the reader maps are kept, the rest counted (and, for a style sheet's style, collected).
fn props_of<'t>(
    r: &mut Reader,
    names: &Names<'t>,
    el: &'t El,
    table: &[(Ns, &str, P)],
    dia: Option<&mut Dia>,
    mut collect: Option<&mut Collect<'t>>,
) -> Vec<(P, Prop)> {
    props_read::collect_into(names, el, collect.as_deref_mut());
    let attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let holder = el.name.rsplit(':').next().unwrap_or_default();
    // **A size DiaCraft wrote as the size of a text that states none**: the size is no row's, so it is held as written and no cell is made of it.
    let default_size = holder == "text-properties"
        && attrs.iter().any(|a| a.ns == Ns::Diacraft && a.local == crate::ext::names::DEFAULT_SIZE_ATTR && a.value == "true");
    let mut walk = props_read::Walk { r, names, el, attrs: &attrs, holder, out: Vec::new(), collect, dia };
    for a in attrs.iter() {
        if default_size && a.ns == Ns::Fo && a.local == "font-size" {
            props_read::default_size_skip(&mut walk, *a);
            continue;
        }
        if let Some((_, _, p)) = table.iter().find(|(ns, local, _)| *ns == a.ns && *local == a.local) {
            props_read::mapped(&mut walk, *a, *p);
        } else if a.ns == Ns::Diacraft
            && let Some((original, uri)) = crate::ext::odf14::carried_on_properties(holder, a.local)
            && names.uri_of(original) == Some(uri)
            && walk.collect.is_some()
        {
            // The form of an earlier ODF that this file's writer carried in an attribute of its own (`text:enable-numbering`, which ODF 1.2 and 1.4
            // have no place for): read back as the attribute it names, so that the style is the one that was read from the file written first.
            props_read::earlier_form(&mut walk, *a, original);
        } else if a.ns == Ns::Diacraft && holder == "text-properties" && a.local == crate::ext::names::DEFAULT_SIZE_ATTR {
            // The mark of the size above: held with the attributes no cell reads, so that a style written again says it as the file had it.
            props_read::default_size_mark(&mut walk, *a);
        } else if a.ns == Ns::Diacraft && holder == "text-properties" && crate::ext::odf14::is_value_carrier(a.local) {
            // The exact value of the attribute it stands for, read with that attribute above: no attribute of the style, and no mark of a carrier another program outdated.
        } else if a.ns == Ns::Diacraft {
            props_read::dia_attribute(&mut walk, *a);
        } else {
            props_read::other_attribute(&mut walk, *a);
        }
    }
    walk.out
}

/// What an **automatic** style of the graphic, paragraph or text family holds that no cell reads, as an element: the style's own attributes, then, for each
/// properties element that holds an attribute no cell reads or a child nothing reads, an element of its name holding only those, then the style's children that are no properties
/// element. The attributes a cell reads are in the cells, and the ones the held values keep (a hatch's name, a paragraph's alignment spelled `start`) are in the shapes'
/// and the paragraphs' own values: the style is **not** kept whole, which would charge every shape that has a style of its own the style's every attribute twice (but for a graphic style's
/// paragraph and text properties, whose attributes the cells read are kept too: [`keep_graphic_text`]). `None` when the style holds nothing of the kind and its element holds no attribute but
/// its names. Charged before it is made.
fn remainder_style<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    attrs: &values::names::Attrs<'t>,
    _kind: &str,
    collect: Collect<'t>,
) -> Result<Option<RawElement>, OdgError> {
    let identity = |a: &values::names::Attr<'_>| a.ns == Ns::Style && matches!(a.local, "name" | "display-name" | "parent-style-name" | "family");
    let extra = attrs.iter().filter(|a| !identity(a)).count();
    if collect.unmapped.is_empty() && collect.children.is_empty() && collect.other.is_empty() && extra == 0 {
        return Ok(None);
    }
    // The properties elements that hold something, in the order they were met, each with the attributes and children it holds.
    let (holders, items, bytes) = remainder::gather_holders(&collect, attrs, el);
    let kept = remainder::write_holders(r, names, el, attrs, &collect, holders, (items, bytes))?;
    Ok(Some(kept))
}

/// The `.odg` data of a style sheet's style (`Style.ext.odf`): its names and family, the attributes of its properties elements that no cell reads (keyed
/// `<properties element>/<attribute>`, as written), what its element holds besides (`kept`: the element's other attributes, its children that are no properties element, and
/// for each properties element with children no cell reads, an element of the same name holding only those children), and the units of the lengths written in `px`.
/// Charged before any of it is made.
fn odf_style<'t>(
    r: &mut Reader,
    attrs: &values::names::Attrs<'t>,
    family: &'static str,
    collect: Collect<'t>,
) -> Result<Box<diacraft_doc::OdfStyle>, OdgError> {
    let name = attrs.peek(Ns::Style, "name");
    let mut kept = Kept::default();
    let mut raw_items = 0usize;
    let mut bytes = 0usize;
    for a in attrs.iter() {
        if a.ns == Ns::Style && matches!(a.local, "name" | "display-name" | "parent-style-name" | "family") {
            continue;
        }
        raw_items = raw_items.saturating_add(2);
        bytes = bytes.saturating_add(a.name.len() + a.value.len());
    }
    for (properties, attribute, value) in &collect.unmapped {
        raw_items = raw_items.saturating_add(2);
        bytes = bytes.saturating_add(properties.len() + 1 + attribute.len() + value.len());
    }
    for attribute in &collect.px {
        raw_items = raw_items.saturating_add(2);
        bytes = bytes.saturating_add(attribute.len() + 2);
    }
    let mut cost = raw_items.saturating_add(cost::EXT_STYLE);
    for child in &collect.other {
        cost = cost.saturating_add(elements::shapes::element_cost(child));
    }
    let mut remainders: Vec<(&'t El, Vec<&'t El>)> = Vec::new();
    for (holder, child) in &collect.children {
        match remainders.last_mut() {
            Some((last, list)) if std::ptr::eq(*last, *holder) => list.push(child),
            _ => remainders.push((holder, vec![child])),
        }
        cost = cost.saturating_add(elements::shapes::element_cost(child));
    }
    cost = cost.saturating_add(remainders.len().saturating_mul(3));
    r.take_items(cost)?;
    r.take_bytes(bytes)?;
    for a in attrs.iter() {
        if a.ns == Ns::Style && matches!(a.local, "name" | "display-name" | "parent-style-name" | "family") {
            continue;
        }
        kept.raw.push(a.name, a.value);
    }
    for child in collect.other {
        kept.kept.push(0, RawNode::Element(diacraft_sheetxml::passthrough::raw_element(child)));
    }
    let mut unmapped = RawAttrs::new();
    for (properties, attribute, value) in &collect.unmapped {
        unmapped.push(&format!("{properties}/{attribute}"), value);
    }
    let mut units = RawAttrs::new();
    for attribute in &collect.px {
        units.push(attribute, "px");
    }
    for (holder, list) in remainders {
        let children: Vec<RawNode> = list.into_iter().map(|c| RawNode::Element(diacraft_sheetxml::passthrough::raw_element(c))).collect();
        kept.kept.push(0, RawNode::Element(RawElement { name: std::sync::Arc::from(holder.name.as_str()), attrs: RawAttrs::new(), children }));
    }
    Ok(Box::new(diacraft_doc::OdfStyle {
        kept,
        name: name.map(std::sync::Arc::from),
        display_name: attrs.peek(Ns::Style, "display-name").map(std::sync::Arc::from),
        parent: attrs.peek(Ns::Style, "parent-style-name").filter(|p| !p.is_empty()).map(std::sync::Arc::from),
        family: Some(std::sync::Arc::from(family)),
        unmapped,
        units,
        // The values the cells only approximate are held when the style sheet's cells are made (`sheets::build`), whose stamps they carry.
        held: Vec::new(),
        text_held: Vec::new(),
    }))
}

/// Makes the values the style gives that its cells only approximate (`held.rs`), once, charged: for an automatic graphic style the values of a shape that names it, for an automatic
/// paragraph or text style the values of a paragraph or a run that names it, and for a common style of a style sheet (`sheet`) both, held in the style's own slot once the sheet's
/// cells are made (`sheets::build`). `(is_sheet, automatic)` says which the style is.
fn make_templates<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    style: &mut OdfStyle,
    (graphic_el, paragraph_el, text_el): Properties<'t>,
    (is_sheet, automatic): (bool, bool),
) -> Result<(), OdgError> {
    if automatic && style.family == Family::Graphic {
        style.templates = kept::held::style_templates(r, names, graphic_el, paragraph_el)?;
    } else if automatic {
        // A paragraph style gives each paragraph its paragraph properties' values, a text style each run its text properties'.
        let (paragraph, text) = if style.family == Family::Paragraph { (paragraph_el, None) } else { (None, text_el) };
        style.text_templates = kept::held::text_templates(r, names, paragraph, text)?;
    } else if is_sheet {
        style.templates = kept::held::style_templates(r, names, graphic_el, paragraph_el)?;
        style.text_templates = kept::held::text_templates(r, names, paragraph_el, text_el)?;
    }
    Ok(())
}

/// The values of an automatic graphic or paragraph style's properties that the cells only approximate and that have no paragraph or run to be held with (a paragraph style's
/// paragraph properties are held for each paragraph, `held::text_templates`): they are collected with the attributes no cell reads.
fn keep_text_values<'t>(names: &mut Names<'t>, family: Family, (paragraph_el, text_el): (Option<&'t El>, Option<&'t El>), collect: &mut Collect<'t>) {
    if !matches!(family, Family::Graphic | Family::Paragraph) {
        return;
    }
    let paragraph = if family == Family::Graphic { paragraph_el } else { None };
    for (group, pairs) in kept::held::found_text(names, paragraph, text_el) {
        if let Some(holder) = if group.is_paragraph() { paragraph_el } else { text_el } {
            for (n, v) in pairs {
                collect.hold(holder.name.as_str(), n, v);
            }
        }
    }
}

/// The attributes an automatic **graphic** style's paragraph and text properties state that the cells read, added to what its remainder keeps: a text with no run or
/// paragraph style takes its formatting from the shape's graphic style, so the writer must say it there again, while the shape's cells are the ones that say the value. Each name is kept once
/// ([`Collect::hold`]): one the cells only approximate ([`keep_text_values`]) or one no cell can show (`props_of`) is held already. **The distance of the tab stops is not
/// kept**: it is the shape's cell, not a row's, and no copy written from the model says it (the open names it).
fn keep_graphic_text<'t>(names: &mut Names<'t>, (paragraph_el, text_el): (Option<&'t El>, Option<&'t El>), collect: &mut Collect<'t>) {
    for (element, table) in [(paragraph_el, PARAGRAPH), (text_el, TEXT)] {
        let Some(element) = element else { continue };
        let mark = names.enter(element);
        let holder = element.name.as_str();
        for a in names.attrs(element).iter() {
            let read = table.iter().any(|(ns, local, p)| *ns == a.ns && *local == a.local && *p != P::TabStopDistance);
            if read {
                collect.unmapped(names, holder, a.name, a.value);
            }
        }
        names.leave(mark);
    }
}

/// Whether the tab cells say everything a `style:tab-stops` holds: its stops are `style:tab-stop` elements that name a position that reads and a type of the four, and
/// nothing else is on them or in it.
fn tab_stops_exact<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> bool {
    if names.attrs(el).iter().next().is_some() {
        return false;
    }
    for stop in el.elements() {
        r.saw_element();
        let mark = names.enter(stop);
        let exact = names.is(stop, Ns::Style, "tab-stop") && {
            let attrs = names.attrs(stop);
            r.saw_attrs(attrs.len());
            r.value_parses(1);
            attrs.iter().all(|a| a.ns == Ns::Style && matches!(a.local, "position" | "type"))
                && attrs.peek(Ns::Style, "position").and_then(units::length).is_some()
                && matches!(attrs.peek(Ns::Style, "type").unwrap_or("left"), "left" | "center" | "right" | "char")
                && stop.elements().next().is_none()
        };
        names.leave(mark);
        if !exact {
            return false;
        }
    }
    true
}

fn tabs_of<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<Vec<Tab>, OdgError> {
    let mut out = Vec::new();
    for stop in el.elements() {
        r.saw_element();
        if !names.is(stop, Ns::Style, "tab-stop") {
            r.keep("style_element");
            continue;
        }
        let attrs = names.attrs(stop);
        r.saw_attrs(attrs.len());
        r.value_parses(1);
        let Some(position) = attrs.peek(Ns::Style, "position").and_then(units::length) else {
            r.keep("tab_stop");
            continue;
        };
        let alignment = match attrs.peek(Ns::Style, "type").unwrap_or("left") {
            "center" => 1,
            "right" => 2,
            "char" => 3,
            _ => 0,
        };
        if out.len() >= MOST_TABS {
            return Err(OdgError::TooComplex { what: "tab stops in one style", max: MOST_TABS as u64 });
        }
        out.push(Tab { position, alignment });
    }
    Ok(out)
}

/// The children of a list level: its text properties (face and size) and the label alignment's margin and indent.
fn read_level_children<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, level: &mut ListLevel) {
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        match names.element(child) {
            (Ns::Style, "text-properties") => {
                let a = names.attrs(child);
                r.saw_attrs(a.len());
                level.font_name = a.peek(Ns::Style, "font-name").map(str::to_owned);
                // The family is cut of white space and quotes here, once, and the size read here, once: a list item shows them cut and read.
                level.font_family = a.peek(Ns::Fo, "font-family").map(|f| f.trim().trim_matches(|c| c == '\'' || c == '"').to_owned());
                level.font_size = a.peek(Ns::Fo, "font-size").map(str::to_owned);
                level.font_size_length = level.font_size.as_deref().and_then(|size| {
                    r.value_parses(1);
                    units::length(size)
                });
            }
            (Ns::Style, "list-level-properties") => {
                for inner in child.elements() {
                    r.saw_element();
                    let inner_mark = names.enter(inner);
                    if names.is(inner, Ns::Style, "list-level-label-alignment") {
                        let a = names.attrs(inner);
                        r.saw_attrs(a.len());
                        level.margin_left = a.peek(Ns::Fo, "margin-left").and_then(units::length);
                        level.text_indent = a.peek(Ns::Fo, "text-indent").and_then(units::length);
                    }
                    names.leave(inner_mark);
                }
            }
            _ => r.keep("list_level_child"),
        }
        names.leave(mark);
    }
}
