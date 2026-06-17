# Session Workflow

Icarus is built primarily by AI dev sessions. Follow this workflow every session.

## Iron Rules (summary)

| # | Rule |
|---|---|
| R1 | One workstream per session, one session per branch (`ws/<id>-<slug>`). |
| R2 | Declare crate scope first; touch only crates owned by the workstream. |
| R3 | Frozen interfaces are append-only; breaking change ⇒ RFC, never in-place edit. |
| R4 | All text mutations go through `Document::apply(Transaction)` — features, tools, tests. |
| R5 | Green before merge: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`. |
| R6 | Tests ride with the change; bug fixes need a failing regression test first. |
| R7 | Never delete or rewrite another workstream's code to make yours compile. |
| R8 | No new dependencies without a `docs/03-tech-stack.md` entry in the same PR. |
| R9 | Public items get rustdoc; every module gets a `//!` header stating its contract. |
| R10 | On exit: tick roadmap checkboxes, update freeze ledger, append session log. |

Full detail: `docs/06-development-protocol.md`.

## Workflow

```
READ → BRANCH → DECLARE → BUILD → VERIFY → RECORD → MERGE
```

- **READ:** roadmap → architecture → protocol → relevant F-specs.
- **BRANCH:** `ws/<id>-<slug>` from latest `main`.
- **DECLARE:** list crates to modify; confirm no frozen interface changes needed.
- **BUILD:** implement + tests; small conventional commits.
- **VERIFY:** fmt / clippy / test; phase exit criteria if phase-closing.
- **RECORD:** roadmap checkboxes, freeze ledger, session log.
- **MERGE:** PR to `main`; upstream workstreams merge first.

## Integration workstreams

Workstreams **1C** (Editor MVP) and **6B** (Agent Mode) are solo — they touch many crates. Nothing else should be in flight while they run.

## Parallel work

Workstreams may run concurrently only if they own **disjoint crates** and consume only **frozen** upstream interfaces. See the parallel work guide in `docs/05-roadmap.md`.
