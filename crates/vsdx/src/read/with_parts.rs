//! The phases of a read of a whole package: opening it, the scoped read with its ahead workers, and the checked outcome.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_opc::Package;

use super::Known;
use crate::ahead::{Ahead, Closer, Hook, Lookahead};
use crate::error::{LimitKind, VsdxError};
use crate::limits::Limits;
use crate::read::held::PendingPart;
use crate::read::reader::Reader;
use crate::read::twin::Twin;
use crate::report::ReadReport;

/// The most threads that work ahead on the parts of a read: the read builds the model on its own thread and is the one that limits the speed, so a few threads keep ahead of it (`ahead.rs`).
const AHEAD_THREADS_MOST: usize = 3;

/// Reads the package `bytes`: the package, with the threads its read uses.
pub(super) fn open_package(bytes: &[u8], limits: &Limits, known: Option<&Known<'_>>) -> Result<(Package, usize), VsdxError> {
    let threads = if cfg!(target_arch = "wasm32") { 1 } else { diacraft_container::spare::threads_beside(limits.threads, limits.max_memory) };
    let read = match known {
        Some(known) => known.package(bytes, &limits.opc),
        None => Package::read_threads(bytes, &limits.opc, threads),
    };
    let pkg = read.map_err(VsdxError::Package)?;
    Ok((pkg, threads))
}

/// The scoped read of `pkg` with its workers ahead, and the outcome, report and held parts it gives.
pub(super) fn read_in_scope<'p>(
    pkg: &'p Package,
    threads: usize,
    bytes: &[u8],
    limits: &'p Limits,
    move_held: bool,
    twin: Option<Twin<'p>>,
) -> (Result<Document, VsdxError>, ReadReport, Vec<PendingPart>) {
    let workers = (threads - 1).min(AHEAD_THREADS_MOST);
    let ahead: Option<Arc<Ahead>> = (workers > 0).then(|| Arc::new(Ahead::new(limits.opc.xml.clone())));
    let pkg_ref = pkg;
    let (outcome, report, pending) = std::thread::scope(|scope| {
        // Whatever ends the read (it returns, or it unwinds), the threads are told to go, so that the scope can join them.
        let _closer = ahead.as_deref().map(Closer);
        let mut started = 0usize;
        for _ in 0..workers {
            let Some(work) = ahead.as_ref().map(Arc::clone) else { break };
            // A thread that cannot be made is a thread that is not there: the parts wait for the read, which parses them.
            let spawned = std::thread::Builder::new()
                .name("diacraft-vsdx-ahead".to_owned())
                .spawn_scoped(scope, move || work.serve(&|name| pkg_ref.part(name)));
            if spawned.is_err() {
                break;
            }
            started += 1;
        }
        let mut reader = Reader::new(pkg_ref, limits, bytes.len());
        reader.twin = twin;
        if let Some(ahead) = &ahead
            && started > 0
        {
            reader.look = Some(Lookahead::new(Arc::clone(ahead), started));
            reader.sheets.set_lookahead_hook(Arc::new(Hook(Arc::clone(ahead))));
        }
        reader.package_warnings(pkg_ref.warnings());
        // The model is whole; then the room for the move of the held parts is looked for, as the last thing the budget is asked.
        let read = reader.read_document().and_then(|doc| if move_held { reader.room_to_move().map(|()| doc) } else { Ok(doc) });
        match read {
            Ok(doc) => {
                let pending = std::mem::take(&mut reader.held.pending);
                let report = reader.finish(Some(&doc), bytes.len());
                (Ok(doc), report, pending)
            }
            Err(e) => {
                let mut report = reader.finish(None, bytes.len());
                report.refused_at = Some(crate::report::RefusedAt {
                    part: reader.current_part.as_deref().unwrap_or("").to_owned(),
                    section: reader.sheets.current_section(),
                });
                // A refusal for memory says the budget of the read, whichever of the charges made it (the pool is what is left of it).
                let e = match e {
                    VsdxError::Limit { kind: LimitKind::Memory, .. } => VsdxError::Limit { kind: LimitKind::Memory, max: limits.max_memory },
                    other => other,
                };
                (Err(e), report, Vec::new())
            }
        }
    });
    drop(ahead);
    (outcome, report, pending)
}

/// The outcome, its held parts moved into the document when `move_held`, and every cap checked once more.
pub(super) fn checked_outcome(
    outcome: Result<Document, VsdxError>,
    mut pkg: Package,
    pending: Vec<PendingPart>,
    mut report: ReadReport,
    move_held: bool,
) -> (Result<Document, VsdxError>, ReadReport) {
    match outcome {
        Ok(mut doc) => {
            if move_held {
                crate::read::held::move_parts(&mut pkg, pending, &mut doc, &mut report);
            }
            // The cap of every sheet and the document as a whole, once more over what was built: the reader keeps each cap as it builds, so
            // this finds nothing, and a document that fails it must not be handed out.
            match doc.check_limits() {
                Ok(()) => (Ok(doc), report),
                Err(e) => (Err(VsdxError::Model(e)), report),
            }
        }
        Err(e) => (Err(e), report),
    }
}
