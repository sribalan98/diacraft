//! The XML of an SVG: the tree of the container's bounded XML reader (which refuses a document type with declarations, expands no entity of the
//! file's own and fetches nothing), and which of its names are the SVG language's.

use diacraft_container::xml::{El, Node, ParseOptions, parse_with_options};
use diacraft_container::{Work, XmlLimits};

use super::error::ReadError;
use super::limits::Limits;

/// The SVG namespace.
const SVG_NS: &str = "http://www.w3.org/2000/svg";
/// The XLink namespace, of the old `href`.
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";
/// The most namespace declarations in force round one element: a look-up walks them.
const MOST_DECLARATIONS: usize = 256;

/// Each declaration's prefix, address and the one in force before it; the default namespace has an empty prefix. The declarations in force are
/// the chain from `head`, so that those around another element can be put in force again.
struct Declared<'t> {
    prefix: &'t str,
    uri: &'t str,
    before: Option<usize>,
    /// How many are in force with this one: the count of the one before it, plus one.
    count: usize,
}

/// The namespaces declared around the element being read.
#[derive(Default)]
pub(super) struct Scope<'t> {
    declared: Vec<Declared<'t>>,
    head: Option<usize>,
}

/// Where a [`Scope`] stood, to go back to.
#[derive(Clone, Copy)]
pub(super) struct Mark {
    len: usize,
    head: Option<usize>,
}

impl<'t> Scope<'t> {
    fn mark(&self) -> Mark {
        Mark { len: self.declared.len(), head: self.head }
    }

    /// Takes in what `el` declares, and gives the mark to leave to.
    pub(super) fn declare(&mut self, el: &'t El) -> Result<Mark, ReadError> {
        let mark = self.mark();
        for (name, value) in &el.attrs {
            let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                let count = self.head.and_then(|i| self.declared.get(i)).map_or(1, |entry| entry.count.saturating_add(1));
                if count > MOST_DECLARATIONS {
                    return Err(ReadError::TooLarge { what: "namespaces round one element", limit: MOST_DECLARATIONS as u64 });
                }
                let before = self.head;
                let index = self.declared.len();
                self.declared.push(Declared { prefix, uri: value.as_str(), before, count });
                self.head = Some(index);
            }
        }
        Ok(mark)
    }

    /// Forgets the declarations made since `mark`.
    pub(super) fn leave(&mut self, mark: Mark) {
        self.declared.truncate(mark.len);
        self.head = mark.head;
    }

    /// Takes the declarations made since `mark` out of force and keeps them, for [`Self::enter`] to put them in force again.
    pub(super) fn keep(&mut self, mark: Mark) {
        self.head = mark.head;
    }

    /// The declarations in force here.
    pub(super) fn here(&self) -> Option<usize> {
        self.head
    }

    /// Puts in force the declarations that were at `place`, until [`Self::leave`] takes the mark this gives.
    pub(super) fn enter(&mut self, place: Option<usize>) -> Mark {
        let mark = self.mark();
        self.head = place;
        mark
    }

    fn resolve(&self, prefix: &str) -> Option<&'t str> {
        let mut at = self.head;
        while let Some(entry) = at.and_then(|i| self.declared.get(i)) {
            if entry.prefix == prefix {
                return Some(entry.uri);
            }
            at = entry.before;
        }
        None
    }

    /// The default namespace declared round everything, the outermost, if there is one.
    fn outermost_default(&self) -> Option<&'t str> {
        let (mut at, mut found) = (self.head, None);
        while let Some(entry) = at.and_then(|i| self.declared.get(i)) {
            if entry.prefix.is_empty() {
                found = Some(entry.uri);
            }
            at = entry.before;
        }
        found
    }

    /// The local name of `el` when it is an element of the SVG language: its namespace is SVG's, or it has no namespace at all (a clipboard
    /// drawing that leaves the declaration out). `None` for an element of another language.
    pub(super) fn svg_name(&self, el: &'t El) -> Option<&'t str> {
        let prefix = el.prefix();
        let ours = match self.resolve(prefix) {
            // `xmlns=""` takes the default namespace away, so the element is in none (XML Namespaces 1.0, 6.2): of SVG in a drawing that is in none,
            // and not in a drawing of SVG's namespace, which it leaves.
            Some("") => prefix.is_empty() && self.outermost_default() == Some(""),
            Some(uri) => uri == SVG_NS,
            None => prefix.is_empty(),
        };
        ours.then(|| el.local())
    }

    /// The `href` of `el`: its own, or XLink's.
    pub(super) fn href(&self, el: &'t El) -> Option<&'t str> {
        if let Some(value) = el.attr("href") {
            return Some(value);
        }
        el.attrs.iter().find_map(|(name, value)| {
            let (prefix, local) = name.split_once(':')?;
            let xlink = self.resolve(prefix).map_or(prefix == "xlink", |uri| uri == XLINK_NS);
            (local == "href" && xlink).then_some(value.as_str())
        })
    }
}

/// What one reading of `el` costs, in bytes: its attributes, its children, the text in it, and the text of a title or a description it
/// holds (which are read for its name).
pub(super) fn read_cost(el: &El) -> u64 {
    let text = |nodes: &[Node]| {
        nodes.iter().fold(0usize, |n, node| match node {
            Node::Text(t) | Node::CData(t) => n.saturating_add(t.len()),
            _ => n,
        })
    };
    let attrs = el.attrs.iter().fold(0usize, |n, (name, value)| n.saturating_add(1 + name.len() + value.len()));
    let named = el.elements().filter(|c| matches!(c.local(), "title" | "desc")).fold(0usize, |n, c| n.saturating_add(text(&c.children)));
    let total = 1 + attrs.saturating_add(el.children.len()).saturating_add(text(&el.children)).saturating_add(named);
    total as u64
}

/// Parses the bytes into the tree whose root is the drawing's `svg` element.
pub(super) fn parse(bytes: &[u8], limits: &Limits) -> Result<El, ReadError> {
    if !looks_like_xml(bytes) {
        return Err(ReadError::NotSvg);
    }
    let xml = XmlLimits { max_depth: limits.max_xml_depth, max_nodes: limits.max_xml_items, max_attr_bytes: limits.max_input_bytes };
    let options = ParseOptions { allow_external_doctype: true, allow_us_ascii: true };
    let root = parse_with_options(bytes, &xml, options, &mut Work::default()).map_err(|e| ReadError::Xml { class: e.class() })?;
    let mut scope = Scope::default();
    scope.declare(&root)?;
    if scope.svg_name(&root) == Some("svg") { Ok(root) } else { Err(ReadError::NotSvg) }
}

/// Whether the bytes could be an XML document: after a byte order mark and white space, `<`. UTF-16 begins with its mark or with `<`.
fn looks_like_xml(bytes: &[u8]) -> bool {
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) || bytes.starts_with(&[0, b'<']) {
        return true;
    }
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    body.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'<')
}
