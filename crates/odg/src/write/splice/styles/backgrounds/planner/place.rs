//! Places the foreground pages of the plan on the master pages they name after the save.

use std::collections::HashMap;
use std::sync::Arc;

use super::Planner;
use super::one_size;
use crate::write::{Paper, WriteError};

use diacraft_doc::Page;

impl<'a, 'w> Planner<'a, 'w> {
    /// The master page each foreground page the plan places names after the save, by the page's place.
    pub(super) fn place_pages(&mut self, users: &mut HashMap<String, usize>) -> Result<HashMap<usize, String>, WriteError> {
        let doc = self.i.doc;
        let mut named = HashMap::new();
        let on = self.pages_on_masters();
        self.work.charge_steps(doc.pages.len())?;
        for (at, page) in doc.pages.iter().enumerate() {
            self.place_page(at, page, &on, &mut named, users)?;
        }
        Ok(named)
    }

    /// A page of the file on each master page, by the master page's name, as the file is.
    fn pages_on_masters(&self) -> HashMap<&'a str, usize> {
        let doc = self.i.doc;
        let mut on: HashMap<&str, usize> = HashMap::new();
        for at in 0..doc.pages.len() {
            if let (Some(h), Some(m)) = (self.i.diff.structure.matched.get(at).copied().flatten(), self.current_master(at))
                && let Some(info) = self.i.masters.get(m)
            {
                on.entry(info.name.as_str()).or_insert(h);
            }
        }
        on
    }

    /// The master page the foreground page at `at` names after the save; `on` holds a page of the file on each master page.
    fn place_page(
        &mut self,
        at: usize,
        page: &Arc<Page>,
        on: &HashMap<&'a str, usize>,
        named: &mut HashMap<usize, String>,
        users: &mut HashMap<String, usize>,
    ) -> Result<(), WriteError> {
        if page.background {
            return Ok(());
        }
        self.work.charge_steps(1)?;
        let matched = self.i.diff.structure.matched.get(at).copied().flatten();
        let current = self.current_master(at);
        let (target, base) = (self.target(at), self.base_back(at));
        let has_back = current.is_some_and(|c| self.i.masters.get(c).is_some_and(|i| i.page.is_some() || i.copy_of.is_some()));
        if matched.is_some() && target.is_none() && base.is_none() && !has_back {
            return Ok(());
        }
        self.out.handled.insert(at);
        let now = self.content_place(at).and_then(|k| self.i.content.pages.get(k)).and_then(|p| p.master.clone());
        let assign = matched.is_none()
            || self.resized(at)
            || self.back_changed(at)
            || current.is_some_and(|c| self.gone.contains(&c))
            || target.is_some_and(|t| self.held_master(t).is_none() || self.resized(t));
        let name = match (&now, assign) {
            (Some(now), false) => now.clone(),
            _ => {
                let size = self.size(at)?;
                match target {
                    Some(t) => {
                        let of_back = self.size(t)?;
                        if one_size(&size, &of_back) { self.name_of(t)? } else { self.copy_for(t, &size, at)? }
                    }
                    None => self.blank_for(&size, at, current)?,
                }
            }
        };
        if let Some(now) = &now
            && let Some(count) = users.get_mut(now.as_str())
        {
            *count = count.saturating_sub(1);
        }
        *users.entry(name.clone()).or_insert(0) += 1;
        match (matched.and(self.content_place(at)), &now) {
            (Some(k), now) if now.as_deref() != Some(name.as_str()) => {
                self.out.pages.push((k, name.clone()));
                self.out.repointed.insert(at);
            }
            (Some(_), _) => {}
            (None, _) => {
                self.out.added.insert(at, name.clone());
            }
        }
        // The layout of a master page of a background page, or of a copy, need not have the page's own margins and orientation: the document file is told whose it has.
        if let Some(t) = target {
            self.work.charge_steps(self.copies.len())?;
            let paper = if self.names.get(&t) == Some(&name) {
                Some(Paper::Model(t))
            } else if let Some((.., made_for)) = self.copies.iter().find(|(_, _, copy, _)| *copy == name) {
                Some(Paper::Model(*made_for))
            } else if now.as_deref() == Some(name.as_str()) {
                matched.map(Paper::Held)
            } else {
                on.get(name.as_str()).copied().map(Paper::Held)
            };
            if let Some(paper) = paper {
                self.out.entries.papers.insert(at, paper);
            }
        }
        named.insert(at, name);
        Ok(())
    }
}
