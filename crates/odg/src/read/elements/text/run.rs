//! The pieces of a paragraph as they are read, and its white space state.

mod elements;

use crate::read::{Reader, cost, kept, values};

use crate::read::values::names::{Attrs, Names, Ns};

use crate::read::styling::props::{self, CharacterInput, Out, Serves, View};

use super::super::shapes::Cx;

use crate::read::styling::sheets;

use crate::read::styling::styles::{Family, Kind, ListLevel, P, Resolved, list_level};

use crate::read::values::units;

use super::Numbering;

use crate::error::OdgError;

use crate::read::elements::text::ParaOdf;

use crate::read::elements::text::RowOf;

use crate::read::elements::text::SpanOdf;

use diacraft_container::xml::{El, Node};

use diacraft_doc::{Cell, MAX_LIST_LEVELS, OdfListLevel, RawAttrs, RawElement, RawNode};

use diacraft_fonts::script::FontSlot;

use diacraft_sort::SharedSort as _;

use std::collections::HashSet;

use std::rc::Rc;

use std::sync::Arc;

/// The bullet characters of `Bullet` 1 to 7.
const BULLETS: [(char, u8); 7] =
    [('\u{2022}', 1), ('\u{25C6}', 2), ('\u{25AA}', 3), ('\u{25A1}', 4), ('\u{2756}', 5), ('\u{27A2}', 6), ('\u{2713}', 7)];

/// The most spaces one `text:s` stands for: `text:c` is a count the file gives, so it is bounded before a string is made of it.
pub(crate) const MOST_SPACES: i64 = 1 << 16;

/// The deepest nesting of spans read; the tree's own depth cap is the bound, and this keeps the recursion to it.
const MOST_SPAN_DEPTH: usize = 256;

/// The pieces of a paragraph as they are read, and its white space state.
pub(super) struct Run {
    pieces: Vec<Piece>,
    space: Space,
    /// The last collapsed space, while it is the paragraph's last character.
    trailing: Option<Trailing>,
    /// The characters the paragraph holds so far.
    count: usize,
    /// The spans read so far, by where they lie in the characters.
    spans: Vec<SpanOdf>,
    /// How many elements of the paragraph's text have been opened, for [`SpanOdf::opened`].
    opened: usize,
}

/// A list the reader is in: the elements of it that no paragraph has yet taken.
pub(super) struct OpenLevel {
    list: Arc<RawElement>,
    item: Option<Arc<RawElement>>,
    list_fresh: bool,
    item_fresh: bool,
}

/// What the shape's own text chain resolves, as paragraph and character cells: what the shape's links and local cells give a run that no
/// style of its own changes.
pub(super) struct Base {
    paragraph: Vec<(&'static str, Cell)>,
    character: Vec<(&'static str, Cell)>,
}

/// One stretch of a paragraph's text on one `Character` row, or a field.
pub(super) enum Piece {
    Chars {
        text: String,
        row: u32,
    },
    Field {
        ix: u32,
        shown: String,
        row: u32,
    },
    /// A zero-width node of the file that the text keeps whole: a bookmark, a reference mark, a soft page break (`TextPart::OdfRaw`).
    Raw(RawNode),
}

/// A paragraph as it is read.
pub(super) struct Para {
    pub(super) row: u32,
    pub(super) pieces: Vec<Piece>,
    pub(super) odf: ParaOdf,
}

/// What reading one shape's text keeps.
pub(super) struct State<'v> {
    pub(super) shape_layers: &'v [(Rc<Resolved>, Serves)],
    pub(super) size: f64,
    pub(super) paragraphs: Numbering,
    pub(super) characters: Numbering,
    pub(super) fields: Vec<Cell>,
    pub(super) paras: Vec<Para>,
    /// What the shape's chain resolves, worked out when the first row is made (a shape with no text costs none).
    pub(super) base: Option<Rc<Base>>,
    /// Whether the text holds the frame of an object ([`TextOut::holds_object`]).
    pub(super) holds_object: bool,
    /// The lists the reader is in, outermost first.
    pub(super) levels: Vec<OpenLevel>,
}

/// Where a paragraph's white space stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    /// Nothing written yet: white space here is leading, and goes.
    Start,
    /// A collapsed space was just written: more white space adds nothing.
    Collapsed,
    /// Something other than a collapsed space was written last.
    Normal,
}

