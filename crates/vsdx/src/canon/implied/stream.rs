//! A content types stream as a tree, with its rows found the way OPC's reader finds them: the first row of a key wins.

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::xml::{El, Node, XmlLimits, parse_counted, to_bytes};
use diacraft_opc::Package;
use diacraft_opc::name::{fold, is_rels_part, lenient_decode};

use crate::parts::props::{CT_APP, CT_CORE, CT_CUSTOM};
use crate::report::Variant;

use super::{Adjusted, OD, PK, count};

/// The relationships media type: what the `Default` for `rels` gives (ECMA-376 Part 2, 10.1.2.2).
const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";

/// A content types stream as a tree, with its rows found the way OPC's reader finds them: the first row of a key wins.
struct Stream {
    root: El,
    rows: Vec<TypeRow>,
    defaults: HashMap<String, usize>,
    overrides: HashMap<String, usize>,
}

/// A row of a content types stream that gives a type: its place among the children of the root, what it names, and the type.
struct TypeRow {
    child: usize,
    is_default: bool,
    /// The extension as OPC's reader folds it (lower case), or the part name as it folds it.
    key: String,
    content_type: String,
}

/// What a row gives the parts both packages hold: how many it gives a type to, and how many of them are no difference by the rules above.
#[derive(Clone, Copy, Default)]
struct Serves {
    pub(super) parts: u32,
    explained: u32,
}

impl Stream {
    fn read(package: &Package, limits: &XmlLimits, work: &mut Work) -> Option<Stream> {
        let root = parse_counted(package.content_types_bytes(), limits, work).ok()?;
        if !root.is("Types") {
            return None;
        }
        let (mut rows, mut defaults, mut overrides) = (Vec::new(), HashMap::new(), HashMap::new());
        for (child, node) in root.children.iter().enumerate() {
            let Node::El(row) = node else { continue };
            let is_default = row.is("Default");
            if !is_default && !row.is("Override") {
                continue;
            }
            let (key_attr, map) = if is_default { ("Extension", &mut defaults) } else { ("PartName", &mut overrides) };
            let (Some(key), Some(content_type)) = (row.attr(key_attr), row.attr("ContentType")) else { continue };
            let key = if is_default { key.to_ascii_lowercase() } else { fold(&lenient_decode(key)) };
            map.entry(key.clone()).or_insert(rows.len());
            rows.push(TypeRow { child, is_default, key, content_type: content_type.to_owned() });
        }
        count(work, rows.len());
        Some(Stream { root, rows, defaults, overrides })
    }

    /// The row that gives the part its type, as OPC's lookup finds it.
    fn serving(&self, part: &str) -> Option<usize> {
        let key = fold(part);
        if let Some(&row) = self.overrides.get(&key) {
            return Some(row);
        }
        let (_, extension) = key.rsplit('/').next()?.rsplit_once('.')?;
        self.defaults.get(extension).copied()
    }
}

/// The type of its kind that a package relationship gives a part, for each part that one reaches: `None` for a part two relationships give two kinds.
fn property_kinds(packages: [&Package; 2]) -> HashMap<String, Option<&'static str>> {
    let mut kinds: HashMap<String, Option<&'static str>> = HashMap::new();
    let by_type =
        [(format!("{OD}extended-properties"), CT_APP), (format!("{OD}custom-properties"), CT_CUSTOM), (format!("{PK}core-properties"), CT_CORE)];
    for package in packages {
        let Ok(rels) = package.rels("/") else { continue };
        for rel in &rels.items {
            let Some(&(_, own)) = by_type.iter().find(|(ty, _)| *ty == rel.ty) else { continue };
            let Some(target) = rel.target.as_deref() else { continue };
            kinds.entry(fold(target)).and_modify(|k| *k = k.filter(|k| *k == own)).or_insert(Some(own));
        }
    }
    kinds
}

