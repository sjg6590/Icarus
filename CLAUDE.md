@AGENTS.md

# Icarus — Claude Code

Terminal-native, AI-powered IDE for Rust. **Phase 0 complete.** Next: **1A TUI shell** and **1B text engine** (parallel) — see `docs/05-roadmap.md`.

## Session start

1. Read `docs/05-roadmap.md` → confirm workstream, dependencies, exit criteria.
2. Read `docs/02-architecture.md` → crate boundaries for your workstream.
3. Read `docs/06-development-protocol.md` → Iron Rules (binding contract).
4. Read relevant `F-xxx` specs in `docs/04-features.md`.
5. Branch `ws/<id>-<slug>` from latest `main`; declare which crates you will touch.

## Build & verify

Once Phase 0 lands, every PR must be green:

```bash
cargo fmt --check && cargo clippy -- -D warnings && cargo test
```

Push the workstream branch and open a PR to `main` — **never push directly to `main`**. See [CONTRIBUTING.md](CONTRIBUTING.md).

Phase-closing PRs must additionally demonstrate that phase's exit criteria from the roadmap.

## Conventions

- **Commits:** conventional — `feat(lsp): …`, `fix(core): …`; scopes = crate short names (`core`, `tui`, `syntax`, `lsp`, `cargo`, `ai`, `context`, `agent`, `app`, `docs`).
- **New dependency:** add a row to `docs/03-tech-stack.md` in the same PR (protocol R8).
- **Frozen interface change:** draft `docs/rfcs/NNNN-<slug>.md`; human accepts — never self-accept.
- **Session end:** tick roadmap checkboxes, update freeze ledger if phase closed, append session log row in `docs/06-development-protocol.md`.
- **Logging:** `tracing` to file only — never stdout/stderr (TUI owns the terminal).

## Claude-specific guidance

- Use **plan mode** before touching frozen interfaces, integration workstreams (1C, 6B), or multi-crate changes.
- One workstream per session; do not expand scope mid-session without explicit user approval.
- If an upstream interface does not fit, stop and report — do not rewrite another workstream's code to compile.
- Prefer path-scoped rules in `.claude/rules/` and subdirectory `CLAUDE.md` files over growing this file.

## Modular rules

| File | When loaded |
|---|---|
| `.claude/rules/session-workflow.md` | Every session |
| `.claude/rules/rust.md` | When editing `crates/**/*.rs` |
| `.claude/rules/docs.md` | When editing `docs/**` |
| `crates/CLAUDE.md` | When working under `crates/` |
| `docs/CLAUDE.md` | When working under `docs/` |

Personal overrides: create `CLAUDE.local.md` at the repo root (gitignore it).