/// The collapsed space that is, so far, a paragraph's last character: where it was written, and whether its run of white space lays the file out.
#[derive(Clone, Copy)]
struct Trailing {
    piece: usize,
    at: usize,
    /// The run holds a tab, a line feed or a carriage return: the paragraph's end takes the space off.
    lays_out: bool,
}

/// The content of a paragraph or a span: its element, bindings, read context, text state, layers, run and depth.
struct ContentIn<'a, 'c, 't, 'v> {
    names: &'a mut Names<'t>,
    cx: &'a mut Cx<'c>,
    el: &'t El,
    st: &'a mut State<'v>,
    layers: RunCells<'a>,
    run: &'a mut Run,
    depth: usize,
}
/// One element inside a paragraph: its element, bindings, read context, text state, layers, run, row and depth.
pub(super) struct ElementIn<'a, 'c, 't, 'v> {
    names: &'a mut Names<'t>,
    cx: &'a mut Cx<'c>,
    child: &'t El,
    st: &'a mut State<'v>,
    run_cells: RunCells<'a>,
    run: &'a mut Run,
    row: &'a mut RowOf<'t>,
    depth: usize,
}
/// The chain a run's properties read through.
type RunCells<'a> = &'a [(Rc<Resolved>, Serves)];

impl Run {
    /// Appends `text` on `row`, and says where it starts (piece, byte).
    fn push(&mut self, row: u32, text: &str) -> (usize, usize) {
        self.count = self.count.saturating_add(text.chars().count());
        if let Some(Piece::Chars { text: last, row: last_row }) = self.pieces.last_mut()
            && *last_row == row
        {
            let at = last.len();
            last.push_str(text);
            return (self.pieces.len() - 1, at);
        }
        self.pieces.push(Piece::Chars { text: text.to_owned(), row });
        (self.pieces.len() - 1, 0)
    }

    /// Text as the file holds it, white space collapsed: a run of white space characters is one space, none at the start. A run goes on across
    /// the text of elements (a span's last space and the line feed after the span are one run).
    fn collapsible(&mut self, row: u32, text: &str) {
        let mut word = String::new();
        for c in text.chars() {
            if matches!(c, ' ' | '\t' | '\n' | '\r') {
                if self.space == Space::Normal {
                    if !word.is_empty() {
                        self.push(row, &word);
                        word.clear();
                    }
                    let (piece, at) = self.push(row, " ");
                    self.trailing = Some(Trailing { piece, at, lays_out: false });
                    self.space = Space::Collapsed;
                }
                if let Some(trailing) = &mut self.trailing {
                    trailing.lays_out |= c != ' ';
                }
            } else {
                word.push(c);
                self.space = Space::Normal;
                self.trailing = None;
            }
        }
        if !word.is_empty() {
            self.push(row, &word);
        }
    }

    /// Characters that are not collapsed: `text:s`, `text:tab`, `text:line-break`, a field's text.
    fn literal(&mut self, row: u32, text: &str) {
        self.push(row, text);
        self.space = Space::Normal;
        self.trailing = None;
    }
}

/// The element `el` as the model holds the element of a paragraph, a list or a run: its name and attributes as written but `skip`, the name as written of the style name a
/// `style` of the record holds, and none of its children. Charged before it is made.
fn shell(r: &mut Reader, names: &Names<'_>, el: &El, skip: Option<&str>) -> Result<Arc<RawElement>, OdgError> {
    let kept = || el.attrs.iter().filter(|(k, _)| Some(k.as_str()) != skip);
    let (mut items, mut bytes) = (3usize, el.name.len());
    for (k, v) in kept() {
        items = items.saturating_add(2);
        bytes = bytes.saturating_add(k.len()).saturating_add(v.len());
    }
    r.take_items(items.saturating_add(cost::text(bytes).div_ceil(crate::read::ITEM_BYTES)))?;
    let mut made = RawElement {
        name: Arc::from(el.name.as_str()),
        attrs: RawAttrs::from_pairs(kept().map(|(k, v)| (k.as_str(), v.as_str()))),
        children: Vec::new(),
    };
    // The prefixes the element uses that an element above it declares on its own start tag are declared on the element.
    super::super::shapes::bind_locals(r, names, &mut made)?;
    Ok(Arc::new(made))
}

