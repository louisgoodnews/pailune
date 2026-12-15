# DEC-007: Undo instead of confirmations

- **Status:** accepted
- **Formerly:** D-07 in `docs/decisions.md` (same number; code and docs may still cite D-07)

**Decision.** Deleting a mod moves it to a trash with Undo; dialogs only for rare, irreversible
actions, with buttons naming the action.
**Why.** Confirmations habituate and stop protecting (Anderson et al., 2015); undo protects
without interrupting (Raskin, 2000). See [ux-principles.md](ux-principles.md) R-04, R-05.
