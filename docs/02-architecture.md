# 02 — Architecture

This document defines the system structure. Its primary job, given AI-driven development, is to draw **hard boundaries**: which code lives where, which interfaces connect subsystems, and which invariants may never be violated. Workstreams in [the roadmap](05-roadmap.md) map 1:1 onto these boundaries.

## Design Tenets

1. **One source of truth.** A single `AppState` owned by the main thread. Rendering is a pure function of state. No subsystem holds its own copy of document text.
2. **Every text mutation is a `Transaction`.** Keystrokes, LSP rename edits, AI ghost-text acceptance, agent file edits — all flow through one choke point: `Document::apply()`. This single rule gives us undo/redo, LSP incremental sync, AI-edit auditability, and checkpoint/revert *for free*, and is the main defense against subsystems corrupting each other's work.
3. **Async at the edges, sync in the core.** The main loop is synchronous and fast. LSP, AI, cargo, and indexing run as tokio tasks that communicate with the core *only* via message channels.
4. **Crates are ownership boundaries.** Each subsystem is its own crate with a deliberately small public API. Concurrent AI dev sessions work on disjoint crates and may not reach across boundaries except through frozen interfaces (see [06-development-protocol.md](06-development-protocol.md)).
5. **Stale results are discarded, not applied.** Every async request carries the document `version` it was computed against. Results arriving after the document changed are rebased when trivial, dropped otherwise. This prevents AI/LSP races from overwriting user edits.

## System Overview

```mermaid
flowchart LR
    subgraph TERM["Terminal"]
        IN["input events"]
        OUT["rendered frames"]
    end

    subgraph MAIN["Main thread — event loop"]
        BUS["event bus<br/>(tokio mpsc)"]
        UPD["update(AppState, Event)"]
        REN["render(AppState) → frame"]
        BUS --> UPD --> REN
    end

    subgraph ASYNC["Tokio runtime — subsystem tasks"]
        LSP["LSP client<br/>↔ rust-analyzer (stdio)"]
        AI["AI providers<br/>↔ Anthropic / OpenAI / Ollama"]
        CGO["Cargo runner<br/>build / test / clippy"]
        IDX["Context indexer<br/>symbols + embeddings"]
        FSW["File watcher"]
    end

    IN --> BUS
    REN --> OUT
    UPD -- "commands (mpsc)" --> ASYNC
    LSP -- "messages" --> BUS
    AI -- "messages" --> BUS
    CGO -- "messages" --> BUS
    IDX -- "messages" --> BUS
    FSW -- "messages" --> BUS
```

The pattern is Elm-style: events in, state update, render. ratatui's immediate-mode model fits this exactly, and `ratatui::backend::TestBackend` lets us snapshot-test rendering headlessly.

## Crate Layout (Cargo workspace)

```
icarus/
├── Cargo.toml              # workspace root
├── crates/
│   ├── icarus-core/        # text engine: rope, Transaction, Selection, History, Document
│   ├── icarus-tui/         # rendering: widgets, layout, themes, input decoding
│   ├── icarus-syntax/      # tree-sitter: parsing, highlight spans, node queries
│   ├── icarus-lsp/         # LSP client: JSON-RPC over stdio, rust-analyzer lifecycle
│   ├── icarus-cargo/       # cargo build/test/clippy runner + JSON diagnostic parsing
│   ├── icarus-ai/          # provider abstraction, streaming, prompts, token budgeting
│   ├── icarus-context/     # codebase index: symbols, embeddings, retrieval
│   ├── icarus-agent/       # agent loop, tool definitions, checkpoints
│   └── icarus/             # binary: AppState, event loop, keymaps, config, glue
```

### Internal dependency graph

```mermaid
flowchart BT
    core["icarus-core"]
    syntax["icarus-syntax"] --> core
    tui["icarus-tui"] --> core
    lsp["icarus-lsp"] --> core
    cargo["icarus-cargo"]
    ai["icarus-ai"]
    context["icarus-context"] --> core
    context --> syntax
    context --> ai
    agent["icarus-agent"] --> ai
    agent --> context
    app["icarus (binary)"] --> tui
    app --> lsp
    app --> cargo
    app --> agent
    app --> syntax
    app --> context
```

