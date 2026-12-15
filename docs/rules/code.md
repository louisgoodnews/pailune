# General code rules

These rules apply to all source code, in any language. The language-specific rules are in
[rust.md](rust.md). The [core principles](principles.md) take precedence over these.

## Clarity

- Names MUST say what a thing is or does. Avoid abbreviations except widely known ones (`id`, `url`, `ctx` in short scopes). *(review)*
- A function name SHOULD be a verb phrase (`parse_header`). A type or data name SHOULD be a noun (`Header`). *(review)*
- Code MUST be written for the reader first. Prefer the obvious version over the clever one. *(review)*
- Comments MUST explain why, not what. If a comment restates the code, delete it. *(review)*
- Commented-out code MUST NOT be committed. Git keeps the history. *(review)*

## Correctness

- Errors MUST NOT be silently ignored. Handle them, return them, or document why they are safe to drop. *(review)*
- Input from outside the program (files, network, arguments, environment) MUST be validated where it enters. *(review)*
- Inputs that cannot happen MUST be made unrepresentable in the types, not checked at runtime everywhere. *(review)*
- Magic numbers and strings MUST be named constants, unless they are self-explanatory in place. *(review)*
- Code MUST NOT depend on undefined behaviour, uninitialised memory or implementation accidents. *(review)*

## Simplicity

- Write the simplest code that solves the problem now. Do not build for hypothetical needs. *(review)*
- Dead code MUST be removed, not kept behind a flag or a `_` prefix. *(review)*
- A function SHOULD do one thing at a time and fit on one screen (about 30 lines). Split it when it does not. *(review)*
- Boolean parameters SHOULD be replaced by an enum when a call site would read as `true` or `false` alone. *(review)*

## Efficiency

- Measure before optimising. A performance change MUST come with a benchmark or a profile that justifies it. *(review)*
- Avoid needless allocation and copying. Borrow where ownership is not needed. *(review)*
- Choose the data structure for the access pattern. A linear scan over a small vector beats a map that is built and dropped. *(review)*
- Avoid work in hot loops that can be hoisted out of them. *(review)*
- Efficiency MUST NOT cost clarity without a measured reason. *(review)*

## Consistency

- Formatting MUST be done by the project formatter, not by hand. *(CI)*
- Files MUST end with a newline and use LF line endings. *(review)*
- A new file SHOULD follow the structure of the files around it. *(review)*