/// The name as written of the `text:style-name` attribute of `el`, if it has one.
fn style_attr<'t>(names: &Names<'t>, el: &'t El) -> Option<&'t str> {
    names.attrs(el).iter().find(|a| a.ns == Ns::Text && a.local == "style-name").map(|a| a.name)
}

/// Whether `el` has an attribute but the one named `skip`.
fn has_other_attrs(el: &El, skip: Option<&str>) -> bool {
    el.attrs.iter().any(|(k, _)| Some(k.as_str()) != skip)
}

/// A `text:list` at `level` (1 for the outermost). A list that names a list style looks it up, hashing the name once; one that names none
/// reads the style of the list around it (`inherited`), already found, so that nested lists inheriting a long name do not hash it again
/// each, and the levels are borrowed from the style set and not copied. The level the list's depth names is found by a binary search.
pub(super) fn list<'t, 's>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'s>,
    el: &'t El,
    st: &mut State<'_>,
    inherited: Option<&'s [ListLevel]>,
    level: u32,
) -> Result<(), OdgError> {
    let attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let set = cx.set;
    let levels = match attrs.peek(Ns::Text, "style-name") {
        Some(name) => {
            r.name_bytes(name.len());
            set.list_style(name, cx.file)
        }
        None => inherited,
    };
    let this = levels.and_then(|ls| list_level(r, ls, level));
    // The list's own element is held by the first paragraph in it, and each item's by the item's first.
    if st.levels.len() >= MAX_LIST_LEVELS {
        return Err(OdgError::TooComplex { what: "levels of lists round a paragraph", max: MAX_LIST_LEVELS as u64 });
    }
    let at = st.levels.len();
    let shell_list = shell(r, names, el, None)?;
    st.levels.push(OpenLevel { list: shell_list, item: None, list_fresh: true, item_fresh: false });
    for item in el.elements() {
        r.saw_element();
        let mark = names.enter(item);
        let header = names.is(item, Ns::Text, "list-header");
        if names.is(item, Ns::Text, "list-item") || header {
            let shell_item = shell(r, names, item, None)?;
            if let Some(open) = st.levels.get_mut(at) {
                open.item = Some(shell_item);
                open.item_fresh = true;
            }
            for child in item.elements() {
                r.saw_element();
                let inner = names.enter(child);
                match names.element(child) {
                    (Ns::Text, "p" | "h") => paragraph(r, names, cx, child, st, if header { None } else { this })?,
                    (Ns::Text, "list") => list(r, names, cx, child, st, levels, level.saturating_add(1))?,
                    _ => r.keep("text_element"),
                }
                names.leave(inner);
            }
            if let Some(open) = st.levels.get_mut(at) {
                open.item = None;
                open.item_fresh = false;
            }
        } else {
            r.keep("text_element");
        }
        names.leave(mark);
    }
    st.levels.truncate(at);
    Ok(())
}

/// The cells a list level adds to its paragraphs' own set. The level's strings are the style set's, held for as long as the cache of
/// its texts lives (`texts.rs`), which is what lets each be one shared value.
fn bullet_cells<'s>(r: &mut Reader, cx: &mut Cx<'s>, level: &'s ListLevel) -> Result<Vec<(&'static str, Cell)>, OdgError> {
    let mut out = Vec::new();
    if level.numbered {
        r.keep("numbered_list");
        return Ok(out);
    }
    let Some(bullet) = level.bullet.as_deref() else {
        r.keep("list_level");
        return Ok(out);
    };
    let mut chars = bullet.chars();
    let first = chars.next();
    match first.and_then(|c| BULLETS.iter().find(|(b, _)| *b == c)).filter(|_| chars.next().is_none()) {
        Some((_, n)) => out.push(("Bullet", values::cells::plain(f64::from(*n)))),
        None => {
            out.push(("Bullet", values::cells::plain(1.0)));
            // The file's characters, and its font's family below: one shared value for every paragraph that shows them.
            out.push(("BulletStr", Cell::constant(cx.texts.value(r, bullet)?)));
        }
    }
    let declared = match level.font_name.as_deref() {
        Some(name) => cx.texts.face(r, name, cx.file)?,
        None => None,
    };
    // The family was cut of its white space and quotes when the list style was read.
    let face = declared.or(level.font_family.as_deref());
    if let Some(face) = face {
        out.push(("BulletFont", Cell::constant(cx.texts.value(r, face)?)));
    }
    // The size was read when the list style was read.
    match (level.font_size.is_some(), level.font_size_length) {
        (_, Some(l)) => out.push(("BulletFontSize", values::cells::length(l.inches, l.unit.word()))),
        (true, None) => r.keep("property_value"),
        (false, None) => {}
    }
    if let Some(l) = level.margin_left {
        out.push(("IndLeft", values::cells::length(l.inches, l.unit.word())));
    }
    if let Some(l) = level.text_indent {
        out.push(("IndFirst", values::cells::length(l.inches, l.unit.word())));
    }
    Ok(out)
}

