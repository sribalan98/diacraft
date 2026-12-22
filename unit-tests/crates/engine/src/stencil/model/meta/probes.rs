//! Readers of the translation keys of a master for the tests.

use super::MasterSpec;

impl MasterSpec {
    /// The keys a translation table looks the words of the Shape Data rows the catalogue holds up by: `(row, label key, prompt key)`. **Keys hold the stable ids of a master and its rows and
    /// never a displayed word**, so that a renamed label keeps its key. A master's own name is not among them: it is keyed by the master's id in the one name table (`names.rs`).
    pub fn data_keys(&self) -> Vec<(&'static str, String, String)> {
        let rows = self.table_catalog().map_or(&[][..], |c| c.data);
        rows.iter()
            .map(|f| (f.row, format!("master.{}.data.{}.label", self.id, f.row), format!("master.{}.data.{}.prompt", self.id, f.row)))
            .collect()
    }

    /// The keys of the shortcut-menu items the catalogue holds: `(row, menu key)`.
    pub fn action_keys(&self) -> Vec<(&'static str, String)> {
        let rows = self.table_catalog().map_or(&[][..], |c| c.actions);
        rows.iter().map(|a| (a.row, format!("master.{}.action.{}.menu", self.id, a.row))).collect()
    }
}
