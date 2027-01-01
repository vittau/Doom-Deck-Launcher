# 127 — Website: the cathedral journey

**Status:** Implemented, owner-approved 2027-01-01 · **Depends on:** 083, 126
**Origin:** owner, 2027-01-01: make the site more interesting, beautiful and dynamic (scroll
animation, moving details), tastefully and without excess; show DDL on a real Steam Deck render;
have GPT-6.3 Astra (high) judge visual quality, usability, readability, SEO and indexability, and
iterate twice.

## Concept

The visitor walks into the Ember Cathedral. The existing vector scene is split into depths, the
Deck rests in the nave, and it stays at hand while the tour changes what is on its screen.

## Requirements

- **R1 — Scene.** The hero and the closing section use the project's own cathedral art
  (`docs/design/logo/scene.py`), split by `scripts/flatpak/generate-site-scene.py` into apse, near
  arch, rose window and flames. Scrolling brings the near arch closer than the apse.
- **R2 — Deck.** The console is Valve's press render with only its lit panel cut out by
  `scripts/flatpak/cut-deck.py`. The black bezel keeps its original pixels, and scene light never
  tints it. A dark gradient separates the console from the stonework. The render is credited on
  the page and in the asset credits.
- **R3 — Tour.** On wide windows the Deck stays pinned while five steps pass; its screen and the
  highlighted button follow the current step. Steps not in focus stay readable (at least 4.5:1).
- **R4 — Details.** Flames, embers, the slow rose window, the header compass and the fuse on the
  install steps. No sound, video, scroll hijacking or moving text.
- **R5 — Content does not depend on motion.** Without JavaScript, without scroll-driven animation
  support or with reduced motion, every word, screenshot and link is present and readable, each
  step shows its own screenshot and nothing moves.
- **R6 — Search.** Title, canonical URLs, structured data, section ids, guides and FAQ answers stay in the
  HTML source. No text is added or removed by script.
- **R7 — Cost.** No library, third-party request or new analytics event (D-040). Images are WebP/SVG
  with fixed dimensions, sized per viewport; layout shift stays near zero.
- **R8 — Hero order.** Download, its note, the setup steps, the release line, then Donate.
- **R9 — Current launcher images.** The shared screenshots come from the current interface through
  `scripts/readme-screenshots.py`, with real catalog entries, mapsets that have their own art and
  disclosed sample state. Asset credits name every mapset whose card or cover is shown in full.

## Acceptance

Offline site tests cover R5–R8 structure. Headless renders at 1440, 1280×800, 1920, 820 and 390
pixels, with reduced motion and with JavaScript off, show no overflow or overlap. Two judge rounds are
recorded in `docs/reports/127-site-cathedral-journey.md`. Publication waits for the owner.
