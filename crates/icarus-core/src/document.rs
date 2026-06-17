//! Rope-backed document buffer. All text mutations go through [`Document::apply`].

use std::path::PathBuf;

use ropey::Rope;

use crate::{DocumentId, History, Selection, SyntaxState, Transaction};

/// Summary of what changed when a transaction was applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedChange {
    /// Document version after the transaction.
    pub version: u64,
    /// Inverse transaction for undo.
    pub inverse: Transaction,
}

/// A single editable text buffer.
#[allow(dead_code)] // Phase 1: history and syntax wired through apply/undo.
pub struct Document {
    pub id: DocumentId,
    text: Rope,
    pub version: u64,
    history: History,
    syntax: Option<SyntaxState>,
    pub path: Option<PathBuf>,
    pub modified: bool,
}

impl Document {
    /// Creates an empty document with the given id.
    #[must_use]
    pub fn new(id: DocumentId) -> Self {
        Self {
            id,
            text: Rope::new(),
            version: 0,
            history: History::new(),
            syntax: None,
            path: None,
            modified: false,
        }
    }

    /// Returns read-only access to the underlying rope.
    #[must_use]
    pub fn text(&self) -> &Rope {
        &self.text
    }

    /// Returns the current selection (Phase 1: stored on document).
    #[must_use]
    pub fn selection(&self) -> Selection {
        Selection::cursor(crate::CharIdx::new(0))
    }

    /// The single choke point for text mutation. No other code path may mutate text.
    pub fn apply(&mut self, _tx: &Transaction) -> AppliedChange {
        todo!("Document::apply")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_is_empty() {
        let doc = Document::new(DocumentId::new(1));
        assert_eq!(doc.text().len_chars(), 0);
        assert_eq!(doc.version, 0);
        assert!(!doc.modified);
    }
}
