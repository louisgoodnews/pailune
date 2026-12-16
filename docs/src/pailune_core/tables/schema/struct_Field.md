# `Field`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/schema.rs:28`
- **Visibility:** `pub`

## Purpose

One field of a record payload. The key and the name come before the first field.

## Parameters or fields

- `name`: the field name.
- `shape`: how the field is sized, such as `fixed:N`, `str`, `loc`, `list:N`, `list:str`, `list:struct` or `struct`.
- `meaning`: what the bytes mean, such as `bool`, `int`, `float`, `ref`, `hash`, `vec3` or `raw`.
- `offset`: `proven` or `inferred`, how sure the field's position is.
- `name_certain`: whether the field name is certain.
- `subfields`: the subfields of a struct or list of structs.

## Notes

`editable()` says whether mods may change this field by name: a proven fixed field with a certain name, any list the layout places, or a struct.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