Rules encoded in this graph:

- **`icarus-core` depends on no internal crate.** It is the foundation everything trusts.
- **`icarus-ai` and `icarus-cargo` depend on no internal crate.** They speak in plain types (strings, paths, ranges, streams). This is what makes Phase 4 (AI foundation) buildable *in parallel* with Phases 1–3: it never touches editor internals.
- **`icarus-agent` does not depend on the editor.** It defines tool *traits* (`ReadFile`, `ApplyEdit`, `RunCargo`, …); the `icarus` binary implements them against real buffers. Dependency inversion keeps the agent testable against a fake workspace.
- Only the `icarus` binary may depend on everything. All cross-subsystem glue lives there.

## Core Types (`icarus-core`)

These are the most important interfaces in the project. They are designed first and frozen at the end of Phase 1 (see freeze ledger).

```rust
pub struct Document {
    pub id: DocumentId,
    text: Rope,                  // ropey rope — O(log n) edits
    pub version: u64,            // bumped on every applied transaction
    history: History,            // undo tree of inverse transactions
    syntax: Option<SyntaxState>, // tree-sitter incremental parse state
    pub path: Option<PathBuf>,
    pub modified: bool,
}

/// An atomic, undoable, attributable set of text changes.
pub struct Transaction {
    changes: ChangeSet,                  // ordered, non-overlapping (range → replacement)
    selection_after: Option<Selection>,
    pub origin: EditOrigin,
}

/// Who produced an edit. Enables auditing, selective revert, and
/// "never let a stale AI result clobber a user edit" policies.
pub enum EditOrigin {
    User,
    Lsp { request: &'static str },
    Ai { request_id: AiRequestId },
    Agent { run_id: AgentRunId, step: u32 },
}

impl Document {
    /// THE single choke point. No other code path may mutate text.
    pub fn apply(&mut self, tx: &Transaction) -> AppliedChange;
}
```

```rust
/// Multi-cursor-ready from day one (even if v1 ships single-cursor).
pub struct Selection { ranges: SmallVec<[SelRange; 1]>, primary: usize }

/// Position encoding utilities. LSP defaults to UTF-16 line/col; ropey
/// indexes by char/byte. rust-analyzer negotiates utf-8 — but conversion
/// must be correct for BOTH. Historically a top source of editor bugs;
/// exhaustively unit-tested here, used everywhere, written once.
pub mod position {
    pub fn char_to_lsp(doc: &Rope, pos: CharIdx, enc: PositionEncoding) -> lsp::Position;
    pub fn lsp_to_char(doc: &Rope, pos: lsp::Position, enc: PositionEncoding) -> CharIdx;
}
```

## Event Model (`icarus` binary)

```rust
pub enum AppEvent {
    Input(KeyEvent),          // crossterm
    Lsp(LspMessage),          // diagnostics, completion results, …
    Ai(AiMessage),            // stream chunks / completions — version-stamped
    Cargo(CargoMessage),      // build progress, parsed diagnostics
    Index(IndexMessage),      // indexing progress, search results
    Fs(FsMessage),            // external file changes
    Tick,                     // coalesced redraw timer
}

// Main loop (simplified):
loop {
    let event = tokio::select! {
        Some(e) = input_stream.next()  => AppEvent::Input(e),
        Some(m) = subsystem_rx.recv()  => m,
    };
    update(&mut state, event);            // sync, fast, no I/O
    while let Ok(m) = subsystem_rx.try_recv() { update(&mut state, m); } // drain burst
    if state.dirty { terminal.draw(|f| render(f, &state))?; }
    if state.should_quit { break; }
}
```

Invariants:

