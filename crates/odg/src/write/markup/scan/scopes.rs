//! The namespace declarations of a part, as the shapes see them ([`Scopes`]).

use crate::read::values::names::Ns;
use crate::write::markup::scan::HolderNames;
use crate::write::markup::scan::ODF_NAMESPACES;
use crate::write::markup::scan::odf_kind;
use crate::write::markup::scan::starved;
use crate::write::{WriteError, WriteWork};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What the start tag of a shape element sees of the namespace declarations in force on it, as far as an edit of the tag can ask: the namespace
/// each prefix of its attribute names stands for, and the least prefix in force bound to ODF's own `drawing` and `svg` namespaces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Snapshot {
    /// The namespace each prefix stands for, and whether its URI is one of the two W3C ones the reader folds into ODF's:
    /// two attributes in the same folded namespace are one name only when they are in the same URI.
    pub(super) prefixes: BTreeMap<String, (Ns, bool)>,
    /// The least prefix in force bound to each of ODF's own namespaces, by [`odf_kind`]: `draw`, `svg`, `fo`, `style`, `text`, DiaCraft's, `dr3d`.
    pub(super) odf: [Option<String>; ODF_NAMESPACES],
}

/// The namespace declarations of a part, as the shapes see them. A shape's scope is the number of the snapshot the scan took of it; the scan takes
/// one for each shape whose declarations differ from the last shape's, and a part whose shapes see the same ones holds a single snapshot. The
/// declarations are not kept as a chain a lookup walks: a shape that declares a prefix of its own would walk the whole chain behind it, and a part of
/// many such shapes would be quadratic in them. The scan holds the bindings in force (a stack for each prefix, and the least prefixes bound to ODF's
/// namespaces in a set) and gives each shape a snapshot of what its start tag can ask of them, shared by every shape that sees the same, so that a
/// lookup is a read.
#[derive(Default)]
pub(crate) struct Scopes {
    pub(super) snapshots: Vec<Snapshot>,
    by_value: HashMap<Snapshot, u32>,
    /// Every prefix any element of the part declares, in scope or not.
    pub(super) declared: HashSet<String>,
    /// The fresh prefix chosen for a base (`fresh_prefix`).
    fresh: HashMap<String, String>,
    /// The bindings in force on the element that holds the pages, the first `office:drawing` of `content.xml` or `office:master-styles` of `styles.xml`, by prefix (`""` the default
    /// namespace), when the part has one and the scan is the model path's: the namespaces a shape's kept markup was read in, as far as the model knows them ([`super::super::kept`]).
    pub(super) holder: Option<HashMap<String, String>>,
    /// The least prefixes the element that holds the pages sees bound to ODF's office namespace, to Dublin Core's and to ODF's meta namespace: what an annotation is
    /// written under without a declaration of its own.
    pub(super) names: Option<HolderNames>,
}

impl Scopes {
    /// The prefixes `office`, `dc` and `meta` are bound under where the pages are, when the part has such an element.
    pub(crate) fn holder_names(&self) -> Option<&HolderNames> {
        self.names.as_ref()
    }

    /// Whether any element of the part declares `prefix`, in scope or not.
    pub(crate) fn is_declared(&self, prefix: &str) -> bool {
        self.declared.contains(prefix)
    }

    /// The namespace `prefix` names in `scope`: `""` is the default namespace; the prefix `xml` is the XML namespace; a prefix the tag of the
    /// scope does not use is no namespace. One look in a map of the tag's own prefixes, charged as a step.
    pub(crate) fn ns_of_prefix(&mut self, scope: u32, prefix: &str, work: &mut WriteWork) -> Ns {
        self.ns_of_prefix_exact(scope, prefix, work).0
    }

    /// [`Scopes::ns_of_prefix`], and whether the prefix is bound to one of the W3C URIs the reader reads as ODF's: the
    /// namespace and that flag together say the URI. A tag may hold `svg:x` and a prefix bound to the W3C's SVG namespace with an `x`
    /// of its own, which are two names though the reader folds them.
    pub(crate) fn ns_of_prefix_exact(&mut self, scope: u32, prefix: &str, work: &mut WriteWork) -> (Ns, bool) {
        if prefix == "xml" {
            return (Ns::Xml, false);
        }
        if !work.step() {
            return (Ns::None, false);
        }
        self.snapshots.get(scope as usize).and_then(|s| s.prefixes.get(prefix)).copied().unwrap_or((Ns::None, false))
    }

