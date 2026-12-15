# `apply_notice`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/reduce/notices.rs:6`
- **Visibility:** `pub(crate)`

## Purpose

Applies one notification intent (toggle the center, dismiss a toast, clear all) to the notification state and returns the new state. It is a free function so the dispatcher can move the state out and back without a `&mut self` method.

## Signature

```rust
pub(crate) fn apply_notice(mut notes: Notifications, action: NoticeAction) -> Notifications
```

## Returns

The updated `Notifications`. Only `open`, `items` change; `next` and the ids are untouched.

## Notes

Called from `dispatch` in `src/ui/actions/mod.rs` as `self.notices = apply_notice(std::mem::take(&mut self.notices), action)`.Operates on `Notifications` from `src/ui/notify.rs`.
