# 04 — Feature Specifications

Every feature has a stable ID (`F-xxx`) so roadmap items, branches, and commits can reference an exact spec. Priorities: **P0** = must ship for the milestone that contains it, **P1** = should, **P2** = post-v0.5.

Series: 100 editor · 200 Rust intelligence · 300 AI editing · 400 context & agent · 500 platform.

## 100 — Editor Core

| ID | Feature | Pri | Phase | Spec |
|---|---|---|---|---|
| F-101 | Text editing engine | P0 | 1 | Rope buffer, multi-range `Selection`, `Transaction` undo/redo (undo tree), full UTF-8 incl. grapheme-aware cursor movement, LF/CRLF round-trip. |
| F-102 | Modal editing | P0 | 2 | Normal / Insert / Visual / Visual-Line / Command modes. Vim-familiar grammar: motions (`w b e f t 0 $ gg G {count}j …`), operators (`d c y p > <`), text objects (`iw aw i" i( ip` + tree-sitter objects `if af` for functions). Not full vim: macros/registers beyond `"` are P2. |
| F-103 | Viewport & rendering | P0 | 1 | Smooth scroll, virtual rendering of visible lines only, gutter (line numbers, signs), soft-wrap toggle, 100k-line files at 60fps. |
| F-104 | Buffers, splits, tabs | P0 | 2 | Multiple buffers; horizontal/vertical splits; per-split viewport state; buffer picker. |
| F-105 | File explorer | P0 | 2 | Toggleable tree sidebar, gitignore-aware, CRUD operations, git status badges (P1). |
| F-106 | Fuzzy finder | P0 | 2 | nucleo-powered: files, buffers, commands, symbols (post-LSP). Single overlay UI, <50ms updates on 100k files. |
| F-107 | In-buffer + project search | P0 | 2 | Incremental `/` search with highlights; project-wide search/replace with preview list (ripgrep engine). |
| F-108 | Command palette / `:` | P0 | 2 | All commands discoverable + fuzzy-searchable with keybinding hints; `:` ex-style line for power users (`:w :q :e :42`). |
| F-109 | Statusline | P0 | 1 | Mode, file, position, diagnostics counts, LSP/AI activity spinners, recording indicators. |
| F-110 | Syntax highlighting | P0 | 2 | Tree-sitter incremental highlighting; <50ms re-highlight on edit; injections (doc comments, macros) P1. |
| F-111 | Themes | P1 | 2/7 | TOML theme format; ship 2 built-ins (dark/light); 24-bit + 256-color fallback. |
| F-112 | Config + hot reload | P0 | 0/2 | Single TOML; keymap overrides; reload on save without restart (P1). |
| F-113 | Auto-pairs, indent, comments | P1 | 2 | Tree-sitter-driven indent; `gc` comment toggle; bracket auto-pairing. |
| F-114 | Multiple cursors | P2 | 7 | `Selection` supports it from day one; UX ships later. |

## 200 — Rust Intelligence

| ID | Feature | Pri | Phase | Spec |
|---|---|---|---|---|
| F-201 | rust-analyzer lifecycle | P0 | 3 | Auto-spawn per workspace, health in statusline, crash auto-restart w/ backoff, version check, graceful absence (editor still works). |
| F-202 | Diagnostics UI | P0 | 3 | Inline underlines + gutter signs, virtual-text message at line end, hover detail, project-wide diagnostics panel, `]d [d` navigation. |
| F-203 | Completion | P0 | 3 | LSP completion popup with fuzzy filter, signature help, auto-import on accept, snippet expansion. Merged-source design so AI ghost text (F-301) coexists without fighting the popup. |
| F-204 | Navigation | P0 | 3 | Goto definition/type/references, document & workspace symbols (via F-106), jumplist (`Ctrl-o/Ctrl-i`). |
| F-205 | Hover & inlay hints | P0/P1 | 3 | Hover docs in float (markdown rendered); type/parameter inlay hints toggleable. |
| F-206 | Refactoring | P1 | 3 | Rename across files (preview first), LSP code actions menu, format-on-save via rust-analyzer/rustfmt. |
| F-207 | Cargo tasks | P0 | 3 | `cargo check/build/run/test/clippy` as managed async tasks; output panel; `--message-format=json` parsed into the same diagnostics store as LSP; rerun-last keybind. |
| F-208 | Test runner UX | P1 | 3 | Run test under cursor (tree-sitter locates `#[test]`), per-test pass/fail in gutter, failure output linked to source. |
| F-209 | Macro expansion viewer | P2 | 7 | rust-analyzer `expandMacro` in a side buffer (feeds F-304 explanations). |

