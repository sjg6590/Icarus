---
paths:
  - "docs/**"
  - "AGENTS.md"
  - "CLAUDE.md"
  - "README.md"
---

# Documentation Conventions

## Doc hierarchy

Read in order — later docs assume earlier ones:

1. `01-vision.md` — goals, non-goals, UX principles
2. `02-architecture.md` — crate layout, event loop, invariants
3. `03-tech-stack.md` — dependencies with rationale
4. `04-features.md` — F-xxx feature specs, keymap
5. `05-roadmap.md` — phases, workstreams, exit criteria
6. `06-development-protocol.md` — Iron Rules, freeze ledger, session log

## When editing docs

- **Roadmap:** tick checkboxes when exit criteria are met; do not mark complete without evidence.
- **Freeze ledger:** update status (`pending` → `frozen@<tag>`) only when a phase closes.
- **Session log:** append one row per session (newest first) in `06-development-protocol.md`.
- **Tech stack:** add a row (what/why/alternatives) for every new dependency — same PR as the dependency.
- **RFCs:** place in `docs/rfcs/NNNN-<slug>.md`; AI may draft, humans accept.
- **Feature specs (F-xxx):** treat as contracts; scope changes need an RFC, not silent edits.

## Agent instruction files

- `AGENTS.md` — shared agent quickstart (Cursor, Codex, etc.).
- `CLAUDE.md` — imports `AGENTS.md`; Claude Code entry point.
- Keep agent files concise; link to `docs/` for detail rather than duplicating.
