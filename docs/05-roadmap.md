# 05 — Roadmap & Dependency Graph

This is the build order. It exists to answer two questions before any code is written:

1. **What must be finished (and frozen) before X can start?** — so later work never forces rewrites of earlier work.
2. **What can be built concurrently?** — two workstreams may run in parallel **iff they own disjoint crates and only consume each other's *frozen* interfaces.** This is the rule that lets multiple AI dev sessions run without overwriting each other. (Enforcement details: [06-development-protocol.md](06-development-protocol.md).)

## How to read the flowchart

- Each node is a **workstream** — a unit of work one AI dev session (or short series of sessions) owns end-to-end. Size tags: S / M / L / XL.
- Arrows are **hard dependencies**: the upstream workstream's exit criteria must be met and its interfaces frozen before the downstream starts.
- Workstreams inside the same phase box with **no arrow between them are parallel-safe** — they live in different crates.

## Master Dependency Flowchart

```mermaid
flowchart TD
    P0["Phase 0 — Foundation (M)<br/>workspace scaffolding, CI,<br/>config, logging, core type stubs"]

    subgraph PH1["Phase 1 — Core Editor"]
        P1A["1A — TUI Shell (M)<br/>event loop, rendering,<br/>input, layout, panic hook"]
        P1B["1B — Text Engine (L)<br/>rope, Transaction, Selection,<br/>undo tree, position encoding"]
        P1C["1C — Editor MVP (M)<br/>integration: open, edit, save,<br/>viewport, statusline"]
        P1A --> P1C
        P1B --> P1C
    end

    subgraph PH2["Phase 2 — Editor Essentials"]
        P2A["2A — Modal Editing (L)<br/>keymap engine, modes,<br/>motions, operators, objects"]
        P2B["2B — Syntax (M)<br/>tree-sitter parse,<br/>highlighting, themes"]
        P2C["2C — Files & Nav (M)<br/>explorer, fuzzy finder,<br/>buffers, splits"]
        P2D["2D — Search (S)<br/>in-buffer + project<br/>search & replace"]
        P2A --> P2D
    end

    subgraph PH3["Phase 3 — Rust Intelligence"]
        P3A["3A — LSP Client (XL)<br/>rust-analyzer: diagnostics,<br/>completion, goto, hover,<br/>rename, code actions"]
        P3B["3B — Cargo Tooling (M)<br/>check/build/test/clippy,<br/>JSON diagnostics, task panel"]
    end

    subgraph PH4["Phase 4 — AI Foundation ⟂ runs parallel with Phases 1–3"]
        P4A["4A — Provider Layer (L)<br/>Anthropic/OpenAI/Ollama,<br/>SSE streaming, retries,<br/>cancellation, CLI harness"]
        P4B["4B — Prompt & Budget Core (M)<br/>templates, token counting,<br/>context assembly, caching"]
        P4A --> P4B
    end

    subgraph PH5["Phase 5 — AI Editing"]
        P5A["5A — Ghost Text (L)<br/>FIM completions,<br/>overlay render, accept keys"]
        P5B["5B — Chat Panel (L)<br/>markdown, streaming,<br/>@-mentions, sessions"]
        P5C["5C — Inline Edit (L)<br/>Ctrl-K: prompt → diff<br/>preview → apply pipeline"]
        P5D["5D — Diagnostic AI (M)<br/>explain & fix errors,<br/>clippy explainers"]
        P5C --> P5D
    end

    subgraph PH6["Phase 6 — Context & Agent"]
        P6A["6A — Context Engine (L)<br/>symbol index, embeddings,<br/>retrieval, file watching"]
        P6B["6B — Agent Mode (XL)<br/>tool loop, multi-file edits,<br/>cargo self-repair,<br/>checkpoints & revert"]
        P6A --> P6B
    end

    P7["Phase 7 — Polish & Release (L)<br/>performance, themes, docs,<br/>packaging, v0.5 public beta"]

    P0 --> P1A
    P0 --> P1B
    P0 -.->|"independent of editor —<br/>can start immediately"| P4A
    P1C --> P2A
    P1C --> P2B
    P1C --> P2C
    P2A --> P3A
    P2C --> P3A
    P1C --> P3B
    P2A --> P5A
    P4B --> P5A
    P2C --> P5B
    P4B --> P5B
    P2A --> P5C
    P4B --> P5C
    P3A --> P5D
    P3B --> P5D
    P2B --> P6A
    P4B --> P6A
    P5C --> P6B
    P3B --> P6B
    PH5 --> P7
    P6B --> P7
```

**The key concurrency insight:** `icarus-ai` (Phase 4) has zero dependencies on editor internals — it speaks strings, ranges, and streams, and is tested through a CLI harness and mocked HTTP. It can be developed *the entire time* Phases 1–3 are being built. Likewise 3A and 3B are disjoint crates, and Phase 2's four tracks touch different modules.

## Parallel Work Guide

What N concurrent dev sessions should work on at each stage:

