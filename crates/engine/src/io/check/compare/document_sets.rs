//! What a document holds beside its pages, masters and styles: its validation, its shape data sets and DiaCraft's own data.

use std::collections::HashMap;

use diacraft_doc::{Issue, RawElement, RawNode, Rule, RuleSet};

use super::super::class::Class;
use super::super::meter::Stop;
use super::Compare;

impl Compare<'_> {
    /// The sets of the document, each against the file's. What does not come back is told: the data sets in their own class ([`Compare::data_sets`]), the rest as data kept
    /// beside the cells.
    pub(super) fn document_sets(&mut self) -> Result<(), Stop> {
        self.validation_sets()?;
        self.shape_data_sets()?;
        self.own_data()?;
        self.data_sets()
    }

    /// The rule sets and issues of the validation, by `ID`, its properties and what it keeps beside them.
    fn validation_sets(&mut self) -> Result<(), Stop> {
        let (before, after) = (self.before, self.after);
        let (wanted, found) = (&before.validation, &after.validation);
        if wanted.is_empty() {
            return Ok(());
        }
        let rules: usize = wanted.rule_sets.iter().map(|set| set.rules.len()).sum();
        let lists = [wanted.rule_sets.len(), found.rule_sets.len(), wanted.issues.len(), found.issues.len()];
        self.step(lists.iter().fold(rules, |sum, n| sum.saturating_add(*n)))?;
        let sets: HashMap<u32, &RuleSet> = found.rule_sets.iter().map(|set| (set.id, &**set)).collect();
        let lost = wanted.rule_sets.iter().filter(|set| !sets.get(&set.id).is_some_and(|other| self.same_rule_set(set, other))).count();
        self.count(Class::KeptData, items(lost), || format!("{lost} rule sets of the validation are not in the file as they were"));
        let issues: HashMap<u32, &Issue> = found.issues.iter().map(|issue| (issue.id, &**issue)).collect();
        let lost = wanted.issues.iter().filter(|issue| !issues.get(&issue.id).is_some_and(|other| self.same_issue(issue, other))).count();
        self.count(Class::KeptData, items(lost), || format!("{lost} issues of the validation are not in the file as they were"));
        let properties_lost = wanted.properties.is_some() && wanted.properties != found.properties;
        if properties_lost || !self.kept_kept(&wanted.kept, &found.kept) {
            self.count(Class::KeptData, 1, || "what the validation holds beside its rules and issues".to_owned());
        }
        Ok(())
    }

    /// Whether a rule set of the file is the drawing's: every field, every rule in order, and what they keep.
    fn same_rule_set(&self, wanted: &RuleSet, found: &RuleSet) -> bool {
        wanted.name == found.name
            && wanted.name_u == found.name_u
            && wanted.description == found.description
            && wanted.enabled == found.enabled
            && wanted.hidden == found.hidden
            && wanted.rules.len() == found.rules.len()
            && wanted.rules.iter().zip(&found.rules).all(|(rule, other)| self.same_rule(rule, other))
            && self.kept_kept(&wanted.kept, &found.kept)
    }

    /// Whether a rule of the file is the drawing's.
    fn same_rule(&self, wanted: &Rule, found: &Rule) -> bool {
        wanted.id == found.id
            && wanted.name_u == found.name_u
            && wanted.category == found.category
            && wanted.description == found.description
            && wanted.target == found.target
            && wanted.ignored == found.ignored
            && wanted.filter == found.filter
            && wanted.test == found.test
            && self.kept_kept(&wanted.kept, &found.kept)
    }

    /// Whether an issue of the file is the drawing's.
    fn same_issue(&self, wanted: &Issue, found: &Issue) -> bool {
        wanted.ignored == found.ignored
            && wanted.page == found.page
            && wanted.shape == found.shape
            && wanted.rule_set == found.rule_set
            && wanted.rule == found.rule
            && self.kept_kept(&wanted.kept, &found.kept)
    }

    /// The shape data sets, by name, and what the drawing keeps beside them.
    fn shape_data_sets(&mut self) -> Result<(), Stop> {
        let (before, after) = (self.before, self.after);
        let (wanted, found) = (&before.shape_data_sets, &after.shape_data_sets);
        if wanted.is_empty() {
            return Ok(());
        }
        let fields: usize = wanted.sets.iter().map(|set| set.fields.len()).sum();
        self.step(wanted.sets.len().saturating_mul(found.sets.len().max(1)).saturating_add(fields))?;
        let lost = wanted
            .sets
            .iter()
            .filter(|set| !found.set(&set.name).is_some_and(|other| set.fields == other.fields && self.kept_kept(&set.kept, &other.kept)))
            .count();
        self.count(Class::KeptData, items(lost), || format!("{lost} shape data sets are not in the file as they were"));
        let rest_lost = wanted.version.is_some() && wanted.version != found.version
            || wanted.log.is_some() && wanted.log != found.log
            || !self.kept_kept(&wanted.kept, &found.kept)
            || !self.kept_kept(&wanted.defns_kept, &found.defns_kept);
        if rest_lost {
            self.count(Class::KeptData, 1, || "what the shape data sets hold beside the sets".to_owned());
        }
        Ok(())
    }

    /// DiaCraft's own data: each element of the drawing's is in the file's.
    fn own_data(&mut self) -> Result<(), Stop> {
        let (before, after) = (self.before, self.after);
        let Some(wanted) = before.diacraft.as_deref() else { return Ok(()) };
        let found: Vec<&RawElement> = after.diacraft.as_deref().map(|data| elements(data).collect()).unwrap_or_default();
        self.step(wanted.children.len().saturating_mul(found.len().max(1)))?;
        let lost = elements(wanted)
            .filter(|element| {
                !found
                    .iter()
                    .any(|other| element.name == other.name && self.attrs_kept(&element.attrs, &other.attrs) && element.children == other.children)
            })
            .count();
        self.count(Class::KeptData, items(lost), || format!("{lost} of DiaCraft's own settings are not in the file as they were"));
        Ok(())
    }
}

/// The elements directly in `data`.
fn elements(data: &RawElement) -> impl Iterator<Item = &RawElement> {
    data.children.iter().filter_map(|node| match node {
        RawNode::Element(element) => Some(element),
        _ => None,
    })
}

/// A number of items as the tally counts them.
fn items(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}
