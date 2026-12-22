//! Writing a ZIP archive, from entries in the order they should have (PKWARE's APPNOTE).
//!
//! [`ArchiveWriter`] writes each entry as it is added, so nothing is held twice, and the central directory and the end record at
//! [`ArchiveWriter::finish`]; its documentation lists what it promises, each of which a test reads back with this crate's reader.
//! [`ArchiveWriter::copy`] copies an entry of an archive this crate read as it is, and [`copy_account`] says,
//! without writing anything, what such a copy rewrites and leaves out, so that a copy that is not the same file always has a stated
//! cause.

mod add;
mod body;
mod copy_account;
mod copy_plan;
mod dropped;
mod header;
mod packed;
mod sink;
mod workers;

pub use add::Add;
pub use copy_account::CopyAccount;
pub use dropped::Dropped;
pub use packed::Packed;
pub use workers::Workers;

use std::io::Write;

use flate2::Compression;
use flate2::write::DeflateEncoder;

use crate::ContainerError;
use crate::limits::MAX_RATIO;
use crate::par::{self, Failed, Lane};
use crate::work::Work;
use crate::zip::dir::{self as zipdir, FLAG_UTF8_NAME, ROW_OFFSET_FIELD};
use crate::zip::read::{Archive, Entry, Method};
use body::Body;
use copy_plan::CopyPlan;
use header::Header;
use sink::Sink;

/// An entry over this many bytes is deflated at the fast level.
const FAST_ABOVE: usize = 4 * 1024 * 1024;

/// The most entries a plain end record counts.
const MAX_ITEMS: usize = 65_535;

/// ZIP's earliest date, 1980-01-01, in DOS format; the time is midnight.
const DOS_DATE: u16 = 0x0021;

/// The MS-DOS attribute byte's directory bit, in the external attributes of a folder's row (the rows are made by MS-DOS, version 0).
const DOS_DIRECTORY: u32 = 0x10;

/// The largest the archive may grow: offsets and sizes are 32 bits.
const MAX_ARCHIVE: u64 = u32::MAX as u64;

/// General purpose flag bit 3: the checksum and the sizes follow the data, in a data descriptor.
const FLAG_DESCRIPTOR: u16 = 0x0008;

/// The ZIP64 "look elsewhere" value of a 32-bit field.
const SENTINEL32: u32 = 0xFFFF_FFFF;

/// The least size of an entry that [`ArchiveWriter::add_many`] gives to a worker: a smaller one is made by the caller's thread, where the time of a hand-over is more than its compression.
const PARALLEL_FROM: usize = 32 * 1024;

/// An entry already written: its row of the central directory, whole, and the names the duplicate rule knows it by.
struct Row {
    /// The row's bytes, as the directory will hold them.
    central: Vec<u8>,
    /// The entry's name as the reader will decode it, and, for a copy, the name its archive kept it under when that is another.
    names: Vec<Vec<u8>>,
}

/// How [`ArchiveWriter::copy`] wrote an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copied {
    /// Every byte as it was read: the local header, the data, the data descriptor when there is one, and the central row, of which only the
    /// offset of the local header is written anew.
    Exact,
    /// The data as it was read, still compressed, under headers written anew from the central row (see [`ArchiveWriter::copy`]).
    Rewritten,
}

/// An archive being written. **What it promises**:
///
/// * **The method asked for, and only stored and deflate**. [`ArchiveWriter::add`] writes the method it is given;
///   [`ArchiveWriter::add_smallest`] deflates and stores the entry instead when deflate does not make it smaller. A part over 4 MiB is
///   deflated at the fast level, since a person waits for a save and the size of the file is not content.
/// * **Local and central headers agree**: name, flags, method, version, time, date, checksum and both sizes. No data descriptor, no
///   extra field, no comment, no encryption. So the first entry, if it is stored, has its name at byte 30 and its bytes right after the
///   name, of `mimetype`.
/// * **Folders and names as given.** [`ArchiveWriter::add_directory`] writes a folder entry (a name that ends in a slash, no data, the
///   MS-DOS directory attribute), as an ODF package may hold one. A name is written as its UTF-8 bytes, spaces and all, with flag
///   bit 11 set when it is not ASCII; a name that would leave the package (a leading slash, a backslash, a drive letter, a `..` segment),
///   an empty one, a file's that ends in a slash and a folder's that does not are refused, and two entries of one name are refused at
///   [`ArchiveWriter::finish`]. The writer holds no reading limits, so the reader takes back what it writes only *within the limits it
///   is given*: under [`crate::Limits::default`], [`crate::zip::Plain`] refuses a name of more than 1,024 bytes as `invalid_part_name`
///   (any up to 65,489 bytes is written: a row of 46 bytes with its name, extra field and comment may take 65,535), and more than
///   50,000 files (up to 65,535 are written) as `too_many_parts`. A caller that must read its own output with the defaults keeps within them.
/// * **The same entries give the same bytes.** The time is the first of January 1980, midnight, the earliest a ZIP can hold (times
///   are not content).
/// * **No ZIP64.** The format needs it past 4 GiB or 65,535 entries; this crate's limits read at most 50,000 parts and 1 GiB of them, so
///   an archive the writer cannot hold could not be read back: `package_too_large` or `too_many_parts`, not a file of the wrong shape.
#[derive(Default)]
pub struct ArchiveWriter {
    out: Vec<u8>,
    rows: Vec<Row>,
    /// Whether the output grows by an eighth ([`ArchiveWriter::tight`]) and not by what a `Vec` does by itself.
    tight: bool,
}

