//! A style sheet's markup of an earlier ODF version, in the form ODF 1.4 takes (`docs/diacraft-format.md` 3.15).
//!
//! The model writer labels every part 1.4, and a style sheet read from a file of ODF 1.0 or 1.1 may hold what the 1.4 schema refuses. Each such form
//! is written as 1.4 takes it ([`of`], [`form_14`]); the source's form rides in the style's entry of the document file (`older` children) or in a
//! `diacraft:older-` attribute on the same element ([`carrier_on_properties`], [`listed`]). A read gives it back, a carried value only while the
//! attribute beside it is the one the writer wrote ([`carried_still`]).
//!
//! **What it costs.** [`prepare`] works out each style's form once a save, each walk charged before it is made, and a style of more than
//! [`MOST_RECORDS`] records is refused in words; the reader keeps at most that many and puts the source's form back in one charged walk
//! ([`restore`]).

mod index;
mod namer;
mod older;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, OdfStyle, Passthrough, Placed, RawAttrs, RawElement, RawNode};

use crate::ns::{DC, FO as FO_URI, STYLE as STYLE_URI, TEXT as TEXT_URI};
use crate::write::{WriteError, WriteWork};
pub(crate) use index::Index;
use namer::Namer;
pub(crate) use older::Older;

/// The unmapped properties ODF 1.4 has no place for, by the local name of the properties element and the attribute's qualified name as the reader keys them (`<element>/<attribute>`).
const NOT_IN_1_4: [(&str, &str); 1] = [("paragraph-properties", "text:enable-numbering")];

/// The attributes of the standard's own namespaces, other than `fo` and `style`, that the schemas of ODF 1.2 and 1.4 give the properties elements of a text or a paragraph style
/// (`style:text-properties` and `style:paragraph-properties`): by the element's local name, the namespace and the attribute's local name. Those two namespaces are written as they always
/// were; **every other attribute of a namespace of the standard is one the schemas give no place there**, and is not written (see [`refused_on_properties`]).
const TAKEN_ON_PROPERTIES: [(&str, &str, &str); 5] = [
    ("paragraph-properties", TEXT_URI, "line-number"),
    ("paragraph-properties", TEXT_URI, "number-lines"),
    ("paragraph-properties", TEXT_URI, "relative-tab-stop-position"),
    ("text-properties", TEXT_URI, "condition"),
    ("text-properties", TEXT_URI, "display"),
];

/// The attributes of an earlier version that no later version has a place for on a properties element of an **automatic** text or paragraph style, and the attribute of DiaCraft's own that
/// each rides in on the same element, so that a read of the file gives it back: the element's local name, the namespace and local name of the attribute, the DiaCraft attribute's local
/// name and the qualified name the read gives back (`text` is the prefix the standard's text namespace has in every file this writer makes). (A common style's are the document file's:
/// [`NOT_IN_1_4`].)
const CARRIED_ON_PROPERTIES: [(&str, &str, &str, &str, &str); 1] =
    [("paragraph-properties", TEXT_URI, "enable-numbering", "older-enable-numbering", "text:enable-numbering")];

/// The pre-standard W3C `fo` namespace the reader takes for the standard's.
const FO_URI_W3C: &str = "http://www.w3.org/1999/XSL/Format";

/// The five attributes of the group `Style` that a style's text properties may spell in a form 1.4 lists no value for (the schemas of 1.0 and 1.1 take any text there): the vocabulary, the
/// local name, what 1.4 lists, and the local name of the attribute of DiaCraft's own that the value it had rides in on the same element.
const LISTED: [(Space, &str, Listed, &str); 5] = [
    (Space::Fo, "font-weight", Listed::Weight, "older-font-weight"),
    (Space::Fo, "font-style", Listed::Slant, "older-font-style"),
    (Space::Fo, "font-variant", Listed::Variant, "older-font-variant"),
    (Space::Style, "font-weight-complex", Listed::Weight, "older-font-weight-complex"),
    (Space::Style, "font-style-complex", Listed::Slant, "older-font-style-complex"),
];

