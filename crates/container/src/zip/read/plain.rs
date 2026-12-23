//! The judge [`Archive::read`](crate::zip::Archive::read) uses, for a package whose names are plain names compared exactly.

use crate::ContainerError;
use crate::limits::Limits;
use crate::work::Work;

use super::{Entry, Judge, Verdict};

/// The judge [`Archive::read`](crate::zip::Archive::read) uses, for a package whose names are plain names compared exactly. Every row is kept,
/// folders included, under the name it has, with the part limit as its cap and counted. Refused, for the name a row has and for its
/// name as written when a Unicode path field replaced it: a leading slash, a backslash, a drive letter or a `..` segment
/// (`path_traversal`); an empty name, and one longer than the name limit (`invalid_part_name`); a Unicode path that is a folder where the
/// name as written is not, or the other way (`invalid_part_name`); and two rows with one name, by either name (`duplicate_part`).
#[derive(Debug, Clone)]
pub struct Plain {
    max_name: usize,
    cap: u64,
    /// The names as written that a Unicode path field replaced, with the index of their row among those kept.
    written: Vec<(String, usize)>,
}

impl Plain {
    /// The judge for one read within these limits (it keeps what the rows of that read wrote, for the duplicate rule).
    pub fn new(limits: &Limits) -> Plain {
        Plain { max_name: limits.max_part_name_bytes, cap: limits.max_part_bytes, written: Vec::new() }
    }
}

impl Judge for Plain {
    type Error = ContainerError;

    fn entry(&mut self, entry: &Entry, kept: &[Entry]) -> Result<Verdict, ContainerError> {
        if let Some(written) = &entry.written {
            check_plain_name(written, self.max_name)?;
            if entry.name.ends_with('/') != entry.folder {
                return Err(ContainerError::InvalidPartName {
                    name: entry.name.chars().take(64).collect(),
                    reason: "a Unicode path that is a folder where the name as written is not, or the other way",
                });
            }
        }
        check_plain_name(&entry.name, self.max_name)?;
        if let Some(written) = &entry.written {
            self.written.push((written.clone(), kept.len()));
        }
        Ok(Verdict::Keep { rename: None, cap: self.cap, counted: true })
    }

    /// Two rows with one name, exactly, by the names kept or the names as written: one sort and one pass, each comparison of two names
    /// counted in [`Work::name_comparisons`].
    fn listed(&mut self, kept: &[Entry], work: &mut Work) -> Result<(), ContainerError> {
        let mut names: Vec<(&str, usize)> = kept.iter().enumerate().map(|(i, e)| (e.name.as_str(), i)).collect();
        names.extend(self.written.iter().map(|(name, owner)| (name.as_str(), *owner)));
        let mut comparisons = 0u64;
        names.sort_unstable_by(|a, b| {
            comparisons = comparisons.saturating_add(1);
            a.cmp(b)
        });
        let mut found = None;
        for pair in names.windows(2) {
            comparisons = comparisons.saturating_add(1);
            if let [(first, a), (second, b)] = pair
                && first == second
                && a != b
            {
                found = Some(ContainerError::DuplicatePart { first: (*first).to_owned(), second: (*second).to_owned() });
                break;
            }
        }
        work.name_comparisons = work.name_comparisons.saturating_add(comparisons);
        found.map_or(Ok(()), Err)
    }
}

/// A name a plain package may hold.
fn check_plain_name(name: &str, max_name: usize) -> Result<(), ContainerError> {
    let bytes = name.as_bytes();
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    let bare = name.strip_suffix('/').unwrap_or(name);
    if name.starts_with('/') || name.contains('\\') || drive || bare.split('/').any(|segment| segment == "..") {
        return Err(ContainerError::PathTraversal { name: name.to_owned() });
    }
    if bare.is_empty() {
        return Err(ContainerError::InvalidPartName { name: name.to_owned(), reason: "empty" });
    }
    if bare.len() > max_name {
        return Err(ContainerError::InvalidPartName { name: name.chars().take(64).collect(), reason: "longer than the limit" });
    }
    Ok(())
}