/// How an entry's bytes are written: what each of [`ArchiveWriter::add`] (with a method), [`ArchiveWriter::add_smallest`] and [`ArchiveWriter::add_at_level`] does with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pack {
    /// Stored, as [`ArchiveWriter::add`] with [`Method::Stored`].
    Stored,
    /// Deflated, even where that is larger, at the default level and the fast one past 4 MiB, as [`ArchiveWriter::add`] with [`Method::Deflated`].
    Deflated,
    /// Deflated, or stored when deflate does not make it smaller or would pass the ratio the reader reads, as [`ArchiveWriter::add_smallest`].
    Smallest,
    /// Deflated at this level (0 to 9) whatever the size, as [`ArchiveWriter::add_at_level`] (stored where the level would pass the ratio the reader reads).
    Level(u32),
}

#[derive(Debug)]
enum PackedBody {
    Stored,
    Deflated(Vec<u8>),
}

/// Why a [`Sink`] stopped taking bytes, kept where the caller can read it after the encoder has taken the sink and given an error for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stopped {
    No,
    TooLarge,
    NoMemory,
}

impl ArchiveWriter {
    /// An archive with no entry yet.
    pub fn new() -> ArchiveWriter {
        ArchiveWriter::default()
    }

    /// How many entries have been written.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether no entry has been written.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Writes the file `name` with `data`, by `method` exactly: deflated even when that is larger, which a save that keeps an entry's
    /// method wants.
    pub fn add(&mut self, name: &str, data: &[u8], method: Method) -> Result<(), ContainerError> {
        self.check(name, data.len(), false)?;
        let body = match method {
            Method::Stored => Body::Stored(data),
            Method::Deflated => Body::Deflated(deflate(data)?),
        };
        self.put(name, crc32fast::hash(data), data.len(), &body, false)
    }

    /// Writes the file `name` with `data` deflated at `level` (0 to 9), **at that level whatever the size of the entry**, and as deflate even where that
    /// is no smaller (a package of the same model gives the same bytes), **but stored where the level would make the entry a thousand times smaller and
    /// more** (`readable_ratio`: this crate's reader refuses such an entry, so the package would be one it cannot read back; the same data gives the same bytes still).
    /// [`ArchiveWriter::add`] deflates an entry over 4 MiB at the fast level, which makes the bytes depend on a size; this does not. A level past 9 is refused as
    /// `unsupported_compression`, and nothing is written then, nor for a name this writer would refuse. Gives the method written.
    pub fn add_at_level(&mut self, name: &str, data: &[u8], level: u32) -> Result<Method, ContainerError> {
        level_is_deflate(name, level)?;
        self.check(name, data.len(), false)?;
        let bytes = deflate_at(data, Compression::new(level), usize::try_from(u32::MAX).unwrap_or(usize::MAX))?;
        let body = if readable_ratio(data.len(), bytes.len()) { Body::Deflated(bytes) } else { Body::Stored(data) };
        self.put(name, crc32fast::hash(data), data.len(), &body, false).map(|()| body.method())
    }

    /// Writes the file `name` with `data` deflated, or stored when deflate does not make it smaller (an empty entry is stored) **or would make it a thousand times smaller and more**
    /// (`readable_ratio`: this crate's reader refuses an entry that inflates to more than [`MAX_RATIO`] times its size, so the package would be one the writer's caller cannot read
    /// back). Gives the method written.
    pub fn add_smallest(&mut self, name: &str, data: &[u8]) -> Result<Method, ContainerError> {
        self.check(name, data.len(), false)?;
        let body = if data.is_empty() {
            Body::Stored(data)
        } else {
            let bytes = deflate(data)?;
            if bytes.len() < data.len() && readable_ratio(data.len(), bytes.len()) { Body::Deflated(bytes) } else { Body::Stored(data) }
        };
        self.put(name, crc32fast::hash(data), data.len(), &body, false)?;
        Ok(body.method())
    }

    /// Writes the file `name` as [`pack`] made it (which a worker may have done): what [`ArchiveWriter::add`], [`ArchiveWriter::add_smallest`] or
    /// [`ArchiveWriter::add_at_level`] does for `how`, with the same refusals in the same order, and the compression already made. Gives the method written. **`data` is the entry's
    /// bytes, which are written as they are when the entry is stored** (and are not looked at when it is deflated, so that a caller that let them go when they were compressed passes none);
    /// bytes that are not the length the entry was packed from are `zip_corrupt`.
    pub fn add_packed(&mut self, name: &str, data: &[u8], how: Pack, packed: Result<Packed, ContainerError>) -> Result<Method, ContainerError> {
        if let Pack::Level(level) = how {
            level_is_deflate(name, level)?;
        }
        self.check(name, packed.as_ref().map_or(data.len(), |p| p.size), false)?;
        let packed = packed?;
        let method = packed.method();
        let body = match packed.body {
            PackedBody::Stored if data.len() == packed.size => Body::Stored(data),
            PackedBody::Stored => return Err(corrupt("the bytes of an entry to write are not the ones it was packed from")),
            PackedBody::Deflated(bytes) => Body::Deflated(bytes),
        };
        self.put(name, packed.crc, packed.size, &body, false)?;
        Ok(method)
    }

