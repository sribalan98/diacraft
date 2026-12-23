//! The parts of a package joined into the one document it says.

use diacraft_container::Work;
use diacraft_container::xml::{self, Node};

use super::{
    AUTOMATIC, Added, COPY_COST, FONTS, NAME_CLASH_MARKER, OFFICE, REST, ROOT_ATTRIBUTE_MARKER, Scopes, add, buckets, carry, declarations,
    is_declaration, items_of, join, most_items, put, rank_in_part,
};
use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;
use crate::package::Package;

pub(super) struct PackageParts {
    pub(super) ranked: Vec<Vec<Node>>,
    pub(super) versions: Vec<String>,
    pub(super) leftovers: Vec<String>,
    pub(super) added: Added,
}

pub(super) fn package_parts(package: &Package, limits: &Limits, work: &mut Work) -> Result<PackageParts, OdgError> {
    /// The parts, `styles.xml` first (the order its shared children are joined in), each with the root it must have.
    const PARTS: [(&str, &str); 4] = [
        ("styles.xml", "document-styles"),
        ("content.xml", "document-content"),
        ("meta.xml", "document-meta"),
        ("settings.xml", "document-settings"),
    ];
    let mut ranked = buckets();
    let mut versions: Vec<String> = Vec::new();
    let mut leftovers: Vec<String> = Vec::new();
    let mut xml_bytes = 0u64;
    // One budget of items for the four parts together, as a flat file has for its one document: each part is parsed with what the parts before it left, so
    // that two parts each just under the cap on one part are refused (`xml_too_complex`) and the trees of the four are never all held.
    let mut nodes_left = most_items(limits);
    let mut added = Added::of(limits);
    for (part, root_local) in PARTS {
        let Some(data) = package.part(part) else { continue };
        xml_bytes = xml_bytes.saturating_add(data.len() as u64);
        if xml_bytes > limits.max_xml_bytes {
            return Err(OdgError::Limit { kind: LimitKind::XmlBytes, max: limits.max_xml_bytes });
        }
        let mut xml_limits = limits.container.xml.clone();
        xml_limits.max_nodes = nodes_left;
        let mut root = xml::parse_counted(data, &xml_limits, work).map_err(|error| OdgError::Xml { part: part.to_owned(), error })?;
        nodes_left = nodes_left.saturating_sub(items_of(&root));
        let mut scopes = Scopes::default();
        scopes.enter(&root);
        if scopes.element(&root.name) != (OFFICE, root_local) {
            return Err(OdgError::UnexpectedRoot { part });
        }
        let version = root.attrs.iter().find(|(k, _)| !is_declaration(k) && scopes.attribute(k) == (OFFICE, "version")).map(|(_, v)| v.clone());
        if let Some(version) = version.filter(|v| !versions.contains(v)) {
            versions.push(version);
        }
        // An attribute of the part's root other than its version and its declarations has no place on the joined root of a flat document: it goes there under a
        // name no flat file has, so that it is a difference and is not dropped unseen.
        for (key, value) in root.attrs.iter().filter(|(k, _)| !is_declaration(k) && scopes.attribute(k) != (OFFICE, "version")) {
            added.charge(part.len().saturating_add(key.len()).saturating_add(value.len()).saturating_add(COPY_COST))?;
            leftovers.push(format!("{part} {key}={value}"));
        }
        let decls = declarations(&root.attrs);
        let mut taken = [false; REST];
        for node in std::mem::take(&mut root.children) {
            let Node::El(mut child) = node else {
                // Text (blank between children, or not), CDATA and instructions of a part's root stay as they are; a comment is no content.
                if !matches!(node, Node::Comment(_)) {
                    put(&mut ranked, REST, node);
                }
                continue;
            };
            let pushed = scopes.enter(&child);
            let (ns, local) = scopes.element(&child.name);
            let place = if ns == OFFICE { rank_in_part(part, local) } else { None };
            scopes.leave(pushed);
            // The first of each name a part may hold is that child; a repeat is kept beside, never merged.
            let rank = match place.and_then(|r| taken.get_mut(r).map(|t| (r, t))) {
                Some((r, seen)) if !*seen => {
                    *seen = true;
                    r
                }
                _ => REST,
            };
            // What the child needs of its part's root to mean what it meant there: the declarations of the prefixes its tree uses.
            carry(&mut child, &decls, &mut added, work)?;
            put(&mut ranked, rank, Node::El(child));
        }
    }
    Ok(PackageParts { ranked, versions, leftovers, added })
}

pub(super) fn join_parts(ranked: Vec<Vec<Node>>, added: &mut Added, work: &mut Work) -> Result<(Vec<Node>, Vec<&'static str>), OdgError> {
    add(&mut work.canon_steps, ranked.iter().map(Vec::len).sum());
    let mut children = Vec::new();
    let mut clashes: Vec<&'static str> = Vec::new();
    for (rank, bucket) in ranked.into_iter().enumerate() {
        match rank {
            FONTS => {
                let joined = join(bucket, true, added, work)?;
                if joined.clash {
                    clashes.push("font-face-decls");
                }
                children.extend(joined.nodes);
            }
            AUTOMATIC => {
                let joined = join(bucket, false, added, work)?;
                if joined.clash {
                    clashes.push("automatic-styles");
                }
                children.extend(joined.nodes);
            }
            _ => children.extend(bucket),
        }
    }
    Ok((children, clashes))
}

pub(super) fn package_attrs(package: &Package, parts: &PackageParts, clashes: &[&'static str]) -> Vec<(String, String)> {
    let mut attrs = vec![("xmlns:office".to_owned(), OFFICE.to_owned())];
    if !parts.versions.is_empty() {
        attrs.push(("office:version".to_owned(), parts.versions.join("|")));
    }
    if let Some(media) = package.media_type() {
        attrs.push(("office:mimetype".to_owned(), media.to_owned()));
    }
    for (i, text) in parts.leftovers.iter().enumerate() {
        attrs.push((format!("{ROOT_ATTRIBUTE_MARKER}{i}"), text.clone()));
    }
    // A name both parts hold has no place in a flat file's one container: the root says so, in a name no flat file has, and the package differs from every flat file.
    for (i, local) in clashes.iter().enumerate() {
        attrs.push((format!("{NAME_CLASH_MARKER}{i}"), format!("{local}: a name of the later part is the first part's too")));
    }
    attrs
}
