---
paths:
  - "crates/**/*.rs"
  - "crates/**/Cargo.toml"
---

# Rust Conventions (Icarus)

## Architecture invariants

- **`icarus-core` depends on no internal crate.** Foundation everything trusts.
- **`icarus-ai` and `icarus-cargo` depend on no internal crate.** Plain types only — enables Phase 4 parallel with editor work.
- **`icarus-tui` never mutates documents.** Renders only.
- **Only the `icarus` binary** may depend on all crates; cross-subsystem glue lives there.
- **All text mutations** go through `Document::apply(Transaction)` with a correct `EditOrigin`. No direct rope writes, no `std::fs::write` to open buffers.
- **Async at the edges:** main loop is sync; LSP/AI/cargo/indexing communicate via channels (`AppEvent`). Subsystems never call into `AppState`.
- **Stale async results:** version-stamp every request; discard or rebase when document version changed.

## Code style

- `#![forbid(unsafe_code)]` in all crates unless RFC justifies otherwise.
- `deny(clippy::unwrap_used)` outside tests in subsystem crates.
- `thiserror` in library crates; `anyhow` in the binary only.
- `icarus-core` stays minimal: ropey, smallvec, thiserror — nothing else without RFC.

## Module headers

Every module gets a `//!` contract comment: what it owns, what it must never do.

```rust
//! Renders editor widgets. Never mutates documents or performs I/O.
```

## Testing per crate

| Crate | Required coverage |
|---|---|
| icarus-core | proptest: apply∘invert, ChangeSet composition, position round-trips; undo tree unit tests |
| icarus-tui | insta snapshots via `TestBackend`; input-decode unit tests |
| icarus-syntax | golden highlight-span fixtures |
| icarus-lsp | mock-server protocol tests; optional rust-analyzer smoke |
| icarus-cargo | fixture JSON diagnostics; task lifecycle |
| icarus-ai | wiremock: streaming, 429/500/timeout, malformed SSE, cancellation, key redaction |
| icarus-context | index determinism on fixture repo; retrieval fixtures |
| icarus-agent | scripted tool-loop against fake workspace; checkpoint/revert byte-identity |
| icarus (binary) | end-to-end scripted-keystroke tests |

Full matrix: `docs/06-development-protocol.md`.

## Error handling

Subsystem failure (rust-analyzer crash, API 500) must never crash the editor. Surface in statusline; auto-restart with backoff where applicable.