/// The weights ODF 1.4 lists, lightest first, and their values as numbers.
const WEIGHTS: [(&str, f64); 9] =
    [("100", 100.0), ("200", 200.0), ("300", 300.0), ("400", 400.0), ("500", 500.0), ("600", 600.0), ("700", 700.0), ("800", 800.0), ("900", 900.0)];

/// The first weight at which reads a weight as bold (`bold` or 600 to 900), and so the first of [`WEIGHTS`] that is on the bold side.
const BOLD_FROM: f64 = 600.0;

/// The most records of one style sheet: list styles named, label widths brought to 0 and properties left out. The writer refuses a style of more; the reader keeps the first this many.
pub(crate) const MOST_RECORDS: usize = 4_096;

/// The words of the refusal of a style of more than [`MOST_RECORDS`] records.
const WORDS_TOO_MANY: &str = "a style sheet with more than 4,096 list styles with no name, label widths below 0 or properties of an earlier ODF version (ODF 1.4 takes none of them, and DiaCraft carries each)";

/// Which of the two vocabularies a style's text properties take an attribute of the group `Style` from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Fo,
    Style,
}

/// What a list of values ODF 1.4 gives an attribute of the group `Style` of a text's properties is a list of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listed {
    /// `normal`, `bold` and 100 to 900 in steps of 100 (the schema's `fontWeight`).
    Weight,
    /// `normal`, `italic` and `oblique` (`fontStyle`).
    Slant,
    /// `normal` and `small-caps` (`fontVariant`).
    Variant,
}

/// One style's form for a save: the kept children in 1.4's form (`None`: as they are) and the record of what is in another form, beside the style's name (the check that the place the cache
/// holds it at holds the style it was worked out for).
#[derive(Clone, Debug, Default)]
pub(crate) struct Form14 {
    pub name: Option<Arc<str>>,
    pub kept: Option<Passthrough>,
    pub older: Older,
}

/// What the first walk of the kept children finds: the nodes, the names the list styles hold, and how many list styles have none and how many widths are below 0.
struct Survey {
    nodes: usize,
    names: HashSet<String>,
    unnamed: usize,
    negative: usize,
}

/// The vocabulary a namespace URI is, for [`listed`]: `fo` (the standard's and the pre-standard W3C one) and `style`.
pub(crate) fn space_of(uri: &str) -> Option<Space> {
    match uri {
        FO_URI | FO_URI_W3C => Some(Space::Fo),
        STYLE_URI => Some(Space::Style),
        _ => None,
    }
}

/// What the attribute `local` of `space` on a style's **text properties** lists, and the local name of the attribute of DiaCraft's own its exact value rides in: `None` for any other attribute.
pub(crate) fn listed(space: Space, local: &str) -> Option<(Listed, &'static str)> {
    LISTED.iter().find(|(s, l, _, _)| *s == space && *l == local).map(|(_, _, kind, carrier)| (*kind, *carrier))
}

/// Whether `local` is the local name of a carrier of [`listed`]: an attribute of DiaCraft's own that stands for the value of another attribute and is no attribute of the style.
pub(crate) fn is_value_carrier(local: &str) -> bool {
    LISTED.iter().any(|(_, _, _, carrier)| *carrier == local)
}

/// Whether `local` is the local name of a carrier of [`CARRIED_ON_PROPERTIES`]: an attribute of DiaCraft's own that stands in the place of an attribute the schemas have no place for.
pub(crate) fn is_move_carrier(local: &str) -> bool {
    CARRIED_ON_PROPERTIES.iter().any(|(_, _, _, carrier, _)| *carrier == local)
}

