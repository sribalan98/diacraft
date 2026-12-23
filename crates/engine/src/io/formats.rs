//! The file formats a drawing opens from and saves to besides VSDX (native, ODG, draw.io, scene JSON, SVG, BPMN, DOT, GraphML, legacy XML and Mermaid), and what a dropped file is.

pub mod bpmnfile;
pub mod dotfile;
pub mod drawiofile;
pub mod graphmlfile;
pub mod legacyxmlfile;
pub mod mermaidfile;
pub mod nativefile;
pub mod odgfile;
pub mod scenejsonfile;
pub mod svgfile;

pub(crate) mod drop_kind;
pub(crate) mod graphpage;

use crate::HeldMemory;

/// Reads a file with no session: `Ok(None)` when `check` says the file belongs to another reader; else gives `read` the room reserved for it, and says a refusal beside the memory other reads hold.
pub(crate) fn read_unattended<T, E>(
    check: impl FnOnce() -> bool,
    read: impl FnOnce(u64) -> std::result::Result<T, E>,
    said: impl FnOnce(&E, &HeldMemory, u64) -> String,
) -> std::result::Result<Option<T>, String> {
    if !check() {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    read(reservation.bytes()).map(Some).map_err(|refusal| {
        let held = HeldMemory { process: reservation.beside(), ..HeldMemory::default() };
        said(&refusal, &held, reservation.beside_reads())
    })
}