/// What a paragraph style or a text style sets itself, as the cells it gives: the paragraph cells and the character cells.
fn own_cells(r: &mut Reader, cx: &mut Cx<'_>, style: Option<usize>, layers: &[(Rc<Resolved>, Serves)], size_base: f64) -> Result<Out, OdgError> {
    let Some(at) = style else { return Ok(Out::default()) };
    let resolved = cx.res.resolved(r, cx.set, at)?;
    let mut all = vec![(resolved, Serves::All)];
    all.extend(layers.iter().cloned());
    let view = View { set: cx.set, layers: all };
    let set = cx.set;
    let own = |kind: Kind, p: P| set.get(at).is_some_and(|s| s.own(kind, p).is_some());
    let size =
        if set.get(at).is_some_and(|s| s.own(Kind::Text, P::FontSize).is_some()) { Some(cx.res.font_size(r, set, at, size_base)) } else { None };
    let mut out = Out::default();
    props::paragraph(r, &view, &own, &mut out);
    let base = cx.sheets.base();
    props::character(r, CharacterInput { texts: &mut cx.texts, view: &view, own: &own, size, base: &base, slot: FontSlot::Latin, out: &mut out })?;
    if set.get(at).is_some_and(|s| s.tabs.is_some()) {
        r.keep("paragraph_tabs");
    }
    // `DefaultTabStop` is the shape's (a text-block cell), not a paragraph's.
    if !out.direct.is_empty() {
        r.keep_n("paragraph_tabs", out.direct.len() as u64);
        out.direct.clear();
    }
    Ok(out)
}

/// Every paragraph and character cell the chain `layers` resolves, with the size always: what a row of `IX` 1 or more holds. What
/// these conversions keep is counted once, by the run's own conversion, so the counts are put back. `slot` is the script type of the run's letters, which its language is read through.
fn full_cells(r: &mut Reader, cx: &mut Cx<'_>, layers: &[(Rc<Resolved>, Serves)], size_base: f64, slot: FontSlot) -> Result<Out, OdgError> {
    let mut present: HashSet<(Kind, P)> = HashSet::new();
    for (resolved, serves) in layers {
        for (key, _) in resolved.iter() {
            r.style_step();
            if *serves != Serves::ParagraphDefault || key.0 != Kind::Graphic {
                present.insert(*key);
            }
        }
    }
    present.insert((Kind::Text, P::FontSize));
    let counted = ["property_value", "text_position"].map(|k| r.report.kept.get(k).copied());
    let view = View { set: cx.set, layers: layers.to_vec() };
    let size = sheets::view_size(r, cx.set, cx.res, &view, size_base).unwrap_or(size_base);
    let own = |k: Kind, p: P| present.contains(&(k, p));
    let mut out = Out::default();
    props::paragraph(r, &view, &own, &mut out);
    let base = cx.sheets.base();
    props::character(r, CharacterInput { texts: &mut cx.texts, view: &view, own: &own, size: Some(size), base: &base, slot, out: &mut out })?;
    // `DefaultTabStop` is the shape's, not a row's.
    out.direct.clear();
    for (k, before) in ["property_value", "text_position"].into_iter().zip(counted) {
        match before {
            Some(n) => {
                r.report.kept.insert(k, n);
            }
            None => {
                r.report.kept.remove(k);
            }
        }
    }
    Ok(out)
}

