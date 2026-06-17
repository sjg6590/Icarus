# Icarus

**A terminal-native, AI-powered IDE built for Rust.**

Icarus combines a fast modal editor (Neovim-style), deep rust-analyzer and cargo integration, and Cursor-class AI assistance — inline ghost-text completions, prompt-driven edits with diff review, codebase-aware chat, and an autonomous agent mode — in a single terminal binary. Its signature feature: turning Rust's famously dense compiler errors into plain-English explanations with ranked, reviewable fixes.

> **Status: Phase 0 complete.** Foundation scaffolding is in place (workspace, CI, config, logging, core type stubs). Next up: Phase 1 — TUI shell (1A) and text engine (1B) in parallel. See [development protocol](docs/06-development-protocol.md) for session rules.

## Why

- **Rust's learning curve** — the borrow checker is precise but doesn't teach. Icarus pairs rust-analyzer's accuracy with an LLM's ability to explain *this* error in *this* code.
- **Terminal tooling is an assembly project** — Neovim + 15 plugins vs. one binary that works out of the box.
- **AI IDEs are Electron-only** — Cursor-class features shouldn't require leaving the terminal.

## Planned Feature Highlights

| | |
|---|---|
| Modal editing | Vim-familiar Normal/Insert/Visual/Command grammar, tree-sitter text objects |
| Rust intelligence | rust-analyzer (diagnostics, completion, goto, rename, code actions) + cargo check/test/clippy wired into one diagnostics view |
| Ghost text | Inline AI completions (FIM), `Tab` to accept — never blocks typing |
| Inline edit | `Ctrl-K`: describe a change → streamed diff preview → accept/reject per hunk |
| Chat | Codebase-aware panel with `@file` / `@symbol` / `@diagnostics` / `@codebase` mentions; apply code blocks as diffs |
| Error translation | Plain-English borrow checker explanations + ranked one-key fixes |
| Agent mode | Multi-file tasks with a cargo-check self-repair loop, checkpoints, and full-run revert |
| Providers | Anthropic, OpenAI-compatible, and local models via Ollama |

## Documentation

Read in order — later docs assume earlier ones:

| Doc | Contents |
|---|---|
| [01 — Vision](docs/01-vision.md) | Problem, goals, non-goals, UX principles, success criteria |
| [02 — Architecture](docs/02-architecture.md) | Crate layout, event loop, transaction model, data flows |
| [03 — Tech Stack](docs/03-tech-stack.md) | Every dependency, with rationale and alternatives |
| [04 — Features](docs/04-features.md) | Numbered feature specs (F-xxx) and the default keymap |
| [05 — Roadmap](docs/05-roadmap.md) | **Phases, the dependency flowchart, parallel work guide, exit criteria, risks** |
| [06 — Development Protocol](docs/06-development-protocol.md) | Rules for AI-driven development: crate ownership, interface freeze ledger, testing matrix |

## Roadmap at a Glance

```
Phase 0  Foundation        scaffolding, CI, config, core type stubs
Phase 1  Core Editor       TUI shell ∥ text engine → editor MVP
Phase 2  Essentials        modal editing ∥ syntax ∥ files/nav ∥ search
Phase 3  Rust Intelligence LSP client ∥ cargo tooling
Phase 4  AI Foundation     provider layer (runs in parallel with 1–3)
Phase 5  AI Editing        ghost text ∥ chat ∥ inline edit → diagnostic AI
Phase 6  Context & Agent   codebase index → agent mode
Phase 7  Polish & Release  v0.5 public beta
```

Milestones: `v0.1 Feather` → `v0.2 Wax` → `v0.3 Wings` → `v0.4 Flight` → `v0.5 Sunward`.

## Contributing / AI Sessions

**All changes go through pull requests** — no direct pushes to `main`. See [CONTRIBUTING.md](CONTRIBUTING.md) for branch naming, PR checklist, and GitHub branch-protection setup.

All work — human or AI — follows [docs/06-development-protocol.md](docs/06-development-protocol.md): one workstream per branch, declared crate scope, frozen interfaces, green CI before merge. Agent-facing quickstart lives in [AGENTS.md](AGENTS.md).

## License

TBD (planned: MIT OR Apache-2.0, the Rust convention).
