//! The judging of a package part by what it is called: a macro project, a file of an embedded object, or the role of an `.odg` entry.
//!
//! A part's role says it too. One rule for every reader and writer of every format, so that a change of it goes into one place. A name that only looks like one of these is an ordinary part.

use super::{Part, PartRole};

/// The folders of a VSDX package that hold embedded objects and ActiveX controls, lower case.
pub const VSDX_OBJECT_FOLDERS: [&str; 2] = ["/visio/embeddings/", "/visio/activex/"]; // brand-ok: part names the format defines

/// How the names of a VBA project's parts end, lower case: the project, its data part and its signature.
const VBA_PART_NAMES: [&str; 3] = ["vbaproject.bin", "vbadata.xml", "vbaprojectsignature.bin"];

/// Whether `part` is a macro project or a part of one: by its role or by its name ([`is_macro_name`]). Either says it is.
pub fn is_macro_part(part: &Part) -> bool {
    matches!(part.role, PartRole::MacroProject | PartRole::MacroSignature | PartRole::MacroData) || is_macro_name(&part.name)
}

/// Whether `name` is the name of a part of a macro project: a VBA project, data or signature part of a VSDX package (in any folder), or an entry of an `.odg` package under
/// `Basic/` or `Scripts/`, or its macro signatures. **Compared ASCII case-insensitively, and a leading slash says nothing**: a program that unzips on a case-folding file
/// system sees the same entry, and a part of a VSDX package is named with the slash.
pub fn is_macro_name(name: &str) -> bool {
    let folded = name.trim_start_matches('/').to_ascii_lowercase();
    VBA_PART_NAMES.iter().any(|end| folded.ends_with(end))
        || folded.starts_with("basic/")
        || folded.starts_with("scripts/")
        || folded == "meta-inf/macrosignatures.xml"
}

/// Whether `part` is a file of an embedded object: by its role (an embedding, an object's own file or the picture that stands for it), or by its name, whatever its format:
/// an `Object N` entry or folder or an entry of `ObjectReplacements/` of an `.odg` package (whose reader gives the file of an OLE object no role), or a part under one of
/// [`VSDX_OBJECT_FOLDERS`]. The names are compared as [`is_macro_name`] compares them.
pub fn is_object_part(part: &Part) -> bool {
    if matches!(part.role, PartRole::Embedding | PartRole::ObjectFile | PartRole::ObjectReplacement) {
        return true;
    }
    let folded = part.name.trim_start_matches('/').to_ascii_lowercase();
    folded.starts_with("objectreplacements/")
        || after_object_number(&folded, "object ").is_some_and(|tail| tail.is_empty() || tail.starts_with('/'))
        || VSDX_OBJECT_FOLDERS.iter().any(|folder| folded.starts_with(folder.trim_start_matches('/')))
}

/// What an entry of an `.odg` package is for, **by its name**: a thumbnail, a macro project or its signatures, a document signature, an object's file or its
/// replacement picture, an embedded font, or anything else. A name ending in `/` is a folder of the same role as the files in it. The names of a macro project and its
/// signatures are compared ASCII case-insensitively, so that a name that differs in case only is no way round the rule; the others are as the package spells them.
pub fn odf_role_of(name: &str) -> PartRole {
    let folded = name.to_ascii_lowercase();
    if name.starts_with("Thumbnails/") && !name.ends_with('/') {
        PartRole::Thumbnail
    } else if folded == "meta-inf/macrosignatures.xml" {
        PartRole::MacroSignature
    } else if folded.starts_with("basic/") || folded.starts_with("scripts/") {
        PartRole::MacroProject
    } else if name == "META-INF/documentsignatures.xml" {
        PartRole::Signature
    } else if name.starts_with("ObjectReplacements/") {
        PartRole::ObjectReplacement
    } else if after_object_number(name, "Object ").is_some_and(|tail| tail.starts_with('/')) {
        PartRole::ObjectFile
    } else if name.starts_with("Fonts/") {
        PartRole::Font
    } else {
        PartRole::Other
    }
}

/// What follows `<word><n>` at the start of `name`, when `name` starts with it and `<n>` is a number: `word` is `Object ` as the package spells it, or folded.
fn after_object_number<'n>(name: &'n str, word: &str) -> Option<&'n str> {
    let rest = name.strip_prefix(word)?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    rest.get(digits..)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/package/judge/tests.rs"]
mod tests;