    /// Writes every entry of `items`, in order, as [`ArchiveWriter::add`], [`ArchiveWriter::add_smallest`] or [`ArchiveWriter::add_at_level`] writes it for its [`Pack`], **and on
    /// more than one thread when `workers` allows**: the compression of each entry (one stream, never cut into pieces) is made on a worker, and the entries are written in the order they
    /// were given, so **the archive is byte for byte the one that adding them one after another makes**, at any number of threads. Gives the method each was written with.
    ///
    /// **Memory**: the bytes of compression that are in the hands of workers, and of workers' results not written yet, are held to [`Workers::window`], each entry charged by its size
    /// ([`Workers`]) before it is given to a worker; an entry that is more than the window is made alone, when nothing else is in flight, as a single thread makes it. A worker
    /// that panics is `zip_corrupt` ("an entry could not be compressed"), in the place of its entry, and a name or a size the writer refuses is refused in its place as it is when one adds
    /// entry after entry: the entries before it are written, the error is the first of the sequence, and nothing after it is.
    pub fn add_many(&mut self, items: &[Add<'_>], workers: Workers) -> Result<Vec<Method>, ContainerError> {
        let mut methods: Vec<Method> = Vec::new();
        methods.try_reserve_exact(items.len()).map_err(|_| out_of_memory())?;
        let large = items.iter().filter(|item| item.data.len() >= PARALLEL_FROM).count();
        if workers.threads <= 1 || large < 2 {
            for item in items {
                methods.push(self.add_one(item)?);
            }
            return Ok(methods);
        }
        // Workers when there is more than one entry to make that is worth a worker's start; the main thread, which would wait, makes the small ones and writes.
        par::lane(workers.threads, |lane: &Lane<'_, '_, Result<Packed, ContainerError>>| -> Result<(), ContainerError> {
            let mut written = 0usize;
            for item in items {
                let charge = item.charge();
                while lane.pending() > 0 && lane.charged().saturating_add(charge) > workers.window {
                    self.write_next(lane, items, &mut written, &mut methods)?;
                }
                let item = *item;
                if item.data.len() < PARALLEL_FROM {
                    lane.submit_done(charge, pack(item.name, item.data, item.how));
                } else {
                    lane.submit(charge, move || pack(item.name, item.data, item.how));
                }
            }
            while written < items.len() {
                self.write_next(lane, items, &mut written, &mut methods)?;
            }
            Ok(())
        })?;
        Ok(methods)
    }

    /// Writes one entry the way a single thread does.
    fn add_one(&mut self, item: &Add<'_>) -> Result<Method, ContainerError> {
        match item.how {
            Pack::Stored => self.add(item.name, item.data, Method::Stored).map(|()| Method::Stored),
            Pack::Deflated => self.add(item.name, item.data, Method::Deflated).map(|()| Method::Deflated),
            Pack::Smallest => self.add_smallest(item.name, item.data),
            Pack::Level(level) => self.add_at_level(item.name, item.data, level),
        }
    }

    /// Takes the result of the oldest entry given to `lane` that is not written yet, and writes it.
    fn write_next(
        &mut self,
        lane: &Lane<'_, '_, Result<Packed, ContainerError>>,
        items: &[Add<'_>],
        written: &mut usize,
        methods: &mut Vec<Method>,
    ) -> Result<(), ContainerError> {
        let Some(result) = lane.take() else { return Ok(()) };
        let Some(item) = items.get(*written) else { return Err(corrupt("a result of a compression that has no entry")) };
        *written += 1;
        let packed = result.unwrap_or_else(|Failed| Err(corrupt("an entry could not be compressed: the compressor stopped")));
        methods.push(self.add_packed(item.name, item.data, item.how, packed)?);
        Ok(())
    }

    /// Writes the folder `name`, which ends in a slash (`Configurations2/`): stored, with no data.
    pub fn add_directory(&mut self, name: &str) -> Result<(), ContainerError> {
        self.check(name, 0, true)?;
        self.put(name, crc32fast::hash(&[]), 0, &Body::Stored(&[]), true)
    }

    /// Writes the entry at `index` of `archive` as it is: its compressed bytes, never inflated, and its headers byte for byte when they can
    /// be kept, else headers written anew from its row. Gives which. An index past the archive's entries, and a row or local header that is
    /// not where the entry says, are `zip_corrupt`; a name this writer would not write is refused as [`ArchiveWriter::add`] refuses it; and
    /// nothing is written then.
    ///
    /// An entry a save did not change keeps its compressed bytes, method, flags, extra fields, dates and order. Its
    /// row and layout were checked when it was read; the copy reads the row and the local header again and keeps them **byte for byte**
    /// ([`Copied::Exact`]: the local header, the data, the data descriptor when the entry has one, and the central row with its extra field
    /// and comment, of which only the local header's offset is written anew) when a reader that walks the copy from local header to local
    /// header, as a streaming reader does, reads each entry as its row says:
    ///
    /// * the row gives the local header's offset in its own 32-bit field, the one field a copy writes anew (not in a ZIP64 field), and says
    ///   the entry is on disk 0;
    /// * the local header has the row's name, method and flags;
    /// * when its flags do not say a data descriptor follows the data (bit 3), it states the checksum and the two sizes as the row's own
    ///   fields state them, and sizes it leaves to a ZIP64 field (0xFFFFFFFF in both headers) are the ones its own ZIP64 record gives (both
    ///   sizes, APPNOTE 4.5.3) and the row gives;
    /// * when they do, a descriptor that states the row's checksum and sizes follows the data **in the form the local header announces**
    ///   (APPNOTE 4.3.9.2): sizes of 8 bytes when the local header holds a ZIP64 record and of 4 bytes when it does not, with or without
    ///   its signature (4.3.9.3), ending by the next entry's local header or the directory. So a zero-length entry whose local header holds
    ///   a ZIP64 record keeps its 24-byte descriptor, though its first 16 bytes also read as a short one that states zeros; a descriptor of
    ///   the other form is not kept.
    ///
    /// Otherwise ([`Copied::Rewritten`]; the central header wins) the data is still copied compressed, under headers
    /// written from the row: its versions, flags (but the data descriptor's bit), method, time, date, checksum, sizes, name as written and
    /// attributes, the row's extra field and comment, and the local header's extra field. Each extra field loses its ZIP64 records (this
    /// writer writes no ZIP64), and the local one its Unicode path records too: the reader never reads them, and one that named nothing
    /// under the local name could name a path once the header holds the row's name (the row's own, which the reader checked, is kept).
    /// Either way the name as written is held to the rules of every name this writer writes, and the duplicate rule at
    /// [`ArchiveWriter::finish`] holds over copied names too (by the name as written, decoded as the reader decodes it, and by the name
    /// the archive kept the entry under).
    ///
    /// **What a copy does not keep**, since it writes a well-formed archive, and what [`copy_account`] counts by why ([`CopyAccount`],
    /// [`Dropped`]): bytes no header announces (before the first entry, between two, after the last, and between the directory and the end
    /// records; a data descriptor where no flag says one follows, or of a form its local header does not announce, is such bytes), the
    /// directory's bytes after its last row, the archive's ZIP64 end records, its comment, bytes after the end record, and the order of a
    /// central directory that is not the order of the file. A copy of every entry in the order of the file is the file, byte for byte,
    /// exactly when the account says nothing was rewritten, reordered or left out.
    pub fn copy(&mut self, archive: &Archive<'_>, index: usize) -> Result<Copied, ContainerError> {
        self.copy_counted(archive, index, &mut Work::default())
    }

    /// [`ArchiveWriter::copy`], adding the records of the extra fields the copy walked to `work` ([`Work::local_extra_records`]: the local
    /// header's, looked through for its ZIP64 record, and, for an entry written under headers made anew, the local header's and the row's
    /// again). The count is made whether the entry is copied or refused.
    pub fn copy_counted(&mut self, archive: &Archive<'_>, index: usize, work: &mut Work) -> Result<Copied, ContainerError> {
        let Some(entry) = archive.entries().get(index) else { return Err(corrupt("the archive holds no such entry to copy")) };
        let source = archive.source();
        let plan = plan(archive, entry, work)?;
        let (row, local, data_end) = (&plan.row, &plan.local, plan.data_end);
        let written = zipdir::decode_written(row.name);
        check_name(&written, row.name.len(), entry.folder)?;
        let size = usize::try_from(entry.size).map_err(|_| too_large())?;
        self.check_room(size)?;
        let data = source.get(local.data..data_end).ok_or_else(|| corrupt("the data of an entry to copy is not in the file"))?;
        let mut names = vec![written.into_bytes()];
        if entry.name.as_bytes() != names.first().map(Vec::as_slice).unwrap_or_default() {
            names.push(entry.name.as_bytes().to_vec());
        }
        let offset = u32::try_from(self.out.len()).map_err(|_| too_large())?;
        if plan.exact {
            let bytes = source.get(entry.local_offset..plan.end()).ok_or_else(|| corrupt("an entry to copy is not in the file"))?;
            let mut central = row.bytes.to_vec();
            central.get_mut(ROW_OFFSET_FIELD..ROW_OFFSET_FIELD + 4).ok_or_else(|| corrupt("a row too short"))?.copy_from_slice(&offset.to_le_bytes());
            self.grow(bytes.len())?;
            self.out.extend_from_slice(bytes);
            self.rows.push(Row { central, names });
            return Ok(Copied::Exact);
        }
        let (local_extra, central_extra) = (zipdir::local_extra_kept(local.extra, work), zipdir::row_extra_kept(row.extra, work));
        let header = Header {
            made_by: entry.version_made_by,
            needed: entry.version_needed,
            flags: entry.flags & !FLAG_DESCRIPTOR,
            method: entry.method,
            time: entry.time,
            date: entry.date,
            crc: entry.crc,
            compressed: u32::try_from(data.len()).map_err(|_| too_large())?,
            size: u32::try_from(size).map_err(|_| too_large())?,
            name: row.name,
            internal: entry.internal_attributes,
            external: entry.external_attributes,
            local_extra: &local_extra,
            central_extra: &central_extra,
            comment: row.comment,
        };
        self.write(&header, data, names)?;
        Ok(Copied::Rewritten)
    }

    /// Writes the file at `index` of `archive` with `data` in place of what it holds, under the entry's own headers: its name as written, its
    /// method (stored stays stored and deflated stays deflated, even where that is larger, "a changed entry keeps its
    /// method"), versions, flags but the data descriptor's bit, date and time, attributes, extra fields (ZIP64 records, and a local header's
    /// Unicode path records, left out as for a copy) and comment; only the checksum and the sizes are those of `data`. So a save that changes
    /// one part of a package changes that part's bytes and sizes and no other field of its headers. A folder, an index past the archive's
    /// entries, a row or local header that is not where the entry says, and a name this writer would not write are refused as
    /// [`ArchiveWriter::copy`] refuses them, and nothing is written then. The records of the extra fields walked are added to `work`.
    pub fn replace(&mut self, archive: &Archive<'_>, index: usize, data: &[u8], work: &mut Work) -> Result<(), ContainerError> {
        let Some(entry) = archive.entries().get(index) else { return Err(corrupt("the archive holds no such entry to replace")) };
        if entry.folder {
            return Err(corrupt("a folder holds no data to replace"));
        }
        let method = entry.compression().ok_or_else(|| corrupt("an entry to replace is neither stored nor deflated"))?;
        let plan = plan(archive, entry, work)?;
        let row = &plan.row;
        let written = zipdir::decode_written(row.name);
        check_name(&written, row.name.len(), false)?;
        self.check_room(data.len())?;
        let mut names = vec![written.into_bytes()];
        if entry.name.as_bytes() != names.first().map(Vec::as_slice).unwrap_or_default() {
            names.push(entry.name.as_bytes().to_vec());
        }
        let body = match method {
            Method::Stored => Body::Stored(data),
            Method::Deflated => Body::Deflated(deflate(data)?),
        };
        let bytes = body.bytes();
        let (local_extra, central_extra) = (zipdir::local_extra_kept(plan.local.extra, work), zipdir::row_extra_kept(row.extra, work));
        let header = Header {
            made_by: entry.version_made_by,
            needed: entry.version_needed,
            flags: entry.flags & !FLAG_DESCRIPTOR,
            method: method.number(),
            time: entry.time,
            date: entry.date,
            crc: crc32fast::hash(data),
            compressed: u32::try_from(bytes.len()).map_err(|_| too_large())?,
            size: u32::try_from(data.len()).map_err(|_| too_large())?,
            name: row.name,
            internal: entry.internal_attributes,
            external: entry.external_attributes,
            local_extra: &local_extra,
            central_extra: &central_extra,
            comment: row.comment,
        };
        self.write(&header, bytes, names)
    }

    /// The name rules, the count and the size, before anything is compressed.
    fn check(&self, name: &str, size: usize, folder: bool) -> Result<(), ContainerError> {
        check_name(name, name.len(), folder)?;
        self.check_room(size)
    }

    /// Room for one more entry of `size` uncompressed bytes: under the count a plain end record holds, and under 4 GiB.
    fn check_room(&self, size: usize) -> Result<(), ContainerError> {
        if self.rows.len() >= MAX_ITEMS {
            return Err(ContainerError::TooManyParts { limit: MAX_ITEMS });
        }
        if u32::try_from(size).is_err() {
            return Err(too_large());
        }
        Ok(())
    }

    /// The archive, with `more` bytes and the directory still to come, stays under 4 GiB; and the memory for them is had.
    fn grow(&mut self, more: usize) -> Result<(), ContainerError> {
        let after = self.out.len().checked_add(more).ok_or_else(too_large)?;
        if u32::try_from(after).is_err() {
            return Err(too_large());
        }
        self.rows.try_reserve(1).map_err(|_| out_of_memory())?;
        self.reserve_out(more)
    }

    /// This writer, with an output that grows **by an eighth** of what it holds at least (and by exactly what is needed when the eighth is not to be had), the growth
    /// of the buffer the encoder deflates into, and not by what a `Vec` does by itself, which can reserve twice what is held: a package of 500 MB then reserves 500 MB
    /// and a little, not a gigabyte of address space. The bytes written are the same. A writer made by [`ArchiveWriter::new`] keeps the growth it always had,
    /// since a caller's measured memory (the `.odg` writer's) rests on it.
    #[must_use]
    pub fn tight(mut self) -> ArchiveWriter {
        self.tight = true;
        self
    }

    /// Room for `more` bytes in the output: the growth of the `Vec` itself, or an eighth at a time for a [`tight`](ArchiveWriter::tight) writer.
    fn reserve_out(&mut self, more: usize) -> Result<(), ContainerError> {
        if !self.tight {
            return self.out.try_reserve(more).map_err(|_| out_of_memory());
        }
        if self.out.capacity().saturating_sub(self.out.len()) >= more {
            return Ok(());
        }
        let step = (self.out.len() / 8).max(more);
        if self.out.try_reserve_exact(step).is_ok() {
            return Ok(());
        }
        self.out.try_reserve_exact(more).map_err(|_| out_of_memory())
    }

    /// How many bytes the archive holds so far: the local headers and the data of the entries written, and not the directory, which [`ArchiveWriter::finish`]
    /// adds. A caller that holds a budget of memory counts what each entry took by the difference.
    pub fn written_bytes(&self) -> usize {
        self.out.len()
    }

    /// Writes an entry this writer made: its local header and data, and its row for the directory.
    fn put(&mut self, name: &str, crc: u32, size: usize, body: &Body<'_>, folder: bool) -> Result<(), ContainerError> {
        let method = body.method().number();
        let bytes = body.bytes();
        let header = Header {
            made_by: version_needed(method, folder),
            needed: version_needed(method, folder),
            flags: if name.is_ascii() { 0 } else { FLAG_UTF8_NAME },
            method,
            time: 0,
            date: DOS_DATE,
            crc,
            compressed: u32::try_from(bytes.len()).map_err(|_| too_large())?,
            size: u32::try_from(size).map_err(|_| too_large())?,
            name: name.as_bytes(),
            internal: 0,
            external: if folder { DOS_DIRECTORY } else { 0 },
            local_extra: &[],
            central_extra: &[],
            comment: &[],
        };
        self.write(&header, bytes, vec![name.as_bytes().to_vec()])
    }

    /// Writes the local header of `header` and `data` after it, and keeps its row.
    fn write(&mut self, header: &Header<'_>, data: &[u8], names: Vec<Vec<u8>>) -> Result<(), ContainerError> {
        if !header.fits() {
            let name = String::from_utf8_lossy(header.name.get(..64).unwrap_or(header.name)).into_owned();
            return Err(ContainerError::InvalidPartName { name, reason: "longer, with its extra fields and comment, than a ZIP header holds" });
        }
        let offset = u32::try_from(self.out.len()).map_err(|_| too_large())?;
        self.grow(30usize.saturating_add(header.name.len()).saturating_add(header.local_extra.len()).saturating_add(data.len()))?;
        header.local(&mut self.out);
        self.out.extend_from_slice(data);
        self.rows.push(Row { central: header.central(offset), names });
        Ok(())
    }

    /// The central directory and the end record: the archive is complete. Two entries of one name, compared exactly, are
    /// `duplicate_part`, and nothing is given.
    pub fn finish(mut self) -> Result<Vec<u8>, ContainerError> {
        let mut order: Vec<(&[u8], usize)> =
            self.rows.iter().enumerate().flat_map(|(owner, row)| row.names.iter().map(move |name| (name.as_slice(), owner))).collect();
        order.sort_unstable();
        let twice = order.windows(2).find_map(|pair| match pair {
            [(first, a), (second, b)] if first == second && a != b => Some(*first),
            _ => None,
        });
        if let Some(name) = twice {
            let name = String::from_utf8_lossy(name).into_owned();
            return Err(ContainerError::DuplicatePart { first: name.clone(), second: name });
        }
        let directory_start = u32::try_from(self.out.len()).map_err(|_| too_large())?;
        let directory_bytes: usize = self.rows.iter().map(|r| r.central.len()).fold(22usize, usize::saturating_add);
        let end = self.out.len().checked_add(directory_bytes).ok_or_else(too_large)?;
        if u32::try_from(end).is_err() {
            return Err(too_large());
        }
        self.reserve_out(directory_bytes)?;
        let count = u16::try_from(self.rows.len()).map_err(|_| ContainerError::TooManyParts { limit: MAX_ITEMS })?;
        let out = &mut self.out;
        for row in &self.rows {
            out.extend_from_slice(&row.central);
        }
        let directory_size = u32::try_from(out.len() - directory_start as usize).map_err(|_| too_large())?;
        out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&directory_size.to_le_bytes());
        out.extend_from_slice(&directory_start.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        Ok(self.out)
    }
}

fn too_large() -> ContainerError {
    ContainerError::PackageTooLarge { limit: MAX_ARCHIVE }
}

fn out_of_memory() -> ContainerError {
    ContainerError::OutOfMemory { what: "the archive being written".to_owned() }
}

fn corrupt(detail: &str) -> ContainerError {
    ContainerError::ZipCorrupt { detail: detail.to_owned() }
}

/// The name rules of every entry this writer writes, for `name` as it will be written (`raw_len` bytes of it).
fn check_name(name: &str, raw_len: usize, folder: bool) -> Result<(), ContainerError> {
    let bytes = name.as_bytes();
    let bare = name.strip_suffix('/').unwrap_or(name);
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    if name.starts_with('/') || name.contains('\\') || drive || bare.split('/').any(|segment| segment == "..") {
        return Err(ContainerError::PathTraversal { name: name.to_owned() });
    }
    let invalid = |reason: &'static str| ContainerError::InvalidPartName { name: name.chars().take(64).collect(), reason };
    if bare.is_empty() {
        return Err(invalid("empty"));
    }
    if name.ends_with('/') != folder {
        return Err(invalid(if folder {
            "a folder's name that does not end in a slash"
        } else {
            "a file's name that ends in a slash, as a folder's does"
        }));
    }
    if u16::try_from(raw_len).is_err() {
        return Err(invalid("longer than the 65,535 bytes a ZIP name can be"));
    }
    Ok(())
}

/// The plan of `entry`'s copy (see [`ArchiveWriter::copy`]): its headers are kept as they are when the offset, the one field written
/// anew, is the row's own, and the local header says what the row says, as a reader that walks the file from local header to local header
/// reads it. Its data, and a data descriptor, must end by the next local header in the file or the directory: the layout the reader checked
/// holds the data there, and a descriptor that ran on would be another entry's bytes.
fn plan<'a>(archive: &Archive<'a>, entry: &Entry, work: &mut Work) -> Result<CopyPlan<'a>, ContainerError> {
    let source = archive.source();
    let row = zipdir::row_fields(source, entry.row_offset, entry.row_len)?;
    let local = zipdir::local_fields(source, entry.local_offset)?;
    let room = archive.room_after(entry.local_offset);
    let data_end = usize::try_from(entry.compressed)
        .ok()
        .and_then(|c| local.data.checked_add(c))
        .filter(|&end| end <= room)
        .ok_or_else(|| corrupt("the data of an entry to copy is not where its headers say"))?;
    let local_zip64 = zipdir::zip64_record(local.extra, work);
    let announced = local.flags & FLAG_DESCRIPTOR != 0;
    // The descriptor's form is the local header's to say: sizes of 8 bytes with a ZIP64 record, of 4 without (APPNOTE 4.3.9.2). Trying the
    // short form first took the first 16 bytes of a zero-length entry's 24 for a descriptor, as both state zeros (part (a)).
    let descriptor =
        if announced { zipdir::descriptor_len(source, data_end, room, row.crc, entry.compressed, entry.size, local_zip64.is_some()) } else { None };
    // A descriptor of the other form, where the announced one is not: told apart from bytes no flag announces.
    let wrong_form = if announced && descriptor.is_none() {
        zipdir::descriptor_len(source, data_end, room, row.crc, entry.compressed, entry.size, local_zip64.is_none()).unwrap_or(0)
    } else {
        0
    };
    let plain = row.local32 != SENTINEL32 && row.disk == 0;
    let agree = plain && local.name == row.name && local.method == row.method && local.flags == row.flags;
    let exact = agree
        && if announced {
            descriptor.is_some()
        } else {
            // Sizes left to a ZIP64 field (the 32-bit field 0xFFFFFFFF in both headers) are those the local header's own record gives,
            // both of them (APPNOTE 4.5.3), and the row's: a streaming reader takes them from the local record.
            let stated = (local.crc, local.compressed, local.size) == (row.crc, row.compressed32, row.size32);
            let wide = local.compressed == SENTINEL32 || local.size == SENTINEL32;
            stated && (!wide || local_zip64.and_then(zipdir::zip64_sizes) == Some((entry.size, entry.compressed)))
        };
    Ok(CopyPlan { row, local, data_end, descriptor: descriptor.unwrap_or(0), wrong_form, exact })
}

