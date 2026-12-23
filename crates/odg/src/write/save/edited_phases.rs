//! The phases of an edited save: setting up the picture book, splicing the two parts, gathering the entries and metadata, assembling the package and checking the bytes.

use std::collections::{BTreeSet, HashSet};

use diacraft_container::zip::Method;

use crate::index::{OriginalPackage, PageSource, ReadCost};
use crate::package::Opened;
use crate::write::changes::compare::{Diff, PageDiff};
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::save::made_file::MadeFile;
use crate::write::splice::package::PackageChanges;
use crate::write::splice::package::archive::Changes;
use crate::write::splice::package::media::Retype;
use crate::write::splice::package::parts::Source;
use crate::write::{
    EditedTag, PartCtx, PartOut, SaveNote, Saving, WriteError, WriteOptions, WriteWork, Written, carry_entries, check_glue, check_made_kids,
    check_made_markers, check_made_styles, check_made_texts, check_pages, check_read_back, check_tier2, doomed_entries, elements::picture,
    fingerprint_of_made, new_index, orphaned_markers, package_changes, put_tile_pictures, self_check,
};
use crate::write::{elements, model, splice, splice::styles::newstyles};

/// The state of one edited save as its phases run.
struct Edited<'a, 'o, 'p> {
    opened: &'a mut Opened<'o>,
    original: &'a OriginalPackage<'p>,
    doc: &'a diacraft_doc::Document,
    diff: &'a Diff,
    options: &'a WriteOptions,
    version: Option<&'a str>,
    cost: ReadCost,
    retype: Option<Retype>,
    work: &'a mut WriteWork,
    notes: Vec<SaveNote>,
    changes: Changes,
    added: Vec<&'a PageDiff>,
    outs: Vec<(PartKind, PartOut)>,
    taken: Vec<(Fam, String)>,
    needs: BTreeSet<splice::styles::markers::Def>,
    orphans: BTreeSet<splice::styles::markers::Def>,
    book: Option<picture::PictureBook>,
    rows_gone: HashSet<String>,
    rows_new: Vec<(String, String)>,
    new_pictures: Vec<picture::NewPicture>,
    bytes: Vec<u8>,
}

impl<'a, 'o, 'p> Edited<'a, 'o, 'p> {
    /// Sets up the state of the save and builds the picture book when a new picture is written.
    fn setup(opened: &'a mut Opened<'o>, original: &'a OriginalPackage<'p>, saving: Saving<'a>, work: &'a mut WriteWork) -> Result<Self, WriteError> {
        let Saving { doc, diff, options, version, cost, retype, copies } = saving;
        let limits = &options.limits;
        let notes = copies;
        let changes = Changes { retype, ..Changes::default() };
        // (A background page the model added has no element among the pages: its master page is the plan's.)
        let added: Vec<&PageDiff> = diff.pages.iter().filter(|p| p.held_at.is_none() && matches!(p.source, PageSource::Page(_))).collect();
        // The new pictures of the save, named once over both parts (`picture.rs`); a save that makes none never builds the book.
        let wants_pictures = diff.pages.iter().any(|p| p.new.iter().any(|n| elements::shapes::is_new_picture(&n.shape)));
        let mut book = if wants_pictures { Some(picture::PictureBook::of(opened, limits, work)?) } else { None };
        // Every name either XML part already uses is reserved before any picture is named, whichever part the save changes (found in review).
        if let Some(book) = book.as_mut() {
            book.reserve_parts(opened, limits, work)?;
        }
        Ok(Edited {
            opened,
            original,
            doc,
            diff,
            options,
            version,
            cost,
            retype,
            work,
            notes,
            changes,
            added,
            outs: Vec::new(),
            taken: Vec::new(),
            needs: BTreeSet::new(),
            orphans: BTreeSet::new(),
            book,
            rows_gone: HashSet::new(),
            rows_new: Vec::new(),
            new_pictures: Vec::new(),
            bytes: Vec::new(),
        })
    }

