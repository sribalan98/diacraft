//! What every read of a part is made with: fixed once the document part is read.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::zip::Archive;
use diacraft_doc::{Document, Master, SharedVec};
use diacraft_sheetxml::model::{Budget, CodecError, DecodeNote, PartContext, decode_master_part};

use crate::error::NativeError;
use crate::limits::Pools;
use crate::manifest;

use super::super::{Blobs, Package, Record};
use super::{Live, Loaded};

/// What every read of a part is made with: fixed once the document part is read.
pub(super) struct Fixed {
    pub(super) bytes: Cow<'static, [u8]>,
    pub(super) limits: diacraft_container::Limits,
    pub(super) pools: Pools,
    pub(super) records: Arc<HashMap<u32, Record>>,
    pub(super) context: PartContext,
}

/// What one read of a part spent of its budget.
pub(super) struct Spent {
    /// Bytes of model and of blobs.
    pub(super) bytes: u64,
    pub(super) items: u64,
}

impl Fixed {
    /// Runs `with` over the archive attached to the file's bytes again, and takes it back: whatever `with` answers, the archive, the index and what it cost are
    /// where they were.
    pub(super) fn with_package<T>(
        &self,
        live: &mut Live,
        with: impl FnOnce(&RefCell<Package<'_>>) -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        let detached = live.archive.take().ok_or_else(|| NativeError::damaged("part_missing"))?;
        let archive: Archive<'_> = detached.attach(self.bytes.as_ref())?;
        let package = RefCell::new(Package {
            archive,
            work: live.work,
            xml: manifest::xml_limits(&self.limits, self.pools.tree_items),
            part_cap: self.pools.part_bytes,
            parsed_items: 0,
            items_cap: self.pools.items,
            index: std::mem::take(&mut live.index),
            failure: None,
            document_stamp: None,
        });
        let out = with(&package);
        let package = package.into_inner();
        live.work = package.work;
        live.index = package.index;
        live.archive = Some(package.archive.detach());
        out
    }

    /// A budget of its own for one part, with `items` of the open's items left for it.
    pub(super) fn budget(&self, items: u64) -> Budget {
        let mut budget = self.pools.budget(&self.limits);
        budget.items = items;
        budget
    }

    /// The part named `name`, inflated and given to `decode` with the blobs it names and a budget of its own. A part or a blob that could not be given is the
    /// refusal, in place of whatever the decode made of its absence. `loaded` is the blobs inflated already, and takes the ones this part adds: a caller that
    /// reads many parts keeps it, so that a blob they share is inflated once.
    pub(super) fn part<T>(
        &self,
        live: &mut Live,
        loaded: &mut Loaded,
        name: &str,
        items: u64,
        decode: impl FnOnce(&[u8], &Blobs<'_, '_>, &mut Budget) -> Result<T, CodecError>,
    ) -> Result<(T, Spent), NativeError> {
        self.with_package(live, |package| {
            let bytes = package.borrow_mut().bytes(name)?;
            let blobs = Blobs::new(package, Arc::clone(&self.records));
            blobs.loaded.replace(std::mem::take(loaded));
            let mut budget = self.budget(items);
            let room = budget.room();
            let decoded = decode(&bytes, &blobs, &mut budget);
            *loaded = blobs.loaded.take();
            if let Some(failure) = package.borrow_mut().failure.take() {
                return Err(failure);
            }
            let spent = Spent { bytes: room.saturating_sub(budget.room()), items: items.saturating_sub(budget.items) };
            Ok((decoded?, spent))
        })
    }

    /// The master of the part named `name`, whose `ID` is `id`: decoded, and held to the model's caps.
    pub(super) fn master(
        &self,
        live: &mut Live,
        loaded: &mut Loaded,
        (id, name): (u32, &str),
        items: u64,
        notes: &mut Vec<DecodeNote>,
    ) -> Result<(Arc<Master>, Spent), NativeError> {
        let (master, spent) =
            self.part(live, loaded, name, items, |bytes, blobs, budget| decode_master_part(bytes, id, &self.context, blobs, budget, notes))?;
        live.inflated = live.inflated.saturating_add(1);
        let master = Arc::new(master);
        let mut one = Document::empty();
        one.masters = SharedVec::from_vec(vec![Arc::clone(&master)]);
        one.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
        Ok((master, spent))
    }
}
