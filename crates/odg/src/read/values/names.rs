//! Names by namespace, as the reader walks a tree: each element's and attribute's prefix resolved to the vocabulary it is bound to, as XML Namespaces
//! 1.0 does (a prefix is bound by the nearest `xmlns:p` on the element or above it, an unprefixed element by the nearest `xmlns`, and an unprefixed
//! attribute is in no namespace). ODF names are matched by namespace and never by prefix, and the pre-standard W3C URIs that
//! OpenOffice.org-line files bind `fo` and `svg` to are read as ODF's own.
//!
//! The bindings are a stack the reader pushes on entering an element ([`Names::enter`]) and pops on leaving it ([`Names::leave`]): one map of each
//! prefix to its stack of bindings, so that a lookup is one hash probe however deep the element is. [`Names::attrs`] walks an element's attributes
//! once, and a lookup in what it gives is a scan of a short list, or one hash probe past [`MAP_FROM`] attributes, so an element of a million
//! attributes costs a million steps, not a million for each property the reader asks for.
mod attrs;

use std::borrow::Cow;
use std::collections::HashMap;

pub(crate) use attrs::Attrs;
use diacraft_container::xml::El;

/// The URI of LibreOffice's pre-standard office namespace ([`Ns::Officeooo`]).
pub(crate) const OFFICEOOO_URI: &str = "http://openoffice.org/2009/office";

/// The namespace of LibreOffice's extension (`loext`), in which LibreOffice writes a gradient's stops (`loext:gradient-stop`) and a shadow's blur. The reader reads it as
/// [`Ns::Other`], and tells it by [`Names::uri_of`] where it reads one of its names.
pub(crate) const LOEXT_URI: &str = "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0";

/// Elements past this many attributes are looked in through a map.
const MAP_FROM: usize = 16;

/// The vocabularies the reader reads, by namespace URI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Ns {
    Office,
    Style,
    Text,
    Draw,
    Fo,
    Svg,
    Xlink,
    Meta,
    /// Dublin Core, `http://purl.org/dc/elements/1.1/`: the elements of `meta.xml` that both formats say (`dc:title`, `dc:date`).
    Dc,
    Config,
    Table,
    Dr3d,
    /// The prefix `xml`, bound without a declaration (XML Namespaces 1.0, section 3).
    Xml,
    /// DiaCraft's own extension, `urn:app.diacraft:extension`.
    Diacraft,
    /// LibreOffice's pre-standard office namespace, `http://openoffice.org/2009/office`: a drawing it saves holds a page's comments as `officeooo:annotation`.
    Officeooo,
    /// A namespace the reader does not read: a producer's extension, or anything else.
    Other,
    /// No namespace: an unprefixed attribute, or an element under no default namespace, or a prefix bound to nothing.
    None,
}

/// The bindings in scope, as a stack the walk pushes and pops.
#[derive(Default)]
pub(crate) struct Names<'t> {
    /// Each prefix's bindings, innermost last: the vocabulary and the URI as written (the URI tells a producer's extension the reader reads one element of, LibreOffice's
    /// `loext:gradient-stop`, from any other name of [`Ns::Other`]), and the place of the declaration among the ones made (its number in [`Names::declared`] when it was made).
    bound: HashMap<&'t str, Vec<(Ns, &'t str, usize)>>,
    declared: Vec<&'t str>,
    /// How many declarations were made when the model's own were all made (the root's, and the containers' down to the one that holds the pages: [`Names::hold`]): a binding made
    /// after that is **local**, one the model does not hold, and markup kept whole that uses it must carry the declaration itself ([`Names::local_binding`]). `None` before the pages.
    floor: Option<usize>,
}

/// One attribute, resolved.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Attr<'t> {
    pub ns: Ns,
    pub local: &'t str,
    /// The name as written, prefix and all.
    pub name: &'t str,
    pub value: &'t str,
}