| Stage | Session 1 | Session 2 | Session 3 (optional) |
|---|---|---|---|
| Start | 0 (solo — everything depends on it) | — | — |
| After Phase 0 | 1B Text Engine | 1A TUI Shell | 4A Provider Layer |
| After 1A+1B | 1C Editor MVP (solo — integration) | 4A → 4B continue | — |
| After 1C | 2A Modal Editing | 2B Syntax | 2C Files & Nav |
| After 2A, 2C | 3A LSP Client | 3B Cargo Tooling | 2D Search / finish 4B |
| After 3 + 4 | 5A Ghost Text | 5B Chat Panel | 5C Inline Edit |
| After 5C | 5D Diagnostic AI | 6A Context Engine | — |
| After 6A | 6B Agent Mode (solo — touches many surfaces) | 7 prep (themes, docs) | — |

Integration workstreams (1C, 6B) are deliberately **solo**: they touch many crates at once, so nothing else should be in flight.

**Critical path:** `0 → 1B → 1C → 2A → 3A → 5D → 7` (and `… → 5C → 6B → 7`). The text engine and LSP client are the long poles — staff them first, keep them boring and well-tested.

## Phase Details

Every phase ends with: all exit criteria demonstrably true → listed interfaces frozen in the ledger → tag cut. Phase-closing PRs are blocked on exit criteria.

### Phase 0 — Foundation

**Goal:** a repo where every later session lands safely. **Crates:** workspace root, `icarus` stub, `icarus-core` stub.

- [x] Cargo workspace + all crate stubs compiling, internal dep graph encoded in `Cargo.toml`s
- [x] CI: fmt, clippy `-D warnings`, test, MSRV check (GitHub Actions)
- [x] Config loading (F-501) + tracing-to-file logging (F-502, minimal)
- [x] `icarus-core` type *signatures*: `Document`, `Transaction`, `Selection`, `EditOrigin`, `position` (compile, `todo!()` bodies allowed)
- [x] git repo initialized; docs (this folder) committed; rustfmt/clippy configs

**Exit criteria:** CI green on a PR; `icarus --version` runs; a deliberate clippy warning fails CI.
**Freezes:** crate layout + internal dependency direction.

### Phase 1 — Core Editor

**Goal:** open → edit → save real files, fast.

**1A — TUI Shell** (`icarus-tui`, `icarus` loop): raw-mode setup/teardown + panic hook; event loop per architecture doc; layout splitting; base widgets (text area, statusline, overlay float); `TestBackend` + insta snapshot harness.
**1B — Text Engine** (`icarus-core`): rope ops; ChangeSet compose/invert; undo tree; grapheme-aware movement; LF/CRLF; position encoding (UTF-8/UTF-16) conversions; **proptest suite** (apply∘invert = identity; conversion round-trips).
**1C — Editor MVP** (integration, solo): wire 1A+1B; file open/save with modified-flag; viewport scrolling/virtual render; statusline (F-109); basic insert-mode typing (modal grammar comes in 2A).

**Exit criteria:** edit & save UTF-8 files (emoji, CJK, CRLF) losslessly; undo/redo across a 500-edit fuzz session ends byte-identical; 100k-line file scrolls at 60fps (release); zero panics under `cat /dev/urandom`-style input fuzzing; render snapshots stable.
**Freezes:** `Transaction`/`Document::apply`/`EditOrigin`, `position::*`, `AppEvent` enum shape, render/widget trait.

### Phase 2 — Editor Essentials (4 parallel tracks)

**Goal:** daily-drivable modal editor. **2A** modal editing F-102 (`icarus` keymap module) · **2B** syntax F-110/F-111 (`icarus-syntax`) · **2C** files & nav F-104/105/106 (`icarus-tui` widgets + app) · **2D** search F-107 (after 2A; needs `/` grammar).

**Exit criteria:** the vim-muscle-memory suite passes (scripted key sequences → expected buffer states, ~100 cases); highlight update <50ms on 10k-line file; fuzzy finder <50ms over 100k paths; **dogfood checkpoint: an Icarus dev session on the Icarus repo is tolerable.**
**Freezes:** keymap→command dispatch, `Mode` enum, highlight span API, picker/overlay widget API.

### Phase 3 — Rust Intelligence (2 parallel tracks)

**Goal:** the rust-analyzer experience, complete. **3A** LSP client F-201..F-206 (`icarus-lsp` — XL: transport, lifecycle, incremental didChange from transactions, version-stamped request correlation, then features) · **3B** cargo F-207/F-208 (`icarus-cargo`).

**Exit criteria (3A):** on the Icarus repo itself — diagnostics <1s after save; completion+auto-import works; goto-def cross-file; rename previews & applies via transactions; `kill -9` rust-analyzer → auto-restart, no deadlock, no stale diagnostics. **(3B):** check/test/clippy stream into panel; JSON diagnostics merge into the shared diagnostics store; test-under-cursor runs.
**Freezes:** diagnostics store schema, LSP command/message enums, cargo task API.

