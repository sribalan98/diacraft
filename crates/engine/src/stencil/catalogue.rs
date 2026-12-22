//! The built-in catalogue that the commands read, and the index that finds a master in it (in
//! `docs/commands/stencils.md`). The descriptors are static data, and nothing here makes a master.
//!
//! [`Index`] is made once, by the first lookup, and holds at most [`MAX_INDEXED_MASTERS`] masters: a larger catalogue is walked, with the same
//! answer. A lookup goes in the order: the ids and names of the shown masters, then the aliases, then the hidden masters. The listings of the
//! stencils that name their members (`Member`) are resolved once, by one walk of the catalogue ([`Catalogue::listed`]).
//!
//! The shipped catalogue answers from the stencil index (`docs/architecture.md`, "Built-in stencils"): the basic set from its tables, and every other
//! stencil as descriptors made of the records (`records.rs`). A catalogue a test makes and the one the generator reads (`with_tables`) read the
//! tables alone, and so do this crate's unit tests for the shipped one, to see each family's own figures.

pub mod index;
pub mod quick;

mod index_part;
#[cfg(feature = "stencil-tables")]
pub(super) mod keywords;
mod known;
mod listed;
pub(super) mod records;
pub(super) mod search;
pub(super) mod subject_words;

pub use crate::test_support::catalogue_work as work;

use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

use super::family::{Alias, BuiltGroup, Context, FAMILIES, Family, ShapeChange};
use super::meta::{Catalog, Sizes};
use super::{MasterSpec, StencilSpec, line_ends};
use index::Indexed;

use index_part::Index;

use known::Known;

pub(super) use listed::Listed;

/// The most masters the index holds, the hidden line ends included: a catalogue past it is walked. The 0.2.6 catalogue is planned at about six thousand.
pub(super) const MAX_INDEXED_MASTERS: usize = 65_536;

#[cfg(feature = "stencil-tables")]
thread_local! {
    static TABLES_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What differs for a master in a stencil that lists it with something of its own, as a listing and a drop read it.
pub(super) struct Membership {
    /// The layers a drop from the stencil puts the shape on, where they differ.
    pub layers: Option<Vec<&'static str>>,
    /// The sizes the stencil's sources give, where they differ.
    pub sizes: Option<Sizes>,
}

/// A catalogue: its stencils in order, the families that say what is known of them, and the tables made when first asked.
pub(crate) struct Catalogue {
    stencils: &'static [StencilSpec],
    /// Whether the stencils outside the basic set are descriptors of the index's records.
    from_records: bool,
    families: &'static [&'static Family],
    cap: usize,
    /// The records of the stencil index the catalogue answers from, if it does: the shipped one.
    records: Option<&'static [index::Stencil]>,
    /// The records resolved against the tables, made once.
    indexed: OnceLock<Indexed>,
    index: OnceLock<Option<Index>>,
    known: OnceLock<Known>,
    /// The listings of the stencils that name their members, resolved.
    listed: OnceLock<HashMap<&'static str, Vec<&'static MasterSpec>>>,
    /// The searched aliases of each master.
    words: OnceLock<Words>,
    /// The contexts of the memberships, by stencil and master id.
    contexts: OnceLock<HashMap<(&'static str, &'static str), &'static Context>>,
    /// The stencil that holds the master of a GUID and the master, made when a drawing first asks (`stencil_of_guid`).
    guids: OnceLock<HashMap<String, (&'static str, &'static MasterSpec)>>,
}

/// The words a search reads of a master besides its name, and the aliases of the families, by master id.
type Words = HashMap<&'static str, Vec<(Option<&'static str>, &'static str)>>;

impl Catalogue {
    /// The stencils with the families that say what is known of them.
    pub(super) fn with_families(stencils: &'static [StencilSpec], families: &'static [&'static Family]) -> Catalogue {
        Catalogue::of(stencils, families, MAX_INDEXED_MASTERS)
    }

    fn of(stencils: &'static [StencilSpec], families: &'static [&'static Family], cap: usize) -> Catalogue {
        Catalogue {
            stencils,
            from_records: false,
            families,
            cap,
            records: None,
            indexed: OnceLock::new(),
            index: OnceLock::new(),
            known: OnceLock::new(),
            listed: OnceLock::new(),
            words: OnceLock::new(),
            contexts: OnceLock::new(),
            guids: OnceLock::new(),
        }
    }

    /// The records of the index the catalogue answers from, if it does; nothing is made of them.
    pub(super) fn records(&self) -> Option<&'static [index::Stencil]> {
        self.records
    }

    /// What the catalogue reads of the stencil index; `None` for a catalogue that reads its tables.
    pub(super) fn indexed(&self) -> Option<&Indexed> {
        let records = self.records?;
        Some(self.indexed.get_or_init(|| Indexed::new(records, self.stencils)))
    }

    /// The shipped stencils, in the order the Shapes window lists them.
    pub(super) fn stencils(&self) -> &'static [StencilSpec] {
        self.stencils
    }

