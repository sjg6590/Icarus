# 06 — Development Protocol (AI-Driven)

Icarus is built primarily by AI dev sessions. Many sessions, one codebase. This document is the contract that prevents the two failure modes that kill AI-built projects: **breaking changes** to interfaces other code relies on, and **overwriting** work done in parallel.

If a rule here conflicts with convenience, the rule wins. If a rule is wrong, change the rule (via RFC) — don't silently violate it.

## The Iron Rules


| #   | Rule                                                                                                                                                                                                                                                                                                |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R1  | **One workstream per session, one session per branch.** A session works on exactly one roadmap workstream (e.g. `3A`) on branch `ws/<id>-<slug>` (e.g. `ws/3a-lsp-client`). Sessions never share a branch.                                                                                          |
| R2  | **Declare scope first.** A session's first action after reading the docs is to state which crates it will modify. That set must match the workstream's crate ownership in the roadmap. Touching any other crate's internals is forbidden — needing to is a design smell to report, not work around. |
| R3  | **Frozen interfaces are append-only.** Anything in the freeze ledger may gain new items but its existing signatures/semantics may not change. A genuine breaking need ⇒ RFC (below), never an in-place edit.                                                                                        |
| R4  | **All text mutations go through `Document::apply(Transaction)`.** No direct rope writes, no `std::fs::write` to open files — in features, tools, *and* tests. This invariant is what makes undo, LSP sync, AI audit, and checkpoint revert correct.                                                 |
| R5  | **Green before merge.** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (workspace) must pass. A phase-closing PR must additionally demonstrate the phase exit criteria from the roadmap.                                                                                             |
| R6  | **Tests ride with the change.** New behavior ⇒ tests in the same PR. Bug fix ⇒ failing regression test first. Core-crate logic (transactions, positions, budgets) ⇒ property tests where applicable.                                                                                                |
| R7  | **Never delete or rewrite another workstream's code to make yours compile.** If an upstream interface doesn't fit, stop and file the mismatch in the session summary. Integration friction is resolved in integration workstreams (1C, 6B) or by RFC.                                               |
| R8  | **No new dependencies without a tech-stack entry.** Add the row to [03-tech-stack.md](03-tech-stack.md) (what/why/alternatives) in the same PR.                                                                                                                                                     |
| R9  | **Public items get rustdoc; every module gets a header comment** stating its contract: what it owns, what it must never do (e.g. `//! Renders only; never mutates documents.`). AI sessions read these before humans do — they are load-bearing.                                                    |
| R10 | **Update the ledgers on exit.** Session end = roadmap checkboxes ticked, freeze ledger updated (if the phase closed), session log appended.                                                                                                                                                         |
| R11 | **No direct pushes to `main`.** Every change — human or AI, solo or team — lands via pull request. Push feature branches only; merge after CI is green. See [CONTRIBUTING.md](../CONTRIBUTING.md).                                                                                                  |


## Session Workflow

```
1. READ    docs/05-roadmap.md (pick/confirm workstream) → docs/02-architecture.md (your crates' boundaries) → this doc → relevant F-specs in docs/04-features.md
2. BRANCH  ws/<id>-<slug> from main (rebase on latest main first)
3. DECLARE crates to be touched; confirm they match the workstream; confirm no frozen interface needs changing — else write an RFC instead
4. BUILD   implement + tests; commit in small conventional commits
5. VERIFY  fmt / clippy / test green; exit criteria if phase-closing
6. RECORD  tick roadmap checkboxes; update freeze ledger; append session log
7. PUSH    git push -u origin HEAD  (branch only — never push main)
8. MERGE   open PR to main → CI green → merge; integration order = roadmap order
```

### Conventional commits

`feat(lsp): correlate responses by request id` · `fix(core): CRLF grapheme boundary` · `test(ai): wiremock 429 retry` · scopes = crate short names (`core`, `tui`, `syntax`, `lsp`, `cargo`, `ai`, `context`, `agent`, `app`, `docs`).

## Interface Freeze Ledger

The list of contracts that are settled. Status: `pending` → `frozen@<tag>`. Changing a `frozen` row requires an accepted RFC, and the change + migration of **all** call sites must land in a single PR.


