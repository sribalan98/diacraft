//! Opening an `.odg` or `.otg` file and the words that explain a refusal to open one.

use std::path::Path;

use diacraft_vsdx::{LimitKind, VsdxError};

use super::{Alone, Loaded, odg_variant_of_extension, problem_beside, refused_beside};
use crate::HeldMemory;
use crate::Session;
use crate::error::{OpenProblem, Result, cannot_open, shown};
use crate::memory::Reservation;

/// A flat drawing template is not opened (a template is the package `.otg`: a flat one has no reader's route of its own yet), in words that name no part of the file.
pub(super) fn refuse_a_flat_template(cmd: &str, bytes: &[u8]) -> Result<()> {
    if diacraft_odg::Form::of(bytes) == diacraft_odg::Form::Flat && diacraft_odg::sniff(bytes) == Some(diacraft_odg::Variant::Template) {
        return Err(cannot_open(
            cmd,
            OpenProblem::NotAPackage,
            "this is a flat OpenDocument drawing template, which is not opened: open a template as a package (.otg), or a drawing (.odg or .fodg)",
        ));
    }
    Ok(())
}

/// What a person is told when a file's name says one OpenDocument type and the package is the other (`.odg` for a template, `.otg` for a drawing): the package's own type decides, as for a VSDX
/// file, and the name is only noted. A name that says neither (`.fodg`, none) is told nothing: the bytes decide.
pub(super) fn odg_extension_note(path: &str, variant: diacraft_odg::Variant) -> Option<String> {
    let named = odg_variant_of_extension(Path::new(path).extension()?.to_str()?)?;
    let is = |kind: diacraft_odg::Variant| match kind {
        diacraft_odg::Variant::Drawing => "an OpenDocument drawing",
        diacraft_odg::Variant::Template => "an OpenDocument drawing template",
    };
    (named != variant).then(|| format!("the extension says {}, and the package is {}", is(named), is(variant)))
}

/// The limits of an `.odg` read made under `room`, with the file's `bytes` already in memory: the reader's own, with each cap that counts memory lowered to what the
/// reservation leaves beside the file. A room that holds the reader's own caps leaves them as they are.
pub(super) fn odg_limits(room: &Reservation, bytes: usize) -> diacraft_odg::Limits {
    let own = diacraft_odg::Limits::default();
    let share = room.bytes().saturating_sub(u64::try_from(bytes).unwrap_or(u64::MAX));
    let count = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    let nodes = count(share / diacraft_odg::PARSED_TREE_NODE_BYTES);
    let mut container = own.container.clone();
    container.max_package_bytes = container.max_package_bytes.min(share);
    container.max_part_bytes = container.max_part_bytes.min(share);
    container.xml.max_nodes = container.xml.max_nodes.min(nodes);
    diacraft_odg::Limits {
        container,
        max_manifest_bytes: own.max_manifest_bytes.min(share),
        max_manifest_nodes: own.max_manifest_nodes.min(nodes),
        max_xml_bytes: own.max_xml_bytes.min(share),
        max_small_part_bytes: own.max_small_part_bytes.min(share),
        max_items: own.max_items.min(count(share / diacraft_odg::MODEL_ITEM_BYTES)),
        max_media_bytes: own.max_media_bytes.min(share),
        max_text_bytes: own.max_text_bytes.min(count(share)),
        max_read_xml_nodes: own.max_read_xml_nodes.min(nodes),
        threads: crate::open_threads(),
        ..own
    }
}

