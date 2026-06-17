# Contributing to Icarus

All changes land on `main` through **pull requests** — including solo work. Direct pushes to `main` are not used. This keeps the repo ready for multiple contributors and matches the AI session workflow in [docs/06-development-protocol.md](docs/06-development-protocol.md).

## Quick start

```bash
git clone https://github.com/sjg6590/Icarus.git
cd Icarus
cargo test --workspace
```

## Workflow (every change)

1. **Sync** — `git fetch origin && git checkout main && git pull origin main`
2. **Branch** — `git checkout -b ws/<id>-<slug>` (e.g. `ws/1b-text-engine`)
3. **Declare scope** — note which crates you will touch; they must match the roadmap workstream
4. **Implement** — conventional commits (`feat(core): …`, `fix(tui): …`)
5. **Verify locally** —
   ```bash
   cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
   ```
6. **Push branch** — `git push -u origin HEAD` (never push to `main`)
7. **Open PR** — target `main`; fill out the PR template; wait for CI green
8. **Merge** — squash or merge commit per maintainer preference; delete the branch after merge

## Branch naming

| Pattern | Example | When |
|---|---|---|
| `ws/<id>-<slug>` | `ws/1a-tui-shell` | Roadmap workstream (preferred) |
| `fix/<slug>` | `fix/core-crlf-boundary` | Bugfix outside a workstream |
| `docs/<slug>` | `docs/contributing-pr-flow` | Docs-only |

One workstream per branch. Do not reuse branches across sessions.

## Pull request requirements

- [ ] CI passes (fmt, clippy `-D warnings`, test, MSRV on supported toolchain)
- [ ] Scope matches a single workstream (or a clearly scoped fix/docs change)
- [ ] Crate ownership respected — no edits outside declared crates
- [ ] New dependencies documented in [docs/03-tech-stack.md](docs/03-tech-stack.md)
- [ ] Phase-closing PRs: roadmap exit criteria demonstrated in the PR description
- [ ] Session log / roadmap checkboxes updated when closing a workstream or phase

## Review expectations

- **Solo maintainer today:** self-review on PR is fine; the PR still provides an audit trail and runs CI before merge.
- **Multiple contributors:** at least one approval required (enforced via branch protection — see below).
- **Integration workstreams** (1C, 6B): merge solo; no parallel PRs that touch the same integration surface.

## GitHub setup (repository admin)

Configure [sjg6590/Icarus](https://github.com/sjg6590/Icarus) once so PRs are enforced even for admins:

**Settings → Branches → Add branch ruleset (or classic protection) for `main`:**

| Rule | Setting |
|---|---|
| Require a pull request before merging | ✅ |
| Require approvals | 1 (when team grows; optional solo with “dismiss stale” off) |
| Require status checks to pass | ✅ — select **fmt · clippy · test** and **MSRV (1.87)** |
| Require branches to be up to date | ✅ (recommended) |
| Do not allow bypassing | ✅ (recommended once comfortable) |
| Restrict pushes | ✅ — no direct push to `main` |

**Settings → General → Pull Requests:**

- Allow squash merging (recommended for clean history) and/or merge commits
- Enable “Automatically delete head branches” after merge

## Remote setup (first time)

```bash
git remote add origin https://github.com/sjg6590/Icarus.git
git fetch origin
```

Initial history still goes through a PR: push a branch (e.g. `ws/0-foundation`), open PR into `main`, merge once CI is green.

## Further reading

| Doc | Purpose |
|---|---|
| [docs/06-development-protocol.md](docs/06-development-protocol.md) | Iron Rules, freeze ledger, session log |
| [docs/05-roadmap.md](docs/05-roadmap.md) | Workstreams, dependencies, exit criteria |
| [AGENTS.md](AGENTS.md) | AI dev session quickstart |