/// The bytes from `from` to `to`, none when `to` is not past `from`.
fn span(from: usize, to: usize) -> u64 {
    u64::try_from(to.saturating_sub(from)).unwrap_or(u64::MAX)
}

/// What a copy of every entry of `archive`, in the order the entries lie in the file, keeps and leaves out ([`CopyAccount`]): each entry
/// planned as [`ArchiveWriter::copy`] plans it, one sort of the entries, and no byte written or inflated. A row or local header that is not
/// where its entry says is `zip_corrupt`, as for [`ArchiveWriter::copy`].
pub fn copy_account(archive: &Archive<'_>) -> Result<CopyAccount, ContainerError> {
    copy_account_counted(archive, &mut Work::default())
}

/// [`copy_account`], adding the records of the local headers' extra fields it walked to `work` ([`Work::local_extra_records`]), whether the
/// account is made or the archive refused.
pub fn copy_account_counted(archive: &Archive<'_>, work: &mut Work) -> Result<CopyAccount, ContainerError> {
    let entries = archive.entries();
    let mut account = CopyAccount {
        rows_reordered: entries.windows(2).any(|pair| matches!(pair, [a, b] if a.local_offset > b.local_offset)),
        rows_not_kept: archive.rows().saturating_sub(entries.len()),
        ..CopyAccount::default()
    };
    let mut order: Vec<(usize, &Entry)> = entries.iter().map(|e| (e.local_offset, e)).collect();
    order.sort_unstable_by_key(|&(offset, _)| offset);
    let mut at = 0usize;
    for (offset, entry) in order {
        let plan = plan(archive, entry, work)?;
        account.dropped.unannounced = account.dropped.unannounced.saturating_add(span(at, offset));
        account.dropped.descriptor_form = account.dropped.descriptor_form.saturating_add(u64::try_from(plan.wrong_form).unwrap_or(u64::MAX));
        at = plan.accounted_end().max(at);
        if plan.exact {
            account.exact += 1;
        } else {
            account.rewritten += 1;
        }
    }
    let tail = archive.tail();
    let records = tail.zip64_record.unwrap_or(tail.end_record);
    let dropped = &mut account.dropped;
    dropped.unannounced = dropped.unannounced.saturating_add(span(at, archive.directory_start())).saturating_add(span(tail.directory_end, records));
    dropped.directory_tail = span(tail.rows_end, tail.directory_end);
    dropped.zip64_end_records = span(records, tail.end_record);
    dropped.archive_comment = u64::try_from(tail.comment).unwrap_or(u64::MAX);
    dropped.after_end_record = u64::try_from(archive.bytes_after_end_record()).unwrap_or(u64::MAX);
    Ok(account)
}

