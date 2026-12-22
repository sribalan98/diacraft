//! The nodes being listed.

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::DataSet;

use super::{ItemAt, ShapeField, Source, key_of, listed_columns, numbers};

/// The most fields that are listed, over all the nodes.
pub(crate) const MAX_PAGE_FIELDS: usize = 512;

/// The title of the node of the Shape Data fields that no data set names.
pub const SHAPE_DATA: &str = "Shape Data";

/// A field being counted, however many nodes list it.
pub(super) struct Tally {
    /// Whether every shape that holds it holds it as a number.
    pub(super) number: bool,
    /// Whether the columns that name it hold numbers: what the field holds where no shape holds it.
    pub(super) column_number: bool,
    pub(super) holders: usize,
    /// How many of the holders a change that names no shapes reaches: those not on a locked layer.
    pub(super) reached: usize,
    pub(super) with: usize,
    pub(super) item: Option<ItemAt>,
}

/// A node being listed.
pub(super) struct Listed {
    pub(super) source: Source,
    pub(super) title: String,
    /// Each field's name, as its node spells it, and the place of the field it counts in `Listing::tallies`.
    pub(super) entries: Vec<(String, usize)>,
}

/// The nodes being listed.
#[derive(Default)]
pub(super) struct Listing {
    pub(super) tallies: Vec<Tally>,
    /// By the name as it is compared, the place of a field in `tallies`.
    pub(super) places: HashMap<String, usize>,
    pub(super) nodes: Vec<Listed>,
    /// How many rows the nodes have.
    pub(super) rows: usize,
    /// The names that data sets' columns name, listed or not: Shape Data has none of them.
    pub(super) named: HashSet<String>,
    /// How many columns are past the limit.
    pub(super) columns_left_out: usize,
    /// The names of Shape Data past the limit.
    pub(super) fields_left_out: HashSet<String>,
}

impl Listing {
    /// The field compared as `key`, made when it is new.
    fn tally(&mut self, key: &str, column_number: bool) -> usize {
        if let Some(at) = self.places.get(key) {
            if let Some(tally) = self.tallies.get_mut(*at) {
                tally.column_number &= column_number;
            }
            return *at;
        }
        self.places.insert(key.to_owned(), self.tallies.len());
        self.tallies.push(Tally { number: true, column_number, holders: 0, reached: 0, with: 0, item: None });
        self.tallies.len() - 1
    }

    /// A node for a data set, with its columns.
    pub(super) fn data_set(&mut self, set: &DataSet) {
        let mut entries = Vec::new();
        for column in listed_columns(set) {
            let key = key_of(&column.display_name);
            self.named.insert(key.clone());
            if self.rows >= MAX_PAGE_FIELDS {
                self.columns_left_out += 1;
                continue;
            }
            self.rows += 1;
            let at = self.tally(&key, numbers(column.kind));
            entries.push((column.display_name.to_string(), at));
        }
        self.nodes.push(Listed { source: Source::DataSet(set.id()), title: set.name().to_owned(), entries });
    }

    /// The field a shape holds, in the row of Shape Data it makes when no data set names it. `None` for a field past the limit.
    pub(super) fn held(&mut self, field: &ShapeField) -> Option<&mut Tally> {
        let at = match self.places.get(&field.key).copied() {
            Some(at) => at,
            None if self.named.contains(&field.key) => return None,
            None if self.rows >= MAX_PAGE_FIELDS => {
                self.fields_left_out.insert(field.key.clone());
                return None;
            }
            None => {
                self.rows += 1;
                let at = self.tally(&field.key, true);
                if !matches!(self.nodes.last(), Some(Listed { source: Source::ShapeData, .. })) {
                    self.nodes.push(Listed { source: Source::ShapeData, title: SHAPE_DATA.to_owned(), entries: Vec::new() });
                }
                if let Some(node) = self.nodes.last_mut() {
                    node.entries.push((field.label.clone(), at));
                }
                at
            }
        };
        self.tallies.get_mut(at)
    }
}