/// A text as a finite number, when it is one (a decimal, with a sign or an exponent if it has them).
fn finite(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// The weight of [`WEIGHTS`] nearest to `n`, **on the side of 600 that `n` is on** (R22 reads 100 to 500 as not bold and 600 to 900 as bold, and a weight that is not bold stays so): a tie goes to
/// the lighter weight, so that 250 is 200.
fn nearest_weight(n: f64) -> &'static str {
    let (from, to) = if n < BOLD_FROM { (0, 5) } else { (5, WEIGHTS.len()) };
    let mut best: Option<(&'static str, f64)> = None;
    for (text, weight) in WEIGHTS.iter().skip(from).take(to.saturating_sub(from)) {
        let apart = (n - weight).abs();
        // Strictly nearer: the lighter weight keeps a tie.
        if best.is_none_or(|(_, so_far)| apart < so_far) {
            best = Some((text, apart));
        }
    }
    best.map_or("normal", |(text, _)| text)
}

/// The word of `words` that `text` is, when it differs from it by nothing but white space and letter case.
fn listed_word(text: &str, words: &[&'static str]) -> Option<&'static str> {
    let text = text.trim();
    words.iter().copied().find(|word| text.eq_ignore_ascii_case(word))
}

/// **The value ODF 1.4 lists nearest to `value`** of an attribute of `kind`, or `None` when 1.4 takes `value` as it is. A weight is the nearest of 100 to 900 on the side of 600 it is on (a tie to the
/// lighter: 250 is 200, 650 is 600), `bolder` is `bold` and `lighter` `normal`, and any other text is `normal`; a slant or a variant is the word it differs from by white space or letter case, and
/// any other text is `normal` (the value the cells of a style write when the group has no bit of it).
pub(crate) fn form_14(kind: Listed, value: &str) -> Option<&'static str> {
    const SLANTS: [&str; 3] = ["normal", "italic", "oblique"];
    const VARIANTS: [&str; 2] = ["normal", "small-caps"];
    let taken: &[&str] = match kind {
        Listed::Weight => &["normal", "bold", "100", "200", "300", "400", "500", "600", "700", "800", "900"],
        Listed::Slant => &SLANTS,
        Listed::Variant => &VARIANTS,
    };
    if taken.contains(&value) {
        return None;
    }
    Some(match kind {
        Listed::Weight => match value.trim().to_ascii_lowercase().as_str() {
            "bold" | "bolder" => "bold",
            "normal" | "lighter" => "normal",
            other => finite(other).map_or("normal", nearest_weight),
        },
        Listed::Slant => listed_word(value, &SLANTS).unwrap_or("normal"),
        Listed::Variant => listed_word(value, &VARIANTS).unwrap_or("normal"),
    })
}

/// The value a carrier gives back, **when it is still the one the attribute beside it stands for**: the value the writer wrote for `carried` is `written`, which is the value of the attribute
/// now. `None` for a carrier another program has outdated (it changed the attribute and left the carrier), and for a value 1.4 takes as it is (no carrier is written for one).
pub(crate) fn carried_still<'a>(kind: Listed, carried: &'a str, written: &str) -> Option<&'a str> {
    (form_14(kind, carried) == Some(written)).then_some(carried)
}

/// Whether `uri` is a namespace of the standard's own (ODF 1.4 Part 3's, and the W3C's and Dublin Core's that it takes names of): a schema of ODF says what an attribute of it may be where it
/// stands. Every other namespace is a producer's own, foreign markup that a schema of ODF takes anywhere.
pub(crate) fn is_standards_namespace(uri: &str) -> bool {
    uri.starts_with("urn:oasis:names:tc:opendocument:xmlns:")
        || matches!(
            uri,
            "http://www.w3.org/1999/XSL/Format"
                | "http://www.w3.org/2000/svg"
                | "http://www.w3.org/1999/xlink"
                | DC
                | "http://www.w3.org/1998/Math/MathML"
        )
}

/// **Whether an attribute of a namespace of the standard's other than `fo` and `style` is one the schemas of ODF 1.2 and 1.4 give no place on the properties element `holder` (its local
/// name) of an automatic text or paragraph style**: the schemas of 1.0 and 1.1 take any attribute there, and a file of those versions holds what no later version has (`text:enable-numbering`,
/// or an attribute of a vocabulary that belongs on a graphic's properties). A save that writes a file of 1.2 or later writes none of it as it stands. An attribute of another namespace is
/// foreign markup, and no case of this.
pub(crate) fn refused_on_properties(holder: &str, uri: &str, local: &str) -> bool {
    is_standards_namespace(uri) && !TAKEN_ON_PROPERTIES.iter().any(|(h, u, l)| *h == holder && *u == uri && *l == local)
}

