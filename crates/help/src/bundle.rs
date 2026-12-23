//! A help tree read for use: the English topics, the tables, and the catalogs of the other languages.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::catalog::{Catalog, translate};
use crate::header::Alias;
use crate::host;
use crate::md::{Topic, parse};
use crate::tables::{Map, Sections, Tips};
use crate::{Code, MAX_BUNDLE_BYTES, MAX_TOPICS, Problem};

/// The texts of a help tree, as the host has them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts<'a> {
    /// The topics: file name (for the problems) and text.
    pub topics: &'a [(&'a str, &'a str)],
    /// `tips.tsv`.
    pub tips: &'a str,
    /// `map.tsv`.
    pub map: &'a str,
    /// `sections.tsv`.
    pub sections: &'a str,
    /// Catalogs: locale, topic id and text.
    pub catalogs: &'a [(&'a str, &'a str, &'a str)],
}

/// A help tree read: what could be read of it, and what was skipped.
#[derive(Debug, Default)]
pub struct Bundle {
    topics: BTreeMap<String, Topic>,
    /// The id of each merged topic, to the id of the topic that lists it.
    aliases: BTreeMap<String, String>,
    catalogs: BTreeMap<(String, String), Catalog>,
    tips: Tips,
    map: Map,
    sections: Sections,
    problems: Vec<(String, Problem)>,
}

impl Bundle {
    /// The id of the topic that `id` names: `id` itself, or that of the topic that lists it in `aliases`. An id that is neither is given back as it is.
    pub fn resolve<'a>(&'a self, id: &'a str) -> &'a str {
        if self.topics.contains_key(id) {
            return id;
        }
        self.aliases.get(id).map_or(id, String::as_str)
    }

    /// The English topic `id`, or the one that lists `id` in `aliases`.
    pub fn topic(&self, id: &str) -> Option<&Topic> {
        self.topics.get(self.resolve(id))
    }

    /// The ids of the topics, in alphabetical order.
    pub fn ids(&self) -> Vec<&str> {
        self.topics.keys().map(String::as_str).collect()
    }

    /// The topic `id` in `locale` (a tag such as `de` or `pt-br`): the English topic with the catalog's translations in it, or the English topic when there is no catalog.
    pub fn translated(&self, id: &str, locale: &str) -> Option<Topic> {
        let id = self.resolve(id);
        let topic = self.topics.get(id)?;
        Some(match self.catalogs.get(&(locale.to_owned(), id.to_owned())) {
            Some(catalog) => translate(topic, catalog).topic,
            None => topic.clone(),
        })
    }

    /// The catalog of the topic `id` in `locale`.
    pub fn catalog(&self, locale: &str, id: &str) -> Option<&Catalog> {
        self.catalogs.get(&(locale.to_owned(), self.resolve(id).to_owned()))
    }

    /// The tips table.
    pub fn tips(&self) -> &Tips {
        &self.tips
    }

    /// The help map.
    pub fn map(&self) -> &Map {
        &self.map
    }

    /// The sections of the help home.
    pub fn sections(&self) -> &Sections {
        &self.sections
    }

    /// What was skipped when the tree was read, each with the file it was in. The host logs these; a checker fails on any.
    pub fn problems(&self) -> &[(String, Problem)] {
        &self.problems
    }
}

/// Reads a help tree from texts. A topic that cannot be read is skipped with its problem, at most [`MAX_TOPICS`] topics and [`MAX_BUNDLE_BYTES`] of them are kept, and a row
/// of a table or a catalog that breaks a rule is skipped: the rest is read.
pub fn from_parts(parts: &Parts<'_>) -> Bundle {
    let mut bundle = Bundle::default();
    let mut bytes = 0usize;
    // What the topics list in `aliases`, taken once every id is known: a topic's own id wins over an alias of it.
    let mut claims: Vec<(&str, String, Vec<Alias>)> = Vec::new();
    for (file, text) in parts.topics {
        if bundle.topics.len() >= MAX_TOPICS || bytes.saturating_add(text.len()) > MAX_BUNDLE_BYTES {
            bundle.problems.push(((*file).to_owned(), Problem::new(0, Code::BundleTooLarge, "")));
            break;
        }
        bytes += text.len();
        match parse(text) {
            Err(problem) => bundle.problems.push(((*file).to_owned(), problem)),
            Ok(parsed) => {
                bundle.problems.extend(parsed.problems.into_iter().map(|p| ((*file).to_owned(), p)));
                match bundle.topics.entry(parsed.topic.header.id.clone()) {
                    Entry::Occupied(taken) => bundle.problems.push(((*file).to_owned(), Problem::new(0, Code::TopicDuplicate, taken.key()))),
                    Entry::Vacant(free) => {
                        if !parsed.topic.header.aliases.is_empty() {
                            claims.push((file, free.key().clone(), parsed.topic.header.aliases.clone()));
                        }
                        free.insert(parsed.topic);
                    }
                }
            }
        }
    }
    read_aliases(&mut bundle, claims);
    let (tips, problems) = Tips::parse(parts.tips);
    bundle.tips = tips;
    bundle.problems.extend(problems.into_iter().map(|p| ("tips.tsv".to_owned(), p)));
    let (map, problems) = Map::parse(parts.map);
    bundle.map = map;
    bundle.problems.extend(problems.into_iter().map(|p| ("map.tsv".to_owned(), p)));
    let (sections, problems) = Sections::parse(parts.sections);
    bundle.sections = sections;
    bundle.problems.extend(problems.into_iter().map(|p| ("sections.tsv".to_owned(), p)));
    for (locale, id, text) in parts.catalogs {
        let (catalog, problems) = Catalog::parse(text, is_rtl(locale));
        bundle.problems.extend(problems.into_iter().map(|p| (format!("{locale}/{id}.tsv"), p)));
        bundle.catalogs.insert(((*locale).to_owned(), (*id).to_owned()), catalog);
    }
    bundle
}

/// Keeps the claims of `aliases` that stand: an alias that is the id of a topic (one of the tree, or one the program makes), or that an earlier topic lists, is left out with
/// its problem.
fn read_aliases(bundle: &mut Bundle, claims: Vec<(&str, String, Vec<Alias>)>) {
    for (file, owner, aliases) in claims {
        for alias in aliases {
            let code = if bundle.topics.contains_key(&alias.id) || host::GENERATED_TOPICS.contains(&alias.id.as_str()) {
                Code::AliasTaken
            } else {
                match bundle.aliases.entry(alias.id.clone()) {
                    Entry::Vacant(free) => {
                        free.insert(owner.clone());
                        continue;
                    }
                    Entry::Occupied(_) => Code::AliasRepeated,
                }
            };
            bundle.problems.push((file.to_owned(), Problem::new(0, code, &alias.id)));
        }
    }
}

/// Whether a language is written right to left, by its tag's primary subtag.
fn is_rtl(locale: &str) -> bool {
    let primary = locale.split(['-', '_']).next().unwrap_or_default();
    ["ar", "he", "fa", "ur"].iter().any(|r| primary.eq_ignore_ascii_case(r))
}
