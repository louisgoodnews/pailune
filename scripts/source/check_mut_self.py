#!/usr/bin/env python3
"""Stateful-method check for Rust code.

A method whose first parameter is `&mut self` MUST NOT exist outside tests (principle 4): behaviour
that changes a struct is a free function that takes the data and returns the new data. Files in a
directory named `tests` are skipped. The check reads the token stream from rust_tokens.py.

Exemption: a `&mut self` method inside `impl <Trait> for <Type>` is not reported, because the trait
fixes its signature (eframe::App, io::Write, io::Read). Inherent `impl <Type>` blocks stay strict,
and the receiver must be spelled `self`.

Known problems are listed in scripts/source/baseline_mut_self.txt; see known_problems.py.
Standard library only.
"""

from __future__ import annotations

import sys
from collections import Counter

from check_source import ROOT, rust_files
from known_problems import run
from rust_tokens import tokenize

BASELINE = ROOT / "scripts" / "source" / "baseline_mut_self.txt"


def value_at(tokens: list, j: int) -> str:
    """The value of the token at `j`, or "" past the end."""
    return tokens[j][1] if j < len(tokens) else ""


def skip_generics(tokens: list, j: int) -> int:
    """Index just past the `<...>` group that starts at `j`."""
    depth = 0
    while j < len(tokens):
        depth += (tokens[j][1] == "<") - (tokens[j][1] == ">")
        j += 1
        if depth == 0:
            break
    return j


def takes_mut_self(tokens: list, j: int) -> bool:
    """True when the parameter list that starts at `j` begins with `&mut self` or `&'a mut self`."""
    if value_at(tokens, j) != "&":
        return False
    j += 2 if j + 1 < len(tokens) and tokens[j + 1][0] == "life" else 1
    return value_at(tokens, j) == "mut" and value_at(tokens, j + 1) == "self"


ITEM_STARTS = ("", "}", ";", "{", "]", "unsafe", "default")


def impl_blocks(tokens: list) -> list:
    """(open, close, is_trait) for each item-level `impl` block: the token indexes of its braces and
    whether its header has `for` outside generics, which makes it `impl <Trait> for <Type>`."""
    blocks = []
    for i, (kind, value, _) in enumerate(tokens):
        if kind != "ident" or value != "impl" or (i > 0 and tokens[i - 1][1] not in ITEM_STARTS):
            continue
        j, depth, is_trait, in_where = i + 1, 0, False, False
        if value_at(tokens, j) == "<":
            j = skip_generics(tokens, j)
        while j < len(tokens) and tokens[j][1] not in ("{", ";"):
            v = tokens[j][1]
            if v == "where":
                in_where = True
            elif v in ("<", "(", "["):
                depth += 1
            elif v in (">", ")", "]"):
                depth -= 1
            elif v == "for" and depth == 0 and not in_where:
                is_trait = True
            j += 1
        if value_at(tokens, j) != "{":
            continue
        level, close = 0, j
        while close < len(tokens):
            level += (tokens[close][1] == "{") - (tokens[close][1] == "}")
            if level == 0:
                break
            close += 1
        blocks.append((j, close, is_trait))
    return blocks


def in_trait_impl(blocks: list, i: int) -> bool:
    """True when the innermost impl block that contains token `i` is a trait impl."""
    inside = [b for b in blocks if b[0] < i < b[1]]
    return bool(inside) and max(inside, key=lambda b: b[0])[2]


def method_names(tokens: list) -> list:
    """(name, line) for each `fn` whose first parameter is `&mut self`, except methods of trait impls."""
    found, blocks = [], impl_blocks(tokens)
    for i, (kind, value, line) in enumerate(tokens):
        if kind != "ident" or value != "fn" or i + 1 >= len(tokens) or tokens[i + 1][0] != "ident":
            continue
        j = i + 2
        if value_at(tokens, j) == "<":
            j = skip_generics(tokens, j)
        if value_at(tokens, j) == "(" and takes_mut_self(tokens, j + 1) and not in_trait_impl(blocks, i):
            found.append((tokens[i + 1][1], line))
    return found


def problems_in(path, text: str) -> list:
    """The stateful-method problems of one file, as "path:line: text" strings."""
    rel = path.relative_to(ROOT).as_posix()
    seen, problems = Counter(), []
    for name, line in method_names(tokenize(text)):
        seen[name] += 1
        label = name if seen[name] == 1 else f"{name}#{seen[name]}"
        problems.append(f"{rel}:{line}: method {label} takes &mut self")
    return problems


def main() -> int:
    files = [p for p in rust_files() if "tests" not in p.relative_to(ROOT).parts]
    problems = []
    for path in files:
        problems.extend(problems_in(path, path.read_text(encoding="utf-8")))
    return run(problems, BASELINE, "Stateful methods (&mut self)", "Stateful-method", len(files))


if __name__ == "__main__":
    sys.exit(main())