    /// The shipped stencil with this exact id.
    pub(super) fn stencil(&self, id: &str) -> Option<&'static StencilSpec> {
        match self.indexed() {
            Some(indexed) => indexed.tables.get(id).copied(),
            None => self.stencils.iter().find(|s| s.id == id),
        }
    }

    /// Every master of every shipped stencil, in the catalogue's order: the definitions, each once.
    pub(super) fn masters(&self) -> impl Iterator<Item = &'static MasterSpec> {
        let indexed = self.indexed();
        let by_record = indexed.map(|indexed| indexed.masters.iter().copied()).into_iter().flatten();
        let by_table = indexed.is_none().then(|| self.stencils.iter().flat_map(|s| s.masters())).into_iter().flatten();
        by_record.chain(by_table)
    }

    fn index(&self) -> Option<&Index> {
        let made = || match self.indexed() {
            Some(indexed) => Index::of_records(indexed, self.cap),
            None => Index::of_tables(self.stencils, self.families, self.cap),
        };
        self.index.get_or_init(made).as_ref()
    }

    fn known(&self) -> &Known {
        self.known.get_or_init(|| Known::new(self.families))
    }

    /// The first shipped master whose id or name compares as `wanted` (in the form [`simple`] gives), in the order: a shown one, an alias, a hidden one.
    pub(super) fn find(&self, wanted: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        if let Some(index) = self.index() {
            return index.keys.get(wanted).copied().inspect(|_| work::examined());
        }
        let (shown, hidden) = first_of(self.masters().inspect(|_| work::examined()), wanted);
        shown
            .or_else(|| aliases(self.families).filter(|a| a.stencil.is_none() && is_simple(a.key, wanted)).find_map(|a| self.find_exact(a.master)))
            .or(hidden)
    }

    /// The first master with this exact id among the shipped ones and then the hidden line ends.
    pub(super) fn find_exact(&self, id: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        match self.index() {
            Some(index) => index.ids.get(id).copied().inspect(|_| work::examined()),
            None => self.masters().chain(line_ends::MASTERS.iter()).inspect(|_| work::examined()).find(|m| m.id == id),
        }
    }

    /// The master `wanted` (in the form [`simple`] gives) means in the listing of `stencil`: a shown master of it, an alias held in it (whose master may be listed elsewhere), an
    /// alias held everywhere whose master it lists, then a hidden master of it.
    pub(super) fn find_in(&'static self, stencil: &StencilSpec, wanted: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        let (shown, hidden) = first_of(self.listed(stencil).inspect(|_| work::examined()), wanted);
        shown
            .or_else(|| self.scoped_alias(stencil.id, wanted))
            .or_else(|| {
                let listed = |of: &str| self.listed(stencil).inspect(|_| work::examined()).find(|m| m.id == of);
                match self.indexed() {
                    Some(indexed) => {
                        let everywhere = indexed.aliases.iter().filter(|n| n.alias.scope.is_none() && is_simple(&n.alias.key, wanted));
                        everywhere.map(|n| n.master.id).find_map(listed)
                    }
                    None => aliases(self.families).filter(|a| a.stencil.is_none() && is_simple(a.key, wanted)).map(|a| a.master).find_map(listed),
                }
            })
            .or(hidden)
    }

    /// The master of the first alias held in the stencil `stencil` only whose key compares as `wanted`.
    fn scoped_alias(&self, stencil: &str, wanted: &str) -> Option<&'static MasterSpec> {
        match self.indexed() {
            Some(indexed) => {
                let held = indexed.aliases.iter().find(|n| n.alias.scope.as_deref() == Some(stencil) && is_simple(&n.alias.key, wanted));
                held.map(|n| n.master)
            }
            None => aliases(self.families).find(|a| a.stencil == Some(stencil) && is_simple(a.key, wanted)).and_then(|a| self.find_exact(a.master)),
        }
    }

    /// The masters `stencil` lists, in order: its own, or the members it names that a stencil of the catalogue defines.
    pub(super) fn listed(&'static self, stencil: &StencilSpec) -> Listed {
        if let Some(masters) = self.indexed().and_then(|indexed| indexed.listed.get(stencil.id)) {
            return Listed::Members(masters.iter());
        }
        if stencil.members.is_empty() {
            return Listed::Own(stencil.masters().iter());
        }
        let resolved = self.listed.get_or_init(|| self.resolve_members());
        Listed::Members(resolved.get(stencil.id).map_or(&[][..], Vec::as_slice).iter())
    }

    /// The listings of the stencils that name their members, resolved once and **without a lookup or the index**: a listing, a search and Quick Shapes read
    /// descriptors, so the first listing that meets such a stencil (an available one is counted for More Shapes) must not look each member up or make the index of every master.
    ///
    /// A member is the master [`Catalogue::find_exact`] gives for its id: the first of the catalogue's masters in its order, else a hidden line end. One walk finds them all: the catalogue
    /// in its order, which stops at the master that is the last one named, and goes on to the hidden line ends only for an id no stencil defines. A member that nothing defines is left out.
    fn resolve_members(&self) -> HashMap<&'static str, Vec<&'static MasterSpec>> {
        let naming = || self.stencils.iter().filter(|s| !s.members.is_empty());
        let mut met: HashMap<&'static str, Option<&'static MasterSpec>> = HashMap::new();
        for member in naming().flat_map(|s| s.members.iter()) {
            met.entry(member.id).or_insert(None);
        }
        let mut left = met.len();
        for master in self.masters().chain(line_ends::MASTERS.iter()) {
            if left == 0 {
                break;
            }
            work::resolved();
            if let Some(slot @ None) = met.get_mut(master.id) {
                *slot = Some(master);
                left = left.saturating_sub(1);
            }
        }
        naming().map(|s| (s.id, s.members.iter().filter_map(|member| met.get(member.id).copied().flatten()).collect())).collect()
    }

    /// What differs for the master `master` in the stencil `stencil`, if the stencil names it as a member with a context: one read of a table made once, so that a listing of a stencil of many
    /// members costs a read for each.
    pub(super) fn context_of(&self, stencil: &str, master: &str) -> Option<&'static Context> {
        let contexts = self.contexts.get_or_init(|| {
            let members = self.stencils.iter().flat_map(|s| s.members.iter().map(move |m| (s.id, m)));
            members.filter_map(|(stencil, member)| member.context.map(|context| ((stencil, member.id), context))).collect()
        });
        // A map of `'static` keys is a map of keys that live as long as the question's.
        let contexts: &HashMap<(&str, &str), &'static Context> = contexts;
        contexts.get(&(stencil, master)).copied()
    }

    /// The group a drop of the master `master` places in its place, as a family declares it.
    pub(super) fn built_of(&self, master: &str) -> Option<&'static BuiltGroup> {
        self.families.iter().flat_map(|f| f.built.iter()).find(|(id, _)| *id == master).map(|(_, group)| *group)
    }

    /// What differs for `master` in the stencil `stencil`, where it lists it with something of its own: what the records say of it, or the family's context.
    pub(super) fn membership(&self, stencil: &str, master: &str) -> Option<Membership> {
        if self.from_records {
            let record = self.records?.iter().find(|record| !record.bundled && record.id == stencil)?;
            let member = record.members.iter().find(|member| member.id == master && member.context)?;
            let layers = member.layers.as_ref().map(|layers| layers.iter().map(String::as_str).collect());
            return Some(Membership { layers, sizes: records::observed(member.observed_us, member.observed_metric) });
        }
        let context = self.context_of(stencil, master)?;
        Some(Membership { layers: context.layers.map(<[_]>::to_vec), sizes: context.sizes })
    }

    /// What a family knows of the master of this identity; a descriptor of the index has none of it.
    pub(super) fn catalog_of(&self, spec: &MasterSpec) -> Option<&'static Catalog> {
        if spec.record().is_some() {
            return None;
        }
        self.known().catalog.get(&spec.identity).copied()
    }

    /// The finisher of the family that owns the master of this identity; a descriptor of the index has none.
    pub(super) fn finisher_of(&self, spec: &MasterSpec) -> Option<ShapeChange> {
        if spec.record().is_some() {
            return None;
        }
        self.known().finishers.get(&spec.identity).copied()
    }

    /// The search words of a master by its id: the family's, else the words of `keywords.rs`.
    pub(super) fn keywords(&self, master: &str) -> &'static str {
        if let Some(words) = self.indexed().and_then(|indexed| indexed.words.get(master)) {
            return words;
        }
        let family = self.families.iter().map(|f| (f.keywords)(master)).find(|words| !words.is_empty());
        family.unwrap_or_else(|| first_batch_words(master))
    }

    /// The aliases a search reads as words of the master `master` in the stencil `stencil`: the names held everywhere and in that stencil.
    pub(super) fn alias_words<'a>(&'static self, stencil: &'a str, master: &str) -> impl Iterator<Item = &'static str> + use<'a> {
        let words = self.words.get_or_init(|| {
            let mut words: Words = HashMap::new();
            match self.indexed() {
                Some(indexed) => {
                    for named in indexed.aliases.iter().filter(|n| n.alias.searched) {
                        words.entry(named.master.id).or_default().push((named.alias.scope.as_deref(), named.alias.key.as_str()));
                    }
                }
                None => {
                    for alias in aliases(self.families).filter(|a| a.searched) {
                        words.entry(alias.master).or_default().push((alias.stencil, alias.key));
                    }
                }
            }
            words
        });
        let held = words.get(master).map_or(&[][..], Vec::as_slice);
        held.iter().filter(move |(scope, _)| scope.is_none_or(|s| s == stencil)).map(|(_, key)| *key)
    }

    /// The one shipped stencil a family's title alias `key` names, compared as a master's name is; none for a title no family has or two stencils are given.
    pub(super) fn titled(&self, key: &str) -> Option<&'static StencilSpec> {
        let wanted = simple(key);
        let named: Vec<&str> = match self.indexed() {
            Some(indexed) => {
                let held = indexed.stencils.iter().filter(|s| s.former_titles.iter().any(|title| is_simple(title, &wanted)));
                held.map(|s| s.id.as_str()).collect()
            }
            None => self.families.iter().flat_map(|f| f.stencil_aliases).filter(|(title, _)| is_simple(title, &wanted)).map(|(_, id)| *id).collect(),
        };
        let first = *named.first()?;
        if named.iter().any(|other| *other != first) {
            return None;
        }
        self.stencil(first)
    }

    /// Calls `found` with each identity of each master a shipped stencil defines (upper case), the stencil's id and the master, in the catalogue's order.
    pub(super) fn each_identity(&self, mut found: impl FnMut(String, &'static str, &'static MasterSpec)) {
        match self.indexed() {
            Some(indexed) => {
                for (stencil, record, spec) in &indexed.rows {
                    for guid in index::identities(record) {
                        found(guid.to_ascii_uppercase(), stencil, spec);
                    }
                }
            }
            None => {
                for stencil in self.stencils {
                    for master in stencil.masters() {
                        for guid in master.identities() {
                            found(guid.to_ascii_uppercase(), stencil.id, master);
                        }
                    }
                }
            }
        }
    }

    /// The shipped stencil and the master of this `BaseID` or `UniqueID` ([`super::MasterSpec`]'s identities, compared whole, in upper case): the stencil that defines it. One table, made
    /// once.
    pub(super) fn by_identity(&self, guid: &str) -> Option<(&'static str, &'static MasterSpec)> {
        let table = self.guids.get_or_init(|| {
            let mut table = HashMap::new();
            // The first stencil that holds a master names it, which is the stencil it is in when it is in one only.
            self.each_identity(|guid, stencil, master| {
                table.entry(guid).or_insert((stencil, master));
            });
            table
        });
        table.get(guid).copied()
    }
}

