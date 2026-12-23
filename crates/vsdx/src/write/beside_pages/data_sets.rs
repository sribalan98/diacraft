//! The data parts in a save (the forms are `crate::data_parts`'s): `connections.xml`,
//! `recordsets.xml` and a `recordset<n>.xml` for each data set, in the folder `data` beside the document part.
//!
//! A save into a file writes them only when the model's data sets differ from the baseline's, and then only the parts whose bytes differ from the
//! file's. A drawing that never had a data set gets no part; one whose data sets were all removed keeps its list with `NextID`, so that no number is
//! given again. A connection the file held stays while it still says its set's source, and one no data set names stays while the file had
//! it so. A link or a conflict of a shape the drawing no longer has is not written; a character XML cannot hold is
//! written as a space, with a warning. What a record held that the model has no field for is written back on it (`markup.rs`); a list the read did
//! not take is never hidden (`unread.rs`), and a list too large to be read is refused before it is built (`size.rs`).

mod markup;
mod recordset;
mod size;
mod unread;

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::{Column, ColumnType, Connection, DataRecord, DataSet, DataSets, LinkTarget, ReadOnly, Source};
use diacraft_doc::{Document, Passthrough, RawAttrs};
use diacraft_formula::currency_by_code;
use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::passthrough::node_to_tree;

use crate::ns::{NS_2012, NS_REL};
use crate::parts::data_parts::{
    CT_CONNECTIONS, CT_RECORDSET, CT_RECORDSETS, connection_still_says, connections_type, recordset_type, recordsets_type, rowset_root,
    written_connection, xml_text,
};
use crate::write::from_model::held::{self, Body as ModelBody, Book, Entry};
use crate::write::trees::parts::{IdWalk, RelRow, folder_of, relative_target};
use crate::write::{Plan, R, Tree, WriteError, within};
use markup::Markup;
use size::{MAX_DATA_PART_BYTES, TOO_LARGE, check_list_size};

/// What the save says when a character was written as a space.
const CLEANED: &str = "a data set holds a character a file cannot hold, which was written as a space";

/// What the save says when a Link Data rule has no place in the file.
const BY_NAME: &str = "a Link Data rule that compares with the shape's name is not saved: the file has no place for it";

// ------------------------------------------------------------------------------------------------------------ connections

/// The connections the data sets are written with.
struct Connections {
    /// Each connection once, in the order the data sets use them, then those no data set names.
    list: Vec<Connection>,
    /// The connection and the command of each data set that has them, by the data set's id.
    of_set: HashMap<u32, (Option<u32>, Option<String>)>,
    next_id: u32,
}

/// The connections as they are gathered: each id once, and the next one free.
struct Pool {
    list: Vec<Connection>,
    by_id: HashMap<u32, usize>,
    /// Every number a connection of the drawing holds, placed yet or not.
    taken: HashSet<u32>,
    next: u32,
}

impl Pool {
    /// A number no connection holds: the next one, or the least one when the last number is taken.
    fn fresh(&mut self) -> u32 {
        let from = self.next.max(1);
        let id = (from..=u32::MAX).chain(1..from).find(|id| !self.taken.contains(id) && !self.by_id.contains_key(id)).unwrap_or(from);
        self.taken.insert(id);
        self.next = self.next.max(id.saturating_add(1));
        id
    }

    /// Puts a connection under `id`: the one there when it is the same, under a fresh id when it is another.
    fn put(&mut self, mut connection: Connection) -> u32 {
        connection.id = match self.by_id.get(&connection.id).and_then(|&at| self.list.get(at)) {
            Some(there) if *there == connection => return connection.id,
            Some(_) => self.fresh(),
            None => connection.id,
        };
        let id = connection.id;
        self.by_id.insert(id, self.list.len());
        self.list.push(connection);
        id
    }
}

// ------------------------------------------------------------------------------------------------------------ a save into a file

