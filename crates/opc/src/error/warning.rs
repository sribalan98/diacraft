//! A thing found while reading that is not an error.

use std::fmt;

/// A thing found while reading that is not an error. The reader keeps the data and says what it saw (the spec's "report it").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// Bytes after the end record and its comment, ignored: how many. The record was the last one in the final 65,557
    /// bytes whose comment ends inside the file, because none ended exactly at the end.
    BytesAfterEndRecord { count: usize },
    /// A directory item such as `visio/pages/`: not a part. Dropped.
    DirectoryItem { name: String },
    /// More directory items than are named one by one: how many were dropped without a name. Dropped all the same.
    MoreDirectoryItems { count: usize },
    /// A relationships part whose source part is not in the package: kept as a part, and reported. `part` is the relationships
    /// part.
    OrphanRelationships { part: String },
    /// More relationships parts with no source part than are named one by one: how many were reported without a name. They are parts
    /// and are kept all the same.
    MoreOrphanRelationships { count: usize },
    /// Two `Default` rows for one extension: the first wins (R6 allows one).
    DuplicateDefault { extension: String },
    /// Two `Override` rows for one part name: the first wins (R6 allows one).
    DuplicateOverride { part_name: String },
    /// A `Default` or `Override` row without both of its attributes: skipped.
    IncompleteContentTypeEntry { element: String },
    /// A `Relationship` without `Id`, `Type` or `Target`: skipped. `part` is the relationships part.
    IncompleteRelationship { part: String },
    /// Two relationships in one part with the same `Id` (R11 requires unique): both are kept, and a lookup by `Id` finds the first.
    DuplicateRelationshipId { part: String, id: String },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Warning::BytesAfterEndRecord { count } => write!(f, "{count} bytes after the end record of the archive were ignored"),
            Warning::DirectoryItem { name } => write!(f, "directory item \"{}\" is not a part and was dropped", name.escape_debug()),
            Warning::MoreDirectoryItems { count } => write!(f, "{count} more directory items are not parts and were dropped"),
            Warning::OrphanRelationships { part } => {
                write!(f, "\"{}\" holds relationships for a part that is not in the package", part.escape_debug())
            }
            Warning::MoreOrphanRelationships { count } => {
                write!(f, "{count} more relationships parts are for parts that are not in the package")
            }
            Warning::DuplicateDefault { extension } => {
                write!(f, "two Default rows for extension \"{}\": the first is used", extension.escape_debug())
            }
            Warning::DuplicateOverride { part_name } => write!(f, "two Override rows for \"{}\": the first is used", part_name.escape_debug()),
            Warning::IncompleteContentTypeEntry { element } => {
                write!(f, "a {} row of [Content_Types].xml lacks an attribute and was skipped", element.escape_debug())
            }
            Warning::IncompleteRelationship { part } => {
                write!(f, "a relationship in \"{}\" lacks Id, Type or Target and was skipped", part.escape_debug())
            }
            Warning::DuplicateRelationshipId { part, id } => {
                write!(f, "\"{}\" has two relationships with Id \"{}\"", part.escape_debug(), id.escape_debug())
            }
        }
    }
}
