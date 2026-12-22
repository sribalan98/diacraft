//! What a file carries, in plain words: the classes of data a save across routes into the target's carrier, named in the `carried` field of the save
//! result so that nothing is carried, or left out, without a word (`docs/commands/file.md`; `docs/diacraft-format.md` 7.7 lists the
//! words, which [`VOCABULARY`] holds).
//!
//! * **Into a VSDX file** ([`into_vsdx`]): one counted walk of the model finds the ODF-tagged data, what a newer DiaCraft wrote, and the parts and
//!   custom properties of the other formats. The walk **destructures each type of ODF data without `..`**, so a field the model gains is a compile
//!   error until it is classed.
//! * **Into an `.odg`**: the `.odg` writer's own words (`SaveNote::Carried`), made plain by [`plain`], and the window settings the drawing holds
//!   ([`into_odf`]).

mod class;
mod walk;

pub(crate) use class::Class;

use std::collections::HashSet;
use walk::Walk;

use diacraft_doc::{DefFamily, Document, Format, OdfDoc, PartRole};

use super::hold::{is_macro_part, is_object_part};

/// The words, in the order a note lists them.
pub const VOCABULARY: [&str; 21] = {
    let mut words = [""; 21];
    let mut at = 0;
    while at < Class::ALL.len() {
        words[at] = Class::ALL[at].word();
        at += 1;
    }
    words
};

/// A set of classes: a bit for each [`Class`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Classes(u32);

impl Classes {
    /// Puts the "document data" class in: something rides that no finer word names (the catch-all that keeps a carrier from carrying anything unnamed).
    pub(crate) fn catch_all(&mut self) {
        self.add(Class::DocumentData);
    }

    pub(crate) fn add(&mut self, class: impl Into<usize>) {
        self.0 |= Classes::bit(class.into());
    }

    /// Whether the class is in.
    pub(crate) fn has(self, class: impl Into<usize>) -> bool {
        self.0 & Classes::bit(class.into()) != 0
    }

    /// The bit of a class, and none for a class past the bits of the set (a class past `u32::MAX` gives none, and not the bit 31).
    fn bit(class: usize) -> u32 {
        u32::try_from(class).ok().and_then(|class| 1u32.checked_shl(class)).unwrap_or(0)
    }

    /// The words, in the order of the vocabulary.
    pub(crate) fn words(self) -> Vec<String> {
        VOCABULARY.iter().enumerate().filter(|(at, _)| self.has(*at)).map(|(_, word)| (*word).to_owned()).collect()
    }

    /// Whether no class is in.
    pub(crate) fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The class a word of the `.odg` writer's own (`diacraft_odg::SaveNote::Carried`) stands for, in the vocabulary: its "package parts" are the parts no other word names.
pub(crate) fn plain(writer_class: &str) -> Option<Class> {
    Some(match writer_class {
        "package parts" => Class::UnknownParts,
        other => Class::ALL.into_iter().find(|class| class.word() == other)?,
    })
}

/// The classes `words` name (the writer's words, made plain) among `into`.
pub(crate) fn from_writer<'a>(words: impl IntoIterator<Item = &'a str>, into: &mut Classes) {
    for word in words {
        if let Some(class) = plain(word) {
            into.add(class);
        }
    }
}

