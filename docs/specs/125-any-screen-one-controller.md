# 125 — Any screen size, one controller

**Status:** Implemented, needs Deck validation · **Depends on:** 008, 029, 102, 111
**Origin:** owner, 2026-12-22: Deck docked to a 1920×1080 TV with a PS4 DualShock. Tabs and
cards were skipped and B did not go back.

## Facts

- **Confirmed (DDL source, 0.0.25).** L1/R1 and B never auto-repeat, so one press moving two tabs
  needs two press events. `Mapper` treated every evdev pad independently, and on a root screen B
  opens the quit dialog and B again closes it (D-032): a doubled B looks like B doing nothing.
- **Confirmed (upstream).** Steam Input creates a virtual pad (`28de:11ff`) per physical
  controller and tells SDL and Proton to ignore the physical one
  ([SDL #10073](https://github.com/libsdl-org/SDL/issues/10073)). SDL reads that list from
  `SDL_GAMECONTROLLER_IGNORE_DEVICES[_EXCEPT]`
  ([SDL 2.30.9](https://github.com/libsdl-org/SDL/blob/release-2.30.9/src/joystick/SDL_gamecontroller.c#L2097-L2143)).
  gilrs 0.11.2 does not read it. Non-SDL readers see a press twice
  ([steam-for-linux #10175](https://github.com/ValveSoftware/steam-for-linux/issues/10175)).
- **Confirmed (gilrs-core 0.6.8).** Linux events are drained one device at a time, so after a slow
  frame a whole press on one pad can precede its copy; the kernel timestamp still pairs them.
- **Confirmed (DDL source, 0.0.25).** Focus-follow, the sheet and the file picker used the
  window's *physical* height as if it were the 800 px design height. At 1080p the viewport was
  thought to be 280 px taller than it is, so focused List rows could sit off screen.
- **Needs Deck Validation.** That the owner's DualShock was exposed twice in that session.

## Requirements

- **R1 — One controller at a time.** Overlapping input from several pads acts once. The pad that
  starts a gesture owns input until it is neutral; input another pad starts meanwhile, or within
  60 ms of its end by event time, is ignored until that pad is neutral. Repeat and right-stick
  scroll come from the owner only. A different controller works normally afterwards.
- **R2 — Honour SDL's ignore list.** While a Steam virtual pad is connected, pads SDL is told to
  ignore are ignored too. With no virtual pad they stay usable. This only selects which device is
  read: no Steam layout, file or API is touched.
- **R3 — Layout never depends on pixels.** Scrolling, sheets and the picker use the design height.
  Focus and scroll offsets are identical at any window size and aspect ratio.
- **R4 — Centred.** The design is centred on any aspect ratio; the wall and the dialog dimming
  cover the whole window. 1280×800 output is unchanged.

## Acceptance

Mapper tests cover mirrored buttons, holds, batches in either order, hand-over and unplugging;
ignore-list tests cover both SDL variables. A headless test compares Discover focus and
scroll offsets, in Cards and List, at 1280×800, 1280×720, 1920×1080, 2560×1080, 1280×1024 and 3840×2160.
Deck: check TV1–TV3 in `docs/deck-testing.md`.