impl Plan<'_> {
    /// The model's data sets against the baseline's: see the module documentation.
    pub(in crate::write) fn data_sets(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        if base.data_sets == doc.data_sets {
            return Ok(());
        }
        let document = self.document_part.clone();
        let (base_recordsets, base_connections, base_rows) = self.base_parts();
        if doc.data_sets.is_unused() {
            // The drawing holds no data set and no trace of one (an undo took the first back): the parts that hold them go.
            if let Some(recordsets) = &base_recordsets {
                self.remove_gone_rows(recordsets, &base_rows, &HashSet::new())?;
            }
            for list in [base_recordsets, base_connections].into_iter().flatten() {
                self.drop_rels_to(&document, &list)?;
                self.remove_part(&list);
                self.edited = true;
            }
            return Ok(());
        }
        if !self.settle_unread_lists()? {
            return Ok(());
        }
        check_list_size(&doc.data_sets, &shapes_of(doc))?;
        let connections = connections(&doc.data_sets);
        let recordsets = match base_recordsets {
            Some(name) => name,
            None => {
                let name = self.data_part_name(folder_of(&document), "data/", "recordsets")?;
                self.point_at(&document, &recordsets_type(), &name)?;
                name
            }
        };
        let folder = folder_of(&recordsets).to_owned();
        let (rel_ids, kept_parts, cleaned) = self.write_set_rows(&recordsets, &folder, &base_rows)?;
        self.remove_gone_rows(&recordsets, &base_rows, &kept_parts)?;
        self.write_lists(&document, &recordsets, &connections, &rel_ids, base_connections.as_deref())?;
        if cleaned {
            self.warnings.push(CLEANED.to_owned());
        }
        if has_a_rule_by_name(&doc.data_sets) {
            self.warnings.push(BY_NAME.to_owned());
        }
        Ok(())
    }

    /// The recordsets and connections parts of the file, and the rows part of each data set of the file.
    fn base_parts(&self) -> (Option<String>, Option<String>, HashMap<u32, String>) {
        let base = self.base;
        let base_record = base.data_sets.file_record();
        let base_recordsets = base_record.and_then(|r| r.recordsets_part.as_deref()).filter(|n| self.alive(n)).map(str::to_owned);
        let base_connections = base_record.and_then(|r| r.connections_part.as_deref()).filter(|n| self.alive(n)).map(str::to_owned);
        // The rows part of each data set of the file.
        let base_rows: HashMap<u32, String> = base
            .data_sets
            .iter()
            .filter_map(|s| {
                let part = s.file_record()?.part.as_deref()?;
                self.alive(part).then(|| (s.id(), part.to_owned()))
            })
            .collect();
        (base_recordsets, base_connections, base_rows)
    }

    /// Each data set's rows part and its relationship: the relationship of each data set, the parts kept and whether a character was written as a space.
    fn write_set_rows(
        &mut self,
        recordsets: &str,
        folder: &str,
        base_rows: &HashMap<u32, String>,
    ) -> R<(HashMap<u32, String>, HashSet<String>, bool)> {
        let doc = self.doc;
        let mut rel_ids: HashMap<u32, String> = HashMap::new();
        let mut kept_parts: HashSet<String> = HashSet::new();
        let mut cleaned = false;
        // The relationships of the recordsets part, read once for all the data sets.
        let rels = self.rels_mut(recordsets)?;
        let (found, mut ids) = (rels.by_part(recordsets, &recordset_type()), rels.id_walk());
        for set in doc.data_sets.iter() {
            if !has_rows(set) {
                continue;
            }
            let part = match base_rows.get(&set.id()) {
                Some(part) if !kept_parts.contains(&fold(part)) => part.clone(),
                _ => self.data_part_name(folder, "", &format!("recordset{}", set.id()))?,
            };
            kept_parts.insert(fold(&part));
            let unchanged = base_rows.get(&set.id()) == Some(&part) && self.base.data_sets.get(set.id()).is_some_and(|b| same_rows(b, set));
            if !unchanged && let Some((bytes, spaces)) = rows_bytes(set, &part)? {
                cleaned |= spaces;
                self.write_if_changed(&part, bytes, CT_RECORDSET);
            }
            let id = self.rel_to(recordsets, &part, &found, &mut ids)?;
            rel_ids.insert(set.id(), id);
        }
        Ok((rel_ids, kept_parts, cleaned))
    }

    /// The rows of a data set that is gone go, with their relationship.
    fn remove_gone_rows(&mut self, recordsets: &str, base_rows: &HashMap<u32, String>, kept_parts: &HashSet<String>) -> R<()> {
        // In the order of the file's data sets, so that the list of what was removed is the same each time.
        let parts = self.base.data_sets.iter().filter_map(|set| base_rows.get(&set.id()));
        let gone: Vec<String> = parts.filter(|p| !kept_parts.contains(&fold(p))).cloned().collect();
        for part in gone {
            self.drop_rels_to(recordsets, &part)?;
            self.remove_part(&part);
            self.edited = true;
        }
        Ok(())
    }

    /// The recordsets and connections parts of the file.
    fn write_lists(
        &mut self,
        document: &str,
        recordsets: &str,
        connections: &Connections,
        rel_ids: &HashMap<u32, String>,
        base_connections: Option<&str>,
    ) -> R<()> {
        let doc = self.doc;
        let bytes = within(Tree::new(recordsets_root(doc, connections, rel_ids)).bytes(recordsets)?, MAX_DATA_PART_BYTES, TOO_LARGE)?;
        self.write_if_changed(recordsets, bytes, CT_RECORDSETS);
        // A connections part is written when a data set has a connection, and a file's own is kept, empty or not.
        if !connections.list.is_empty() || base_connections.is_some() {
            let name = match base_connections {
                Some(name) => name.to_owned(),
                None => {
                    let name = self.data_part_name(folder_of(document), "data/", "connections")?;
                    self.point_at(document, &connections_type(), &name)?;
                    name
                }
            };
            let bytes = Tree::new(connections_root(&doc.data_sets, connections)).bytes(&name)?;
            self.write_if_changed(&name, bytes, CT_CONNECTIONS);
        }
        Ok(())
    }

    /// Writes the part when its bytes are not the ones it has.
    fn write_if_changed(&mut self, name: &str, bytes: Vec<u8>, content_type: &str) {
        if self.bytes_of(name) == Some(bytes.as_slice()) {
            return;
        }
        let new = !self.alive(name);
        self.set_part(name, bytes, new.then_some(content_type));
        self.edited = true;
    }

    /// A name for a new data part: `<folder><sub><stem>.xml`, else the next number free.
    fn data_part_name(&mut self, folder: &str, sub: &str, stem: &str) -> R<String> {
        let dir = format!("{folder}{sub}");
        let free = |plan: &Plan<'_>, name: &str| !plan.present.contains_key(&fold(name)) && !plan.reserved.contains(&fold(name));
        let preferred = format!("{dir}{stem}.xml");
        let name = if free(self, &preferred) {
            preferred
        } else {
            (2..=10_000u32)
                .map(|n| format!("{dir}{stem}-{n}.xml"))
                .find(|name| free(self, name))
                .ok_or(WriteError::Limit("no part name was left for a data part"))?
        };
        self.reserved.insert(fold(&name));
        Ok(name)
    }

    /// The document's relationship of the type leads to `name` and to no other: an older one of the type, to a part held as bytes, goes.
    fn point_at(&mut self, source: &str, ty: &str, name: &str) -> R<()> {
        let rels = self.rels_mut(source)?;
        let old: HashSet<String> = rels.rows().into_iter().filter(|r| r.ty == ty).map(|r| r.id).collect();
        rels.remove_ids(&old.iter().map(String::as_str).collect());
        let id = rels.next_id();
        rels.add(&id, ty, &relative_target(source, name));
        self.edited = true;
        Ok(())
    }

    /// The `Id` of the relationship from the recordsets part `source` to the rows part `part`: the one `found` holds, or a new one of `ids`.
    fn rel_to(&mut self, source: &str, part: &str, found: &HashMap<String, String>, ids: &mut IdWalk) -> R<String> {
        if let Some(id) = found.get(&fold(part)) {
            return Ok(id.clone());
        }
        let id = ids.next().ok_or(WriteError::Limit("no relationship id was left for a data set"))?;
        self.rels_mut(source)?.add(&id, &recordset_type(), &relative_target(source, part));
        self.edited = true;
        Ok(id)
    }

    fn drop_rels_to(&mut self, source: &str, part: &str) -> R<()> {
        let wanted = fold(part);
        let rels = self.rels_mut(source)?;
        let ids: HashSet<String> =
            rels.rows().into_iter().filter(|r| !r.external && resolve(source, &r.target).is_some_and(|t| fold(&t) == wanted)).map(|r| r.id).collect();
        rels.remove_ids(&ids.iter().map(String::as_str).collect());
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------------------ the model writer

impl Book<'_> {
    /// The data parts of a drawing written from the model alone: under the names and relationship ids they were read with where those are free.
    pub(in crate::write) fn data_sets(&mut self) -> R<()> {
        let doc = self.doc;
        let sets = &doc.data_sets;
        let document = self.document_part.clone();
        let (rs_type, conn_type) = (recordsets_type(), connections_type());
        if sets.is_unused() {
            return Ok(());
        }
        if !self.settle_unread_lists() {
            return Ok(());
        }
        check_list_size(sets, &shapes_of(doc))?;
        let record = sets.file_record();
        let connections = connections(sets);
        let recordsets = self.data_part(&document, &rs_type, record.and_then(|r| r.recordsets_part.as_deref()), ("data/", "recordsets", ".xml"))?;
        let folder = folder_of(&recordsets).to_owned();
        let mut rel_ids = HashMap::new();
        let mut cleaned = false;
        for set in sets.iter() {
            if !has_rows(set) {
                continue;
            }
            let wanted = set.file_record().and_then(|r| r.part.as_deref()).filter(|n| held::plausible(n));
            let part = match wanted {
                Some(name) if self.claim(name) => name.to_owned(),
                _ => {
                    let preferred = format!("{folder}recordset{}.xml", set.id());
                    if held::plausible(&preferred) && !self.is_reserved(&preferred) && self.claim(&preferred) {
                        preferred
                    } else {
                        self.fresh_name(&folder, "recordset", ".xml", |w| &mut w.other)?
                    }
                }
            };
            let Some((bytes, spaces)) = rows_bytes(set, &part)? else { continue };
            cleaned |= spaces;
            let target = relative_target(&recordsets, &part);
            let wanted_id = set.file_record().and_then(|r| r.rel_id.as_deref()).map(str::to_owned);
            let rows = self.rows_of(&recordsets);
            let id = match wanted_id {
                Some(id) if rows.push(RelRow { id: id.clone(), ty: recordset_type(), target: target.clone(), external: false }) => Some(id),
                _ => rows.add(&recordset_type(), &target, false),
            };
            match id {
                Some(id) => rel_ids.insert(set.id(), id),
                None => return Err(WriteError::Limit("no relationship id was left for a data set")),
            };
            let at = self.add_data_body(bytes);
            self.entries.push(Entry { name: part, ct: CT_RECORDSET.to_owned(), body: ModelBody::Data(at) });
        }
        let bytes = within(Tree::new(recordsets_root(doc, &connections, &rel_ids)).bytes(&recordsets)?, MAX_DATA_PART_BYTES, TOO_LARGE)?;
        let at = self.add_data_body(bytes);
        self.entries.push(Entry { name: recordsets, ct: CT_RECORDSETS.to_owned(), body: ModelBody::Data(at) });
        if connections.list.is_empty() && record.and_then(|r| r.connections_part.as_deref()).is_none() {
            self.drop_document_rows(&conn_type);
        } else {
            let name = self.data_part(&document, &conn_type, record.and_then(|r| r.connections_part.as_deref()), ("data/", "connections", ".xml"))?;
            let bytes = Tree::new(connections_root(sets, &connections)).bytes(&name)?;
            let at = self.add_data_body(bytes);
            self.entries.push(Entry { name, ct: CT_CONNECTIONS.to_owned(), body: ModelBody::Data(at) });
        }
        if cleaned {
            self.warn(CLEANED.to_owned());
        }
        if has_a_rule_by_name(sets) {
            self.warn(BY_NAME.to_owned());
        }
        Ok(())
    }

    /// The part of the document's relationship of the type, when it is the one the data was read from, else a new part and a relationship to it (an older one of the type, to a part held
    /// as bytes, goes).
    fn data_part(&mut self, document: &str, ty: &str, read_as: Option<&str>, dir_file: (&str, &str, &str)) -> R<String> {
        let read_as = read_as.map(fold);
        if let Some(name) = self.usable(document, ty).filter(|name| read_as.as_deref() == Some(fold(name).as_str())) {
            self.claim(&name);
            return Ok(name);
        }
        self.drop_document_rows(ty);
        self.fresh_structural(ty, dir_file)
    }
}

