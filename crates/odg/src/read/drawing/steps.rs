//! The steps of reading a drawing from a package: its parts, styles, content and document.

use std::collections::HashSet;

use diacraft_container::xml::El;
use diacraft_doc::Document;

use super::{
    Reader, document::comments, document::layers, document::pages, elements::shapes, kept::keep, kept::links, kept::master_alt, kept::odfdoc,
    styling::sheets, styling::styles, values::names,
};
use crate::error::{Missing, OdgError};
use crate::package::Package;
use crate::report::shown_plain;

pub(super) struct Drawing {
    package: Package,
    held: keep::Held,
    scale: Option<(f64, f64)>,
    file: Option<El>,
    set: styles::StyleSet,
    res: styles::Resolver,
    shared: shapes::Shared,
    sheets: sheets::Sheets,
    masters: Vec<pages::MasterOut>,
    pages: Vec<pages::PageOut>,
}

pub(super) fn open_package(r: &mut Reader<'_>, bytes: &[u8]) -> Result<Drawing, OdgError> {
    let mut work = diacraft_container::Work::default();
    // The two trees are parsed one at a time, each when it is converted, so that a read never holds both (`Package::read_kept`).
    let package = Package::read_kept(bytes, r.limits, &mut work);
    r.report.work.package = work;
    let package = package?;
    r.report.variant = package.variant();
    r.report.signed = package.signed();
    for w in package.warnings() {
        let words = w.to_string();
        r.warn(w.class(), || words);
    }
    // A file nothing reads that is damaged is left out of the model's parts, and said: a damaged entry does not stop a read.
    let damaged = package.damaged().len();
    if damaged > 0 {
        let first = package.damaged().first().map(|name| shown_plain(name)).unwrap_or_default();
        r.warn_counted("part_not_kept", damaged as u64, || {
            format!("{damaged} files of the package are damaged and were not kept (the first is \"{first}\"): they are left out of the model and are in the file's bytes as they were")
        });
    }
    if package.part("content.xml").is_none() {
        return Err(OdgError::NoDrawingContent { missing: Missing::ContentPart });
    }
    Ok(Drawing {
        package,
        held: keep::Held::default(),
        scale: None,
        file: None,
        set: styles::StyleSet::default(),
        res: styles::Resolver::default(),
        shared: shapes::Shared::default(),
        sheets: sheets::Sheets::default(),
        masters: Vec::new(),
        pages: Vec::new(),
    })
}

pub(super) fn read_meta(r: &mut Reader<'_>, drawing: &mut Drawing) -> Result<(), OdgError> {
    let Drawing { package, held, scale, .. } = drawing;
    // Step 2. What the read keeps of the document's own parts (`keep.rs`): `meta.xml` into fields, `settings.xml` whole, and the roots.
    let mut read = keep::Held::default();
    if let Some(meta) = r.small_part(package, "meta.xml")? {
        r.report.generator = pages::generator(r, &meta)?;
        read.meta = keep::meta(r, &meta)?;
        if read.meta.is_some() {
            read.root(r, "meta.xml", &meta.attrs)?;
        }
    }
    *scale = match r.small_part(package, "settings.xml")? {
        Some(settings) => {
            let scale = pages::scale(r, &settings)?;
            read.settings = Some(keep::settings(r, &settings)?);
            read.root(r, "settings.xml", &settings.attrs)?;
            scale
        }
        None => None,
    };
    *held = read;
    Ok(())
}

pub(super) fn read_docfile(r: &mut Reader<'_>, drawing: &mut Drawing) -> Result<(), OdgError> {
    let Drawing { package, file, .. } = drawing;
    // DiaCraft's document file is read ahead of the master pages and the pages (a group's data is put on the group as it is built, and a master page is told a background page or a copy of one by it);
    // what else it holds goes over the document after.
    let parsed = crate::ext::docfile::parse(r, package)?;
    if let Some(root) = &parsed {
        r.groups = crate::ext::docfile::read_groups(r, root)?;
        r.marks = crate::ext::docfile::master_marks(r, root)?;
    }
    *file = parsed;
    Ok(())
}

pub(super) fn read_styles(r: &mut Reader<'_>, drawing: &mut Drawing) -> Result<(), OdgError> {
    let Drawing { package, held, scale, set, res, shared, sheets, masters, .. } = drawing;
    // Step 3. The common styles are all `styles.xml`'s, so the style sheets are complete before the content part is read.
    let styles_tree = r.tree(package, "styles.xml");
    let (built_sheets, built_masters) = match styles_tree {
        None => (sheets::build(r, set, res)?, Vec::new()),
        Some(Err(error)) => return Err(error),
        Some(Ok(tree)) => {
            let mut names = names::Names::default();
            let mark = names.enter(&tree);
            if !names.is(&tree, names::Ns::Office, "document-styles") {
                return Err(OdgError::UnexpectedRoot { part: "styles.xml" });
            }
            held.root(r, "styles.xml", &tree.attrs)?;
            let part_masters = pages::read_styles_part(r, &mut names, &tree, set, None)?;
            // The part is read, so every dash, gradient and marker a name may mean is known: the names are looked up, once.
            set.resolve(r, 0);
            let sheets_from_part = sheets::build(r, set, res)?;
            let out = {
                let mut cx = shapes::Cx::new(
                    &*set,
                    res,
                    &sheets_from_part,
                    Some(&*package),
                    styles::File::Styles,
                    &mut *shared,
                    crate::write::is_legacy(names.attrs(&tree).peek(names::Ns::Office, "version")),
                );
                pages::read_master_pages(r, &mut names, &part_masters, &mut cx, scale.as_ref())?
            };
            // The automatic styles of this part that no master page's shape named, or that kept markup names.
            set.hold_unused(r, &mut names, &tree, styles::File::Styles, None)?;
            names.leave(mark);
            (sheets_from_part, out)
        }
    };
    *sheets = built_sheets;
    *masters = built_masters;
    Ok(())
}