    /// The namespace `prefix` stands for on the element that holds the pages (`""` the default namespace, which is the empty name where nothing declares one; `xml` the XML
    /// namespace): `None` for a prefix bound there to nothing, and for any prefix when the part has no such element. **Only the bindings in force on that element count**, never a
    /// declaration another element of the part makes (a sibling's kept element that declares a prefix binds nothing where a shape is written, and the scan
    /// answered once for any declaration in the part).
    pub(crate) fn holder_binding(&self, prefix: &str) -> Option<&str> {
        if prefix == "xml" {
            return Some(super::super::kept::XML_URI);
        }
        let holder = self.holder.as_ref()?;
        match holder.get(prefix).map(String::as_str) {
            Some(uri) if !uri.is_empty() || prefix.is_empty() => Some(uri),
            Some(_) => None,
            None if prefix.is_empty() => Some(""),
            None => None,
        }
    }

    /// The prefix, bound in `scope` to the ODF namespace `uri` and not hidden by another binding, to write an attribute of that namespace
    /// under: the least of them, so that the same input gives the same bytes; `None` when none is. The prefix of a binding to any other URI
    /// is never taken, though the reader reads the W3C XSL-FO and SVG URIs as ODF's: what the file binds there it keeps, and
    /// an attribute the writer adds is written in ODF's own namespace under a prefix of its own ([`Scopes::fresh_prefix`]). The scan found
    /// the answer as it passed the tag, from the bindings it held then, so a lookup is a read and never a walk.
    pub(crate) fn prefix_for(&mut self, scope: u32, uri: &str, work: &mut WriteWork) -> Option<String> {
        if !work.step() {
            return None;
        }
        let snapshot = self.snapshots.get(scope as usize)?;
        snapshot.odf.get(odf_kind(uri)?).cloned().flatten()
    }

    /// A prefix starting with `base` and ending in a number that no element of the part declares: `svg1`, or the next number up when that is
    /// declared. It is free wherever it is written, since nothing binds it anywhere in the part, and it is the same for every tag of the part,
    /// so it is looked for once (each candidate a step) however many tags ask.
    pub(crate) fn fresh_prefix(&mut self, base: &str, work: &mut WriteWork) -> String {
        if let Some(chosen) = self.fresh.get(base) {
            return chosen.clone();
        }
        // The extension's own prefix is written as it is when the part declares no prefix of that name (a file DiaCraft wrote declares it at its root,
        // and an attribute then takes the prefix the place binds, [`Scopes::prefix_for`]).
        if base == crate::ext::names::PREFIX && !self.declared.contains(base) {
            self.fresh.insert(base.to_owned(), base.to_owned());
            return base.to_owned();
        }
        let mut n = 1usize;
        let chosen = loop {
            if !work.step() {
                return format!("{base}1");
            }
            let candidate = format!("{base}{n}");
            if !self.declared.contains(&candidate) {
                break candidate;
            }
            n += 1;
        };
        self.fresh.insert(base.to_owned(), chosen.clone());
        chosen
    }

    /// The scope of a tag whose attribute names use these prefixes (as places in `bytes`, each with the namespace it stands for) and that sees these
    /// least prefixes bound to ODF's namespaces: the last snapshot's when it answers the same, else one found among those taken, else a new one.
    pub(super) fn scope_of(
        &mut self,
        last: Option<u32>,
        bytes: &[u8],
        used: &[((usize, usize), Ns, bool)],
        odf: &[Option<&str>; ODF_NAMESPACES],
    ) -> Result<u32, WriteError> {
        let text = |r: &(usize, usize)| bytes.get(r.0..r.1).and_then(|b| std::str::from_utf8(b).ok());
        let answers = |s: &Snapshot| {
            s.odf.iter().zip(odf.iter()).all(|(a, b)| a.as_deref() == *b)
                && used.iter().all(|(r, ns, w3c)| text(r).is_some_and(|p| s.prefixes.get(p) == Some(&(*ns, *w3c))))
        };
        if let Some(at) = last.filter(|at| self.snapshots.get(*at as usize).is_some_and(answers)) {
            return Ok(at);
        }
        let snapshot = Snapshot {
            prefixes: used.iter().filter_map(|(r, ns, w3c)| text(r).map(|p| (p.to_owned(), (*ns, *w3c)))).collect(),
            odf: odf.map(|p| p.map(str::to_owned)),
        };
        if let Some(at) = self.by_value.get(&snapshot) {
            return Ok(*at);
        }
        let at = u32::try_from(self.snapshots.len()).unwrap_or(u32::MAX);
        let what = "memory for the namespace scopes of a part";
        self.by_value.try_reserve(1).map_err(|_| starved(what, self.snapshots.len()))?;
        self.snapshots.try_reserve(1).map_err(|_| starved(what, self.snapshots.len()))?;
        self.by_value.insert(snapshot.clone(), at);
        self.snapshots.push(snapshot);
        Ok(at)
    }
}