/// The level of [`Pack::Level`] is deflate's (0 to 9): a level past it is refused as `unsupported_compression`.
fn level_is_deflate(name: &str, level: u32) -> Result<(), ContainerError> {
    if level > 9 {
        return Err(ContainerError::UnsupportedCompression { name: name.chars().take(64).collect(), method: format!("deflate level {level}") });
    }
    Ok(())
}

/// What the compression of the entry `name` of `data`, for `how`, makes: the bytes deflated, or stored, and the checksum, with nothing written. **It does what [`ArchiveWriter::add`],
/// [`ArchiveWriter::add_smallest`] or [`ArchiveWriter::add_at_level`] does before it writes**, and may be called on any thread; [`ArchiveWriter::add_packed`] writes it.
pub fn pack(name: &str, data: &[u8], how: Pack) -> Result<Packed, ContainerError> {
    crate::fault::strike_pack(name);
    if let Pack::Level(level) = how {
        level_is_deflate(name, level)?;
    }
    check_name(name, name.len(), false)?;
    if u32::try_from(data.len()).is_err() {
        return Err(too_large());
    }
    let whole = usize::try_from(u32::MAX).unwrap_or(usize::MAX);
    let body = match how {
        Pack::Stored => PackedBody::Stored,
        Pack::Deflated => PackedBody::Deflated(deflate(data)?),
        Pack::Smallest if data.is_empty() => PackedBody::Stored,
        Pack::Smallest => {
            let bytes = deflate(data)?;
            if bytes.len() < data.len() && readable_ratio(data.len(), bytes.len()) { PackedBody::Deflated(bytes) } else { PackedBody::Stored }
        }
        Pack::Level(level) => {
            let bytes = deflate_at(data, Compression::new(level), whole)?;
            if readable_ratio(data.len(), bytes.len()) { PackedBody::Deflated(bytes) } else { PackedBody::Stored }
        }
    };
    Ok(Packed { body, crc: crc32fast::hash(data), size: data.len() })
}