/// The layers a span's runs read through: its style's chain over the enclosing ones, as one layer over the default styles, so that a span
/// nested in many costs what one alone does.
fn span_layers(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    style: Option<usize>,
    outer: &[(Rc<Resolved>, Serves)],
) -> Result<Vec<(Rc<Resolved>, Serves)>, OdgError> {
    let mut chains: Vec<Rc<Resolved>> = Vec::with_capacity(outer.len() + 1);
    if let Some(at) = style {
        chains.push(cx.res.resolved(r, cx.set, at)?);
    }
    let mut defaults = Vec::new();
    for (resolved, serves) in outer {
        if *serves == Serves::All {
            chains.push(Rc::clone(resolved));
        } else {
            defaults.push((Rc::clone(resolved), *serves));
        }
    }
    let refs: Vec<&Resolved> = chains.iter().map(Rc::as_ref).collect();
    let flat = Resolved::flattened(&refs);
    for _ in 0..flat.len() {
        r.style_step();
    }
    let mut layers = Vec::with_capacity(defaults.len() + 1);
    layers.push((Rc::new(flat), Serves::All));
    layers.extend(defaults);
    Ok(layers)
}

/// The layers a paragraph's runs read through: its style's chain over the shape's.
fn paragraph_layers(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    style: Option<usize>,
    shape: &[(Rc<Resolved>, Serves)],
) -> Result<Vec<(Rc<Resolved>, Serves)>, OdgError> {
    let mut layers = Vec::with_capacity(shape.len() + 1);
    if let Some(at) = style {
        layers.push((cx.res.resolved(r, cx.set, at)?, Serves::All));
    }
    layers.extend(shape.iter().cloned());
    Ok(layers)
}

/// A paragraph (`text:p` or `text:h`), bulleted by `bullet` when it is a list item's.
pub(super) fn paragraph<'t, 's>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'s>,
    el: &'t El,
    st: &mut State<'_>,
    bullet: Option<&'s ListLevel>,
) -> Result<(), OdgError> {
    let attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let style = attrs.peek(Ns::Text, "style-name").and_then(|name| cx.set.find(r, Family::Paragraph, name, cx.file));
    let style_name = kept::held::named(r, cx.shared, &attrs, Ns::Text, "style-name")?;
    // What the paragraph is besides its style name: a heading, or a paragraph that has an attribute of its own; and the lists round it that it opens.
    let skip = style_attr(names, el);
    let element = if !names.is(el, Ns::Text, "p") || has_other_attrs(el, skip) { Some(shell(r, names, el, skip)?) } else { None };
    let levels = take_levels(r, st)?;
    // The paragraph's own conversion counts what the styles keep without a cell, once (`full_cells` puts the counts back).
    own_cells(r, cx, style, st.shape_layers, st.size)?;
    let layers = paragraph_layers(r, cx, style, st.shape_layers)?;
    let mut full_para = full_cells(r, cx, &layers, st.size, FontSlot::Latin)?.paragraph;
    if let Some(level) = bullet {
        for (name, cell) in bullet_cells(r, cx, level)? {
            full_para.retain(|(n, _)| *n != name);
            full_para.push((name, cell));
        }
    }
    let base = shape_base(r, cx, st)?;
    let row = st.paragraphs.row(r, &base.paragraph, full_para)?;
    let mut run = Run { pieces: Vec::new(), space: Space::Start, trailing: None, count: 0, spans: Vec::new(), opened: 0 };
    let own_row = content(r, ContentIn { names, cx, el, st, layers: &layers, run: &mut run, depth: 0 })?;
    // White space at the end that lays the file out goes; a run of spaces alone there is the paragraph's last character.
    if let Some(Trailing { piece, at, lays_out: true }) = run.trailing
        && let Some(Piece::Chars { text, .. }) = run.pieces.get_mut(piece)
    {
        run.count = run.count.saturating_sub(text.get(at..).map_or(0, |gone| gone.chars().count()));
        text.truncate(at);
        // **The spans end where the characters do**: a span, or a hyperlink, that closes after the white space that goes would end one character past
        // the text. The writer finds the file's paragraph by the stamp of its characters and where its runs lie, and passes by one whose runs end
        // past the characters, so a paragraph whose last run ends in a space would be written with none of its hyperlinks.
        let end = run.count;
        for span in &mut run.spans {
            span.from = span.from.min(end);
            span.to = span.to.min(end);
        }
    }
    run.pieces.retain(|p| !matches!(p, Piece::Chars { text, .. } if text.is_empty()));
    // The spans in the order they begin, an outer span before an inner one that begins where it does.
    let mut spans = std::mem::take(&mut run.spans);
    spans.shared_sort_by(|a, b| a.from.cmp(&b.from).then(b.to.cmp(&a.to)).then(a.opened.cmp(&b.opened)));
    let characters = characters_stamp(&run.pieces, &spans, run.count);
    // What the paragraph named is held until the text's `.odg` data is made, and is charged here, before it is: a text of a million paragraphs is a million of them.
    r.take_items(cost::TEXT_PARAGRAPH)?;
    st.paras.push(Para { row, pieces: run.pieces, odf: ParaOdf { style, name: style_name, row, own_row, characters, spans, element, levels } });
    Ok(())
}

