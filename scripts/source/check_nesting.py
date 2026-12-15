#!/usr/bin/env python3
"""Nesting check for Rust code.

A function body MUST NOT nest control blocks deeper than MAX_DEPTH. Control blocks are the bodies
of `if`, `match`, `for`, `while`, `loop` and `unsafe`, and closures with a block body. Depth is
counted per function: a `fn` item nested in a body starts its own count. The check reads the token
stream from rust_tokens.py, never the indentation.

Known problems are listed in scripts/source/baseline_nesting.txt; see known_problems.py.
Standard library only.
"""

from __future__ import annotations

import sys
from collections import Counter

from check_source import ROOT, rust_files
from known_problems import run
from rust_tokens import tokenize

MAX_DEPTH = 2
BASELINE = ROOT / "scripts" / "source" / "baseline_nesting.txt"
CONTROL_WORDS = {"if", "match", "while", "loop"}
BEFORE_CLOSURE = {"(", ",", "=", ";", "{", "}", "=>", "[", ":", "move", "return"}


def find_after(tokens: list, start: int, wanted: tuple, limit: int = 40):
    """Index of the first token at or after `start` whose value is in `wanted`, or None."""
    for j in range(start, min(start + limit, len(tokens))):
        if tokens[j][1] in wanted:
            return j
    return None


def closure_bodies(tokens: list) -> set:
    """Indices of the `{` tokens that open the block body of a closure."""
    found = set()
    for i, (kind, value, _) in enumerate(tokens):
        if kind != "punct" or value not in ("|", "||") or (i and tokens[i - 1][1] not in BEFORE_CLOSURE):
            continue
        end = i + 1
        if value == "|":
            bar = find_after(tokens, i + 1, ("|",))
            if bar is None:
                continue
            end = bar + 1
        if end < len(tokens) and tokens[end][1] == "->":
            end = find_after(tokens, end, ("{", ";"))
        if end is not None and end < len(tokens) and tokens[end][1] == "{":
            found.add(end)
    return found


def is_control(word: str, nxt: tuple, in_impl: bool) -> bool:
    """True when the keyword `word` starts a control block, whose body is the next `{`."""
    if word == "for":
        return not in_impl and nxt[1] != "<"
    if word == "unsafe":
        return nxt[1] == "{"
    return word in CONTROL_WORDS


def innermost_fn(frames: list):
    """The nearest open function frame, or None outside any function."""
    for frame in reversed(frames):
        if frame["kind"] == "fn":
            return frame
    return None


def open_block(frames: list, pending: list, nest: int, is_closure: bool, line: int) -> None:
    """Push the frame for a `{`: a closure body, a pending header, or a plain block."""
    if is_closure:
        frame = {"kind": "ctl", "name": None, "line": line}
    elif pending and pending[-1][1] == nest:
        kind, _, name, start = pending.pop()
        frame = {"kind": kind, "name": name, "line": start}
    else:
        frame = {"kind": "other", "name": None, "line": line}
    frame.update(depth=0, deepest=0)
    fn = innermost_fn(frames)
    if frame["kind"] == "ctl" and fn:
        fn["depth"] += 1
        fn["deepest"] = max(fn["deepest"], fn["depth"])
    frames.append(frame)


def close_block(frames: list, results: list) -> None:
    """Pop the innermost frame; a finished function is recorded in `results`."""
    if not frames:
        return
    frame = frames.pop()
    fn = innermost_fn(frames)
    if frame["kind"] == "ctl" and fn:
        fn["depth"] -= 1
    if frame["kind"] == "fn":
        results.append((frame["name"], frame["line"], frame["deepest"]))


def function_depths(tokens: list) -> list:
    """(name, line, deepest) for each function body; deepest counts nested control blocks."""
    closures, frames, results, pending = closure_bodies(tokens), [], [], []
    nest, in_impl = 0, False
    for i, (kind, value, line) in enumerate(tokens):
        nxt = tokens[i + 1] if i + 1 < len(tokens) else ("", "", 0)
        if kind == "ident":
            if value == "impl":
                in_impl = True
            elif value == "fn" and nxt[0] == "ident":
                pending.append(("fn", nest, nxt[1], line))
            elif is_control(value, nxt, in_impl):
                pending.append(("ctl", nest, None, line))
        elif kind == "punct":
            if value in ("(", "["):
                nest += 1
            elif value in (")", "]"):
                nest -= 1
            elif value == "{":
                in_impl = False
                open_block(frames, pending, nest, i in closures, line)
            elif value == "}":
                close_block(frames, results)
            elif value == ";":
                in_impl = False
                pending = [p for p in pending if p[1] < nest]
    return results


def problems_in(path, text: str) -> list:
    """The nesting problems of one file, as "path:line: text" strings."""
    rel = path.relative_to(ROOT).as_posix()
    seen, problems = Counter(), []
    for name, line, deepest in function_depths(tokenize(text)):
        if deepest > MAX_DEPTH:
            seen[name] += 1
            label = name if seen[name] == 1 else f"{name}#{seen[name]}"
            problems.append(f"{rel}:{line}: function {label} nests control blocks deeper than {MAX_DEPTH}")
    return problems


def main() -> int:
    files = list(rust_files())
    problems = [p for path in files for p in problems_in(path, path.read_text(encoding="utf-8"))]
    return run(problems, BASELINE, "Nesting depth", "Nesting", len(files))


if __name__ == "__main__":
    sys.exit(main())
