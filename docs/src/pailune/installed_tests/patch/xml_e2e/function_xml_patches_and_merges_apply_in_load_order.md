# `xml_patches_and_merges_apply_in_load_order`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/installed_tests/patch/xml_e2e.rs:18`
- **Visibility:** `private`

## Purpose

Applies an XML texture merge and an HTML page patch, in load order, on top of a game file. It packs the result into the overlay, checks the lookup bytes, and reverts through Unlink.

## Notes

Test-only. It uses the bin's `mod_engine`, `jobs`, `db` and `overlay` modules, which is why it stays in the binary rather than `pailune-core`. It writes only to a temporary fixture directory.
