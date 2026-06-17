//! Multi-cursor-ready selection model (v1 ships single-cursor).

use smallvec::SmallVec;

use crate::CharIdx;

/// A single cursor or selection range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelRange {
    /// Anchor position (where selection started).
    pub anchor: CharIdx,
    /// Head position (where cursor currently is).
    pub head: CharIdx,
}

impl SelRange {
    /// Creates a collapsed cursor at `pos`.
    #[must_use]
    pub const fn cursor(pos: CharIdx) -> Self {
        Self { anchor: pos, head: pos }
    }
}

/// One or more selection ranges with a designated primary cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    ranges: SmallVec<[SelRange; 1]>,
    primary: usize,
}

impl Selection {
    /// Creates a single-cursor selection at `pos`.
    #[must_use]
    pub fn cursor(pos: CharIdx) -> Self {
        Self { ranges: SmallVec::from_elem(SelRange::cursor(pos), 1), primary: 0 }
    }

    /// Returns all selection ranges.
    #[must_use]
    pub fn ranges(&self) -> &[SelRange] {
        &self.ranges
    }

    /// Returns the index of the primary cursor.
    #[must_use]
    pub const fn primary(&self) -> usize {
        self.primary
    }

    /// Returns the primary selection range.
    #[must_use]
    pub fn primary_range(&self) -> SelRange {
        self.ranges[self.primary]
    }
}
