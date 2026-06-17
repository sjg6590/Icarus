//! Stable identifiers for documents and edit attribution.

use std::fmt;

/// Opaque document handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(u64);

impl DocumentId {
    /// Creates a document id from a raw value.
    #[must_use]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Returns the raw id value.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "doc:{}", self.0)
    }
}

/// Opaque AI request id for edit attribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AiRequestId(u64);

impl AiRequestId {
    /// Creates an AI request id from a raw value.
    #[must_use]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Opaque agent run id for edit attribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AgentRunId(u64);

impl AgentRunId {
    /// Creates an agent run id from a raw value.
    #[must_use]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }
}
