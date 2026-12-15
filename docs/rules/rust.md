# Rust rules

Rust rules apply on top of [code.md](code.md) and [principles.md](principles.md).
Where a Rust rule and a core principle disagree, the principle wins.

## Toolchain and lints

- The toolchain is pinned by `rust-toolchain.toml`. Do not change the edition without an ADR. *(review)*
- Code MUST be formatted with `cargo fmt`. *(CI)*
- Clippy MUST pass with warnings denied. *(CI)*
- Every library crate MUST declare `#![forbid(unsafe_code)]` in `lib.rs`, unless an ADR permits `unsafe`. *(review)*
- `#[allow(...)]` MUST be scoped to the smallest item and carry a comment explaining why. *(review)*

## Ownership and data

- Functions SHOULD take `&str`, `&[T]` and `&Path`, not `&String`, `&Vec<T>` or `&PathBuf`. *(review)*
- Functions SHOULD take owned values only when they store or consume them. *(review)*
- `.clone()` MUST be justified when it is not obvious. Prefer borrowing. *(review)*
- Make invalid states unrepresentable: use enums for variants, and newtypes for IDs and units. *(review)*
- Structs and enums SHOULD derive `Debug`, and `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash` where it makes sense. *(review)*
- Public enums that may grow SHOULD be `#[non_exhaustive]`. *(review)*

## Control flow

- `match` on a crate's own enums MUST list every variant. A `_` arm MUST NOT hide new variants. *(review)*
- Use `let ... else` and `?` for early returns. *(review)*
- Prefer iterators and their adapters over index loops. Use a plain `for` loop when it is clearer. *(review)*
- Use `Option` and `Result` combinators (`map`, `and_then`, `ok_or`) when they stay on one line. Otherwise use `match`. *(review)*

## Errors and panics

- Library code MUST NOT panic on bad input. It returns `Result` with an error type that says what failed. *(review)*
- Library errors SHOULD be enums. `Box<dyn Error>` MUST NOT be the error type of a library. *(review)*
- `unwrap()` and `expect()` MUST NOT appear in library code outside tests. *(review)*
- `expect()` MAY appear in `main.rs` and tests, with a message that names the broken invariant. *(review)*
- Functions that return a value the caller must not ignore SHOULD be marked `#[must_use]`. *(review)*

## Visibility and API

- Items MUST be private by default. Use `pub(crate)` before `pub`. *(review)*
- Public items MUST have a `///` doc comment that says what they do, what they return, and when they fail. *(review)*
- Modules that exist only for organisation SHOULD NOT re-export everything. Re-export the intended API from `lib.rs`. *(review)*

## Traits and generics

- Use traits for behaviour that varies, such as an I/O sink or a clock. Keep them small, with one purpose. *(review)*
- Prefer generic functions with trait bounds over trait objects. Use `dyn Trait` only where the set of types is open at runtime. *(review)*
- Trait implementations MUST NOT carry or mutate state. Exception: a `&mut self` method whose signature the trait fixes (`eframe::App`, `io::Read`, `io::Write`) is exempt, because the trait decides the signature. See principle 4. *(review)*

## Modules and tests

Each module is a directory with a `mod.rs`, a `tests/` subdirectory and the module's files:

```text
src/
├── lib.rs                  crate root: declares modules and the public API
├── main.rs                 binary entry point
├── parser/
│   ├── mod.rs              declares submodules and `#[cfg(test)] mod tests;`
│   ├── tokens.rs           one purpose: split input into tokens
│   ├── grammar.rs          one purpose: build a tree from tokens
│   └── tests/
│       ├── mod.rs          declares one test file per source file
│       ├── tokens.rs       unit tests for tokens.rs
│       └── grammar.rs      unit tests for grammar.rs
tests/                      crate-level integration tests (Cargo's directory)
```

- Module tests MUST live in the module's `tests/` directory and be pulled in with `#[cfg(test)] mod tests;`. *(review)*
- Inline `#[cfg(test)] mod tests { ... }` blocks in source files MUST NOT be used. *(review)*
- Each source file SHOULD have a matching test file. *(review)*
- Crate integration tests live in the crate's root `tests/` directory. *(review)*
- Every `.rs` file MUST NOT exceed 150 lines, including tests and comments. Split the file into a submodule when it does. *(script)*
- Modules and crates have no line limit. Add files to a module, or modules to a crate, as needed. *(review)*

## Standard crates

> **Deviation (DEC-017).** Pailune is one crate today. `cli` and `logging` are modules
> (`src/cli/`, `src/logging/`). Creating the three crates is a criterion of EPIC-001.

- Every project MUST contain three standard crates under `crates/`: `crates/cli/`, `crates/debugging/` and `crates/logging/`. Each is a workspace member, named `<project>-cli`, `<project>-debugging` and `<project>-logging`. *(review)*
- `cli` operates the whole application from the command line, for debugging and development.
- `logging` provides structured console and file logging, configurable per file, module, crate and application.
- `debugging` provides crash reports, invariants, timing, introspection and health checks, and does not change behaviour while off.

## Dependencies

- Dependencies MUST be added only when the standard library cannot do the job reasonably. *(review)*
- Each new dependency MUST be justified in the PR description. *(review)*
- Dependencies MUST be pinned in `Cargo.lock`, which is committed for binaries. *(review)*

## Naming

- Types and traits are `CamelCase`. Functions, modules and variables are `snake_case`. Constants are `SCREAMING_SNAKE_CASE`. *(review)*
- Conversions follow the std convention: `as_*` borrows cheaply, `to_*` allocates, `into_*` consumes. *(review)*
- Getters MUST NOT use a `get_` prefix. Name the field instead. *(review)*
