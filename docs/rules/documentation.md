# Documentation rules

## Where things go

| Kind of document                        | Location                |
|-----------------------------------------|-------------------------|
| Architecture decisions (ADRs)           | `docs/adr/`             |
| System design and diagrams              | `docs/architecture/`    |
| How-to guides for contributors          | `docs/guides/`          |
| Planning items and generated views      | `docs/planning/`        |
| Rules                                   | `docs/rules/`           |
| User-visible changes                    | `CHANGELOG.md`          |

## ADRs

- A decision that changes structure, dependencies, tooling or a rule MUST have an ADR. *(review)*
- ADRs are numbered `NNNN-short-title.md` and are never edited after acceptance. Supersede them with a new ADR. *(review)*
- An ADR has these sections: Status, Context, Decision, Consequences. *(review)*

## Changelog

- Every user-visible change MUST add a line under `## [Unreleased]` in `CHANGELOG.md`. *(review)*
- Entries use the Keep a Changelog headings: Added, Changed, Deprecated, Removed, Fixed, Security. *(review)*

## Code documentation

Every top-level item in a crate's `src/` tree is documented in two places: inline, and in a
Markdown page under `docs/src/`.

### Inline

- Every `.rs` file MUST start with a `//!` comment that says what the file is for. *(review)*
- Every top-level item (`fn`, `struct`, `enum`, `trait`, `type`, `const`, `static`) MUST have a `///` doc comment directly above it, attributes excepted. *(script)*
- Inline `//` comments MUST explain why a non-obvious step is taken. They MUST NOT restate the code. *(review)*

### Markdown pages

- Every top-level item MUST have a page at `docs/src/<crate>/<path>/<kind>_<name>.md`. *(script)*
  - `<crate>` is the crate name with `-` replaced by `_`.
  - `<path>` is the `.rs` file's path under `src/`, without `.rs`. For `src/parser/tokens.rs`, that is `parser/tokens`. For `src/lib.rs`, it is `lib`.
  - `<kind>` is `function`, `struct`, `enum`, `trait`, `type`, `const` or `static`.
  - `<name>` is the item's name as written in the code.
- Pages follow [docs/templates/item-doc.md](../templates/item-doc.md). *(review)*
- A page MUST be updated in the same change as the item it describes. *(review)*
- Items inside `tests/` directories are not documented this way. *(script)*

## Decisions

- Every decision that changes the project, its build, or how work is run MUST be recorded in `docs/decisions/` as `DEC-NNN`. *(review)*
- A decision with architectural effect MUST also have an ADR in `docs/adr/`, linked from the decision file. *(review)*
- Decision files MUST name the research that led to them, when there was research. *(review)*
- See [docs/decisions/README.md](../decisions/README.md) for the format and [CONTRACT.md](../agents/CONTRACT.md) for the process. *(review)*

## Content

- The README MUST describe how to build, test and run the project. Keep it current with `scripts/check.sh`. *(review)*
- Docs MUST NOT describe behaviour the code does not have. Update them in the same PR as the change. *(review)*
- Docs SHOULD link to the code or the planning item they describe, instead of copying it. *(review)*
