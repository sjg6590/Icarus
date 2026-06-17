# 01 — Vision

> **Icarus** — a terminal-native, AI-first IDE purpose-built for Rust.

## The Problem

1. **Rust's learning curve is the steepest in mainstream use.** The borrow checker, lifetimes, and trait system produce compiler errors that are *precise* but *dense*. Experienced developers internalize them; newcomers bounce off. The compiler knows exactly what is wrong — it just can't teach.
2. **Terminal Rust tooling is an assembly project.** A productive terminal setup today means Neovim plus 10–20 plugins (lspconfig, nvim-cmp, treesitter, telescope, …), each with its own config format, update cadence, and breakage modes. There is no "install one thing, start coding" experience.
3. **AI coding tools are GUI-first.** Cursor, Windsurf, and Copilot's best experiences live in Electron-based VS Code forks. Terminal developers get CLI chat tools at best — no inline ghost text, no diff-reviewed inline edits, no agentic multi-file editing wired into a modal editor.

## Vision Statement

A single binary that gives a Rust developer a complete, fast, modal editing environment where **the compiler, cargo, rust-analyzer, and LLMs cooperate** to make Rust feel approachable — without ever leaving the terminal.

Icarus is not "an editor with an AI plugin." AI assistance is a first-class subsystem, designed in from the start, with the same architectural standing as the LSP client.

## Goals

| #  | Goal |
|----|------|
| G1 | **Single-binary install.** `cargo install icarus` (or brew) → fully working IDE. Zero plugin assembly. |
| G2 | **First-class modal editing.** Vim-familiar Normal/Insert/Visual/Command modes so existing terminal users feel at home immediately. |
| G3 | **Deep rust-analyzer integration.** Diagnostics, completion, goto-definition, hover, rename, code actions, inlay hints. |
| G4 | **Cursor-class AI features.** Inline ghost-text completions, prompt-driven inline edits with diff preview, codebase-aware chat, and an autonomous agent mode with checkpoints. |
| G5 | **Rust-specific AI.** Plain-English borrow checker explanations, ranked fix suggestions for ownership/lifetime errors, trait-impl scaffolding, clippy explainers. This is the differentiator: rust-analyzer's precision + an LLM's ability to teach. |
| G6 | **Performance budgets enforced.** Typing latency under 16ms; AI and LSP never block input. |
| G7 | **Configurable and themeable** via one TOML file. |
| G8 | **Provider-agnostic AI.** Anthropic, OpenAI, OpenRouter, and local models via Ollama. No vendor lock-in; works with a local model on an airplane. |

## Non-Goals (v1)

| #   | Non-goal | Rationale |
|-----|----------|-----------|
| NG1 | Multi-language IDE | Rust-only focus is the moat. Architecture should not *preclude* other languages later, but no work is spent on them. |
| NG2 | Neovim plugin compatibility / vimscript emulation | We borrow vim's *modal grammar*, not its ecosystem. |
| NG3 | GUI version | Terminal-native is the identity. |
| NG4 | Collaborative editing | Massive complexity, orthogonal to the mission. |
| NG5 | Debugger UI (DAP) | Valuable, but post-v1. AI-assisted *diagnostic* debugging ships first. |
| NG6 | First-class Windows support | macOS + Linux first-class; Windows best-effort (crossterm makes it cheap, but it is not a test target). |

## Target Users

1. **Rust learners** who want an environment that *teaches* — where `error[E0502]: cannot borrow...` comes with a plain-English explanation and two concrete fixes.
2. **Experienced terminal developers** who want Cursor-class AI without leaving the terminal or running Electron.
3. **Remote/SSH developers** for whom a terminal IDE is the only practical option.

## UX Principles

| #  | Principle | Meaning |
|----|-----------|---------|
| P1 | **Typing is sacred** | Keystroke → screen in <16ms, always. No subsystem may block the input loop. |
| P2 | **AI is ambient, not modal** | Suggestions appear; they never steal focus. Esc always dismisses. Everything AI is cancellable mid-stream. |
| P3 | **Trust but verify** | Every AI-originated edit is a reviewable diff. Agent runs create checkpoints with one-key full revert. Nothing is silently overwritten. |
| P4 | **Keyboard-complete** | Every feature reachable without a mouse. Mouse support is a convenience, never a requirement. |
| P5 | **Offline-degradable** | Editor + LSP + cargo are fully functional with no network. AI features degrade gracefully (or run locally via Ollama). |
| P6 | **Progressive disclosure** | A beginner sees a clean editor that works. Power features (agent mode, context tuning) reveal themselves through the command palette. |

## Success Criteria (v0.5 public beta)

- `cargo install icarus` → productive on a real project in under 5 minutes.
- **Self-hosting:** Icarus is daily-drivable for its own development.
- Keystroke latency <16ms p99 on a 100k-line file; ghost text first-token <800ms p50.
- Agent mode completes a benchmark multi-file refactor on a sample repo with `cargo test` passing.
- A Rust newcomer can resolve a borrow checker error using only the in-editor explanation, without visiting a search engine.
