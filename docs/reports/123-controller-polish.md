# 123 — Controller readability and readiness

## Changes

- Discover and Library now share catalog status and compact row rendering. Green
  means the active profile passes direct-play checks. Text also identifies a missing
  base game or setup requirement. Installation, profile counts and catalog notices
  use the secondary line. Blocked installed mapsets show the Play setup action.
- Muted inactive card frames and a gap above the focused Library row separate
  the heading from the ring. The footer drops Start when B already says Quit.
  Both bindings remain available.
- Long descriptions expand with Y using the actual wrapped text height. The
  right-stick hint appears for scrollable details. Expanding from Edit returns
  focus to the first action so the ring stays visible as Edit moves down.
- Numbered first-run headings and aligned buttons preserve both setup paths.
  Updated the Steam Deck guide. No new dependencies.

## Verification

Targeted headless tests covered first run, card padding, catalog changes, direct
play and blocked setup, Library focus, compact navigation, Discover catalog
layouts and long detail text. The translation resource lint passed. Reviewed
1280×800 software renders for both layouts, setup and collapsed/expanded details.
Formatting and Clippy for ddl passed. Only the detail case needed a second run after adjusting focus from Edit.

## Remaining validation

**Needs Deck Validation** — handheld readability, Y and right-stick feel. No
open implementation questions. The full workspace suite was outside this
targeted pass.
