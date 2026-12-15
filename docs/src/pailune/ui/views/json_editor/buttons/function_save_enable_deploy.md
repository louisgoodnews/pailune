# `save_enable_deploy`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/buttons.rs:102`
- **Visibility:** private

## Purpose

Saves the draft when `can_save` is set, enables the mod if it is off, then queues `deploy`.

## Signature

```rust
fn save_enable_deploy(actions: &mut Vec<Action>, path: &Path, entry: &ModEntry, draft: &mut Draft, can_save: bool, deploy: DeployAction)
```
