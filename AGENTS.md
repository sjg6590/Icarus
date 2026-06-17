# Icarus — Agent Instructions

Icarus is a terminal-native, AI-powered IDE for Rust (Rust + ratatui + tokio). It is built primarily by AI dev sessions. **Current status: Phase 0 complete.** Next unblocked workstreams: **1A (TUI shell)** and **1B (text engine)** in parallel — see `docs/05-roadmap.md`.

## Before writing any code

Read, in this order:

1. `docs/05-roadmap.md` — find your workstream (e.g. `3A`), its dependencies, and its exit criteria.
2. `docs/02-architecture.md` — the crate boundaries and invariants you must respect.
3. `docs/06-development-protocol.md` — the Iron Rules. This is the binding contract.
4. The relevant `F-xxx` specs in `docs/04-features.md` for what you're building.

## Hard rules (summary — protocol doc is authoritative)

- **One workstream per session**, on branch `ws/<id>-<slug>`. Declare which crates you will touch before editing; touch nothing else.
- **Never modify a frozen interface** (ledger in protocol doc). Breaking need ⇒ draft an RFC in `docs/rfcs/`; a human accepts it — never self-accept.
- **All text mutations go through `Document::apply(Transaction)`** — in features, agent tools, and tests alike.
- **Green before merge:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test`.
- **Pull requests only:** never push to `main`; see [CONTRIBUTING.md](CONTRIBUTING.md).
- **Never rewrite another workstream's code to make yours fit** — report the mismatch instead.
- New dependency ⇒ add the rationale row to `docs/03-tech-stack.md` in the same PR.
- On session end: tick roadmap checkboxes, update the freeze ledger if a phase closed, append to the session log in the protocol doc.

## Layout (once Phase 0 lands)

| Crate | Owns |
|---|---|
| `crates/icarus-core` | Text engine: rope, `Transaction`, `Selection`, undo, position encoding. Depends on no internal crate. |
| `crates/icarus-tui` | Rendering, widgets, themes, input decoding. Never mutates documents. |
| `crates/icarus-syntax` | Tree-sitter parsing, highlight spans, node queries. |
| `crates/icarus-lsp` | rust-analyzer client (JSON-RPC over stdio). |
| `crates/icarus-cargo` | Cargo task runner + JSON diagnostic parsing. |
| `crates/icarus-ai` | Provider abstraction, streaming, prompts, budgets. No editor deps. |
| `crates/icarus-context` | Codebase index: symbols, embeddings, retrieval. |
| `crates/icarus-agent` | Agent loop + tool traits (implemented by the binary). |
| `crates/icarus` | The binary: `AppState`, event loop, keymaps, config, all glue. |

Logs go to file via `tracing` — never stdout/stderr (the TUI owns the terminal).
