# Crate Boundaries

Each subdirectory here is an ownership boundary for parallel AI sessions. Touch only crates assigned to your workstream.

## Layout

| Crate | Owns |
|---|---|
| `icarus-core` | Rope, `Transaction`, `Selection`, undo, position encoding. No internal deps. |
| `icarus-tui` | Rendering, widgets, themes, input decoding. Never mutates documents. |
| `icarus-syntax` | Tree-sitter parsing, highlight spans, node queries. |
| `icarus-lsp` | rust-analyzer client (JSON-RPC over stdio). |
| `icarus-cargo` | Cargo task runner + JSON diagnostic parsing. No internal deps. |
| `icarus-ai` | Provider abstraction, streaming, prompts, budgets. No editor deps. |
| `icarus-context` | Codebase index: symbols, embeddings, retrieval. |
| `icarus-agent` | Agent loop + tool traits (implemented by the binary). |
| `icarus` | Binary: `AppState`, event loop, keymaps, config, all glue. |

## Dependency rules

```
icarus-core          ← foundation (nothing internal depends into it)
icarus-ai, icarus-cargo  ← independent of editor internals
icarus-syntax → core
icarus-tui → core
icarus-lsp → core
icarus-context → core, syntax, ai
icarus-agent → ai, context
icarus (binary) → all of the above
```

Before adding a `Cargo.toml` dependency across crate boundaries, confirm it matches `docs/02-architecture.md` and record new external deps in `docs/03-tech-stack.md`.

## Workstream → crate map (quick reference)

| Workstream | Crates |
|---|---|
| 0 | workspace root, `icarus`, `icarus-core` stubs |
| 1A | `icarus-tui`, `icarus` |
| 1B | `icarus-core` |
| 1C | `icarus`, `icarus-tui`, `icarus-core` (integration) |
| 2A | `icarus` (keymap) |
| 2B | `icarus-syntax` |
| 2C | `icarus-tui`, `icarus` |
| 2D | `icarus` |
| 3A | `icarus-lsp` |
| 3B | `icarus-cargo` |
| 4A–4B | `icarus-ai` |
| 5A–5D | `icarus-tui`, `icarus`, `icarus-ai` (varies by track) |
| 6A | `icarus-context` |
| 6B | `icarus-agent`, `icarus` (integration) |

Full dependency graph and exit criteria: `docs/05-roadmap.md`.
