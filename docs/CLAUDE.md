# Documentation Area

This folder is the source of truth for Icarus design and process. Implementation follows these docs — not the other way around.

## Before writing code

1. `05-roadmap.md` — pick workstream, check dependencies and exit criteria.
2. `02-architecture.md` — crate boundaries and invariants.
3. `06-development-protocol.md` — Iron Rules and freeze ledger.
4. `04-features.md` — relevant `F-xxx` specs.

## Editing guidelines

- **Do not** mark roadmap items complete without meeting stated exit criteria.
- **Do not** change frozen interface definitions without an accepted RFC in `docs/rfcs/`.
- **Do** append to the session log in `06-development-protocol.md` at the end of every dev session.
- **Do** add tech-stack rows in `03-tech-stack.md` when introducing dependencies.

## RFCs

Breaking changes to frozen interfaces or scope beyond the roadmap require `docs/rfcs/NNNN-<slug>.md` with: motivation, interface diff, affected crates, migration plan. Humans accept; AI sessions draft only.

## Feature specs

`04-features.md` uses `F-xxx` IDs referenced throughout the roadmap. When implementing a feature, read its full spec before coding.
