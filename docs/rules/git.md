# Git rules

## Branches

- `master` is protected. Changes MUST arrive through a pull request. *(review)*
- Branch names SHOULD be `<type>/<short-description>`, for example `feat/milestone-templates`, `fix/parser-crash`. *(review)*
- Branches SHOULD name the item they deliver, for example `task/TASK-004-parse-links`. *(review)*
- Force-pushing to `master` MUST NOT happen. *(review)*

## Commits

- Commits MUST pass `scripts/check.sh` before they are pushed. *(CI)*
- Subject lines MUST be imperative, 72 characters or fewer, and say what changed: `Add resolution field to issue templates`. *(review)*
- Bodies SHOULD say why the change was made when the reason is not obvious from the diff. *(review)*
- Generated planning views MUST be committed with the item change that caused them. *(CI)*
- A commit that closes an item SHOULD reference it, for example `Closes BUG-003`. *(review)*

## Pull requests

- A PR MUST pass CI before merge. *(CI)*
- A PR SHOULD be small enough to review in one sitting. Split large work into several PRs, one per task or subtask.
- A PR that delivers a planning item MUST update that item's `status`, `resolution`, `commits` and `pull_requests`. *(review)*
- PRs are merged with squash merge, so the PR title becomes the commit on `master`. *(review)*
- Pull requests MUST NOT be opened unless asked for. A deployment under [CONTRACT.md](../agents/CONTRACT.md) counts as asking for the item's PR. *(review)*