/// Whether an entry of `size` bytes that deflates to `compressed` is one this crate's reader reads: its size is at most [`MAX_RATIO`] times what it is compressed to (the reader's own
/// rule, which refuses `size > MAX_RATIO * compressed` as `zip_ratio_exceeded`, before a byte is inflated). Deflate cannot go past a ratio of about 1,032, so only an entry of one
/// pattern repeated a megabyte over is not.
pub(crate) fn readable_ratio(size: usize, compressed: usize) -> bool {
    u128::try_from(size).is_ok_and(|size| size <= u128::from(MAX_RATIO).saturating_mul(u128::try_from(compressed).unwrap_or(u128::MAX)))
}

/// APPNOTE 4.4.3.2: 2.0 for deflate and for a folder, 1.0 for a stored file.
fn version_needed(method: u16, folder: bool) -> u16 {
    if method == 8 || folder { 20 } else { 10 }
}

/// `data` deflated: at the default level, or the fast one past [`FAST_ABOVE`]. Memory that is not had is [`ContainerError::OutOfMemory`], and
/// an output of more than a ZIP entry's size field holds is refused as it grows.
fn deflate(data: &[u8]) -> Result<Vec<u8>, ContainerError> {
    deflate_within(data, usize::try_from(u32::MAX).unwrap_or(usize::MAX))
}