/// Whether an `.odg` refusal was made by a cap `limits` lowered from the reader's own for the room: a refusal the file could pass with more room, told as a refusal
/// for memory beside what is open, as a VSDX read refused for memory is.
fn odg_refused_for_room(e: &diacraft_odg::OdgError, limits: &diacraft_odg::Limits) -> bool {
    let own = diacraft_odg::Limits::default();
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    match e {
        diacraft_odg::OdgError::Limit { kind, max } => match kind {
            diacraft_odg::LimitKind::Items => limits.max_items < own.max_items && *max == count(limits.max_items),
            diacraft_odg::LimitKind::XmlBytes => limits.max_xml_bytes < own.max_xml_bytes && *max == limits.max_xml_bytes,
            diacraft_odg::LimitKind::TextBytes => limits.max_text_bytes < own.max_text_bytes && *max == count(limits.max_text_bytes),
            _ => false,
        },
        diacraft_odg::OdgError::Xml { error: diacraft_container::XmlError::TooManyNodes { limit }, .. } => {
            let read_cap = limits.container.xml.max_nodes.min(limits.max_read_xml_nodes);
            let own_read = own.container.xml.max_nodes.min(own.max_read_xml_nodes);
            let manifest_cap = limits.container.xml.max_nodes.min(limits.max_manifest_nodes);
            let own_manifest = own.container.xml.max_nodes.min(own.max_manifest_nodes);
            (*limit == read_cap && read_cap < own_read) || (*limit == manifest_cap && manifest_cap < own_manifest)
        }
        diacraft_odg::OdgError::TooComplex { what: "bytes of pictures" | "bytes of package entries kept", max } => {
            limits.max_media_bytes < own.max_media_bytes && *max == limits.max_media_bytes
        }
        diacraft_odg::OdgError::Container(diacraft_container::ContainerError::PackageTooLarge { limit }) => {
            limits.container.max_package_bytes < own.container.max_package_bytes && *limit == limits.container.max_package_bytes
        }
        diacraft_odg::OdgError::Container(diacraft_container::ContainerError::PartTooLarge { limit, .. }) => {
            (limits.container.max_part_bytes < own.container.max_part_bytes && *limit == limits.container.max_part_bytes)
                || (limits.max_manifest_bytes < own.max_manifest_bytes && *limit == limits.max_manifest_bytes)
        }
        _ => false,
    }
}

/// The refusal of an `.odg` read: a read refused by a cap the room lowered is told in the words of a VSDX read refused for memory beside what is open, with what is
/// held and what to do; any other refusal is the `.odg` reader's own.
pub(super) fn odg_cannot_open(
    s: &Session,
    cmd: &str,
    path: &str,
    loaded: &Loaded,
    limits: &diacraft_odg::Limits,
    e: &diacraft_odg::OdgError,
) -> crate::EngineError {
    if !odg_refused_for_room(e, limits) {
        return cannot_open(cmd, odg_problem(e), odg_refused(e));
    }
    let memory = VsdxError::Limit { kind: LimitKind::Memory, max: loaded.room.bytes() };
    let held = HeldMemory { process: loaded.room.beside(), ..s.held_memory() };
    let extension = Path::new(path).extension().and_then(|e| e.to_str());
    let problem = problem_beside(&memory, &held, Alone::MayFit);
    let words = refused_beside(&memory, &held, Alone::MayFit, loaded.room.beside_reads(), extension);
    let words = if problem == OpenProblem::OutOfMemory { format!("{words} ({})", problem.word()) } else { words };
    cannot_open(cmd, problem, words)
}

/// The kind of trouble a refusal by the `.odg` reader is.
fn odg_problem(e: &diacraft_odg::OdgError) -> OpenProblem {
    match e.kind() {
        diacraft_odg::ErrorKind::NotAPackage => OpenProblem::NotAPackage,
        diacraft_odg::ErrorKind::TooBig => OpenProblem::TooBig,
        diacraft_odg::ErrorKind::Damaged => OpenProblem::Damaged,
    }
}

/// What a person is told when the `.odg` is not a drawing we open: by what kind of trouble it is, and then the reader's own words, which hold numbers,
/// class words and part names escaped, and no content.
fn odg_refused(e: &diacraft_odg::OdgError) -> String {
    let how = match odg_problem(e) {
        OpenProblem::NotAPackage => "this is not a drawing file",
        OpenProblem::TooBig => "this file is too big to open safely",
        _ => "this file is damaged",
    };
    shown(&format!("{how} ({}): {e}", e.class()))
}