/// The attribute of DiaCraft's own (its local name) that carries the attribute `local` of the namespace `uri` that [`refused_on_properties`] refuses on `holder`, when there is one: the
/// source's form rides there (the style sheets' ride in the document file).
pub(crate) fn carrier_on_properties(holder: &str, uri: &str, local: &str) -> Option<&'static str> {
    CARRIED_ON_PROPERTIES.iter().find(|(h, u, l, _, _)| *h == holder && *u == uri && *l == local).map(|(_, _, _, carrier, _)| *carrier)
}

/// The attribute that the DiaCraft attribute `carrier` on the properties element `holder` carries, as its qualified name and the namespace that name is read in: the form the file
/// was in, which a read gives back.
pub(crate) fn carried_on_properties(holder: &str, carrier: &str) -> Option<(&'static str, &'static str)> {
    CARRIED_ON_PROPERTIES.iter().find(|(h, _, _, c, _)| *h == holder && *c == carrier).map(|(_, uri, _, _, qname)| (*qname, *uri))
}

/// The local name of a name as written.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// Whether the unmapped property `key` (`<element>/<attribute>`) is one ODF 1.4 refuses.
pub(crate) fn refused_property(key: &str) -> bool {
    key.split_once('/').is_some_and(|(element, attribute)| NOT_IN_1_4.iter().any(|(e, a)| local(element) == *e && attribute == *a))
}

/// Whether a length is negative (a leading `-` before a digit or a point).
pub(crate) fn negative(length: &str) -> bool {
    length.trim().strip_prefix('-').is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit() || c == '.'))
}

/// A negative length as 0 in its own unit: `-0.4cm` is `0cm`.
fn zero_of(length: &str) -> String {
    let trimmed = length.trim();
    let unit_at = trimmed.rfind(|c: char| !(c.is_ascii_alphabetic() || c == '%')).map_or(0, |at| at.saturating_add(1));
    format!("0{}", trimmed.get(unit_at..).unwrap_or_default())
}

fn survey(kept: &Passthrough) -> Survey {
    let mut found = Survey { nodes: 0, names: HashSet::new(), unnamed: 0, negative: 0 };
    let mut stack: Vec<&RawNode> = kept.iter().map(|p| &p.node).collect();
    while let Some(node) = stack.pop() {
        found.nodes = found.nodes.saturating_add(1);
        let RawNode::Element(el) = node else { continue };
        match local(&el.name) {
            "list-style" => match el.attrs.get("style:name") {
                Some(name) => {
                    found.names.insert(name.to_owned());
                }
                None => found.unnamed = found.unnamed.saturating_add(1),
            },
            "list-level-properties" if el.attrs.get("text:min-label-width").is_some_and(negative) => {
                found.negative = found.negative.saturating_add(1)
            }
            _ => {}
        }
        stack.extend(el.children.iter());
    }
    found
}

/// The form of one style's ODF data for a save (see the [module documentation](self)): each walk of its kept children is charged to `work` (the first as soon as its size is known, before
/// anything is made of it; the reader bounded the tree), and a style of more than [`MOST_RECORDS`] records is refused in words before the second.
pub(crate) fn of(odf: &OdfStyle, work: &mut WriteWork) -> Result<Form14, WriteError> {
    let mut older = Older::default();
    work.charge_steps(odf.unmapped.len())?;
    older.dropped = odf.unmapped.iter().filter(|(k, _)| refused_property(k)).map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
    let mut found = survey(&odf.kept.kept);
    work.charge_steps(found.nodes)?;
    if older.dropped.len().saturating_add(found.unnamed).saturating_add(found.negative) > MOST_RECORDS {
        return Err(WriteError::Unsupported(WORDS_TOO_MANY));
    }
    let mut kept = None;
    if found.unnamed > 0 || found.negative > 0 {
        // The second walk, which makes the children anew, and the names it may try: each name tried is either given or one the style holds, and none is tried twice.
        work.charge_steps(found.nodes.saturating_add(found.unnamed).saturating_add(found.names.len()))?;
        let mut namer = Namer { taken: &mut found.names, next: 1 };
        let nodes: Vec<Placed> = odf
            .kept
            .kept
            .iter()
            .map(|placed| Placed { after: placed.after, node: node_14(&placed.node, &mut namer, &mut older, None, None) })
            .collect();
        kept = Some(Passthrough::from_nodes(nodes));
    }
    Ok(Form14 { name: odf.name.clone(), kept, older })
}

