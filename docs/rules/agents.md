# Agent rules

These rules apply to AI agents working in this repository, in addition to the other rules here.

## Before starting

- An agent MUST read the planning item it works on, and the rules for the area it changes. *(review)*
- An agent MUST read [principles.md](principles.md) and follow it in all code it writes or changes. *(review)*
- An agent MUST check its own change against the 150-line `.rs` file limit, the two-level nesting limit and the single-purpose test before reporting it done. *(review)*
- An agent MUST write a `//!` file comment, a `///` comment on every new top-level item, and the matching Markdown page under `docs/src/`. *(review)*
- An agent MUST check `docs/planning/BOARD.md` or `PRIORITY-LIST.md` before picking work, so it does not duplicate an in-progress item. *(review)*
- If the request has no item, an agent SHOULD ask whether to create one, rather than doing untracked work. *(review)*

## While working

- An agent MUST NOT edit `BOARD.md`, `ROADMAP.md` or `PRIORITY-LIST.md` by hand. It MUST run `python3 scripts/planning/planning.py generate`. *(script)*
- An agent MUST keep the item's `status`, `updated` and links current as it works, not only at the end. *(review)*
- An agent MUST run `scripts/check.sh` before reporting work as done, and MUST report the actual result, including failures. *(review)*
- An agent MUST NOT skip, disable or weaken a check to make it pass. If a check is wrong, change the rule through the process in [README.md](README.md). *(review)*
- An agent MUST NOT commit, push or open a pull request unless asked. A deployment under [CONTRACT.md](../agents/CONTRACT.md) is that request, for its item only. *(review)*
- An agent MUST follow [CONTRACT.md](../agents/CONTRACT.md) for worktrees, build waves and the forum. *(review)*
- An agent MUST NOT store secrets, tokens or credentials in the repository, including in planning items. *(review)*
- When a rule and a request conflict, an agent MUST say so and ask before proceeding. *(review)*

## Decisions

- An agent SHOULD record a non-obvious decision in the item's `## Notes`, or in an ADR if it changes structure. *(review)*
- An agent MUST NOT invent IDs. It takes the next free number in the folder. *(review)*
