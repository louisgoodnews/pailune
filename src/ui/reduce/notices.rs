//! Notification intents as a reducer: the center state in, the new state out.

use crate::ui::notify::{NoticeAction, Notifications};

/// Applies one notification intent to the notification center state.
pub(crate) fn apply_notice(mut notes: Notifications, action: NoticeAction) -> Notifications {
    match action {
        NoticeAction::ToggleCenter => {
            notes.open = !notes.open;
            if notes.open {
                notes.items.iter_mut().for_each(|n| n.read = true);
            }
        }
        NoticeAction::Dismiss(id) => notes
            .items
            .iter_mut()
            .filter(|n| n.id == id)
            .for_each(|n| n.dismissed = true),
        NoticeAction::Clear => notes.items.clear(),
    }
    notes
}
