//! Atomic, undoable, attributable text changes.

use crate::{ChangeSet, EditOrigin, Selection};

/// An atomic, undoable, attributable set of text changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    changes: ChangeSet,
    selection_after: Option<Selection>,
    pub origin: EditOrigin,
}

impl Transaction {
    /// Creates a new transaction.
    #[must_use]
    pub fn new(changes: ChangeSet, selection_after: Option<Selection>, origin: EditOrigin) -> Self {
        Self { changes, selection_after, origin }
    }

    /// Returns the change set.
    #[must_use]
    pub fn changes(&self) -> &ChangeSet {
        &self.changes
    }

    /// Returns the selection to apply after this transaction.
    #[must_use]
    pub fn selection_after(&self) -> Option<&Selection> {
        self.selection_after.as_ref()
    }
}