/// `text` as a lookup compares it: white space round it gone, the ASCII letters in lower case, a space and a hyphen as an underscore.
pub(super) fn simple(text: &str) -> String {
    text.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

/// Whether `text` compares as `wanted`, which is in the form [`simple`] gives already. No string is made: a walk of the catalogue allocates nothing.
pub(super) fn is_simple(text: &str, wanted: &str) -> bool {
    let compared = text.trim().bytes().map(|b| match b {
        b' ' | b'-' => b'_',
        other => other.to_ascii_lowercase(),
    });
    compared.eq(wanted.bytes())
}

/// Whether the master's id or name compares as `wanted`.
fn named_as(master: &MasterSpec, wanted: &str) -> bool {
    is_simple(master.id, wanted) || is_simple(master.name, wanted)
}

/// The first shown master of `masters` whose id or name compares as `wanted`, and the first hidden one met before it: one walk.
fn first_of(masters: impl Iterator<Item = &'static MasterSpec>, wanted: &str) -> (Option<&'static MasterSpec>, Option<&'static MasterSpec>) {
    let mut hidden = None;
    for master in masters {
        if named_as(master, wanted) {
            if !master.is_hidden() {
                return (Some(master), hidden);
            }
            hidden = hidden.or(Some(master));
        }
    }
    (None, hidden)
}

/// The aliases of `families`, in order.
fn aliases(families: &'static [&'static Family]) -> impl Iterator<Item = &'static Alias> {
    families.iter().flat_map(|f| f.aliases.iter())
}