/// The classes of the data of the `.odg` format (and of a newer DiaCraft) that `doc` holds, which a VSDX file has no place for: found by one walk of
/// the model, held to [`MAX_STEPS`](super::MAX_STEPS). A slot that holds anything but defaults is named by a class even when no finer word fits
/// ("shape data", "page data", "style data", "document data"). `writer` says whether a macro project or objects of the other format ride (some
/// objects are written as embeddings and ride nowhere): their words are in the classes then. The parts that ride are named by their roles: "digital
/// signatures" and "unknown parts".
pub(crate) fn into_vsdx(doc: &Document, writer: &diacraft_vsdx::Carried) -> Result<Classes, &'static str> {
    let mut walk = Walk { classes: Classes::default(), steps: 0, sheets: HashSet::new() };
    if writer.macros {
        walk.classes.add(Class::MacroProject);
    }
    if writer.objects {
        walk.classes.add(Class::EmbeddedObjects);
    }
    // The document's own data.
    if let Some(data) = doc.ext.get() {
        let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
        let OdfDoc { kept, mimetype, roots, manifest_rows, meta, settings, definitions, layers, styles } = odf;
        walk.step(definitions.len().saturating_add(styles.len()).saturating_add(layers.len()))?;
        walk.kept(kept, Class::DocumentData);
        if mimetype.is_some() || !roots.is_empty() || !manifest_rows.is_empty() {
            walk.classes.add(Class::PackageDetails);
        }
        if !meta.is_empty() {
            walk.classes.add(Class::DocumentProperties);
        }
        if settings.is_some() {
            walk.classes.add(Class::Settings);
        }
        for definition in definitions {
            walk.classes.add(match definition.family {
                DefFamily::Marker => Class::LineEnds,
                DefFamily::Gradient | DefFamily::Opacity => Class::Gradients,
                DefFamily::Hatch => Class::Hatches,
                DefFamily::StrokeDash => Class::DashPatterns,
                DefFamily::FillImage => Class::FillImages,
            });
        }
        if !layers.is_empty() {
            walk.classes.add(Class::LayerSettings);
        }
        if !styles.is_empty() {
            walk.classes.add(Class::StyleNames);
        }
        walk.kept(native, Class::UnknownParts);
    }
    // The parts and the properties of the other formats.
    walk.step(doc.parts.len())?;
    for part in doc.parts.iter().filter(|p| p.format != Format::Vsdx) {
        if is_macro_part(part) || is_object_part(part) {
            // (Said by the writer: a macro project may be left out, and an object may be an embedding.)
            continue;
        }
        walk.classes.add(match part.role {
            PartRole::Signature => Class::DigitalSignatures,
            _ => Class::UnknownParts,
        });
    }
    if doc.props.custom.iter().any(|c| c.format != Format::Vsdx) {
        walk.classes.add(Class::DocumentProperties);
    }
    for face in doc.fonts.iter() {
        walk.slot_kept(&face.ext, Class::DocumentData);
    }
    walk.sheet(&doc.sheet, Class::DocumentData)?;
    for style in doc.styles.iter() {
        walk.style(style)?;
    }
    for page in doc.pages.iter() {
        walk.page(page)?;
    }
    for master in doc.masters.iter() {
        walk.step(1)?;
        walk.slot_kept(&master.ext, Class::DocumentData);
        walk.sheet(&master.sheet, Class::DocumentData)?;
        walk.shapes(&master.shapes)?;
    }
    Ok(walk.classes)
}

/// The classes the drawing adds to what the `.odg` writer says it carried: the window settings the model holds (the windows part of a VSDX file, which the document file carries).
pub(crate) fn into_odf(doc: &Document) -> Classes {
    let mut classes = Classes::default();
    if doc.vsdx.as_ref().is_some_and(|held| held.windows.is_some()) {
        classes.add(Class::WindowSettings);
    }
    classes
}

/// Whether the class is the one that rides on shapes (the rest ride in DiaCraft's document data).
pub(crate) fn is_shape_class(word: &str) -> bool {
    word == Class::ShapeData.word()
}

/// The number of digital signature parts of the format `format` that `doc` holds: the signatures of a file of that format, which no longer match the file the model writer makes.
pub(crate) fn signatures_of(doc: &Document, format: Format) -> u32 {
    let count = doc
        .parts
        .iter()
        .filter(|p| {
            p.format == format
                && match format {
                    // An `.odg`'s signature entry (`META-INF/documentsignatures.xml`): the file is one signature record. (The macros' own belongs to the macro project.)
                    Format::Odf => p.role == PartRole::Signature,
                    // A VSDX package's XML signature parts, as the writer counts them (`write/held.rs`).
                    Format::Vsdx => p.role == PartRole::Signature && p.media_type.to_ascii_lowercase().contains("xmlsignature"),
                    Format::Native => false,
                }
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/classes/tests.rs"]
mod tests;
