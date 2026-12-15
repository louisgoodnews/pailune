# DEC-020: Allow Nexus endorse and track only under conditions

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** project owner
- **Research:** [docs/research/owner-decisions-2026-12-15.md](../research/owner-decisions-2026-12-15.md) (recommendation adopted)
- **Items affected:** STORY-033, BUG-021, EPIC-021
- **ADR:** none

## Question

Should Pailune offer endorse and track actions on Nexus?

## Options

1. Yes, unconditionally. 2. Yes, under conditions. 3. No.

## Decision

Option 2. Allowed when all of these hold: (1) registration under the API acceptable use policy is complete (BUG-021), and no personal key is in the public build; (2) each write needs an explicit click, with no batch and no background call; (3) each write goes through `limits::allow`; (4) the UI states that endorse and track act on the user's account; (5) BUG-021's summary is corrected.

## Rationale

Endorsing changes an account, and an action already sent to Nexus cannot be undone by Pailune's undo (DEC-007). The conditions keep each write a user decision, in line with DEC-008.

## Consequences

STORY-033 waits for BUG-021. The feature can be removed later; sent actions cannot.
