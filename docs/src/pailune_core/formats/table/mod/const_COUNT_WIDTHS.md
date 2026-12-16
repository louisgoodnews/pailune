# `COUNT_WIDTHS`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:21`
- **Visibility:** private

## Purpose

Count widths, in bytes, tried when reading an index header.

## Parameters or fields

Values: `2`, `4`, `1` (u16, u32, u8), tried in that order.

## Notes

The order matters only when several widths fit a header; the installed form accepts a header only when exactly one width and key size validate (see `installed::parse_installed`).