impl<'t> Names<'t> {
    /// Declares the bindings `el` makes: what [`Names::leave`] is given to undo them.
    pub(crate) fn enter(&mut self, el: &'t El) -> usize {
        let mut pushed = 0;
        for (key, value) in &el.attrs {
            let prefix = if key == "xmlns" {
                ""
            } else if let Some(prefix) = key.strip_prefix("xmlns:") {
                prefix
            } else {
                continue;
            };
            self.bound.entry(prefix).or_default().push((ns_of_uri(value), value.as_str(), self.declared.len()));
            self.declared.push(prefix);
            pushed += 1;
        }
        pushed
    }

    /// Undoes the last `count` declarations.
    pub(crate) fn leave(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(prefix) = self.declared.pop()
                && let Some(stack) = self.bound.get_mut(prefix)
            {
                stack.pop();
            }
        }
    }

    /// The vocabulary `prefix` is bound to here.
    fn prefix(&self, prefix: &str) -> Ns {
        if prefix == "xml" {
            return Ns::Xml;
        }
        self.bound.get(prefix).and_then(|stack| stack.last()).map_or(Ns::None, |(ns, _, _)| *ns)
    }

    /// The URI the prefix of `name` (an element's or an attribute's name as written) is bound to here: `None` for a name with no prefix, and for a prefix bound to nothing.
    pub(crate) fn uri_of(&self, name: &str) -> Option<&'t str> {
        let (prefix, _) = name.split_once(':')?;
        self.uri_of_prefix(prefix)
    }

    /// The URI `prefix` is bound to here: `None` for a prefix bound to nothing.
    pub(crate) fn uri_of_prefix(&self, prefix: &str) -> Option<&'t str> {
        self.bound.get(prefix).and_then(|stack| stack.last()).map(|(_, uri, _)| *uri)
    }

    /// Says that the declarations made so far are the model's own (a package: the root of the part and the containers down to the one that holds the pages, whose attributes the model
    /// holds as the roots; a flat drawing: its one root): from here on a binding is local. Only the first call counts, so that a flat drawing, which holds the root alone, is not made
    /// to hold the containers below it too.
    /// Gives whether this call did it, which is the one that may [`Names::release`].
    pub(crate) fn hold(&mut self) -> bool {
        let first = self.floor.is_none();
        self.floor.get_or_insert(self.declared.len());
        first
    }

    /// Ends [`Names::hold`]: nothing is local any more.
    pub(crate) fn release(&mut self) {
        self.floor = None;
    }

    /// Whether any binding made after [`Names::hold`] is in force here: the quick answer that no markup read here needs a declaration of its own.
    pub(crate) fn has_locals(&self) -> bool {
        self.floor.is_some_and(|floor| self.declared.len() > floor)
    }

    /// The name of the attribute `a` under the prefix the writer binds its namespace to (`draw`, `svg`, `text`, `dr3d`), whatever prefix the file bound: **what is kept of a shape or a page
    /// is written back and looked up by these names**. It stays as written for any other namespace, and where the file binds the usual prefix to something else.
    pub(crate) fn usual_name<'a>(&self, a: &Attr<'a>) -> Cow<'a, str> {
        let usual = match a.ns {
            Ns::Draw => "draw",
            Ns::Svg => "svg",
            Ns::Text => "text",
            Ns::Dr3d => "dr3d",
            _ => return Cow::Borrowed(a.name),
        };
        match a.name.split_once(':') {
            Some((written, _)) if written != usual && [Ns::None, a.ns].contains(&self.prefix(usual)) => Cow::Owned(format!("{usual}:{}", a.local)),
            _ => Cow::Borrowed(a.name),
        }
    }

    /// The namespace `prefix` (`""` the default namespace) stands for by **a declaration the model does not hold**, when that is not the one the model's own declarations bind it to:
    /// markup kept whole that uses the prefix without declaring it must declare it itself, or it is written where the prefix means another namespace, or none. `None` for a
    /// prefix the model's declarations bind (as it was read), for one nothing binds, and for a local declaration that binds what the model's do.
    pub(crate) fn local_binding(&self, prefix: &str) -> Option<&'t str> {
        self.binding_since(prefix, self.floor?)
    }

    /// The declaration depth at the current element.
    pub(in crate::read) fn depth(&self) -> usize {
        self.declared.len()
    }

    /// Bind a fragment inside this child relative to its enclosing element, which is kept separately.
    pub(in crate::read) fn with_child_locals<T>(&mut self, child: &'t El, visit: impl FnOnce(&Self) -> T) -> T {
        let previous = self.floor.replace(self.declared.len());
        let mark = self.enter(child);
        let result = visit(self);
        self.leave(mark);
        self.floor = previous;
        result
    }

    /// The binding of a prefix when it differs from its binding at `floor`.
    pub(in crate::read) fn binding_since(&self, prefix: &str, floor: usize) -> Option<&'t str> {
        let stack = self.bound.get(prefix)?;
        let (_, uri, serial) = stack.last()?;
        if *serial < floor {
            return None;
        }
        let held = stack.iter().rev().find(|(_, _, serial)| *serial < floor).map(|(_, uri, _)| *uri);
        (held != Some(*uri)).then_some(*uri)
    }

    /// The vocabulary and local name of an element here.
    pub(crate) fn element<'n>(&self, el: &'n El) -> (Ns, &'n str) {
        match el.name.split_once(':') {
            Some((prefix, local)) => (self.prefix(prefix), local),
            None => (self.prefix(""), el.name.as_str()),
        }
    }

    /// Whether `el` is `local` in `ns` here.
    pub(crate) fn is(&self, el: &El, ns: Ns, local: &str) -> bool {
        self.element(el) == (ns, local)
    }

    /// The attributes of `el`, namespace declarations left out, resolved here.
    pub(crate) fn attrs(&self, el: &'t El) -> Attrs<'t> {
        let mut items = Vec::with_capacity(el.attrs.len());
        for (key, value) in &el.attrs {
            if key == "xmlns" || key.starts_with("xmlns:") {
                continue;
            }
            let (ns, local) = match key.split_once(':') {
                Some((prefix, local)) => (self.prefix(prefix), local),
                None => (Ns::None, key.as_str()),
            };
            items.push(Attr { ns, local, name: key.as_str(), value: value.as_str() });
        }
        let map = (items.len() > MAP_FROM).then(|| {
            let mut map = HashMap::with_capacity(items.len());
            for (at, a) in items.iter().enumerate() {
                map.entry((a.ns, a.local)).or_insert(at);
            }
            map
        });
        let used = vec![false; items.len()];
        Attrs { items, used, map }
    }
}

