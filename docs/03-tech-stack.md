# 03 — Tech Stack

Implementation language: **Rust** (latest stable, edition 2024). A Rust IDE written in Rust gives us dogfooding from Phase 1, a single static binary, and the performance headroom the latency budgets demand.

Exact dependency versions are resolved at Phase 0 with `cargo add` (latest stable releases) and recorded in `Cargo.lock`. This document records *what* and *why*; adding any dependency not listed here requires updating this file first (see protocol rule R8).

## Core Dependencies

| Concern | Choice | Why | Alternatives considered |
|---|---|---|---|
| Terminal UI | **ratatui** + **crossterm** | De-facto standard Rust TUI stack; immediate-mode rendering fits the Elm-style loop; `TestBackend` enables headless snapshot tests; crossterm gives portable input/raw-mode. | `cursive` (retained-mode, less render control); raw ANSI (reinventing wheels). |
| Async runtime | **tokio** | Subsystem tasks, `select!`, mpsc channels, child-process management (rust-analyzer, cargo) all first-class. | `smol`/`async-std` (smaller ecosystems; async-std deprecated). |
| Text buffer | **ropey** | Battle-tested rope (powers Helix); O(log n) edits; char/byte/line indexing needed for LSP position mapping. | `crop`, `jumprope` (younger); `xi-rope` (unmaintained). |
| Syntax | **tree-sitter** + **tree-sitter-rust** | Incremental, error-tolerant parsing; doubles as the engine for code chunking (context engine) and symbol extraction; also parse TOML/MD for config/docs buffers. | `syntect` (regex-based, not incremental, no AST). |
| LSP | **lsp-types** + hand-rolled JSON-RPC client over stdio | No maintained, editor-grade *client* crate exists; Helix's hand-rolled client is the proven precedent. Evaluate `async-lsp` as a base at Phase 3 kickoff; decision recorded then. | `tower-lsp` (server-focused). |
| HTTP / streaming | **reqwest** (rustls) + **eventsource-stream** | Streaming SSE responses from Anthropic/OpenAI-compatible APIs; rustls avoids OpenSSL linkage pain. | `hyper` direct (more code for no gain here). |
| Serialization | **serde**, **serde_json**, **toml** | Config, LSP payloads, AI APIs, cargo JSON output. | — |
| Diffing | **similar** | Myers diff for inline-edit previews, agent diff review, and applying AI code blocks. | `diffy`, `imara-diff` (fine too; `similar` has the nicest hunk API). |
| Fuzzy matching | **nucleo** | Helix's matcher; markedly faster than alternatives; powers file finder and command palette. | `fuzzy-matcher`, `skim` (slower / brings its own UI). |
| File watching | **notify** | Standard cross-platform watcher; feeds index invalidation and external-change detection. | — |
| Project search | **ignore** + **grep-searcher** | The ripgrep engine as libraries: gitignore-aware walking + fast search for project-wide find and `@codebase` retrieval. | Shelling out to `rg` (extra runtime dependency). |
| CLI args | **clap** | `icarus [path]`, `--log-level`, etc. | — |
| XDG paths | **directories** | Resolve `~/.config/icarus` and `~/.local/share/icarus` for config and logs. | Manual `home`/`dirs` path joins (error-prone). |
| Errors | **thiserror** (crates) / **anyhow** (binary) | Per architecture doc. | — |
| Logging | **tracing** + **tracing-subscriber** | File-based structured logs; stdout is owned by the TUI. | `log` (less structure). |

## Test & Quality Dependencies

| Concern | Choice | Notes |
|---|---|---|
| Property tests | **proptest** | Transaction apply/invert round-trips, position-encoding conversions, ChangeSet composition. |
| Render snapshots | **insta** + ratatui `TestBackend` | Golden-frame tests for widgets and full screens. |
| HTTP mocking | **wiremock** | Provider-layer tests: streaming, retries, error mapping — no live API needed in CI. |
| Benchmarks | **criterion** | Keystroke path, large-file rendering, highlight throughput; regression-gated informally per phase. |
| Lints | clippy (`-D warnings`) + rustfmt | CI gates from Phase 0. |
| Temp dirs (tests) | **tempfile** | Isolated config/logging tests in the binary crate. | Manual `/tmp` paths (not auto-cleaned). |

## AI Provider Matrix (`icarus-ai`)

The provider layer is model-agnostic; models are config values, never hardcoded. Capabilities are declared per provider so features degrade gracefully.

| Provider | Transport | Used for | Notes |
|---|---|---|---|
| Anthropic | Messages API, SSE | Chat, inline edit, agent, diagnostics AI | First-class tool-use support for agent mode. |
| OpenAI / OpenAI-compatible | Chat Completions / Responses, SSE | All features; FIM-capable models for ghost text | "OpenAI-compatible" covers OpenRouter, Groq, etc. via `base_url` override. |
| Ollama | Local HTTP | Everything offline; ghost text with FIM models (e.g. qwen2.5-coder) | The P5 (offline-degradable) story. |

Required provider capabilities, declared not assumed: `chat_streaming`, `fim` (fill-in-middle), `tool_use`, `embeddings`. Ghost text prefers a fast/cheap FIM model; chat/agent use a stronger model — both user-configurable per feature:

```toml
[ai]
default_provider = "anthropic"

[ai.features]
ghost_text = { provider = "ollama", model = "qwen2.5-coder:7b" }
chat       = { provider = "anthropic", model = "<configured>" }
agent      = { provider = "anthropic", model = "<configured>" }

[ai.providers.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
```

## Embeddings & Vector Store (Phase 6)

Start deliberately simple:

- Chunking: tree-sitter nodes (functions/impls/mods), not fixed-size windows.
- Embeddings: via provider API, or local (evaluate `fastembed` at Phase 6 kickoff).
- Store: flat `f32` matrix + brute-force cosine, memmapped from `~/.local/share/icarus/index/`. For codebases under ~100k chunks this is milliseconds — no vector DB needed in v1. Revisit (usearch/lancedb) only if profiling demands it.

## Policies

- **MSRV:** latest stable minus 2; CI-checked.
- **`icarus-core` minimalism:** ropey, smallvec, thiserror — nothing else without an RFC. Everything trusts this crate.
- **Unsafe:** `#![forbid(unsafe_code)]` in all crates; revisit per-crate only with a measured justification.
- **Binary size/feature flags:** default features off for reqwest etc.; keep release binary lean and link-time-optimized (`lto = "thin"`).