/// One node in 1.4's form. `list` is the name of the list style it is in and `level` the level of the list level it is in (as written), for a label
/// width brought to 0. The walk goes one call a level deep, as the reader's trees of kept markup are written: the reader bounds their depth.
fn node_14(node: &RawNode, namer: &mut Namer<'_>, older: &mut Older, list: Option<&str>, level: Option<&str>) -> RawNode {
    let RawNode::Element(el) = node else { return node.clone() };
    let mut attrs = el.attrs.clone();
    let mut list_name: Option<String> = list.map(str::to_owned);
    match local(&el.name) {
        "list-style" => {
            let name = match el.attrs.get("style:name") {
                Some(name) => name.to_owned(),
                None => {
                    let made = namer.give();
                    attrs.push("style:name", &made);
                    older.named.push(made.clone());
                    made
                }
            };
            list_name = Some(name);
        }
        "list-level-properties" => {
            if let Some(width) = el.attrs.get("text:min-label-width").filter(|w| negative(w)) {
                older.labels.push((list.unwrap_or_default().to_owned(), level.unwrap_or_default().to_owned(), width.to_owned()));
                attrs = RawAttrs::from_pairs(
                    el.attrs.iter().map(|(k, v)| if k == "text:min-label-width" { (k.to_owned(), zero_of(v)) } else { (k.to_owned(), v.to_owned()) }),
                );
            }
        }
        _ => {}
    }
    let level = el.attrs.get("text:level").or(level);
    let children: Vec<RawNode> = el.children.iter().map(|c| node_14(c, namer, older, list_name.as_deref(), level)).collect();
    RawNode::Element(RawElement { name: el.name.clone(), attrs, children })
}