- `update()` performs **no blocking I/O**. Long work is dispatched as a command to a subsystem task.
- Subsystems **never** call into `AppState`; they only send `AppEvent`s.
- Redraws are coalesced (drain channel bursts before drawing) so an AI stream emitting 50 chunks/sec cannot starve input handling.

## Data-Flow Walkthroughs

### Keystroke (the hot path, <16ms budget)

1. `crossterm` event → keymap resolves to an editor command (mode-aware).
2. Command builds a `Transaction` → `Document::apply()` → version bump.
3. Incremental tree-sitter re-parse of the edited range (`icarus-syntax`).
4. `textDocument/didChange` queued to `icarus-lsp` (incremental sync, non-blocking).
5. Ghost-text debounce timer resets. Render.

### Ghost text completion (version-stamping in action)

```mermaid
sequenceDiagram
    participant U as User
    participant ED as Editor (main loop)
    participant AI as icarus-ai (tokio task)
    participant API as Provider API

    U->>ED: types in insert mode
    ED->>ED: apply Transaction, version → 42
    Note over ED: pause ≥ 200ms (debounce)
    ED->>AI: CompletionRequest { doc_version: 42, prefix, suffix, context }
    AI->>API: streaming FIM request
    API-->>AI: chunk…
    AI-->>ED: AiMessage::GhostChunk { doc_version: 42, text }
    alt document still at version 42
        ED->>U: render dim ghost-text overlay
        U->>ED: presses Tab
        ED->>ED: ghost text → Transaction (origin: Ai) → undoable edit
    else document changed (version ≠ 42)
        ED->>AI: cancel(request_id)
        ED->>ED: discard stale chunks
    end
```

### Agent edit (safety rails)

1. User submits a task in the agent panel → `icarus-agent` starts a run; the app snapshots all buffers + a workspace checkpoint (`run_id`).
2. Agent loop: plan → tool call (`read_file`, `grep`, `propose_edit`, `cargo_check`, …) → observe → iterate. Tool implementations live in the `icarus` binary; `propose_edit` produces **diffs**, applied as `Transaction { origin: Agent }`.
3. After `cargo check` failures, the agent gets the parsed diagnostics back and self-repairs (bounded iterations).
4. Run ends → summary panel with per-file diffs → accept / reject per file, or one-key revert of the entire run (replay inverse transactions by `run_id`).

## Cross-Cutting Concerns

| Concern | Decision |
|---|---|
| Error handling | `thiserror` in library crates, `anyhow` in the binary. Subsystem failure (rust-analyzer crash, API 500) must never crash the editor — surface in statusline, auto-restart with backoff. |
| Logging | `tracing` → file (`~/.local/share/icarus/icarus.log`). **Never stdout/stderr** (we own the terminal). `:log` opens it in a buffer. |
| Config | Layered: built-in defaults ← `~/.config/icarus/config.toml` ← project `.icarus/config.toml` ← env vars. API keys via env var indirection only (`api_key_env = "ANTHROPIC_API_KEY"`); never stored in config or logs. |
| Persistence | Index/embeddings: `~/.local/share/icarus/index/<project-hash>/`. Chat sessions: `.icarus/sessions/` (gitignored). |
| Panics | `deny(clippy::unwrap_used)` outside tests in subsystem crates; panic hook restores the terminal before printing (a raw-mode panic otherwise wrecks the user's shell). |
| Cancellation | Every async request pairs with a `CancellationToken`. Mode change, new keystroke, or Esc cancels in-flight AI work. |

## Interface Contracts

The full freeze ledger lives in [06-development-protocol.md](06-development-protocol.md). The contracts that matter most, in freeze order:

1. `Transaction` / `Document::apply` / `EditOrigin` / `position::*` (end of Phase 1)
2. `AppEvent` + subsystem command enums (end of Phase 1)
3. Widget/render traits in `icarus-tui` (end of Phase 2)
4. `Provider` trait + request/response types in `icarus-ai` (end of Phase 4)
5. Agent tool traits in `icarus-agent` (start of Phase 6 — defined *before* implementation)
