# Report 125 — Any screen size, one controller

Spec: [125](../specs/125-any-screen-one-controller.md).

## What changed

- `input.rs`: `Mapper` merges all pads into one controller. The pad that starts a gesture owns
  input until neutral; an overlapping or trailing copy (60 ms, by kernel event time) is ignored.
  Pads on SDL's ignore list are skipped while a Steam virtual pad is connected. Startup logs
  every controller found, with vendor, product and whether it is replaced.
- `runtime.rs`, `local_ui.rs`, `shell.rs`: scrolling, sheets and the picker use the design height
  instead of the window's physical height.
- `app-window.slint`: the design sits on a centred 1280×800 canvas; the wall and the dialog
  dimming cover the whole window. The window size is no longer pinned to 1280×800.

No new dependencies.

## Verification

- New mapper, ignore-list and resolution tests; `display.rs` expects the centred layout.
- With the old height calculation put back, the resolution test fails: at 1920×1080 a focused
  List row is not visible. Discover Cards passed at that size, so the skipped cards the owner saw
  there are attributed to doubled input.
- Renders at 1920×1080 and 2560×1080 inspected (`target/headless/navigation_is_identical_…/`).

## Independent review (Claude Opus 5.6, high)

Fixed: a held button with no DDL action (such as the DualShock's digital trigger bit) locked out
every other pad; events gilrs rebuilds with a zero timestamp could still double; `--windowed`
could shrink and crop the design; the first press after a game was swallowed on an idle pad (older
than this change). Its 80,000 random mirrored sequences produced no doubled button.

Not changed: a pad with a *used* button or stick held still owns input until released. The
reviewer's takeover rule lost more presses after slow frames, so it was not rushed in. gilrs may
delay one of two hotplug events that land in the same poll (plausible, from source).

## Open

- Doubled input is inferred from the code, upstream reports and symptoms; it was not reproduced on
  hardware. TV1–TV3 in `docs/deck-testing.md` cover it. The 60 ms window is a proposed value.
- SDL's `@file` list form is not supported; the merging rule still applies.
- Two people cannot navigate with two controllers at the same instant, by design.
- In List, Right jumps to the category strip. This predates the change and was left alone.
- Coordinator: add status and journal entries, and note in D-018 that gilrs needs this merging.
