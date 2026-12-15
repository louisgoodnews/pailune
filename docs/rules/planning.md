# Planning rules

The planning system lives in [`docs/planning/`](../planning/README.md). `planning.py` validates
it and enforces most of these rules *(script)*.

## Items

- Each item MUST be one Markdown file, created from the matching template in `docs/planning/templates/`. *(review)*
- File names MUST be `<ID>-<kebab-case-title>.md`, and the file MUST sit in its type's folder. *(script)*
- IDs MUST be unique, zero-padded to three digits, and never reused. A dropped item keeps its file. *(script)*
- Items MUST NOT be deleted. Close them with `done`/`dropped`, `fixed`/`wont-fix`, or `resolved`/`accepted`. *(review)*
- Every item MUST have a `title` and a valid `priority`. Bugs also MUST have a `severity`. *(script)*

## Statuses and resolutions

| Type                          | Statuses                                                  | Closed statuses (need a resolution)     |
|-------------------------------|-----------------------------------------------------------|-----------------------------------------|
| Milestone                     | planned, active, released, cancelled                      | released, cancelled                     |
| Epic, story, task, subtask    | backlog, ready, in-progress, blocked, done, dropped       | done, dropped                           |
| Bug                           | open, in-progress, blocked, fixed, wont-fix               | fixed, wont-fix                         |
| Gap                           | open, planned, resolved, accepted                         | resolved, accepted                      |

Resolutions:

| Type                          | Allowed resolutions                                       |
|-------------------------------|-----------------------------------------------------------|
| Epic, story, task, subtask    | `completed`, `duplicate`, `obsolete`, `wont-do`           |
| Bug                           | `fixed`, `duplicate`, `cannot-reproduce`, `obsolete`, `wont-fix` |
| Gap                           | `delivered`, `duplicate`, `obsolete`, `accepted`          |

- A closed item MUST have a `resolution` from its type's list. *(script)*
- An open item MUST have `resolution: null`. *(script)*
- A `duplicate` resolution MUST set `duplicate_of` to the original item. *(review)*
- The `## Resolution` section MUST say what was delivered, or why the item was closed without work. *(review)*

## Priority and severity

- `critical`: blocks users or releases now. Work it before anything else.
- `high`: needed for the current milestone.
- `medium`: planned work, no deadline.
- `low`: nice to have.
- Bug `severity` describes impact (`critical`, `major`, `minor`, `trivial`). `priority` describes scheduling. They are set separately.

## Links

- Parent fields MUST point at an item of the right type: `milestone` to a milestone, `epic` to an epic, `story` to a story, `task` to a task. *(script)*
- Every ID in `blocked_by`, `blocks`, `relates_to` and `duplicate_of` MUST exist. *(script)*
- `blocked_by` and `blocks` MUST be mirrored: if A is blocked by B, B's `blocks` MUST list A. *(review)*
- `commits` and `pull_requests` MUST be filled in when work is delivered. *(review)*
- Children are never listed in parent files. The generated views derive them from child links. *(script)*

## Generated views

- `BOARD.md`, `ROADMAP.md` and `PRIORITY-LIST.md` MUST NOT be edited by hand. *(script)*
- After any item change, run `python3 scripts/planning/planning.py generate` and commit the views with the change. *(CI)*
- `scripts/check.sh` and CI fail when the views are stale. *(CI)*

## Work in progress

- There is no work-in-progress limit. `BOARD.md` MAY show any number of `in-progress` items. *(review)*
- An `in-progress` item MUST have an agent or a person working on it, recorded in the forum. See [CONTRACT.md](../agents/CONTRACT.md). *(review)*
- When several agents work in parallel, a generated view conflict is resolved by regenerating, not by hand. See [CONTRACT.md](../agents/CONTRACT.md#8-merging-and-conflicts). *(review)*

## Updates

- `updated` MUST change whenever the file changes. *(review)*
- Keep `status` current. A stale status is a defect in the board. *(review)*
