# 121 — Screenshots for the spec 120 mapsets

**Status:** Done — 2026-12-12. 39 of 55 recipes got screenshots; 16 stay on the fallback because their only known images need the Wayback Machine, which was unreachable (follow-up).  ·  **Depends on:** 120, 103 (precedent), 035, D-024
**Origin:** coordinator, 2026-12-12, during spec 120 integration. Fifty-five of the 56 new
recipes have no screenshot, so Discover would open its first category (Cacowards, oldest first)
on four painted-fallback cards; `headless::journeys::title_band_fades_from_panel` fails on
exactly that. D-024 (owner) makes a real screenshot the rule and painted art the exception.

## Goal

Give each spec 120 recipe one to three real, attributable in-game screenshots before the
batch reaches `main`, following CONTRIBUTING.md "Screenshots" and spec 103's rules.

## Requirements

- **R1 — Sources, in this order of preference.** The author's own release/site page or
  project repository; the mapset's Doomworld Cacowards entry (every winner and runner-up page
  carries screenshots; `docs/research/cacowards.md` links each year's page); the official
  Doomworld release thread or DoomWiki article; ModDB/itch.io pages by the authors. Doomworld
  and DoomWiki block automation: read them through raw archive captures
  (`https://arquivo.pt/wayback/<ts>id_/<url>`, `https://web.archive.org/web/<ts>id_/<url>`),
  and record both the page read and the exact image URL. No download aggregators, piracy or
  "free download" sites, AI-generated or upscaled images, title screens, logos, box art, or
  screenshots of a different mapset. Never run a game or capture the screen.
- **R2 — Files.** Per CONTRIBUTING.md: `scripts/lean-image.sh` output only (JPEG, 640×360 to
  1280×800, ≤ 192 KiB), `SOURCES.toml` with `file`, `source_url`, `source_page`, `credit`,
  `original_size`, `retrieved`, `permission` (quote any found; otherwise say none was found and
  cite D-024), and `[[screenshots]]` entries in the recipe before its first table.
- **R3 — Honest fallback.** A recipe with no attributable in-game image keeps the painted
  fallback; the report says which sources were tried.
- **R4 — Priority.** Within each list, work in the order given (oldest Cacowards entries
  first). `hell-revealed-2` (worker A), `deus-vult` (B), `community-chest-2` (C) and
  `kama-sutra` (D) open the Cacowards category; do them first.

## Assignment

| Worker | Recipes |
| --- | --- |
| A | `hell-revealed-2`, `congestion-1024`, `plutonia-revisited-community-project`, `community-chest-4`, `unholy-realms`, `return-to-hadron`, `stardate-20x7`, `fractured-worlds`, `solar-struggle`, `sepia`, `hardfest-2`, `firefly`, `eternal-doom`, `2002-a-doom-odyssey` |
| B | `deus-vult`, `community-chest-3`, `reverie`, `interception`, `whitemare-2`, `swift-death`, `struggle-antaresian-legacy`, `pagodia`, `capybara`, `ultimate-doom-in-name-only`, `tetanus`, `neon-overdrive`, `hell-revealed`, `italo-doom` |
| C | `community-chest-2`, `whispers-of-satan`, `jenesis`, `hadephobia`, `resurgence`, `bloodstain`, `doom-404`, `dance-on-the-water`, `2022-a-doom-odyssey`, `1x1`, `simulacrum`, `in-the-doghouse`, `requiem`, `phobos-mission-control` |
| D | `kama-sutra`, `epic-2`, `base-ganymede-complete`, `hellbound`, `32in24-14`, `tech-gone-bad`, `180-minutes-pour-vivre`, `altars-of-madness`, `machete`, `pina-colada`, `formless-mother`, `icarus-alien-vanguard`, `demonfear` |

Each worker owns only `crates/ddl/ui/assets/screenshots/<id>/` and the `[[screenshots]]`
block of `catalog/<id>.toml` for its ids, plus `docs/reports/121-<x>.md`.

## Acceptance criteria

- [x] **A1** (R1–R2) — `ddl catalog lint` passes offline; each added image has complete provenance.
- [x] **A2** (R4) — `headless::journeys::title_band_fades_from_panel` passes on the merged branch.
- [x] **A3** (R3) — each report lists recipes left on the fallback and the sources tried.

## Out of scope

Recipe changes other than `[[screenshots]]`, UI or code changes, new hosts.
