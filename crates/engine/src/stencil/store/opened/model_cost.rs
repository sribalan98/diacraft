//! What a stencil's model took of the reader's limits: the figures of its report.

/// What a stencil's model took of the reader's limits: the figures of its report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelCost {
    pub xml_bytes: u64,
    pub items: u64,
    pub media_bytes: u64,
    /// The bytes of memory the model took, as the reader charged them (`Stats::memory_bytes`): what a read of another file leaves room for while the stencil is open. **The
    /// sums above are caps of what the stencils may hold of one file's limits; this is what they hold of the memory** (the items are summed, and a model is
    /// not its items).
    pub memory_bytes: u64,
}

impl ModelCost {
    /// The cost the reader reports for a file it read.
    pub fn of(stats: &diacraft_vsdx::Stats) -> ModelCost {
        ModelCost {
            xml_bytes: stats.xml_bytes,
            items: u64::try_from(stats.items).unwrap_or(u64::MAX),
            media_bytes: stats.media_bytes,
            memory_bytes: stats.memory_bytes,
        }
    }
}
