//! DiaCraft's data in VSDX files: the data of the other format, carried as keyed and stamped items in DiaCraft's solution part.
//!
//! `docs/diacraft-format.md` 7.2 is the format: the solution part and its `Data`, the kinds of item with their keys and fragments, the
//! stamps, DiaCraft's own parts (`/diacraft/blob<n>.<ext>`, each linked by a relationship of the type [`BLOB_REL_TYPE`]), the caps, and how
//! a reader judges each item; are the rules. No cell is copied: the cells are written
//! natively, and the file draws the same without the part. `shell.rs` makes and puts back what of an object rides, `stamp.rs` stamps it,
//! `write.rs` makes the items and `read.rs` judges them. A read never fails the drawing for what the carrier holds.

mod kind;
mod natively;
mod read;
mod shell;
mod size;
mod stamp;
mod write;

use diacraft_opc::xml::El;

pub(crate) use self::read::{Item, known_items};
pub(crate) use self::write::{Built, MacroRule, PicturePlace, build, data_element, data_version, same};
pub(crate) use kind::Kind;
pub(crate) use natively::Natively;

/// The relationship type from the solution part to a part of DiaCraft's. A URI, as every relationship type is: DiaCraft's namespace and `:blob` (`diacraft_doc::DIACRAFT_URN`).
pub const BLOB_REL_TYPE: &str = "urn:app.diacraft:extension:blob";

/// The folder DiaCraft's parts are named in, with its slash.
pub(crate) const BLOB_DIR: &str = "/diacraft/";

/// The most parts of DiaCraft's own one file carries: **a relationships part is at most 4 MiB** (the package's cap for a part of its own kind), and a row of the solution part's, to a part named
/// `/diacraft/blob<n>.<ext>`, is about 130 bytes, so 30,000 rows are 3.9 MB. More is refused at the save, in words (`write.rs`), and a reader that finds more refuses the relationships part as any.
pub(crate) const MAX_CARRIED_PARTS: usize = 30_000;

/// The local name of an item.
pub(crate) const ITEM: &str = "item";

/// The most bytes an entry name of the other format may have: the container's.
const MAX_ENTRY_NAME_BYTES: usize = diacraft_container::limits::MAX_PART_NAME_BYTES;

/// The entries an `.odg` package makes itself and a model never holds as parts, which a carried part may not take the name of (compared ASCII case-insensitively), and the folder of
/// DiaCraft's own entries there.
const ODF_RESERVED: [&str; 4] = ["mimetype", "content.xml", "styles.xml", "meta-inf/manifest.xml"];
const ODF_OWN_FOLDER: &str = "diacraft/";

/// The entries an `.odg` package makes itself from the model's fields **or takes whole from a part of the model of that name** (the `.odg` reader holds a `meta.xml` that is not
/// of the shape the fields hold, and a `settings.xml` past the cap of a small part, as parts of bytes, and the `.odg` model writer writes such a part in the place of the one it would make).
/// A carried part may have **exactly** such a name (a drawing read from an `.odg` holding one could not be saved as a VSDX file); another spelling of it is refused as a
/// reserved name is, since it would stand beside the part the writer makes and take its place where names are compared without case.
const ODF_STAND_INS: [&str; 2] = ["meta.xml", "settings.xml"];

/// Whether a part, by the name the package gives it (absolute, with its slash), may be one of DiaCraft's own: **under `/diacraft/`** (compared ASCII case-insensitively), not a folder and not a
/// relationships part. A relationship of the type of a part of DiaCraft's own that leads anywhere else (a page, a master, the document) is no part of DiaCraft's, whatever it says: the
/// reader never reads such a part as bytes the data names, and **a save never takes it out** (it is another part's, and is kept as the file has it).
pub(crate) fn is_blob_target(name: &str) -> bool {
    let folded = name.to_ascii_lowercase();
    folded.starts_with(BLOB_DIR) && folded.len() > BLOB_DIR.len() && !folded.ends_with('/') && !diacraft_opc::name::is_rels_part(&folded)
}

/// Whether a DiaCraft solution part is the model's: it holds nothing but its `Data`, its relationships are all to parts of DiaCraft's own, and no other relationship of the package
/// names one of those parts.
pub(crate) fn solution_is_ours(only_data: bool, well_formed: bool, no_rows: bool, named_elsewhere: bool) -> bool {
    only_data && well_formed && (no_rows || !named_elsewhere)
}

/// Whether `name` is an entry name an OpenDocument package may hold, and a part of the other format may carry: **the rules of the container that writes one** (a name with `..` as a
/// segment, a leading slash, a backslash or a drive letter reaches outside the package or is no name), with a segment never empty or a control character, and not the name of an
/// entry the package makes itself or of the folder of DiaCraft's own, but for the two parts the package takes from the model as they are ([`ODF_STAND_INS`], spelt exactly). A folder's
/// name ends in a slash. Used before a name is ever written into an `.odg`, and before a part is put in the model.
pub(crate) fn odf_entry_name_ok(name: &str) -> bool {
    let bare = name.strip_suffix('/').unwrap_or(name);
    let bytes = name.as_bytes();
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    if bare.is_empty()
        || name.len() > MAX_ENTRY_NAME_BYTES
        || name.starts_with('/')
        || name.contains('\\')
        || drive
        || name.chars().any(|c| c.is_control())
        || bare.split('/').any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return false;
    }
    if ODF_STAND_INS.contains(&name) {
        return true;
    }
    let folded = bare.to_ascii_lowercase();
    !(ODF_RESERVED.contains(&folded.as_str())
        || ODF_STAND_INS.contains(&folded.as_str())
        || folded.starts_with(ODF_OWN_FOLDER)
        || folded == "diacraft")
}