fn has_a_rule_by_name(sets: &DataSets) -> bool {
    sets.iter().any(|s| s.link_rules().iter().any(|r| r.target == LinkTarget::Name))
}

fn attr(name: &str, value: impl AsRef<str>) -> (String, String) {
    (name.to_owned(), xml_text(value.as_ref()).0)
}

fn element(name: &str, attrs: Vec<(String, String)>, children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs, children }
}

/// The attributes of `raw` after `attrs`, but those of a name `attrs` has already.
fn with_raw(mut attrs: Vec<(String, String)>, raw: &RawAttrs) -> Vec<(String, String)> {
    let have: HashSet<String> = attrs.iter().map(|(k, _)| k.clone()).collect();
    attrs.extend(raw.iter().filter(|(k, _)| !have.contains(*k)).map(|(k, v)| (k.to_owned(), v.to_owned())));
    attrs
}

/// The typed children in order, with each kept node put after as many of them as it stood after.
fn weave(typed: Vec<Node>, kept: &Passthrough) -> Vec<Node> {
    let count = typed.len();
    let mut placed: Vec<(usize, Node)> =
        kept.iter().map(|p| (usize::try_from(p.after).unwrap_or(usize::MAX).min(count), node_to_tree(&p.node))).collect();
    placed.sort_by_key(|(after, _)| *after);
    let mut kept = placed.into_iter().peekable();
    let mut out = Vec::new();
    for (at, child) in typed.into_iter().enumerate() {
        while let Some((_, node)) = kept.next_if(|(after, _)| *after <= at) {
            out.push(node);
        }
        out.push(child);
    }
    out.extend(kept.map(|(_, node)| node));
    out
}