/// The forms of the style sheets of `doc` for a save, by their places (`None`: in 1.4's form already, or no style of a file), worked out once before the save writes anything and kept in
/// `work` (`WriteWork::odf14`); and whether the save writes some of the drawing in 1.4's form where it holds an earlier version's (`WriteWork::forms_1_4`: these, and a font size of 0
/// on a style or a shape, `write::paragraphs::runs::LEAST_FONT_SIZE`). One walk of the shapes, a step each, until a shape is found.
pub(crate) fn prepare(doc: &Document, work: &mut WriteWork) -> Result<(), WriteError> {
    let mut forms: Vec<Option<Arc<Form14>>> = Vec::with_capacity(doc.styles.len());
    let mut any = false;
    for (at, style) in doc.styles.iter().enumerate() {
        work.charge_steps(1)?;
        let form = match style.ext.get() {
            Some(data) if at > 0 => Some(of(&data.odf, work)?).filter(|f| !f.older.is_empty()).map(Arc::new),
            _ => None,
        };
        any |= form.is_some() || crate::write::paragraphs::runs::holds_zero_size(&style.sheet);
        forms.push(form);
    }
    let mut stack: Vec<&diacraft_doc::ShapeList> = doc.pages.iter().map(|page| &page.shapes).collect();
    while !any && let Some(list) = stack.pop() {
        for shape in list.iter() {
            work.charge_steps(1)?;
            if crate::write::paragraphs::runs::holds_zero_size(&shape.sheet) {
                any = true;
                break;
            }
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    work.odf14 = Arc::new(forms);
    work.forms_1_4 = any;
    Ok(())
}

/// The form [`prepare`] worked out for the style at `at` of a save, when the style there is the one it was worked out for (the model a save splices is the drawing with the data of the other
/// format taken out, its styles at the same places).
pub(crate) fn cached(work: &WriteWork, at: usize, odf: &OdfStyle) -> Option<Arc<Form14>> {
    work.odf14.get(at).cloned().flatten().filter(|form| form.name == odf.name)
}

/// The style's ODF data as a read of the file written gives it, put back in the source's form from what the document file carried (`index`): the unmapped properties left out, a list
/// style's name taken out again, a label width given back. What no longer fits (another program renamed the list style, or changed the width) is left as the file has it. `take` is the
/// reader's charge: the unmapped properties are counted before they are looked through and each one put back before it is kept, and the kept children's nodes before the walk that makes them
/// anew, which is made only when a list style of them is one a record names (the walk that finds it is of a tree whose nodes the reader charged when it kept them).
pub(crate) fn restore<E>(odf: &mut OdfStyle, index: &Index, mut take: impl FnMut(usize) -> Result<(), E>) -> Result<(), E> {
    if !index.dropped.is_empty() {
        take(odf.unmapped.len())?;
        let missing: Vec<(String, String)> = {
            let held: HashSet<&str> = odf.unmapped.iter().map(|(k, _)| k).collect();
            index.dropped.iter().filter(|(k, _)| !held.contains(k.as_str())).cloned().collect()
        };
        take(missing.len())?;
        for (key, value) in &missing {
            odf.unmapped.push(key, value);
        }
    }
    if index.named.is_empty() && index.labels.is_empty() {
        return Ok(());
    }
    let mut nodes = 0usize;
    let mut matched = false;
    let mut stack: Vec<&RawNode> = odf.kept.kept.iter().map(|p| &p.node).collect();
    while let Some(node) = stack.pop() {
        nodes = nodes.saturating_add(1);
        if let RawNode::Element(el) = node {
            matched |= local(&el.name) == "list-style" && el.attrs.get("style:name").is_some_and(|n| index.lists.contains(n));
            stack.extend(el.children.iter());
        }
    }
    if !matched {
        return Ok(());
    }
    take(nodes)?;
    let rebuilt: Vec<Placed> = odf.kept.kept.iter().map(|p| Placed { after: p.after, node: restore_node(&p.node, index, None, None) }).collect();
    odf.kept.kept = Passthrough::from_nodes(rebuilt);
    Ok(())
}

fn restore_node(node: &RawNode, index: &Index, list: Option<&str>, level: Option<&str>) -> RawNode {
    let RawNode::Element(el) = node else { return node.clone() };
    let mut attrs = el.attrs.clone();
    let mut list_name = list.map(str::to_owned);
    match local(&el.name) {
        "list-style" => {
            let name = el.attrs.get("style:name").map(str::to_owned);
            if let Some(n) = name.as_deref().filter(|n| index.named.contains(*n)) {
                attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(k, v)| !(*k == "style:name" && *v == n)));
            }
            list_name = name;
        }
        "list-level-properties" => {
            let at_zero = el.attrs.get("text:min-label-width").is_some_and(|w| w.trim().starts_with('0'));
            let key = (list.unwrap_or_default().to_owned(), level.unwrap_or_default().to_owned());
            if at_zero && let Some(width) = index.labels.get(&key) {
                attrs = RawAttrs::from_pairs(
                    el.attrs
                        .iter()
                        .map(|(k, v)| if k == "text:min-label-width" { (k.to_owned(), width.clone()) } else { (k.to_owned(), v.to_owned()) }),
                );
            }
        }
        _ => {}
    }
    let level = el.attrs.get("text:level").or(level);
    let children: Vec<RawNode> = el.children.iter().map(|c| restore_node(c, index, list_name.as_deref(), level)).collect();
    RawNode::Element(RawElement { name: el.name.clone(), attrs, children })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/odf14/tests.rs"]
mod tests;