/// What an entry of an `.odg` package is for, **by its name**: the rule of the `.odg` reader, which fills the role of the parts it keeps. A part that rides in a VSDX file
/// is given the role its name says when it is read, whatever the item that carries it declares: **a role in a file is a claim, and a name is what the entry is**.
pub(crate) fn odf_role_of(name: &str) -> diacraft_doc::PartRole {
    use diacraft_doc::PartRole;
    let object = name.strip_prefix("Object ").is_some_and(|rest| {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest.get(digits..).is_some_and(|tail| tail.starts_with('/'))
    });
    if name.starts_with("Thumbnails/") && !name.ends_with('/') {
        PartRole::Thumbnail
    } else if odf_macro_name(name) && name != "META-INF/macrosignatures.xml" {
        PartRole::MacroProject
    } else if name == "META-INF/macrosignatures.xml" {
        PartRole::MacroSignature
    } else if name == "META-INF/documentsignatures.xml" {
        PartRole::Signature
    } else if name.starts_with("ObjectReplacements/") {
        PartRole::ObjectReplacement
    } else if object {
        PartRole::ObjectFile
    } else if name.starts_with("Fonts/") {
        PartRole::Font
    } else {
        PartRole::Other
    }
}

/// Whether an entry name is a macro project's of an `.odg` package: `Basic/` and `Scripts/` (and what is in them), and the macro signatures. **Compared ASCII case-insensitively**, so that a
/// name that differs in case only is not a way round the rule: a program that unzips on a case-folding file system sees the same entry.
pub(crate) fn odf_macro_name(name: &str) -> bool {
    let folded = name.to_ascii_lowercase();
    folded.starts_with("basic/") || folded.starts_with("scripts/") || folded == "meta-inf/macrosignatures.xml"
}

/// Whether a part of the other format is a file of an embedded object: by its role (an embedding, an object's own file or the picture that stands for it), or by its name (an `Object N`
/// entry or folder, or an entry of `ObjectReplacements/`: the `.odg` reader gives the file of an OLE object no role, `Other`).
pub(crate) fn is_object_part(part: &diacraft_doc::Part) -> bool {
    use diacraft_doc::PartRole;
    let named = part.name.starts_with("ObjectReplacements/")
        || part.name.strip_prefix("Object ").is_some_and(|rest| {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            digits > 0 && rest.get(digits..).is_some_and(|tail| tail.is_empty() || tail.starts_with('/'))
        });
    matches!(part.role, PartRole::Embedding | PartRole::ObjectFile | PartRole::ObjectReplacement) || named
}

/// Whether a part of the other format is a macro project, or a part of one: by its role, or by its name (**a part is judged by both, and either says it is**).
pub(crate) fn is_macro_part(part: &diacraft_doc::Part) -> bool {
    use diacraft_doc::PartRole;
    matches!(part.role, PartRole::MacroProject | PartRole::MacroSignature | PartRole::MacroData) || odf_macro_name(&part.name)
}

/// Whether `name` is a name a part of a newer `.diacraft` package may have (the same rules but for the entries an `.odg` makes).
pub(crate) fn native_entry_name_ok(name: &str) -> bool {
    let bare = name.strip_suffix('/').unwrap_or(name);
    let bytes = name.as_bytes();
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    !(bare.is_empty()
        || name.len() > MAX_ENTRY_NAME_BYTES
        || name.starts_with('/')
        || name.contains('\\')
        || drive
        || name.chars().any(|c| c.is_control())
        || bare.split('/').any(|segment| segment.is_empty() || segment == "." || segment == ".."))
}

/// The content type a part is given in the package: the media type it had when that is one (a `type/subtype` of token characters), else `application/octet-stream`. A media type
/// comes from a file and may be anything.
pub(crate) fn content_type_of(media_type: &str) -> &str {
    let token = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b));
    match media_type.split_once('/') {
        Some((kind, sub)) if token(kind) && token(sub) => media_type,
        _ => "application/octet-stream",
    }
}

/// The `Data` element as the model keeps it: DiaCraft's own settings and anything else the data holds, **without the items this build reads** (`skip`, by their place among the
/// children), which are the carrier's and not the document's.
pub(crate) fn raw_without(data: &El, skip: &std::collections::HashSet<usize>) -> diacraft_doc::RawElement {
    diacraft_doc::RawElement {
        name: std::sync::Arc::from(data.name.as_str()),
        attrs: diacraft_sheetxml::passthrough::all_attrs(data),
        children: data
            .children
            .iter()
            .enumerate()
            .filter(|(at, _)| !skip.contains(at))
            .map(|(_, node)| diacraft_sheetxml::passthrough::raw_node(node))
            .collect(),
    }
}

/// Puts a name on an item: its element, with DiaCraft's prefix where the data has one.
pub(crate) fn item_name(prefix: &str) -> String {
    if prefix.is_empty() { ITEM.to_owned() } else { format!("{prefix}:{ITEM}") }
}

/// An attribute holding text that XML may not hold as it is: the codec's own rule (`-b64` on the name and the bytes in base64), for a name from a person.
pub(crate) fn put_text(el: &mut El, name: &str, value: &str) {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use diacraft_sheetxml::model::escape::needs_base64;
    if needs_base64(value) {
        el.attrs.push((format!("{name}-b64"), STANDARD.encode(value.as_bytes())));
    } else {
        el.attrs.push((name.to_owned(), value.to_owned()));
    }
}

/// An attribute written by [`put_text`].
pub(crate) fn get_text(el: &El, name: &str) -> Option<String> {
    use diacraft_sheetxml::model::escape::base64_string;
    match el.attr(name) {
        Some(value) => Some(value.to_owned()),
        None => el.attr(&format!("{name}-b64")).and_then(base64_string),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vsdx/src/carry/tests.rs"]
mod tests;