fn elements(typed: Vec<El>) -> Vec<Node> {
    typed.into_iter().map(Node::El).collect()
}

/// The attributes of a connection made for a source, then what a file said beside them (a timeout, a name).
fn made_connection(source: &Source, held: Option<&Connection>) -> RawAttrs {
    let written = written_connection(source);
    let mut attrs = RawAttrs::new();
    attrs.push("FileName", &written.file_name);
    attrs.push("ConnectionString", &written.connection_string);
    attrs.push("Command", &written.command);
    for (name, value) in held.iter().flat_map(|c| c.attrs.iter()) {
        if !matches!(name, "FileName" | "ConnectionString" | "Command") {
            attrs.push(name, value);
        }
    }
    attrs
}

fn connections(sets: &DataSets) -> Connections {
    let record = sets.file_record();
    let held_ids = sets.iter().filter_map(|s| s.file_record()?.connection.as_ref().map(|c| c.id));
    let unused_ids = record.iter().flat_map(|r| r.unused_connections.iter().map(|c| c.id));
    let above = held_ids.chain(unused_ids).map(|id| id.saturating_add(1)).max().unwrap_or(1);
    let next = above.max(record.map_or(1, |r| r.next_connection_id.max(1)));
    let held_ids = sets.iter().filter_map(|s| s.file_record()?.connection.as_ref().map(|c| c.id));
    let taken = held_ids.chain(record.iter().flat_map(|r| r.unused_connections.iter().map(|c| c.id))).collect();
    let mut pool = Pool { list: Vec::new(), by_id: HashMap::new(), taken, next };
    let mut of_set = HashMap::new();
    for set in sets.iter() {
        let record = set.file_record();
        let held = record.and_then(|r| r.connection.as_deref());
        let command = record.and_then(|r| r.command.as_deref());
        let kept = held.filter(|c| set.read_only().is_some() || set.source().is_none_or(|s| connection_still_says(c, command, s)));
        let entry = match (kept, set.source()) {
            (Some(c), _) => (Some(pool.put(c.clone())), command.map(str::to_owned)),
            (None, Some(source)) => {
                let attrs = made_connection(source, held);
                let id = match held {
                    Some(c) => c.id,
                    None => pool.fresh(),
                };
                let kept = held.map(|c| c.kept.clone()).unwrap_or_default();
                (Some(pool.put(Connection { id, attrs, kept })), None)
            }
            // A read-only data set that names no connection keeps its command.
            (None, None) => (None, command.map(str::to_owned)),
        };
        of_set.insert(set.id(), entry);
    }
    for c in record.iter().flat_map(|r| r.unused_connections.iter()) {
        if !pool.by_id.contains_key(&c.id) {
            pool.put(Connection::clone(c));
        }
    }
    Connections { list: pool.list, of_set, next_id: pool.next }
}

