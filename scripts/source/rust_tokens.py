#!/usr/bin/env python3
"""Rust tokenizer for the source checks. Standard library only.

tokenize() returns (kind, value, line) tuples. Kinds are "ident", "life" (a lifetime such as 'a),
"lit" (a string, char or number, with its quotes) and "punct". Whitespace and comments, including
nested block comments, are dropped. No Rust parser is in the standard library, and the checks need
only brackets, keywords and closure bars, so a token stream is enough.
"""

from __future__ import annotations

import re

IDENT = re.compile(r"[A-Za-z_]\w*")
NUMBER = re.compile(r"\d\w*")
LIFETIME = re.compile(r"'[A-Za-z_]\w*(?!')")
CHAR = re.compile(r"'(?:\\.[^'\n]*|[^'\\\n])'")
RAW_STRING = re.compile(r'b?r(#*)"')
TWO_CHAR = ("->", "=>", "::", "||", "&&", "..")


def _skip_block_comment(text: str, pos: int) -> int:
    """Return the index just past the block comment that starts at `pos`."""
    depth = 0
    while pos < len(text):
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
            if depth == 0:
                return pos
        else:
            pos += 1
    return pos


def _skip_string(text: str, pos: int) -> int:
    """Return the index just past the string whose body starts at `pos`."""
    while pos < len(text) and text[pos] != '"':
        pos += 2 if text[pos] == "\\" else 1
    return pos + 1


def _skip_raw_string(text: str, pos: int, hashes: str) -> int:
    """Return the index just past the raw string whose body starts at `pos`."""
    end = text.find('"' + hashes, pos)
    return len(text) if end < 0 else end + 1 + len(hashes)


def _token_at(text: str, pos: int) -> tuple:
    """Return (kind, end) for the token that starts at `pos`."""
    raw = RAW_STRING.match(text, pos)
    if raw:
        return "lit", _skip_raw_string(text, raw.end(), raw.group(1))
    if text[pos] == '"':
        return "lit", _skip_string(text, pos + 1)
    if text[pos] == "'":
        for pattern, kind in ((CHAR, "lit"), (LIFETIME, "life")):
            match = pattern.match(text, pos)
            if match:
                return kind, match.end()
        return "punct", pos + 1
    for pattern, kind in ((IDENT, "ident"), (NUMBER, "lit")):
        match = pattern.match(text, pos)
        if match:
            return kind, match.end()
    return "punct", pos + (2 if text[pos:pos + 2] in TWO_CHAR else 1)


def tokenize(text: str) -> list:
    """Return the tokens of `text` as (kind, value, line) tuples."""
    tokens = []
    pos, line = 0, 1
    while pos < len(text):
        start = pos
        if text[pos].isspace():
            pos += 1
        elif text.startswith("//", pos):
            end = text.find("\n", pos)
            pos = len(text) if end < 0 else end
        elif text.startswith("/*", pos):
            pos = _skip_block_comment(text, pos)
        else:
            kind, pos = _token_at(text, pos)
            tokens.append((kind, text[start:pos], line))
        line += text.count("\n", start, pos)
    return tokens