/// The lists round the paragraph about to be made, outermost first: each list and item **it opens** is held, and the others are `None`. Each element is then taken: the next
/// paragraph in it continues it. Charged before it is made.
fn take_levels(r: &mut Reader, st: &mut State<'_>) -> Result<Vec<OdfListLevel>, OdgError> {
    if st.levels.is_empty() {
        return Ok(Vec::new());
    }
    r.take_items(st.levels.len().saturating_mul(cost::TEXT_LEVEL))?;
    let mut out = Vec::with_capacity(st.levels.len());
    for open in &mut st.levels {
        out.push(OdfListLevel {
            list: std::mem::take(&mut open.list_fresh).then(|| Arc::clone(&open.list)),
            item: if std::mem::take(&mut open.item_fresh) { open.item.clone() } else { None },
        });
    }
    Ok(out)
}

/// The stamp of a paragraph's characters and of where its spans lie, as the splice writer's paragraph plan tells an edited paragraph from one it did not touch.
fn characters_stamp(pieces: &[Piece], spans: &[SpanOdf], count: usize) -> diacraft_doc::Stamp {
    let mut digest = diacraft_doc::Digest::new("characters");
    digest.bytes(&u64::try_from(count).unwrap_or(u64::MAX).to_le_bytes());
    for piece in pieces {
        match piece {
            Piece::Chars { text, .. } => {
                digest.text(text);
            }
            Piece::Field { shown, .. } => {
                digest.bytes(&[1]).text(shown);
            }
            Piece::Raw(_) => {
                digest.bytes(&[2]);
            }
        }
    }
    for span in spans {
        digest.bytes(&u64::try_from(span.from).unwrap_or(u64::MAX).to_le_bytes()).bytes(&u64::try_from(span.to).unwrap_or(u64::MAX).to_le_bytes());
    }
    digest.finish()
}

/// The text nodes an element holds itself, in order: the characters of its own run. What a span or a field inside it holds is the run of its own.
fn own_text(el: &El) -> impl Iterator<Item = &str> {
    el.children.iter().filter_map(|node| if let Node::Text(t) | Node::CData(t) = node { Some(t.as_str()) } else { None })
}

/// Whether the chain `layers` states a language in any of the three triplets: only then is the script type of a run's letters worked out.
fn states_language(layers: &[(Rc<Resolved>, Serves)]) -> bool {
    layers.iter().any(|(resolved, _)| resolved.has_language())
}

/// The row of a run's set of resolved character cells, numbered when the run first writes something (in order of first use). **A run's language is read from the triplet of the script
/// type most of its letters belong to**, so the letters of the element's own text are counted when the chain states a language.
fn run_row(r: &mut Reader, cx: &mut Cx<'_>, st: &mut State<'_>, layers: &[(Rc<Resolved>, Serves)], row: &mut RowOf<'_>) -> Result<u32, OdgError> {
    if let Some(ix) = row.ix {
        return Ok(ix);
    }
    let slot = if states_language(layers) { props::script_type_of(r, own_text(row.el)) } else { FontSlot::Latin };
    let full = full_cells(r, cx, layers, st.size, slot)?.character;
    let base = shape_base(r, cx, st)?;
    let made = st.characters.row(r, &base.character, full)?;
    row.ix = Some(made);
    Ok(made)
}