## 300 — AI Editing (the Cursor parity set)

### F-301 · Ghost text completions — P0, Phase 5

Fill-in-middle suggestions rendered as dim inline text.

- **Trigger:** insert-mode pause ≥ debounce (default 200ms), or manual `Alt-\`. Auto-cancel on any keystroke (stale-version discard per architecture doc).
- **Request:** prefix/suffix windows around cursor + lightweight context (open-buffer signatures via tree-sitter), FIM-capable model, streamed.
- **Accept:** `Tab` all · `Ctrl-Right` next word · `Alt-Enter` first line · `Esc` dismiss. Acceptance = one `Transaction { origin: Ai }` (single undo step).
- **Coexistence:** ghost text and LSP completion popup may both be visible; `Tab` = ghost text, `Enter` = popup. Deterministic and documented.
- **Budgets:** context ≤ ~2k tokens; p50 first-token < 800ms (cloud) — below that, feels broken; recommend local FIM model otherwise.

### F-302 · Inline edit ("Ctrl-K") — P0, Phase 5

Natural-language edits on a region, reviewed as a diff, never auto-trusted.

- **Scope:** visual selection; or current tree-sitter function if no selection; or whole file (explicit).
- **Flow:** `Ctrl-k` → one-line prompt overlay → streamed result rendered as **hunk-by-hunk diff preview** (old red / new green) in-buffer → `a`/`r` per hunk, `A` accept all, `R`/`Esc` reject all.
- **Apply:** accepted hunks = one transaction (origin `Ai`), single undo step. Buffer is read-only-locked during preview to prevent conflicting edits.
- **Reuse:** this diff-preview/apply pipeline is *the* shared machinery for chat apply (F-303), diagnostic fixes (F-304), and agent review (F-402). Built once, built well.

### F-303 · Chat panel — P0, Phase 5

- Right-hand split, full markdown rendering, streaming; sessions persisted per project (`.icarus/sessions/`), model switcher inline.
- **Context mentions:** `@file:src/main.rs`, `@symbol:Parser::parse`, `@diagnostics`, `@cargo` (last build output), `@buffer`, `@selection`; Phase 6 adds `@codebase` semantic retrieval.
- **Apply:** code blocks carry inferred target file; `a` on a block routes through the F-302 diff pipeline.
- Esc returns focus to editor; chat never blocks editing; responses keep streaming in background.

### F-304 · Diagnostic AI ("the borrow checker translator") — P0, Phase 5

The flagship Rust-simplification feature.

- On any diagnostic: `Space a e` → **Explain** — floating panel with: what the error means *in this code* (plain English), why Rust forbids it, the relevant rule of thumb. Prompt includes the diagnostic, `rustc --explain Exxxx` text, source spans, and surrounding code.
- `Space a f` → **Fix** — model proposes 1–3 ranked minimal fixes (e.g. "clone here", "borrow instead of move", "restructure with a scope"), each with a one-line trade-off note; selection flows through the F-302 diff preview.
- Works on rust-analyzer diagnostics *and* parsed cargo/clippy output (F-207). Clippy lints get "why does clippy care" explanations.

### Other 300-series

| ID | Feature | Pri | Phase | Spec |
|---|---|---|---|---|
| F-305 | Doc-comment generation | P1 | 5 | `Space a d` on item → `///` docs via diff preview. |
| F-306 | Test generation | P1 | 5/6 | Generate `#[cfg(test)]` tests for item under cursor; agent-verified (compiles, runs) when Phase 6 lands. |
| F-307 | Commit message assistant | P2 | 7 | Stage-aware conventional-commit drafting. |

