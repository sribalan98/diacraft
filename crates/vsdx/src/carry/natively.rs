//! What a save wrote as real VSDX, and the carrier therefore leaves out (`write/foreign/objects.rs`): **the parts of the other format that went natively** as embeddings (their bytes are the embedding's, and ride nowhere else), by the allocation of the part, and **the shapes whose object frame went natively**, by the allocation of the shape, whose item then holds no `draw:object-ole` element: the model read from the file holds the embedding, and no markup that names an entry that is no longer there.

/// What a save wrote as real VSDX, and the carrier therefore leaves out (`write/foreign/objects.rs`): **the parts of the other format that went natively** as embeddings (their bytes are the
/// embedding's, and ride nowhere else), by the allocation of the part, and **the shapes whose object frame went natively**, by the allocation of the shape, whose item then holds no `draw:object-ole`
/// element: the model read from the file holds the embedding, and no markup that names an entry that is no longer there. A part that a frame which did not go natively names too is not in the set.
#[derive(Default)]
pub(crate) struct Natively {
    pub parts: std::collections::HashSet<usize>,
    pub shapes: std::collections::HashSet<usize>,
}

impl Natively {
    /// The names of the parts of `doc` that went natively, in the model's order: what a caller that saves into this file again is told, so that it gives the writer the drawing without
    /// them. The file holds each such object once, as an embedding, and the drawing keeps the part the embedding was written from.
    pub(crate) fn part_names(&self, doc: &diacraft_doc::Document) -> Vec<std::sync::Arc<str>> {
        if self.parts.is_empty() {
            return Vec::new();
        }
        // One look at each part of the model, as the carrier's own walk of them is counted.
        crate::work::carry_walked(doc.parts.len());
        doc.parts
            .iter()
            .filter(|part| self.parts.contains(&std::sync::Arc::as_ptr(part).addr()))
            .map(|part| std::sync::Arc::clone(&part.name))
            .collect()
    }
}
