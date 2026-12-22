//! The app, core and custom property parts of a save.

use diacraft_doc::Document;
use diacraft_opc::dates::is_w3cdtf;

use crate::parts::props::{CT_APP, CT_CORE, CT_CUSTOM};
use crate::write::beside_pages::props;
use crate::write::trees::parts::{OD, PK, rel_type};
use crate::write::{Plan, R};

impl Plan<'_> {
    /// The app property part: a new one when the model changes the manager or company and the file has none, then its patch.
    pub(super) fn patch_app_part(&mut self, base: &Document, doc: &Document) -> R<()> {
        let app_rel = rel_type(OD, "extended-properties");
        if !self.new_file
            && (base.props.manager != doc.props.manager || base.props.company != doc.props.company)
            && self.property_part(&app_rel, CT_APP).is_none()
        {
            let pages = doc.pages.iter().map(|page| page.name.to_string()).collect();
            let masters = doc.masters.iter().filter_map(|master| master.name.as_deref().map(str::to_owned)).collect();
            let tree = props::new_app(&doc.props, pages, masters);
            self.add_property_part("app", &app_rel, CT_APP, tree)?;
        }
        if let Some(part) = self.property_part(&rel_type(OD, "extended-properties"), CT_APP)
            && let Some(mut tree) = self.property_tree(&part, "Properties")?
        {
            let names = |d: &Document| d.pages.iter().map(|p| p.name.to_string()).collect::<Vec<_>>();
            let (old, new) = if self.new_file { (Vec::new(), Vec::new()) } else { (names(base), names(doc)) };
            let mut warnings = Vec::new();
            // (An unedited Save into a file the caller wrote keeps the file's `Application`: `WriteOptions::resave_unedited`.)
            let keeps_name = self.opts.resave_unedited && !self.edited && !self.new_file;
            let mut changed = !keeps_name && props::patch_app(&mut tree, &old, &new, &mut warnings);
            if !self.new_file {
                changed |= props::patch_app_fields(&mut tree, &base.props, &doc.props);
            }
            if changed {
                let out = tree.bytes(&part)?;
                self.set_part(&part, out, None);
            }
            self.warnings.append(&mut warnings);
        }
        Ok(())
    }

    /// The core property part: its patch, or a new one when the file has none.
    pub(super) fn patch_core_part(&mut self, base: &Document, doc: &Document, fields_changed: bool) -> R<()> {
        let time = self.opts.now.and_then(props::format_time);
        let core_rel = rel_type(PK, "core-properties");
        if let Some(part) = self.property_part(&core_rel, CT_CORE) {
            let title = (!self.new_file && base.title != doc.title).then_some(&*doc.title);
            // **A stencil with no title has no `dc:title`**: a save that takes a stencil's title away takes the element out. One that changes no title leaves it as it is (a Save As changes only the document's type).
            let untitled = title.is_some_and(str::is_empty) && self.stencil_written;
            let title = title.filter(|_| !untitled);
            // A copy made from a template is a new document: its times are its own (`WriteOptions::new_copy`).
            let fresh = self.opts.new_copy && !self.new_file;
            let modified = if (self.edited || fresh || self.opts.save_as) && !self.new_file { time.as_deref() } else { None };
            // The creation date the drawing was given when it was made new is the copy's; the one the file holds is the template's, so the save's time stands for it.
            // A creation date that is no date is no date the schema takes: the save's time stands for it too.
            let own = doc.props.created.as_deref().filter(|own| base.props.created.as_deref() != Some(*own) && is_w3cdtf(own));
            let created = if fresh { own.or(time.as_deref()) } else { None };
            if (title.is_some() || untitled || modified.is_some() || created.is_some() || fields_changed)
                && let Some(mut tree) = self.property_tree(&part, "coreProperties")?
            {
                let mut changed = props::patch_core(&mut tree, title, created, modified);
                changed |= untitled && props::remove_title(&mut tree);
                if !self.new_file {
                    changed |= props::patch_core_fields(&mut tree, &base.props, &doc.props);
                }
                if changed {
                    let out = tree.bytes(&part)?;
                    self.set_part(&part, out, None);
                }
            }
        } else if !self.new_file && (fields_changed || base.title != doc.title) {
            // A creation date that is no date is no date the schema takes: the save's time stands for it, as it does for one the model holds none of.
            let own = doc.props.created.as_deref();
            let created = own.filter(|date| is_w3cdtf(date)).or_else(|| own.and(time.as_deref()));
            let tree = props::new_core(Some(&doc.title), &doc.props, created, time.as_deref());
            self.add_property_part("core", &core_rel, CT_CORE, tree)?;
        }
        Ok(())
    }

    /// The custom property part: the model's list, and the recalculation flag when no list was written.
    pub(super) fn write_custom(&mut self, custom: Option<Vec<diacraft_doc::CustomProp>>) -> R<()> {
        // **The part holds the VSDX custom properties, and only they are compared**: the user-defined fields of an `.odg` ride in DiaCraft's part, which compares
        // them. A model written as a new drawing does not list the build number and the unit system its first save gave the file, and they are no edit; a list a person took down to
        // nothing, in a model that came from a package, is written empty (`props::custom_to_write`).
        let listed = custom.is_some();
        if let Some(list) = custom {
            self.write_custom_list(&list)?;
        }
        // **A list this save wrote asks for the recalculation itself** (`props::model_custom`), and the part it made is not one `property_part` finds in this save (`add_property_part`): a lookup
        // here would find no part, and make a second one beside it.
        if self.opts.recalc_document && !listed {
            match self.property_part(&rel_type(OD, "custom-properties"), CT_CUSTOM) {
                Some(part) => {
                    if let Some(mut tree) = self.property_tree(&part, "Properties")?
                        && props::ensure_recalc(&mut tree)
                    {
                        let out = tree.bytes(&part)?;
                        self.set_part(&part, out, None);
                    }
                }
                None => self.add_property_part("custom", &rel_type(OD, "custom-properties"), CT_CUSTOM, props::new_custom(true))?,
            }
        }
        Ok(())
    }
}
