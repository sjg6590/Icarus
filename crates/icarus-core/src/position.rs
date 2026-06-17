//! Position encoding utilities for LSP and rope indexing.

use ropey::Rope;

/// Character index into a rope (Unicode scalar value boundary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharIdx(pub usize);

impl CharIdx {
    /// Creates a character index.
    #[must_use]
    pub const fn new(idx: usize) -> Self {
        Self(idx)
    }

    /// Returns the raw index value.
    #[must_use]
    pub const fn raw(self) -> usize {
        self.0
    }
}

/// LSP-compatible line/character position.
///
/// Will align with `lsp-types::Position` once the LSP client lands (Phase 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LspPosition {
    /// Zero-based line number.
    pub line: u32,
    /// Character offset (encoding-dependent).
    pub character: u32,
}

/// Position encoding negotiated with language servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PositionEncoding {
    /// UTF-16 code units (LSP default).
    #[default]
    Utf16,
    /// UTF-8 byte offset (rust-analyzer preferred).
    Utf8,
}

/// Converts a rope character index to an LSP position.
#[allow(dead_code)] // Phase 1: position encoding implementation.
pub fn char_to_lsp(doc: &Rope, pos: CharIdx, enc: PositionEncoding) -> LspPosition {
    let _ = (doc, pos, enc);
    todo!("position::char_to_lsp")
}

/// Converts an LSP position to a rope character index.
#[allow(dead_code)] // Phase 1: position encoding implementation.
pub fn lsp_to_char(doc: &Rope, pos: LspPosition, enc: PositionEncoding) -> CharIdx {
    let _ = (doc, pos, enc);
    todo!("position::lsp_to_char")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_idx_orders() {
        assert!(CharIdx(1) > CharIdx(0));
    }
}
