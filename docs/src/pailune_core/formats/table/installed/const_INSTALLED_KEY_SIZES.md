# `INSTALLED_KEY_SIZES`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/installed.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Key sizes tried when reading the installed index form.

## Parameters or fields

Values: `1`, `2`, `4`, `8`, `12` bytes.

## Notes

Key size varies between tables. Only one `(count width, key size)` pair may validate against a body; more than one makes the header ambiguous and it is refused.
