# Git workflow for agents

This file tells an AI agent when to branch, use a worktree, commit, push, merge and open a pull
request in this repository. It is the agent's working procedure. It does not replace the rules.

Read these first. They are binding, and where this file is less specific, they decide:

- [docs/rules/git.md](docs/rules/git.md): branch names, commit messages, pull request rules.
- [docs/rules/agents.md](docs/rules/agents.md): when an agent may commit, push or open a PR.
- [docs/agents/CONTRACT.md](docs/agents/CONTRACT.md): worktrees, build waves and merging for
  deployed agents.

If this file and a rule disagree, follow the rule, say so, and ask before you proceed. If the
session or the person names a branch, use that branch.

## 1. Find your mode

Your mode decides what git actions you may take. Check it before you change anything.

| Mode | Who you are | You may | You MUST NOT |
|------|-------------|---------|--------------|
| **Session, no role** | You were asked for a change, with no deployment | Edit files. Create a branch and commit locally when the change is complete. | Push, open a PR or merge, unless the person asks. |
| **Deployed agent** | A `DEPLOY` entry named your `AGT-NNN`, worktree and branch | Commit, push your branch, open a PR, for that item only. | Work on another item, merge into `master`, or touch another agent's worktree. |
| **Research agent** | Deployed for a decision | Read, analyse, post `RESEARCH`. | Commit, push or open a PR. |
| **Coordinator** | Human owner, or an agent a prompt in `docs/prompts/` names | Merge PRs, record decisions, manage worktrees and waves. | Skip the checks to merge. |

A request to "commit", "push" or "open a PR" is the person's explicit ask. It covers that step
only. Ask again before the next outward step.

## 2. Branches

- **Never commit to `master`.** Create a branch first. *(rule: git.md)*
- Name the branch `<type>/<short-description>`, for example `feat/milestone-templates`.
  If the branch delivers a planning item, use `task/<ITEM-ID>-<slug>`, for example
  `task/task-004-parse-links`. Deployed agents use the branch the `DEPLOY` entry gives.
- Use one branch per planning item. Do not mix two items on one branch.
- If the session or person assigns a branch, use it and do not create another one.
- Start every new branch from the latest `master`:

  ```sh
  git fetch origin
  git switch -c feat/short-description origin/master
  ```

  If you are in a worktree, add `origin/master` as the start point instead:
  `git worktree add worktrees/<name> -b <branch> origin/master`.

- Before you start, check that the branch does not already exist locally or on `origin`, and that
  no other agent has claimed the item (`docs/agents/CONTRACT.md`, section 4).

## 3. Worktrees

A worktree is a second checkout of the repository in `worktrees/<name>`. It is git-ignored.

**Use a worktree when:**

- you are deployed, because the contract requires one (`CONTRACT.md`, section 5);
- another agent or person is working in the main checkout, or it has uncommitted work you must
  not touch;
- you need to run a build for one branch while another stays untouched.

**Otherwise a branch in the current checkout is enough.** Do not create a worktree just to be
tidy. Before you switch branches, make sure `git status` shows nothing you do not own.

**Rules:**

- Name a worktree after its item, for example `task-004-parse-links`.
- Create it from `origin/master` (section 2). Work only in your own worktree.
- Do not remove a worktree until its branch is merged into `master` and it is clean. Use
  `python3 scripts/agents/worktrees.py remove-merged --dry-run` to see what can go.
- Never delete a worktree directory by hand with `rm -rf`. Never use `git worktree prune` to
  remove a directory.

## 4. Commits

**Commit when** one coherent step is complete and its tests pass. Examples: a function and its
tests; a rename across the code; a planning item change with the regenerated views. Do not
commit a half-finished change just to save it. Keep work in progress in the working tree until
it is a complete step.

**Before each commit:**

1. Read `git status` and `git diff --staged`. Stage only the files of this step, by name.
2. Check that no secret, token, credential, `.env` file or build output is staged.
3. Run `python3 scripts/planning/planning.py generate` if you changed a planning item. Commit the
   generated views in the same commit as the change that caused them. *(rule: git.md, CI)*

**Messages** (*rule: git.md*):

- Subject: imperative mood, 72 characters or fewer, says what changed. For example
  `Add resolution field to issue templates`.
- Body: say why, when the reason is not obvious from the diff. Wrap at 72 characters.
- Closing an item: reference it, for example `Closes TASK-004`.
- Deployed agents may add the agent ID when it helps tracing, for example `(AGT-007)`.
- End the message with any attribution lines the session gives you. Do not add lines it does not
  give you.

**Do not** amend or rewrite commits that have been pushed. Do not use `--no-verify` or any other
flag that skips a hook.

## 5. Checks before a push

Every commit you push MUST pass `scripts/check.sh`. This is enforced in CI, and it applies to
every commit in the push, not only the last one. *(rule: git.md)*

- Run `scripts/check.sh` on the branch tip before each push.
- If a check fails, fix the cause. Do not skip, disable or weaken the check. *(rule: agents.md)*
- If you cannot run the check, do not push. Say so, and say why.
- If a build is not allowed in the current build wave, follow `CONTRACT.md`, section 6, first.

Do not push a commit you have not checked. Local commits that are still being checked are fine;
they are not yet shared.

