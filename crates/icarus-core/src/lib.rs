//! Text engine foundation: rope-backed documents, transactions, selection, and
//! position encoding. Depends on no internal crate; every other subsystem trusts
//! this module for buffer mutations.

mod changeset;
mod document;
mod history;
mod ids;
mod origin;
mod position;
mod selection;
mod syntax;
mod transaction;

pub use changeset::ChangeSet;
pub use document::{AppliedChange, Document};
pub use history::History;
pub use ids::{AgentRunId, AiRequestId, DocumentId};
pub use origin::EditOrigin;
pub use position::{CharIdx, LspPosition, PositionEncoding};
pub use selection::{SelRange, Selection};
pub use syntax::SyntaxState;
pub use transaction::Transaction;
