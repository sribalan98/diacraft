//! What [`super::flatten`] does beyond the parts' own markup: the pictures the images name, put inline in their parts, and the package's other
//! files, which have no place in a flat document.

use std::collections::{HashMap, HashSet};

use super::super::super::super::{SaveNote, WriteError, WriteWork};
use super::super::super::{Splicer, escape_value};
use super::{DRAW, Image, Look, MOST_PICTURES, PER_PICTURE_BYTES, WORDS_TWO_SOURCES, base64_lines, has_local, left_out, refuse, signature_media};
use crate::limits::Limits;
use crate::ns::OFFICE;
use crate::package::{Opened, href_entry, unescape};

/// What the conversion holds of the package's pictures beyond its parts, and the bytes of the parts it may hold.
pub(super) struct Pictures {
    pub(super) inlined: HashSet<usize>,
    inline_bytes: u64,
    pictures_inline: usize,
    parts_bytes: u64,
}

struct Library<'a> {
    index: &'a HashMap<String, usize>,
    names: &'a [(String, bool)],
}

struct Part<'a> {
    bytes: &'a Vec<u8>,
    found: &'a Look,
    office: Option<String>,
}

struct Run<'a, 'b> {
    opened: &'a mut Opened<'b>,
    limits: &'a Limits,
    work: &'a mut WriteWork,
    pictures: &'a mut Pictures,
}

struct Target {
    href_at: usize,
    at: usize,
    name: String,
}

pub(super) type PartLook<'a> = (&'a str, &'a Vec<u8>, &'a Look);

/// What the package holds beyond the parts: pictures its images name, which go inline, and what has no place.
pub(super) fn beyond_parts<'a>(
    content: &'a Vec<u8>,
    content_look: &'a Look,
    styles: Option<&'a Vec<u8>>,
    styles_look: Option<&'a Look>,
    parts_bytes: u64,
) -> (Pictures, Vec<SaveNote>, Vec<PartLook<'a>>) {
    let mut part_looks: Vec<PartLook<'a>> = vec![("content.xml", content, content_look)];
    if let (Some(b), Some(l)) = (styles, styles_look) {
        part_looks.push(("styles.xml", b, l));
    }
    let pictures = Pictures { inlined: HashSet::new(), inline_bytes: 0, pictures_inline: 0, parts_bytes };
    (pictures, Vec::new(), part_looks)
}

/// Each part with its pictures inlined: the edits are against the part's own bytes.
pub(super) fn inline_pictures<'a>(
    opened: &mut Opened<'_>,
    index: &HashMap<String, usize>,
    names: &[(String, bool)],
    part_looks: &[PartLook<'a>],
    limits: &Limits,
    work: &mut WriteWork,
    pictures: &mut Pictures,
) -> Result<Vec<(&'a str, Vec<u8>)>, WriteError> {
    let library = Library { index, names };
    let mut run = Run { opened, limits, work, pictures };
    let mut made_parts: Vec<(&str, Vec<u8>)> = Vec::new();
    for (name, bytes, found) in part_looks {
        let office = found.decls.iter().filter(|(p, u)| !p.is_empty() && u == OFFICE).map(|(p, _)| p.clone()).min();
        let part = Part { bytes, found, office };
        let mut splicer = Splicer::new(bytes);
        let mut inline_here: HashSet<usize> = HashSet::new();
        for image in &found.images {
            if let Some(entry) = inline_image(&part, &library, image, &mut splicer, &mut run)? {
                inline_here.insert(entry);
            }
        }
        run.pictures.inlined.extend(inline_here.iter().copied());
        // An href that names a file of the package and is no picture of an image: an object, a font, a list's bullet picture.
        let named: HashSet<String> = found.hrefs.iter().cloned().collect();
        for href in &named {
            if let Some(entry) = href_entry(href, library.index)
                && !run.pictures.inlined.contains(&entry)
            {
                return refuse("a package part a flat document has no place for is named by an href (an embedded object, a font or another file)");
            }
        }
        let made = splicer.apply(run.work, run.limits)?;
        made_parts.push((name, made));
    }
    Ok(made_parts)
}