pub(super) fn content_types(a: &Package, b: &Package, limits: &XmlLimits, work: &mut Work, out: &mut (Adjusted, Adjusted)) {
    if a.content_types_bytes() == b.content_types_bytes() {
        return;
    }
    let (Some(mut sa), Some(mut sb)) = (Stream::read(a, limits, work), Stream::read(b, limits, work)) else { return };
    let theirs: HashMap<String, &str> = b.parts().map(|name| (fold(name), name)).collect();
    let kinds = property_kinds([a, b]);
    let mut serves = (vec![Serves::default(); sa.rows.len()], vec![Serves::default(); sb.rows.len()]);
    // The value of a row that is set to the other's: the property parts typed as the drawing.
    let mut set: (HashMap<usize, &'static str>, HashMap<usize, &'static str>) = (HashMap::new(), HashMap::new());
    for name_a in a.parts() {
        let key = fold(name_a);
        let Some(&name_b) = theirs.get(&key) else { continue };
        count(work, 1);
        let (ra, rb) = (sa.serving(name_a), sb.serving(name_b));
        let (ta, tb) =
            (ra.and_then(|r| sa.rows.get(r)).map(|r| r.content_type.as_str()), rb.and_then(|r| sb.rows.get(r)).map(|r| r.content_type.as_str()));
        // A row that the package's own lookup does not read this way is not read at all: the part is compared as it is.
        if a.content_type(name_a) != ta || b.content_type(name_b) != tb {
            continue;
        }
        if let Some(r) = ra.and_then(|r| serves.0.get_mut(r)) {
            r.parts += 1;
        }
        if let Some(r) = rb.and_then(|r| serves.1.get_mut(r)) {
            r.parts += 1;
        }
        let explain = |side: &mut [Serves], row: Option<usize>| {
            if let Some(r) = row.and_then(|r| side.get_mut(r)) {
                r.explained += 1;
            }
        };
        match (ta, tb) {
            // A part that has a type in one package and none in the other: the type is given.
            (Some(_), None) => explain(&mut serves.0, ra),
            (None, Some(_)) => explain(&mut serves.1, rb),
            (Some(x), Some(y)) if x == y => {
                // The relationships type by an `Override` in one package and by the `Default` in the other.
                let (kind_a, kind_b) = (ra.and_then(|r| sa.rows.get(r)).map(|r| r.is_default), rb.and_then(|r| sb.rows.get(r)).map(|r| r.is_default));
                if x == CT_RELS && kind_a != kind_b && is_rels_part(name_a) {
                    explain(&mut serves.0, ra);
                    explain(&mut serves.1, rb);
                }
            }
            (Some(x), Some(y)) => {
                // A property part typed as the drawing in one package and as its kind in the other, both by an `Override` of the part.
                let overridden = |s: &Stream, r: usize| s.rows.get(r).is_some_and(|r| !r.is_default);
                if let (Some(own), Some(ra), Some(rb)) = (kinds.get(&key).copied().flatten(), ra, rb)
                    && overridden(&sa, ra)
                    && overridden(&sb, rb)
                {
                    if Variant::from_content_type(x).is_some() && y == own {
                        set.0.insert(ra, own);
                    } else if Variant::from_content_type(y).is_some() && x == own {
                        set.1.insert(rb, own);
                    }
                }
            }
            (None, None) => {}
        }
    }
    out.0.content_types = taken_out(&mut sa, &serves.0, &set.0, &sb, work);
    out.1.content_types = taken_out(&mut sb, &serves.1, &set.1, &sa, work);
}

/// The stream with what is explained taken out, and the values set, or `None` when nothing is: an `Override` whose part is explained, and a `Default` that the other
/// stream has none of the extension for and that gives a type to parts that are all explained (and at least one).
fn taken_out(stream: &mut Stream, serves: &[Serves], set: &HashMap<usize, &'static str>, other: &Stream, work: &mut Work) -> Option<Vec<u8>> {
    let mut gone: HashSet<usize> = HashSet::new();
    for (at, row) in stream.rows.iter().enumerate() {
        let served = serves.get(at).copied().unwrap_or_default();
        let explained = served.parts > 0 && served.explained == served.parts;
        if explained && (!row.is_default || !other.defaults.contains_key(&row.key)) {
            gone.insert(row.child);
        }
    }
    if gone.is_empty() && set.is_empty() {
        return None;
    }
    for (&at, own) in set {
        let Some(row) = stream.rows.get(at) else { continue };
        let Some(Node::El(el)) = stream.root.children.get_mut(row.child) else { continue };
        if let Some((_, value)) = el.attrs.iter_mut().find(|(k, _)| k == "ContentType") {
            *value = (*own).to_owned();
        }
    }
    let mut index = 0usize;
    stream.root.children.retain(|_| {
        index += 1;
        !gone.contains(&(index - 1))
    });
    count(work, index);
    to_bytes(&stream.root, &[], &[], false).ok()
}