/// What the shape's chain resolves, worked out once for the shape's text: the cells row 0 is held against.
fn shape_base(r: &mut Reader, cx: &mut Cx<'_>, st: &mut State<'_>) -> Result<Rc<Base>, OdgError> {
    if let Some(base) = &st.base {
        return Ok(Rc::clone(base));
    }
    let out = full_cells(r, cx, st.shape_layers, st.size, FontSlot::Latin)?;
    let base = Rc::new(Base { paragraph: out.paragraph, character: out.character });
    st.base = Some(Rc::clone(&base));
    Ok(base)
}

/// The content of a paragraph or a span: text, spans, white space elements and fields. `layers` is the chain a span's properties read
/// through.
fn content(r: &mut Reader, ContentIn { names, cx, el, st, layers, run, depth }: ContentIn<'_, '_, '_, '_>) -> Result<Option<u32>, OdgError> {
    let mut row = RowOf::of(el);
    for node in &el.children {
        match node {
            Node::Text(t) | Node::CData(t) => {
                r.text_units(1);
                r.take_text(t.len())?;
                let ix = run_row(r, cx, st, layers, &mut row)?;
                run.collapsible(ix, t);
            }
            Node::El(child) => {
                r.saw_element();
                r.text_units(1);
                let mark = names.enter(child);
                element(r, ElementIn { names, cx, child, st, run_cells: layers, run, row: &mut row, depth })?;
                names.leave(mark);
            }
            Node::Comment(_) | Node::Pi { .. } => {}
        }
    }
    Ok(row.ix)
}

/// One element inside a paragraph. `run_cells` is the chain of the run it is in.
pub(super) fn element(r: &mut Reader, input: ElementIn<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let mut input = input;
    input.st.holds_object |= super::super::shapes::frame_holds_object(input.names, input.child);
    let attrs = input.names.attrs(input.child);
    r.saw_attrs(attrs.len());
    match input.names.element(input.child) {
        (Ns::Text, "s") => elements::space(r, &mut input, &attrs),
        (Ns::Text, "tab") => elements::tab(r, &mut input),
        (Ns::Text, "line-break") => elements::line_break(r, &mut input),
        (Ns::Text, "span") => elements::span(r, &mut input, &attrs),
        (Ns::Text, kind @ ("page-number" | "page-count" | "file-name" | "date" | "time")) => elements::field(r, &mut input, &attrs, kind),
        (
            Ns::Text,
            "soft-page-break" | "bookmark" | "bookmark-start" | "bookmark-end" | "reference-mark" | "reference-mark-start" | "reference-mark-end",
        ) => elements::mark(r, &mut input),
        (Ns::Draw | Ns::Dr3d, _) => elements::drawing_object(r, &mut input),
        _ => elements::link(r, &mut input),
    }
}

/// The `Value` cell of a field whose formula is `formula`, read from the element `kind` with the attributes `attrs`: the date the element states (`text:date-value`, a time's `text:time-value`) is
/// the field's value, whatever text it shows; an element that states none, or one that is no date, gives the cell its shown text.
fn field_value(r: &mut Reader, attrs: &Attrs<'_>, kind: &str, formula: &str, shown: &str) -> Result<Cell, OdgError> {
    let stated = match kind {
        "date" => attrs.peek(Ns::Text, "date-value").and_then(|v| units::date_time(v, false)),
        "time" => attrs.peek(Ns::Text, "time-value").and_then(|v| units::date_time(v, true)),
        _ => None,
    };
    Ok(match stated {
        Some(date) => {
            r.take_model_bytes(date.len())?;
            r.forms.date_cell(formula, &date)
        }
        None => r.forms.text_cell(formula, shown),
    })
}

/// Whether an element a paragraph holds whole has the frame of an object among its descendants: looked for down its tree, each element in its own namespace scope, no deeper than
/// [`MOST_SPAN_DEPTH`] below the paragraph's spans (the tree's own depth cap is the bound, and this keeps the recursion to it). The tree is the reader's, charged when it was held.
fn holds_object_inside<'t>(names: &mut Names<'t>, el: &'t El, depth: usize) -> bool {
    if depth >= MOST_SPAN_DEPTH {
        return false;
    }
    el.elements().any(|child| {
        let mark = names.enter(child);
        let found = super::super::shapes::frame_holds_object(names, child) || holds_object_inside(names, child, depth + 1);
        names.leave(mark);
        found
    })
}
