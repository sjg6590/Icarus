//! Ordered, non-overlapping text changes. Composed and inverted by transactions.

use crate::CharIdx;

/// A single contiguous replacement in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Start of the range to replace (inclusive).
    pub start: CharIdx,
    /// End of the range to replace (exclusive).
    pub end: CharIdx,
    /// Replacement text.
    pub new_text: String,
}

/// An atomic, ordered set of non-overlapping changes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    changes: Vec<Change>,
}

impl ChangeSet {
    /// Creates an empty change set.
    #[must_use]
    pub fn new() -> Self {
        Self { changes: Vec::new() }
    }

    /// Returns the underlying changes in application order.
    #[must_use]
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Composes two change sets into one.
    pub fn compose(_left: &Self, _right: &Self) -> Self {
        todo!("ChangeSet::compose")
    }

    /// Inverts a change set relative to the document it was applied against.
    pub fn invert(_self_: &Self, _old_text: &ropey::Rope) -> Self {
        todo!("ChangeSet::invert")
    }
}