/// The vocabulary a namespace URI names, for the vocabularies the reader matches: ODF 1.4 Part 3's (§1.5, Tables 1 to 4), XLink's and
/// DiaCraft's. Any other URI, the empty one that unbinds a prefix included, is one the reader reads nothing in.
pub(crate) fn ns_of_uri(uri: &str) -> Ns {
    const ODF: &str = "urn:oasis:names:tc:opendocument:xmlns:";
    if let Some(rest) = uri.strip_prefix(ODF) {
        return match rest {
            "office:1.0" => Ns::Office,
            "style:1.0" => Ns::Style,
            "text:1.0" => Ns::Text,
            "drawing:1.0" => Ns::Draw,
            "xsl-fo-compatible:1.0" => Ns::Fo,
            "svg-compatible:1.0" => Ns::Svg,
            "meta:1.0" => Ns::Meta,
            "config:1.0" => Ns::Config,
            "table:1.0" => Ns::Table,
            "dr3d:1.0" => Ns::Dr3d,
            _ => Ns::Other,
        };
    }
    match uri {
        "http://www.w3.org/1999/xlink" => Ns::Xlink,
        crate::ns::DC => Ns::Dc,
        OFFICEOOO_URI => Ns::Officeooo,
        // The pre-standard URIs (module documentation).
        "http://www.w3.org/1999/XSL/Format" => Ns::Fo,
        "http://www.w3.org/2000/svg" => Ns::Svg,
        diacraft_doc::DIACRAFT_URN => Ns::Diacraft,
        _ => Ns::Other,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/values/names/tests.rs"]
mod tests;