fn connections_root(sets: &DataSets, connections: &Connections) -> El {
    let record = sets.file_record();
    let attrs = vec![attr("xmlns", NS_2012), attr("NextID", connections.next_id.to_string())];
    let attrs = match record {
        Some(r) => with_raw(attrs, &r.connections_attrs),
        None => attrs,
    };
    let typed = connections
        .list
        .iter()
        .map(|held| {
            let mut attrs = vec![attr("ID", held.id.to_string())];
            attrs.extend(held.attrs.iter().map(|(k, v)| attr(k, v)));
            element("DataConnection", attrs, weave(Vec::new(), &held.kept))
        })
        .collect();
    let none = Passthrough::new();
    element("DataConnections", attrs, weave(elements(typed), record.map_or(&none, |r| &r.connections_kept)))
}

// ------------------------------------------------------------------------------------------------------------ the record sets

/// The shapes of the drawing, as `(page, shape)`: what a link or a conflict may name.
fn shapes_of(doc: &Document) -> HashSet<(u32, u32)> {
    let mut out = HashSet::new();
    if doc.data_sets.iter().all(|s| s.link_count() == 0 && s.conflicts().is_empty()) {
        return out;
    }
    for page in doc.pages.iter() {
        for (shape, _) in page.shapes.walk() {
            out.insert((page.id, shape.id));
        }
    }
    out
}