/// [`deflate`], refusing an output of more than `room` bytes as `package_too_large`.
fn deflate_within(data: &[u8], room: usize) -> Result<Vec<u8>, ContainerError> {
    deflate_into(data, Sink::new(room))
}

/// [`deflate_within`] into the sink given.
fn deflate_into(data: &[u8], sink: Sink) -> Result<Vec<u8>, ContainerError> {
    let level = if data.len() > FAST_ABOVE { Compression::fast() } else { Compression::default() };
    deflate_into_at(data, sink, level)
}

/// `data` deflated at exactly `level`, refusing an output of more than `room` bytes as `package_too_large`.
fn deflate_at(data: &[u8], level: Compression, room: usize) -> Result<Vec<u8>, ContainerError> {
    deflate_into_at(data, Sink::new(room), level)
}

/// `data` deflated at `level` into the sink given.
fn deflate_into_at(data: &[u8], sink: Sink, level: Compression) -> Result<Vec<u8>, ContainerError> {
    let stopped = std::rc::Rc::clone(&sink.stopped);
    let mut encoder = DeflateEncoder::new(sink, level);
    let written = encoder.write_all(data);
    let finished = encoder.finish();
    match (stopped.get(), written, finished) {
        (Stopped::TooLarge, ..) => Err(too_large()),
        (Stopped::NoMemory, ..) => Err(out_of_memory()),
        (Stopped::No, Ok(()), Ok(sink)) => Ok(sink.out),
        _ => Err(ContainerError::ZipCorrupt { detail: "an entry could not be compressed".to_owned() }),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/zip/write/tests.rs"]
mod tests;
