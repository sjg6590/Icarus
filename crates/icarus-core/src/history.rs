//! Undo/redo tree of inverse transactions (Phase 1 implementation).

use crate::Transaction;

/// Branching undo history for a document.
#[derive(Debug, Clone, Default)]
pub struct History {
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
}

impl History {
    /// Creates an empty history.
    #[must_use]
    pub fn new() -> Self {
        Self { undo_stack: Vec::new(), redo_stack: Vec::new() }
    }

    /// Pushes an inverse transaction onto the undo stack.
    pub fn push_undo(&mut self, inverse: Transaction) {
        self.undo_stack.push(inverse);
        self.redo_stack.clear();
    }

    /// Returns whether an undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns whether a redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