/// The search words of a master of the first batches, as the tables give them.
#[cfg(feature = "stencil-tables")]
fn first_batch_words(master: &str) -> &'static str {
    keywords::of(master)
}

#[cfg(not(feature = "stencil-tables"))]
fn first_batch_words(_: &str) -> &'static str {
    ""
}

/// The catalogue the calling thread's commands read.
pub(super) fn current() -> &'static Catalogue {
    if let Some(installed) = crate::test_support::synthetic::installed() {
        return installed;
    }
    #[cfg(feature = "stencil-tables")]
    if TABLES_ONLY.get() {
        return tables();
    }
    shipped()
}

/// The catalogue of the stencils DiaCraft ships, which answers from the stencil index.
pub(super) fn shipped() -> &'static Catalogue {
    crate::test_support::catalogue_shipped::shipped(from_records)
}

/// The shipped catalogue as every program builds it: the stencils of the index, the basic set from its tables. Where the index cannot be read (the generator's build, after a
/// conflict), the tables.
pub(super) fn from_records() -> &'static Catalogue {
    static FROM_RECORDS: LazyLock<Catalogue> = LazyLock::new(|| {
        let (stencils, from_records) = records::stencils().map_or_else(|| (super::shipped_stencils(), false), |made| (made, true));
        let mut catalogue = Catalogue::with_families(stencils, FAMILIES);
        catalogue.records = index::records();
        catalogue.from_records = from_records;
        catalogue
    });
    &FROM_RECORDS
}

