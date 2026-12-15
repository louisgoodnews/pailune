# Rules

These rules apply to every contributor, human or agent. Each file covers one area.

| File                                   | Covers                                           |
|----------------------------------------|--------------------------------------------------|
| [principles.md](principles.md)         | The ten core principles. These take precedence   |
| [code.md](code.md)                     | General code quality, for any language           |
| [rust.md](rust.md)                     | Rust idioms, modules, tests, errors and API      |
| [planning.md](planning.md)             | Issue tracking, statuses, links, generated views |
| [git.md](git.md)                       | Branches, commits, pull requests                 |
| [testing.md](testing.md)               | What must be tested, and how                     |
| [documentation.md](documentation.md)   | ADRs, changelog, README and guides               |
| [agents.md](agents.md)                 | Extra rules for AI agents working in this repo   |
| [../agents/CONTRACT.md](../agents/CONTRACT.md) | Deploying agents: IDs, worktrees, build waves, forum |

## Language

- **MUST** and **MUST NOT** mark rules that are not optional.
- **SHOULD** marks defaults. Deviate only with a reason written in the PR or item.

Each rule is enforced in one of three ways. Rules marked *(script)* or *(CI)* fail the build.
The rest are enforced in review.

## Changing a rule

Change a rule file in a pull request, and say why in the description. A rule that changes the
architecture also needs an ADR in `docs/adr/`.
