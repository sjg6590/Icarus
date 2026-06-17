//! Edit attribution. Enables auditing, selective revert, and stale-result policies.

use crate::{AgentRunId, AiRequestId};

/// Who produced an edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditOrigin {
    /// A direct user keystroke or command.
    User,
    /// An LSP-driven edit (rename, code action, etc.).
    Lsp {
        /// LSP method name (e.g. `"textDocument/rename"`).
        request: &'static str,
    },
    /// An AI-assisted edit (ghost text, inline edit, chat apply).
    Ai {
        /// Correlates with the originating AI request.
        request_id: AiRequestId,
    },
    /// An autonomous agent edit.
    Agent {
        /// Agent run this edit belongs to.
        run_id: AgentRunId,
        /// Step within the run.
        step: u32,
    },
}
