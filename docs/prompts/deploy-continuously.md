# Deploy continuously

Paste the prompt below as-is. It hands the session the coordinator role described in the
[agent contract](../agents/CONTRACT.md), section 1.

## Prompt

```text
Please deploy agents continuously to work on the open work items from board, priority list and roadmap. Do not hold back, you have express permission to run any command you need to run. Please don't report decisions for me to make. You have the task to deploy a research agent whenever a decision is needed to analyze and propose an option. Every decision made needs to be recorded in docs/decisions. Commit and merge - and optionally push if possible - whenever an item is done.
```

## What the prompt sets in motion

- **Coordinator role.** The session acts as coordinator for the whole run. It deploys agents, opens and closes build waves, records decisions and merges. Its duties are in [CONTRACT.md, section 9](../agents/CONTRACT.md#9-coordinator-duties).
- **Work source.** Items come from `docs/planning/BOARD.md`, `PRIORITY-LIST.md` and `ROADMAP.md`. Take them in priority-list order, skipping any already claimed in the forum. There is no limit on how many agents run at once.
- **Research instead of asking.** When a decision is needed, the coordinator deploys a research agent. The agent posts `RESEARCH` with options and a recommendation. The coordinator decides, records the decision, and posts `DECISION`. It does not stop to ask the human.
- **Recording decisions.** Every decision goes to `docs/decisions/` as described in [documentation.md](../rules/documentation.md#decisions).
- **Done means merged.** When an item's acceptance criteria are met, the work is committed, merged into `master` following [git.md](../rules/git.md) and [CONTRACT.md, section 8](../agents/CONTRACT.md#8-merging-and-conflicts), and its planning item is closed. The push is optional: it runs when a remote and credentials are available. If a push fails, record that in the forum and continue.

## What the prompt does not override

The prompt grants permission to run the commands the work needs. It does not change the rules:

- **No force-push to `master`**, and no rewriting of published history.
- **No secrets** in the repository, in planning items or in the forum.
- **No disabled checks.** A failing check is fixed, not skipped. See [agents.md](../rules/agents.md).
- **Builds only in waves.** The coordinator opens each wave, as the contract requires.
- **Escalation still applies.** "Don't report decisions" covers choices the research process can settle. It does not cover things the contract says need a human: a credential or external access the session lacks, or a rule that conflicts with the task. Those go to the human as a `BLOCKER`.
- **Items are not deleted.** Work that is no longer wanted is closed as `dropped` or `wont-do`, with a resolution.

## Before the first deployment

The coordinator checks these, and fixes any that fail before deploying:

1. `python3 scripts/planning/planning.py check` passes.
2. `python3 scripts/agents/forum.py lint` passes, and `docs/agents/FORUM.md` exists. If it does not, create it from `docs/agents/FORUM.template.md`.
3. `python3 scripts/agents/worktrees.py list` shows no stale worktrees.
4. A decision in `docs/decisions/` records the shared build directory for this deployment, and every agent builds with it, as [CONTRACT.md, section 6](../agents/CONTRACT.md#6-shared-build-and-build-waves) requires. The template sets no path, so the coordinator chooses one for each project.