## 400 — Context Engine & Agent

### F-401 · Context engine — P0, Phase 6

- **Layered retrieval, cheapest first:** (1) current buffer + cursor vicinity → (2) open/recent buffers → (3) tree-sitter symbol index (exact, fast) → (4) embedding index (semantic). Assembler packs layers under a per-feature token budget with deterministic truncation order.
- **Index:** gitignore-aware walk; chunk by tree-sitter node (fn/impl/mod); content-hash incremental updates on save + `notify` events; full index of a 100-crate workspace < 60s, updates < 200ms.
- Local-only by default; embedding calls batched; opt-out (`[ai.index] enabled = false`) leaves layers 1–3 functional.

### F-402 · Agent mode — P0, Phase 6

Autonomous multi-file task execution with hard safety rails.

- **UI:** dedicated panel: task input → live activity feed (tool calls, file touches, cargo results) → final per-file diff review.
- **Tools (traits in `icarus-agent`, implemented by the app):** `read_file`, `list_dir`, `grep`, `propose_edit` (diff-based), `create_file`, `cargo_check`, `cargo_test`, `ask_user`. Arbitrary shell is **off** in v1.
- **Self-repair loop:** after edits, agent runs `cargo check`; parsed errors feed the next iteration. Bounded: max iterations (default 10) and token budget per run; both configurable.
- **Safety:** checkpoint snapshot before the run; every edit is a transaction tagged `Agent { run_id, step }`; one-key revert of the whole run; per-file accept/reject at review. Buffers the user edits mid-run are flagged and excluded from auto-apply.
- **Acceptance benchmark (exit criteria):** on a sample repo, "add a `--json` output flag to subcommand X, with tests" completes with `cargo test` green, ≤ 10 iterations.

### F-403 · Project rules — P1, Phase 6

`.icarus/rules.md` injected into chat/agent/inline-edit system prompts (the `.cursorrules` equivalent), e.g. "this crate forbids unwrap; prefer thiserror."

## 500 — Platform

| ID | Feature | Pri | Phase | Spec |
|---|---|---|---|---|
| F-501 | Config system | P0 | 0 | Layered TOML per architecture doc; schema-validated with helpful errors. |
| F-502 | Logging & `:health` | P0 | 0/3 | tracing to file; `:health` panel: rust-analyzer status, provider connectivity, index state, version info. |
| F-503 | Packaging | P0 | 7 | `cargo install icarus`, Homebrew tap, prebuilt binaries (macOS arm64/x64, Linux x64/arm64) via release CI. |
| F-504 | Plugin API | P2 | post-v1 | Explicit non-goal until core is stable. |

## Default Keymap (draft — finalized in Phase 2)

| Keys | Mode | Action |
|---|---|---|
| `i a v V : /` etc. | Normal | Standard vim-family mode entries |
| `Space f` / `Space b` / `Space s` | Normal | Find file / buffer / workspace symbol |
| `Space e` | Normal | File explorer |
| `Space /` | Normal | Project search |
| `Space p` | Normal | Command palette |
| `gd gr gy K` | Normal | Goto def / refs / type-def / hover |
| `Space r` / `Space ca` | Normal | Rename / code actions |
| `]d [d` | Normal | Next / prev diagnostic |
| `Space cc` / `Space ct` / `Space cl` | Normal | cargo check / test / clippy |
| `Tab` / `Ctrl-Right` / `Esc` | Insert | Accept ghost text / accept word / dismiss |
| `Alt-\` | Insert | Trigger ghost text manually |
| `Ctrl-k` | Normal/Visual | Inline edit prompt |
| `Space aa` | Normal | Toggle chat panel |
| `Space ag` | Normal | Agent panel |
| `Space ae` / `Space af` | Normal | Explain / fix diagnostic under cursor |
| `Space ad` | Normal | Generate doc comment |

Every binding is remappable via `[keys]` in config; the palette (F-108) is the discoverability safety net.
