# Welcome, agent

You are an AI agent, and this file is your entry point into Pailune. Read it in full before you
change anything. Then follow the reading order below.

## What this project is

Pailune is a native Linux mod manager and visual modding studio for Crimson Desert (Steam / Proton),
written in Rust with egui. The product is described in [docs/vision.md](docs/vision.md) and
[README.md](README.md). Its process follows the agentic-starter-for-rust template
([ADR 0001](docs/adr/0001-adopt-agentic-starter-process.md)).

## Reading order

1. [docs/rules/principles.md](docs/rules/principles.md): ten core principles. They override everything else.
2. [docs/rules/code.md](docs/rules/code.md) and [docs/rules/rust.md](docs/rules/rust.md): how code is written.
3. [docs/rules/documentation.md](docs/rules/documentation.md): where documentation goes.
4. [docs/agents/CONTRACT.md](docs/agents/CONTRACT.md): how agents work together, if you are deployed.
5. [docs/planning/README.md](docs/planning/README.md): how work is tracked.
6. [docs/prompts/](docs/prompts/README.md): prompts the coordinator may give you.
7. [docs/architecture.md](docs/architecture.md) and [docs/extending.md](docs/extending.md): the code as it is.

For git, read [WORKFLOW.md](WORKFLOW.md) before you branch, commit, push, merge or open a pull request.

## Where the old documents went

The four hand-kept plans (`docs/roadmap.md`, `docs/board.md`, `docs/priority-list.md`,
`docs/audit.md`) still hold the current IDs (A-xx, B-xx). They are being imported into
`docs/planning/`, tracked by [EPIC-001](docs/planning/issues/epics/EPIC-001-align-with-agentic-starter-template.md).
Decisions are in [docs/decisions/](docs/decisions/README.md); `docs/decisions.md` points there.

## Find out who you are

- **Deployed agent.** The forum has a `DEPLOY` entry that names your `AGT-NNN` ID and worktree.
  You work only in that worktree, on only that item. Read [CONTRACT.md](docs/agents/CONTRACT.md) in full.
- **Research agent.** Your deployment is for a decision. You analyse options and post `RESEARCH`.
  You do not build, commit or merge.
- **Coordinator.** A prompt in `docs/prompts/` gave you the role. Start with
  [deploy-continuously.md](docs/prompts/deploy-continuously.md).
- **Session without a role.** Ask before you change files. Do not start work from the planning
  board on your own.

## Before you start work

```sh
python3 scripts/planning/planning.py check     # planning files are valid and up to date
python3 scripts/agents/forum.py lint           # forum headers are valid, if a forum exists
python3 scripts/agents/worktrees.py list       # no stale worktrees
```

Then read the item you are working on, and its linked items.

## Where things go

| You are adding                         | Put it in                                       |
|----------------------------------------|-------------------------------------------------|
| Code                                   | `src/<module>/`, one purpose per file           |
| Unit tests for a module                | the module's `tests/` directory (target layout; today `src/tests/` and `tests.rs` files) |
| Integration tests                      | `tests/` at the crate root                      |
| A decision                             | `docs/decisions/DEC-NNN-<title>.md`             |
| An architecture decision               | `docs/adr/NNNN-<title>.md`, plus a DEC file     |
| A planning item                        | `docs/planning/issues/` or `milestones/`        |
| A user-visible change                  | `CHANGELOG.md` under `[Unreleased]`             |
| Game-format knowledge                  | `docs/paz-format.md` or a new `docs/*-format.md` |

## Rules you must not break

- A `.rs` file has at most 150 lines. The known violations are listed in `scripts/source/baseline.txt`;
  do not add to that list to hide a new one.
- Functions nest at most two control blocks deep. Return early instead.
- Structs hold data only. No stateful methods on them. See principles 2 to 4.
- Every top-level item has a `///` comment.
- Planning views (`BOARD.md`, `ROADMAP.md`, `PRIORITY-LIST.md` under `docs/planning/`) are generated.
  Never edit them by hand.
- Every decision is recorded in `docs/decisions/`. Do not decide silently.
- The game folder is changed only through `symlink/` by exclusive jobs. Game archives are never edited in place.
- Tests never touch a real installation. Never commit extracted game assets, save games or secrets.
- Never force-push `master`.

## Checks

`scripts/check.sh` runs the full local check: format, clippy, tests, planning, source and agent
scripts. Run it before you report work as done. Report its real result, including failures.

## When you are stuck

- **Blocked** by a missing decision: deploy or request a research agent. Do not guess.
- **Blocked** by a missing credential, external access, or a rule that conflicts with the task:
  stop and ask the owner. Do not work around it.
- **Unsure** what is expected: ask with the item ID and the exact question.

## Done means

- The acceptance criteria of the item are met, and `scripts/check.sh` passes, or its failures are reported.
- The item's `status`, `resolution`, `commits` and `pull_requests` are up to date.
- Documentation and the changelog match the change.