fn column_el(column: &Column, language: &str) -> El {
    let raw = |name: &str| column.raw.get(name).map(str::to_owned);
    let data_type = match raw("DataType") {
        Some(read) if column.kind == ColumnType::String => Some(read),
        _ => (column.kind != ColumnType::String).then(|| column.kind.code().to_string()),
    };
    let unit = column.unit.as_deref().map(str::to_owned).or_else(|| (column.kind == ColumnType::Date).then(|| "DATE".to_owned()));
    let currency = column.currency.as_deref().and_then(currency_by_code).map(|c| c.id.to_string()).or_else(|| raw("Currency"));
    let optional = [
        ("LangID", raw("LangID").or_else(|| Some(language.to_owned()))),
        ("DataType", data_type),
        ("UnitType", unit),
        ("Mapped", if column.visible { raw("Mapped") } else { Some("0".to_owned()) }),
        ("Currency", currency),
        ("Calendar", column.calendar.filter(|c| *c != 0).map(|c| c.to_string()).or_else(|| raw("Calendar"))),
        ("Hyperlink", if column.hyperlink { Some("1".to_owned()) } else { raw("Hyperlink") }),
    ];
    let mut attrs = vec![
        attr("ColumnNameID", &column.identity),
        attr("Name", &column.field_name),
        attr("Label", &column.display_name),
        attr("DisplayOrder", column.order.to_string()),
        attr("DisplayWidth", column.width.to_string()),
    ];
    attrs.extend(optional.iter().filter_map(|(name, value)| value.as_deref().map(|v| attr(name, v))));
    let named: HashSet<&str> = optional.iter().map(|(name, _)| *name).collect();
    attrs.extend(column.raw.iter().filter(|(k, _)| !named.contains(k)).map(|(k, v)| attr(k, v)));
    element("DataColumn", attrs, Vec::new())
}