pub(super) fn read_content(r: &mut Reader<'_>, drawing: &mut Drawing) -> Result<(), OdgError> {
    let Drawing { package, held, scale, set, res, shared, sheets, masters, pages: page_list, .. } = drawing;
    // Step 4.
    let tree = match r.tree(package, "content.xml") {
        Some(Ok(tree)) => tree,
        Some(Err(error)) => return Err(error),
        None => return Err(OdgError::NoDrawingContent { missing: Missing::ContentPart }),
    };
    // Both trees are looked through for macros now.
    r.report.macros = package.has_macros();
    let mut names = names::Names::default();
    let mark = names.enter(&tree);
    if !names.is(&tree, names::Ns::Office, "document-content") {
        return Err(OdgError::UnexpectedRoot { part: "content.xml" });
    }
    held.root(r, "content.xml", &tree.attrs)?;
    r.report.office_version = names.attrs(&tree).peek(names::Ns::Office, "version").map(shown_plain);
    let first = set.list.len();
    pages::read_content_styles(r, &mut names, &tree, set)?;
    set.resolve(r, first);
    res.prepare(r, set);
    let out = {
        let mut cx = shapes::Cx::new(
            &*set,
            res,
            &*sheets,
            Some(&*package),
            styles::File::Content,
            &mut *shared,
            crate::write::is_legacy(names.attrs(&tree).peek(names::Ns::Office, "version")),
        );
        pages::read_content_pages(r, &mut names, &tree, &mut cx, masters.as_slice(), scale.as_ref(), None)?
    };
    // The automatic styles of this part that no shape, paragraph or run named, or that kept markup names.
    set.hold_unused(r, &mut names, &tree, styles::File::Content, None)?;
    names.leave(mark);
    drop(tree);
    *page_list = out;
    Ok(())
}

pub(super) fn assemble(r: &mut Reader<'_>, drawing: &mut Drawing) -> Result<Document, OdgError> {
    let Drawing { package, held, file, set, shared, sheets, masters, pages: page_list, .. } = drawing;
    // Step 5.
    let mut doc = Document::empty();
    let mut index = crate::index::ShapeIndex::default();
    pages::assemble(r, &mut doc, &mut index, std::mem::take(page_list), std::mem::take(masters))?;
    doc.styles = diacraft_doc::SharedVec::from_vec(std::mem::take(sheets).into_styles());
    r.report.stats.styles = doc.styles.len();
    // The document's own ODF data: the definitions, the layer set and the style elements kept whole.
    let fill_entries = odfdoc::finish(r, &mut doc, std::mem::take(&mut set.doc), Some(&*package))?;
    // DiaCraft's document file, over what the markup gave.
    if r.groups.unclaimed() > 0 {
        r.warn("diacraft_group_unknown", || "DiaCraft's document file holds data for a page the drawing does not have by that name".to_owned());
    }
    if r.groups.left_over() > 0 {
        r.warn("diacraft_group_unclaimed", || {
            "DiaCraft's document file holds data for a group that its page does not have by that name (it was renamed or taken away in another program): that data is not read".to_owned()
        });
    }
    r.report.native = crate::ext::docfile::apply(r, &mut doc, file.as_mut())?;
    // What a page the writer adds reads as its `Layer` rows: it has no layer set of its own, so the document's (a page of the file may have one of its own,
    // which the writer's page-added markup does not). The first page that has none gave it (read and charged); a file whose pages all have one is read for it here.
    r.report.native.new_page_layers = match r.document_layers.take() {
        Some(rows) => rows,
        None => {
            let mut bare = diacraft_doc::Sheet::default();
            layers::layer_rows(r, &mut bare, set.layers.as_deref())?;
            bare.sections.pop()
        }
    };
    // The document file may give a page an `ID` of its own: the index goes by the `ID`s the model has.
    for (at, page) in doc.pages.iter().enumerate() {
        index.set_page_id(at, page.id);
    }
    // The pages' annotations are the document's comments, once every page has its `ID`.
    comments::finish(r, &mut doc)?;
    // Tier 3: the links to a master that went stale keep the shapes' own copies of what the master gave them.
    links::keep_copies(r, &mut doc, &index)?;
    // A title or a description that is the master's is not the shape's own.
    master_alt::leave_to_master(r, &mut doc, &mut index)?;
    // The font faces, `meta.xml`, `settings.xml`, the roots, the manifest's rows and the entries nothing else reads (`keep.rs`).
    // (A fill image's picture is one of the definitions' bytes, and no part beside.)
    // The PNG beside each SVG and WebP picture is what shows it; a cache of the drawing and no content.
    for (original, png) in shared.take_stand_ins() {
        doc.stand_ins.insert(original, png, true);
    }
    let mut pictures: HashSet<&str> = shared.picture_entries().collect();
    pictures.extend(fill_entries.iter().map(String::as_str));
    keep::apply(r, &mut doc, std::mem::take(held), Some(&*package), &pictures)?;
    // The document's own items and its parts', once its title and properties are read.
    if let Some(root) = file.as_ref() {
        crate::ext::items::read_late(r, &mut doc, root, Some(&*package))?;
    }
    r.report.index = index;
    Ok(doc)
}