| Interface                                                    | Crate                         | Freezes at        | Status         |
| ------------------------------------------------------------ | ----------------------------- | ----------------- | -------------- |
| Crate layout & internal dependency direction                 | workspace                     | Phase 0 exit      | frozen@phase-0 |
| `Transaction`, `ChangeSet`, `Document::apply`, `EditOrigin`  | icarus-core                   | Phase 1 exit      | pending        |
| `Selection`, `position::`* (encoding conversions)            | icarus-core                   | Phase 1 exit      | pending        |
| `AppEvent` + subsystem command enums                         | icarus                        | Phase 1 exit      | pending        |
| Render/widget trait, overlay API                             | icarus-tui                    | Phase 1 exit      | pending        |
| Keymap→command dispatch, `Mode` enum                         | icarus                        | Phase 2 exit      | pending        |
| Highlight span API                                           | icarus-syntax                 | Phase 2 exit      | pending        |
| Picker/overlay widget API                                    | icarus-tui                    | Phase 2 exit      | pending        |
| Diagnostics store schema (LSP + cargo merged)                | icarus-core                   | Phase 3 exit      | pending        |
| LSP message/command enums                                    | icarus-lsp                    | Phase 3 exit      | pending        |
| Cargo task API                                               | icarus-cargo                  | Phase 3 exit      | pending        |
| `Provider` trait, request/response/chunk types, capabilities | icarus-ai                     | Phase 4 exit      | pending        |
| Prompt template format, token budgeter API                   | icarus-ai                     | Phase 4 exit      | pending        |
| Diff-preview/apply pipeline API                              | icarus                        | Phase 5 exit      | pending        |
| Ghost-text overlay API                                       | icarus-tui                    | Phase 5 exit      | pending        |
| Chat session schema (on-disk)                                | icarus                        | Phase 5 exit      | pending        |
| Agent tool traits                                            | icarus-agent                  | Phase 6 **start** | pending        |
| Checkpoint format, index schema                              | icarus-agent / icarus-context | Phase 6 exit      | pending        |


## RFC Process (lightweight)

For any change to a frozen interface or any new scope beyond the roadmap:

1. Write `docs/rfcs/NNNN-<slug>.md`: motivation, exact interface diff, affected crates/call sites, migration plan.
2. The repo owner accepts/rejects (a human decision — AI sessions may *draft* RFCs but never self-accept).
3. Accepted ⇒ implement in one PR: interface change + all call-site migrations + ledger update.

## Testing Matrix (what "tested" means per crate)


| Crate           | Required coverage                                                                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| icarus-core     | proptest: apply∘invert identity, ChangeSet composition, position round-trips (ASCII/emoji/CJK/CRLF); unit tests for undo tree.                         |
| icarus-tui      | insta snapshots via `TestBackend` for every widget; input-decode unit tests.                                                                           |
| icarus-syntax   | golden highlight-span fixtures for representative Rust (macros, lifetimes, doc comments).                                                              |
| icarus-lsp      | mock-server protocol tests (init, didChange ordering, request/response correlation, restart); one smoke test against real rust-analyzer (CI-optional). |
| icarus-cargo    | fixture JSON diagnostic parsing; task lifecycle (spawn/stream/cancel).                                                                                 |
| icarus-ai       | wiremock: streaming happy path, 429/500/timeout, malformed SSE, cancellation timing, key-redaction.                                                    |
| icarus-context  | index build/update determinism on fixture repo; retrieval relevance fixtures.                                                                          |
| icarus-agent    | scripted tool-loop runs against a fake workspace (tool traits make this cheap); checkpoint/revert byte-identity.                                       |
| icarus (binary) | end-to-end scripted-keystroke tests: keys in → buffer/screen state out.                                                                                |


## Session Log

Append one line per session (newest first) — this is how sessions discover recent context cheaply:


| Date       | Workstream     | Branch          | Result   | Notes                                                                                                                     |
| ---------- | -------------- | --------------- | -------- | ------------------------------------------------------------------------------------------------------------------------- |
| 2026-06-16 | 0 — Foundation | ws/0-foundation | complete | Workspace + 9 crate stubs; icarus-core type signatures; config (F-501) + file logging (F-502); CI (fmt/clippy/test/MSRV). |
| —          | —              | —               | —        | (no prior sessions)                                                                                                       |