fn set_el(sets: &DataSets, set: &DataSet, connections: &Connections, rel_id: Option<&str>, present: &HashSet<(u32, u32)>, language: &str) -> El {
    let record = set.file_record();
    let mut markup = Markup::of(record);
    let rows_read = set.read_only().is_none_or(ReadOnly::rows_read);
    let attrs = recordset::set_attrs(set, connections, record, rows_read);
    let mut typed: Vec<El> = recordset::columns_el(sets, set, record, rel_id, language, &mut markup);
    let mut links: Vec<_> = set.links().filter(|l| present.contains(&(l.page, l.shape))).collect();
    links.sort_by_key(|l| (l.row, l.page, l.shape));
    typed.extend(recordset::key_rows(set, &links, rows_read, &mut markup));
    typed.extend(recordset::row_maps(&links, &mut markup));
    typed.extend(recordset::conflicts(set, present, &mut markup));
    typed.extend(recordset::link_rules(set, &mut markup));
    let none = Passthrough::new();
    let mut out = element("DataRecordSet", attrs, weave(elements(typed), record.map_or(&none, |r| &r.kept)));
    markup.put(&mut out, &DataRecord::Set);
    out
}

fn recordsets_root(doc: &Document, connections: &Connections, rel_ids: &HashMap<u32, String>) -> El {
    let sets = &doc.data_sets;
    let record = sets.file_record();
    let language = diacraft_doc::lang::document_language(doc, None);
    let present = shapes_of(doc);
    let order: String = sets.tab_order().iter().map(|id| format!("{id};")).collect();
    let attrs = vec![
        attr("xmlns", NS_2012),
        attr("xmlns:r", NS_REL),
        attr("NextID", sets.next_id().to_string()),
        attr("ActiveRecordsetID", sets.active().unwrap_or(0).to_string()),
        attr("DataWindowOrder", order),
        attr("xml:space", "preserve"),
    ];
    let attrs = match record {
        Some(r) => with_raw(attrs, &r.attrs),
        None => attrs,
    };
    let typed =
        sets.iter().map(|set| set_el(sets, set, connections, rel_ids.get(&set.id()).map(String::as_str), &present, language.as_str())).collect();
    let none = Passthrough::new();
    element("DataRecordSets", attrs, weave(elements(typed), record.map_or(&none, |r| &r.kept)))
}

/// The bytes of a data set's rows: those the read kept for a read-only data set (`None` when the file had none), else the rowset made from the model. `true`: a character was written as a space.
fn rows_bytes(set: &DataSet, part: &str) -> R<Option<(Vec<u8>, bool)>> {
    if set.read_only().is_some() {
        return Ok(set.file_record().and_then(|r| r.rowset.as_ref()).map(|bytes| (bytes.to_vec(), false)));
    }
    let (root, cleaned) = rowset_root(set);
    // A rowset part has no XML declaration.
    Ok(Some((Tree::bare(root).bytes(part)?, cleaned)))
}

/// Whether the file has rows for the data set: every data set but a read-only one whose rows the read did not keep.
fn has_rows(set: &DataSet) -> bool {
    set.read_only().is_none() || set.file_record().is_some_and(|r| r.rowset.is_some())
}

/// Whether the rows part of `now` would be the bytes it was for `before`: the same rows, and columns of the same names and types in the same order.
fn same_rows(before: &DataSet, now: &DataSet) -> bool {
    before.read_only() == now.read_only()
        && (before.rows().is_same_list_as(now.rows()) || before.rows() == now.rows())
        && before.columns().len() == now.columns().len()
        && before.columns().iter().zip(now.columns()).all(|(a, b)| a.identity == b.identity && a.kind == b.kind)
}