/// One picture of a part: its file, its bytes and the edit that puts them inline.
fn inline_image(
    part: &Part<'_>,
    library: &Library<'_>,
    image: &Image,
    splicer: &mut Splicer<'_>,
    run: &mut Run<'_, '_>,
) -> Result<Option<usize>, WriteError> {
    let bytes = part.bytes;
    let Some((href_at, entry)) = image
        .attrs
        .iter()
        .enumerate()
        .filter_map(|(k, a)| {
            let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
            (name.split_once(':').is_some_and(|(_, l)| l == "href") && !name.starts_with("xmlns")).then_some((k, a))
        })
        .find_map(|(k, a)| href_entry(&unescape(bytes.get(a.value.0..a.value.1)?), library.index).map(|e| (k, e)))
    else {
        return Ok(None);
    };
    let (entry_name, folder) = library.names.get(entry).cloned().unwrap_or_default();
    if folder {
        return refuse(
            "a package with an embedded object (a folder an href names): a flat document holds it as an inline document, which no rule here writes",
        );
    }
    if image.has_data {
        return refuse(WORDS_TWO_SOURCES);
    }
    let Some(office) = &part.office else {
        return refuse("a package whose root binds no prefix to the office namespace to write an inline picture under");
    };
    // The picture: inflated only now, and charged to the bytes a save may copy; its media type from the manifest, else the signature.
    let at = run.opened.archive.position(&entry_name).ok_or(WriteError::Mismatch("a picture the package lists is gone"))?;
    // Before the picture is inflated: what the conversion holds is estimated from the sizes the archive states, and refused past what a save may hold. Each
    // reference to a picture is a copy of it inline: the picture inflated, its characters, and the part they are spliced into, and the markup round it.
    let stated = run.opened.archive.entries().get(at).map_or(0, |e| e.size);
    run.pictures.inline_bytes = run.pictures.inline_bytes.saturating_add(stated.saturating_mul(4)).saturating_add(PER_PICTURE_BYTES);
    run.pictures.pictures_inline += 1;
    if run.pictures.inline_bytes.saturating_add(run.pictures.parts_bytes.saturating_mul(3)) > run.limits.max_write_memory
        || run.pictures.pictures_inline > MOST_PICTURES
    {
        return Err(WriteError::Limit {
            what: "bytes of memory a conversion to a flat document holds (the package's pictures, each copied inline where an image names it)",
            max: run.limits.max_write_memory,
        });
    }
    write_picture(part, image, splicer, run, office, Target { href_at, at, name: entry_name })?;
    Ok(Some(entry))
}

/// The picture's bytes, its media type and the inline data spliced in its place.
fn write_picture(
    part: &Part<'_>,
    image: &Image,
    splicer: &mut Splicer<'_>,
    run: &mut Run<'_, '_>,
    office: &str,
    target: Target,
) -> Result<(), WriteError> {
    let bytes = part.bytes;
    let data = run.opened.archive.inflate(target.at, &mut run.work.package).map_err(WriteError::Package)?;
    let media = run
        .opened
        .manifest
        .entry(&target.name)
        .and_then(|e| e.media_type.as_deref())
        .filter(|m| !m.is_empty())
        .map_or_else(|| signature_media(&data).to_owned(), str::to_owned);
    let has_mime = has_local(bytes, &image.attrs, "mime-type")?;
    run.work.charge_copy(data.len().saturating_mul(2), run.limits)?;
    let encoded = base64_lines(&data)?;
    let binary = format!("<{office}:binary-data>{encoded}</{office}:binary-data>");
    let attr = image.attrs.get(target.href_at).copied().ok_or(WriteError::Mismatch("an image's href is gone"))?;
    // The attribute's own text, and the white space before it, taken out.
    let mut from = attr.name.0;
    while let Some(before) = from.checked_sub(1)
        && bytes.get(before).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
    {
        from = before;
    }
    splicer.remove(from, attr.value.1 + 1);
    let draw = part.found.decls.iter().filter(|(p, u)| !p.is_empty() && u == DRAW).map(|(p, _)| p.clone()).min();
    let draw_prefix = image.qname.split_once(':').map(|(p, _)| p.to_owned()).or(draw);
    // Only a `draw:image` is given its media type; a `draw:fill-image` is read by the bytes it holds.
    if !has_mime && !image.fill {
        let Some(draw_prefix) = draw_prefix else {
            return refuse("an image whose element binds no prefix to the drawing namespace to write draw:mime-type under");
        };
        let at = if image.empty { image.end.saturating_sub(2) } else { image.end.saturating_sub(1) };
        splicer.insert(at, format!(" {draw_prefix}:mime-type=\"{}\"", escape_value(&media, b'"')));
    }
    if image.empty {
        splicer.replace(image.end.saturating_sub(2), image.end, format!(">{binary}</{}>", image.qname));
    } else {
        splicer.insert(image.end, binary);
    }
    Ok(())
}

/// What else the package holds.
pub(super) fn check_others(
    names: &[(String, bool)],
    index: &HashMap<String, usize>,
    inlined: &HashSet<usize>,
    notes: &mut Vec<SaveNote>,
) -> Result<(), WriteError> {
    for (name, folder) in names {
        let at = index.get(name).copied().unwrap_or(usize::MAX);
        if *folder {
            if !left_out(name) {
                return refuse("a package folder a flat document has no place for (an object, or code)");
            }
            continue;
        }
        let placed = matches!(name.as_str(), "content.xml" | "styles.xml" | "meta.xml" | "settings.xml") || left_out(name) || inlined.contains(&at);
        let signature = name.strip_prefix("META-INF/").is_some_and(|rest| rest.contains("signatures"));
        if signature {
            notes.push(SaveNote::SignatureStale);
        } else if !placed && !name.starts_with("META-INF/") {
            return refuse("a package part a flat document has no place for (code, an object, or a file nothing names)");
        }
    }
    Ok(())
}