    /// Splices `content.xml` and `styles.xml`, recording the pages, styles and parts each part's splice changed.
    ///
    /// The pages of the file that changed go by part: a page the save adds has no element in the file, and is the splice of `content.xml`'s own (`structure::apply`).
    /// The pages whose size was edited, and the pages the model added, go into their master page and layout (the layout is in `styles.xml`, the page in
    /// `content.xml`). A page the model adds is a page of the structure: `any` holds for it. The markers of DiaCraft's name that a style of `content.xml` named before
    /// the save and none names after it are what `styles.xml` is asked to take them out of.
    fn splice_parts(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        let by_part = |kind: PartKind| -> Vec<&PageDiff> {
            self.diff
                .pages
                .iter()
                .filter(|p| {
                    p.any()
                        && p.held_at.is_some()
                        && matches!((kind, p.source), (PartKind::Content, PageSource::Page(_)) | (PartKind::Styles, PageSource::MasterPage(_)))
                })
                .collect()
        };
        let pages_plan = &self.diff.pages_plan;
        let plans = &pages_plan.plans;
        for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
            let pages = by_part(kind);
            let structural = kind == PartKind::Content && self.diff.structure.any();
            let masters_wanted = kind == PartKind::Content && !pages_plan.back.pages.is_empty();
            let styles_wanted = kind == PartKind::Styles
                && (!plans.is_empty()
                    || pages_plan.back.any()
                    || !self.needs.is_empty()
                    || !self.orphans.is_empty()
                    || !self.diff.styles.new.is_empty()
                    || !self.diff.styles.gone.is_empty()
                    || !self.diff.new_layers.is_empty()
                    || !self.diff.layer_flags.is_empty());
            if pages.is_empty() && !structural && !styles_wanted && !masters_wanted {
                continue;
            }
            if kind == PartKind::Styles && !self.needs.is_empty() && self.opened.archive.position(name).is_none() {
                return Err(WriteError::Unsupported("a line end in a package with no styles.xml to put its marker in"));
            }
            if kind == PartKind::Styles
                && !(self.diff.styles.new.is_empty() && self.diff.styles.gone.is_empty())
                && self.opened.archive.position(name).is_none()
            {
                return Err(WriteError::Unsupported("a style sheet added or taken out in a package with no styles.xml to do it in"));
            }
            if kind == PartKind::Styles && !self.diff.new_layers.is_empty() && self.opened.archive.position(name).is_none() {
                return Err(WriteError::Unsupported("a new layer in a package with no styles.xml to declare it in"));
            }
            let ctx = PartCtx {
                plans: pages_plan,
                structure: &self.diff.structure,
                added: &self.added,
                doc: self.doc,
                taken: &self.taken,
                markers: &self.needs,
                orphans: &self.orphans,
                styles: &self.diff.styles,
                layers: &self.diff.new_layers,
                layer_flags: &self.diff.layer_flags,
            };
            let (part, out) = crate::write::splice_part(crate::write::PartSplice {
                source: &mut Source::Package(&mut *self.opened),
                name,
                kind,
                pages: &pages,
                held: self.original.index,
                part_ctx: &ctx,
                pictures: self.book.as_mut(),
                limits,
                work: &mut *self.work,
                notes: &mut self.notes,
            })?;
            self.taken.extend(out.styles.iter().map(|s| (s.family, s.name.clone())));
            if kind == PartKind::Content {
                self.needs.clone_from(&out.markers);
                self.orphans = orphaned_markers(&part, &out.marker_refs, limits, &mut *self.work)?;
            }
            self.changes.replace.insert(name.to_owned(), part);
            self.outs.push((kind, out));
        }
        Ok(())
    }

    /// Gathers the entries and rows of the package the save changes, including pictures, the document file and carried entries.
    fn entries(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        let doomed = doomed_entries(&mut *self.opened, self.diff, &self.outs, limits, &mut *self.work)?;
        self.changes.remove.clone_from(&doomed.entries);
        self.rows_gone = doomed.rows.clone();
        // The entries of the new pictures and their rows come first among the new ones (the order: the pictures, then the thumbnail).
        self.new_pictures = self.book.take().map(picture::PictureBook::finish).unwrap_or_default();
        self.rows_new = picture::put_in(&self.new_pictures, &mut self.changes);
        // The pictures of the tiles the styles name: each one the package lacks, with its row (`tiles.rs`).
        put_tile_pictures(&*self.opened, &self.outs, &mut self.changes, &mut self.rows_new, &mut *self.work)?;
        match &self.diff.docfile {
            Some(crate::ext::docfile::Change::Write(bytes)) => {
                if self.opened.archive.position(crate::ext::docfile::PATH).is_some() {
                    self.changes.replace.insert(crate::ext::docfile::PATH.to_owned(), bytes.clone());
                } else {
                    self.changes.add.push((crate::ext::docfile::PATH.to_owned(), bytes.clone(), Method::Deflated));
                    self.rows_new.push((crate::ext::docfile::PATH.to_owned(), crate::ext::docfile::MEDIA_TYPE.to_owned()));
                }
            }
            Some(crate::ext::docfile::Change::Remove) => {
                self.changes.remove.insert(crate::ext::docfile::PATH.to_owned());
                self.rows_gone.insert(crate::ext::docfile::PATH.to_owned());
            }
            None => {}
        }
        // The entries of DiaCraft's own that the document file's items name, shared with the model and added before every other, and the manifest's row of their folder, which keeps them through a
        // save by another program.
        let carried = std::mem::take(&mut self.work.carried);
        let docfile_written = matches!(&self.diff.docfile, Some(crate::ext::docfile::Change::Write(_)));
        carry_entries(&mut *self.opened, &carried, docfile_written, &mut self.changes, &mut self.rows_new, &mut self.rows_gone, &mut *self.work)?;
        // **The folder's row is there whenever an entry of DiaCraft's is**: the document file alone is such an entry, and LibreOffice 26.8.2.2 dropped it on a save of a file whose manifest
        // listed it and not its folder (measured: a VSDX drawing of three texts saved as an `.odg`, whose data is the document file and no part), so the items on the document, its pages and its faces were
        // lost; with the folder's row every entry came through (probe rule R66).
        // (A save that leaves the document file as the file has it leaves the manifest as it is too.) **A save that takes the last of them out takes the folder's row out with it**: a row for a folder the
        // package does not have is one a reader warns of.
        let folder = crate::ext::items::FOLDER;
        if (docfile_written || !carried.is_empty())
            && self.opened.manifest.entry(folder).is_none()
            && !self.rows_new.iter().any(|(name, _)| name == folder)
        {
            self.rows_new.push((folder.to_owned(), crate::ext::items::FOLDER_MEDIA_TYPE.to_owned()));
        }
        let docfile_removed = matches!(&self.diff.docfile, Some(crate::ext::docfile::Change::Remove));
        if docfile_removed && carried.is_empty() && self.opened.manifest.entry(folder).is_some() {
            let left = self
                .opened
                .archive
                .entries()
                .iter()
                .any(|e| e.name.starts_with(folder) && e.name != folder && !self.changes.remove.contains(&e.name));
            if !left {
                self.rows_gone.insert(folder.to_owned());
            }
        }
        Ok(())
    }

    /// Writes the model's metadata into the package changes when the save changed it.
    fn metadata(&mut self) -> Result<(), WriteError> {
        if !self.diff.metadata {
            return Ok(());
        }
        let limits = &self.options.limits;
        if self.doc.parts.iter().any(|part| part.format == diacraft_doc::Format::Odf && part.name.trim_start_matches('/') == "meta.xml") {
            return Err(WriteError::Unsupported("opaque metadata cannot be replaced"));
        }
        let metadata = model::meta::write(self.doc, false, limits, &mut *self.work)?;
        if self.opened.archive.position("meta.xml").is_some() {
            self.changes.replace.insert("meta.xml".to_owned(), metadata);
        } else {
            self.changes.add.push(("meta.xml".to_owned(), metadata, Method::Deflated));
            if self.opened.manifest.entry("meta.xml").is_none() {
                self.rows_new.push(("meta.xml".to_owned(), "text/xml".to_owned()));
            }
        }
        Ok(())
    }

    /// Applies the package-level changes and assembles the package's bytes.
    fn package_changes(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        package_changes(PackageChanges {
            opened: &mut *self.opened,
            options: self.options,
            version: self.version,
            gone: &self.rows_gone,
            rows: std::mem::take(&mut self.rows_new),
            changes: &mut self.changes,
            notes: &mut self.notes,
            work: &mut *self.work,
        })?;
        if self.opened.signed {
            self.notes.push(SaveNote::SignatureStale);
        }
        self.bytes = splice::package::archive::assemble(&*self.opened, &self.changes, limits, &mut *self.work)?;
        Ok(())
    }

    /// Makes the new index, reads back the bytes made and holds every check of them, returning the save's bytes, index and notes.
    fn checks(&mut self) -> Result<Written, WriteError> {
        let limits = &self.options.limits;
        let bytes = std::mem::take(&mut self.bytes);
        // The pictures are looked at first: the package made is opened here for the first time, and a cap it passes because of them is told in their words (a save that asks
        // for a kind opens it again below, and would say any refusal as a fault of its own).
        picture::check_made(&bytes, &self.new_pictures, limits, &mut *self.work)?;
        if let Some(retype) = self.retype {
            splice::package::media::check_made(&bytes, retype, limits, &mut *self.work)?;
        }
        let made_fingerprint = fingerprint_of_made(&bytes, limits, &mut *self.work)?;
        let mut index =
            new_index(self.original.index, &self.outs, self.cost, (self.doc, self.diff), (made_fingerprint, &self.work.sides, &self.work.given));
        drop(std::mem::take(&mut self.changes));
        let pages_plan = &self.diff.pages_plan;
        let stamped = splice::shapes::member_places::stamp(&bytes, false, self.doc, &index, &self.outs, limits, &mut *self.work)?;
        // First among the notes, but for the one on the outlines, which goes before it.
        if stamped.left_out {
            self.notes.insert(0, SaveNote::MemberPlacesNotRecorded);
        }
        // A drawing saved from the model alone has no memory of a file's model for a read of what it made: where none was left for the members' positions, none is for this.
        let unread = stamped.left_out && self.work.model_path;
        let bytes = if let Some(stamped) = stamped.bytes {
            let fingerprint = fingerprint_of_made(&stamped, limits, &mut *self.work)?;
            index = index.with_fingerprint(fingerprint);
            stamped
        } else {
            bytes
        };
        check_pages(&bytes, false, pages_plan, limits, &mut *self.work)?;

        let mut tags: Vec<EditedTag> = Vec::new();
        let held: usize = self.outs.iter().map(|(_, out)| out.edited.len()).sum();
        tags.try_reserve_exact(held).map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: held as u64 })?;
        for (_, out) in self.outs.iter_mut() {
            tags.append(&mut out.edited);
        }
        tags.sort_unstable_by_key(EditedTag::key);
        self_check(&bytes, false, &index, &tags, limits, &mut *self.work)?;
        check_made_styles(&bytes, false, &self.outs, limits, &mut *self.work)?;
        check_made_texts(&bytes, false, &self.outs, limits, &mut *self.work)?;
        let mut made = MadeFile::of(&bytes);
        check_read_back(&mut made, &self.outs, limits, &mut *self.work)?;
        check_tier2(&mut made, if unread { &[] } else { &self.outs }, limits, &mut *self.work)?;
        check_glue(&mut made, &self.outs, limits, &mut *self.work)?;
        newstyles::check(
            &mut made,
            self.doc,
            &newstyles::Expect { plan: Some(&self.diff.styles), links: newstyles::links_written(self.diff) },
            &index,
            limits,
            &mut *self.work,
        )?;
        made.leave_formats(self.doc, &mut *self.work);
        drop(made);
        check_made_kids(&bytes, false, &self.outs, limits, &mut *self.work)?;
        check_made_markers(&bytes, false, &self.outs, limits, &mut *self.work)?;
        // First among the writer's notes: a caller shows the first of them, and there is one note for each rectangle.
        if self.work.outline_rectangles > 0 {
            self.notes.insert(0, SaveNote::OutlinesOverBudget { shapes: self.work.outline_rectangles });
        }
        Ok(Written { bytes, index, notes: std::mem::take(&mut self.notes), edited: true, work: self.work.clone() })
    }
}

/// An edited save: the phases run in order, from the picture book to the checks of the bytes made.
pub(in crate::write) fn run<'a, 'o, 'p>(
    opened: &'a mut Opened<'o>,
    original: &'a OriginalPackage<'p>,
    saving: Saving<'a>,
    work: &'a mut WriteWork,
) -> Result<Written, WriteError> {
    let mut edited = Edited::setup(opened, original, saving, work)?;
    edited.splice_parts()?;
    edited.entries()?;
    edited.metadata()?;
    edited.package_changes()?;
    edited.checks()
}