## 6. Pushing

- Push with `git push -u origin <branch>`, the first time, so the upstream is set.
- Push only the branch you were given. Never push to `master`.
- Retry network errors up to four times, with backoff.
- **Never force-push** without the person's explicit ask. Use `--force-with-lease` only in that
  case, and never on `master`.
- If the push is rejected because the remote branch has commits you lack:
  - do not force-push and do not rebase;
  - run `git fetch origin <branch>` and `git merge --no-edit FETCH_HEAD`;
  - run `scripts/check.sh` again, then push, and tell the person about the merge.
- If git refuses to merge unrelated histories, stop and ask.

**Rebase before your first PR, merge after the first push.**

- Before the branch is first pushed, you may rebase it onto `origin/master`. Then run
  `scripts/check.sh`.
- After the branch is pushed, bring `master` in with `git merge origin/master`. Do not rebase a pushed
  branch, because that rewrites history others may have fetched.

## 7. Merging

- **Agents do not merge into `master`.** Merging is the coordinator's job. *(contract: section 9)*
- Pull requests are squash-merged, so the PR title becomes the commit on `master`. Write the title
  as a good commit subject. *(rule: git.md)*
- Merging `master` into your own branch is allowed, as section 6 describes. Run `scripts/check.sh`
  after it.
- **Conflicts in generated planning views** (`BOARD.md`, `ROADMAP.md`, `PRIORITY-LIST.md`) are
  never resolved by hand. Resolve other conflicts by reading both sides. Then run
  `python3 scripts/planning/planning.py generate`, stage the result and run `scripts/check.sh`.
  *(contract: section 8)*
- If a conflict changes behaviour you do not understand, stop and ask. Do not guess.

## 8. Pull requests

**Open a PR only when asked.** A deployment under the contract counts as asking, for its item only.
A request from the person in this session counts too. Otherwise, ask first. *(rule: git.md, agents.md)*

Before you open a PR:

1. The branch is pushed and `scripts/check.sh` passes on its tip.
2. The item's `status`, `resolution`, `commits` and `pull_requests` are current, and the planning
   views are regenerated. *(rule: git.md)*
3. The change is small enough to review in one sitting. If not, split it into several PRs, one
   per task or subtask. *(rule: git.md)*
4. `git status` is clean.

**Opening it:**

```sh
gh pr create --base master --head <branch> --title "<imperative subject>" --body-file <file>
```

- **Title:** the subject of the squash commit.
- **Body:** what changed, why, how it was tested, and a link to the planning item. Use full URLs.
  Never write a bare `#123`; write `owner/repo#123`. Mirror the headings of
  `.github/pull_request_template.md`.
- Keep the body free of credentials, environment variables and internal hostnames.
- End the body with any attribution line the session gives you.
- After you open a PR, ask the person whether to watch it for review and CI.

**After it is open:**

- Deployed agents post `DONE` with the PR number in the forum (`CONTRACT.md`, section 7).
- Never merge your own PR, and never approve it on someone else's behalf.
- When a PR merges, its branch is done. Remove its worktree with `worktrees.py remove-merged`.

## 9. Forbidden actions

These need a clear, explicit instruction from the person, and most are never allowed:

- Committing to, pushing to, force-pushing or deleting `master`.
- Merging a PR, your own or another's.
- Force-pushing a shared branch, or rewriting history that has been pushed.
- Skipping hooks, checks or CI (`--no-verify`, disabled tests, weakened lints).
- Committing secrets, tokens, credentials or `.env` files.
- Committing generated files by hand, or editing `BOARD.md`, `ROADMAP.md` or `PRIORITY-LIST.md`.
- Committing `docs/agents/FORUM.md` or anything under `worktrees/`. Both are git-ignored.
- Working in another agent's worktree, or removing a worktree that is dirty or unmerged.

## 10. Stop and ask when

- The branch to use is not clear.
- A push is rejected and the fix is not the fast-forward merge in section 6.
- A check fails and the fix is not obvious, or a check seems wrong.
- The change would touch another item or another agent's work.
- You are asked to force-push, rewrite history, merge or open a PR without a clear ask.
- A rule conflicts with the task.

Stop by posting `BLOCKER` or `QUESTION` in the forum (deployed agents), or by asking the person in
the session. Do not work around the problem.

## 11. Quick reference

| Situation | Action |
|-----------|--------|
| Starting a task | Read the item, check the board and forum, branch from `origin/master`. |
| Need isolation from other work | Create a worktree in `worktrees/<name>` from `origin/master`. |
| One step is complete and tested | Stage its files by name and commit. |
| Work is not yet a complete step | Keep it uncommitted. Do not commit to save it. |
| About to push | Run `scripts/check.sh` on the tip. Then `git push -u origin <branch>`. |
| Push rejected, remote has newer commits | Fetch, merge `FETCH_HEAD`, check, push. Never force. |
| Branch already pushed, `master` moved on | Merge `origin/master`, check, push. Do not rebase. |
| Asked to open a PR, or deployed to an item | Push, update the item, open the PR, post `DONE` if deployed. |
| PR merged | Remove the worktree with `worktrees.py remove-merged`. |
| Unsure, or a rule conflicts | Stop and ask. |