/// The master `id` as the tables define it, with no count of the work of finding it: what a descriptor of the index is built from.
#[cfg(feature = "stencil-tables")]
pub(super) fn table_spec(id: &str) -> Option<&'static MasterSpec> {
    static BY_ID: LazyLock<HashMap<&'static str, &'static MasterSpec>> = LazyLock::new(|| {
        let mut by_id = HashMap::new();
        for spec in super::shipped_stencils().iter().flat_map(|stencil| stencil.masters()).chain(line_ends::MASTERS.iter()) {
            by_id.entry(spec.id).or_insert(spec);
        }
        by_id
    });
    BY_ID.get(id).copied()
}

/// The shipped stencils as the tables give them, with no index: what the generator reads to write the index and the stencil files, so that a stale index never writes itself again.
#[cfg(feature = "stencil-tables")]
fn tables() -> &'static Catalogue {
    static TABLES: LazyLock<Catalogue> = LazyLock::new(|| Catalogue::with_families(super::shipped_stencils(), FAMILIES));
    &TABLES
}

/// Runs `read` with the calling thread's catalogue reading its tables alone, not the stencil index ([`tables`]).
#[cfg(feature = "stencil-tables")]
pub(super) fn with_tables<T>(read: impl FnOnce() -> T) -> T {
    /// Puts the thread back as it was, a panic included.
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            TABLES_ONLY.set(self.0);
        }
    }
    let _back = Back(TABLES_ONLY.replace(true));
    read()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/catalogue/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/stencil/catalogue/seams.rs"]
pub(crate) mod seams;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/catalogue/probes.rs"]
pub(in crate::stencil) mod probes;