### Phase 4 — AI Foundation (parallel with 1–3)

**Goal:** rock-solid provider layer before any AI UX exists. **4A** providers (`icarus-ai`): `Provider` trait (capabilities: chat_streaming/fim/tool_use/embeddings); Anthropic + OpenAI-compatible + Ollama; SSE streaming; retries w/ backoff; `CancellationToken` plumbing; key redaction in logs/errors; **`icarus-ai-cli` harness** for manual testing. **4B** prompt core: template registry, token counting/budgeter, context-block assembly types, response cache (keyed by content hash), wiremock suite.

**Exit criteria:** harness streams from all 3 providers; mid-stream cancel <50ms; wiremock covers 429/500/timeout/malformed-SSE; a leaked-key grep of logs after a full run finds nothing.
**Freezes:** `Provider` trait + request/response/chunk types, prompt template format, budgeter API.

### Phase 5 — AI Editing (needs 2+4; 5D also needs 3)

**Goal:** Cursor-parity assist, terminal-native. **5A** ghost text F-301 · **5B** chat F-303 · **5C** inline edit F-302 (the shared diff-preview/apply pipeline — 5D and 6B build on it) · **5D** diagnostic AI F-304 + F-305/F-306.

**Exit criteria:** ghost text never blocks typing (latency suite proves <16ms keystroke with stream active); stale completions never apply (version-stamp tests); inline-edit diff preview round-trips cleanly on accept/reject/partial-accept incl. single-step undo; chat applies a code block to the correct file via diff preview; borrow-checker benchmark — curated set of 25 real E0382/E0499/E0502/E0597 cases — produces explanation + compiling fix for ≥ 20.
**Freezes:** diff-preview/apply pipeline API, ghost-text overlay API, chat session schema.

### Phase 6 — Context Engine & Agent

**Goal:** whole-codebase awareness, then autonomy. **6A** context engine F-401 (`icarus-context`) · **6B** agent F-402/F-403 (`icarus-agent` + app glue; tool traits frozen *before* implementation; solo integration).

**Exit criteria (6A):** index 100-crate workspace <60s, incremental update <200ms; `@codebase` retrieval returns the right definition for 9/10 curated queries. **(6B):** benchmark task ("add `--json` flag to subcommand X with tests") ends `cargo test`-green in ≤10 iterations on a sample repo; mid-run user edits are never clobbered (flagged + excluded); full-run revert restores byte-identical workspace; every agent edit visible in review UI before final accept.
**Freezes:** tool trait set, checkpoint format, index schema.

### Phase 7 — Polish & Release (v0.5 public beta)

Performance pass against all budgets (criterion suite) · theme pack + theme docs · `:health` complete · onboarding (first-run screen, sample config, `icarus tutor`?) · packaging F-503 (release CI, brew tap) · README/site/demo recordings (vhs) · triage of P1/P2 stragglers.

**Exit criteria:** vision doc success criteria all true; clean-machine install → productive in <5 min, timed; soak: 8-hour session, zero crashes, memory <500MB on large workspace.

## Milestones

| Tag | Name | After phase | One-line definition |
|---|---|---|---|
| v0.1 | **Feather** | 2 | A modal editor you can actually use. |
| v0.2 | **Wax** | 3 | The Rust toolchain holds it together: rust-analyzer + cargo. |
| v0.3 | **Wings** | 5 | AI assist: ghost text, inline edit, chat, error translation. |
| v0.4 | **Flight** | 6 | The agent flies on its own — with checkpoints. |
| v0.5 | **Sunward** | 7 | Public beta. (We pack checkpoints precisely because we fly close to the sun.) |

## Risk Register

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | LSP position-encoding bugs (UTF-16 vs UTF-8) corrupt edits | High | High | One conversion module in `icarus-core`, proptest round-trips, negotiate utf-8 with rust-analyzer, fuzz with multibyte files. |
| R2 | Terminal render perf on large files | Med | High | Viewport-only rendering + highlighting from day one; criterion benches in CI from Phase 1. |
| R3 | Stale AI/LSP results overwrite user edits | Med | High | Version-stamping protocol (architecture doc) is mandatory for every async result; tested explicitly in 5A. |
| R4 | Ghost-text latency/cost makes the feature feel bad | Med | Med | Debounce, caching, cheap FIM models, first-class Ollama path; feature-level model config. |
| R5 | Concurrent AI dev sessions overwrite each other | Med | High | Crate-ownership rule + freeze ledger + one-workstream-per-branch (protocol doc); integration workstreams run solo. |
| R6 | rust-analyzer lifecycle flakiness (crashes, slow cold start) | Med | Med | Supervised restarts w/ backoff, health surfacing, editor fully functional without LSP. |
| R7 | Scope creep (multi-language, plugins, DAP) | High | Med | Non-goals table in vision doc; new scope requires an RFC, not a commit. |
| R8 | Agent makes destructive edits | Low | High | No shell tool in v1; diff-only edits; checkpoints; bounded iterations; review-before-accept default. |
