# Spec 120 — fifty more curated PWADs: integration

**Status:** Done — 2026-12-12. **Coordinator branch:** `verify/120-pwads`.

## Result

The catalog grows from 118 to **174** recipes: 56 downloadable mapsets from `/idgames` mirrors
already on the host allowlist. Three titles were dropped with evidence, two of the eleven
alternates were used, and Legacy of Rust is held back (below).

Eight Orca workers (Grok 4.7, effort high, at the owner's request; the first wave briefly
started on OpenCode and was stopped before any edit) each owned a disjoint set of recipes,
tests, research and report files. No runtime, schema, UI, engine, dependency or host change.

| Worker | Added | Dropped | Evidence |
| --- | --- | --- | --- |
| A | Hell Revealed, Requiem, Icarus: Alien Vanguard, Kama Sutra, Hell Revealed 2, Eternal Doom, 32in24-14 (alternate) | Revolution! | [research](../research/reference-120-a.md), [report](120-a.md) |
| B | 2002: A Doom Odyssey (1994–2002 classic, Ultimate Doom), Resurgence, Swift Death, Community Chest 2, Capybara, Whispers of Satan, Sepia | — | [research](../research/reference-120-b.md), [report](120-b.md) |
| C | Plutonia Revisited Community Project (Plutonia), 1x1, Community Chest 3, Unholy Realms, Congestion 1024, Jenesis, Epic 2 | — | [research](../research/reference-120-c.md), [report](120-c.md) |
| D | 180 Minutes Pour Vivre, Hardfest 2, Stardate 20X7, Community Chest 4, Reverie, Doom 404, Interception (alternate) | Deus Vult II | [research](../research/reference-120-d.md), [report](120-d.md) |
| E | Hadephobia, Simulacrum, Cydonia (Plutonia), Struggle: Antaresian Legacy, Hellbound, Machete, Base Ganymede: Complete (Ultimate Doom) | — | [research](../research/reference-120-e.md), [report](120-e.md) |
| F | Pagodia, Deus Vult, Bloodstain, Fractured Worlds, Piña Colada, Firefly, In the Doghouse | — | [research](../research/reference-120-f.md), [report](120-f.md) |
| G | Whitemare 2, Solar Struggle, 2022: A Doom Odyssey, Tetanus, Dance on the Water, Return to Hadron, Altars of Madness | — | [research](../research/reference-120-g.md), [report](120-g.md) |
| H | Ultimate Doom in Name Only, Italo-Doom, Demonfear, Tech Gone Bad (Romero's E1M8b), Phobos Mission Control (Romero's E1M4b), Neon Overdrive, Formless Mother, Legacy of Rust (player-supplied) | Master Levels for DOOM II | [research](../research/reference-120-h.md), [report](120-h.md) |

## Dropped titles

- **Revolution!** — `tvr.zip` uses ZIP implode, which DDL does not extract, and its readme
  says `TVR!.WAD` is incomplete until DeuSF merges it with `DOOM2.WAD`. **Confirmed.**
- **Deus Vult II** — the campaign order lives only in a ZDoom `MAPINFO` lump, with filler map
  slots. DSDA-Doom v0.30.1 reads that lump only in Hexen mode:
  [`dsda_HexenLoadMapInfo` returns when `!hexen`](https://github.com/kraflab/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo/hexen.c#L391-L399)
  (coordinator re-read the pinned source). **Confirmed.**
- **Master Levels for DOOM II** — the 1995 release is twenty separate PWADs, the KEX
  `masterlevels.wad` was not available to inspect, and there is no DSDA archive entry. The
  current single-import flow cannot express the first form without a schema change, and the
  second would claim an unseen file. **Confirmed** (research §9 in reference-120-h).

## Review

- **Confirmed:** every worker stayed in its owned files; the coordinator re-downloaded one
  archive per worker and matched size and SHA-256 (Unholy Realms, Reverie, Swift Death, Icarus,
  Base Ganymede, Pagodia, Return to Hadron, Phobos Mission Control).
- **Confirmed:** `combos/hr.zip` in the first spec table was a name collision (a sprite pack);
  Hell Revealed uses `themes/hr/hr.zip`, maps then `HRMUS.WAD`.
- **Confirmed:** `classics` for Hell Revealed, Requiem, Eternal Doom and Icarus cites Doomworld's
  2003 *Top 100 WADs of All Time* (arquivo.pt raw captures); the coordinator read the 1997 page.
- **Confirmed:** Legacy of Rust imports `id1.wad` only, at complevel `mbf21`, with DSDA archive
  demos recorded on DSDA-Doom v0.30.1 cl21 (`https://dsdarchive.com/wads/id1`). Its SHA-256 is
  unknown (no local copy), so imports carry the existing unknown-hash warning. ID24
  intermissions and animated skies do not appear in DSDA-Doom. MAP99 (test map) is excluded
  from progress.
- **Legacy of Rust held back (coordinator decision).** The recipe is ready on
  `vittau/pwads-120-h`, but none of the eight visible Discover tags fits a sixteen-map official
  expansion with evidence, so it would be unreachable
  (`every_embedded_mapset_is_reachable_from_a_requested_category` and the compact card-chip
  journey failed on it). Resolved by spec 122: the owner approved an Official Expansions
  category, and the recipe joined the catalog with `tags = ["official"]` in v0.0.24-official.
- **Screenshots (spec 121).** The first pass left 55 recipes on the painted fallback, so
  Discover's first category opened on four fallback cards and
  `headless::journeys::title_band_fades_from_panel` failed. Spec 121 added real in-game images
  for 39 more (Doomworld Cacowards and file pages via Wayback, author sites, Realm667, iddqd.ru,
  Bethesda's add-on page, and WikiTeam's DoomWiki dump on archive.org); with Cydonia, 40 of 56
  have screenshots. The 16 left (Eternal Doom, 2002: A Doom Odyssey, Pagodia, Capybara, Ultimate
  Doom in Name Only, Whispers of Satan, Hadephobia, Bloodstain, Doom 404, 2022: A Doom Odyssey,
  Simulacrum, In the Doghouse, 32in24-14, Altars of Madness, Machete, Piña Colada) have known
  images only in Wayback captures, which timed out from this machine all evening; the URLs are in
  reports 121-a to 121-d. Native 320×200 shots may be enlarged 3× nearest-neighbour (now in
  CONTRIBUTING.md). The Grok account hit its weekly limit mid-task; spec 121 continued on
  Claude Opus 5.5 high per the owner's global routing rules.

## Verification

- Every worker: focused `catalog_120_<x>` tests, `ddl-core` Clippy, rustfmt, offline and
  `--fetch` catalog lint for its recipes.
- Coordinator on `verify/120-pwads`: `cargo fmt --all --check`; `ddl catalog lint` (offline,
  all 175 recipes); `cargo clippy --workspace --all-targets -- -D warnings`; the ordinary test
  command from `docs/orchestration.md`. Results are recorded in `docs/status.md`.

## Needs Deck Validation

Gameplay, IWAD selection, complevel, music and progression for all 57 additions; in particular
Whispers of Satan's ZDoom-only secret maps, 2002: A Doom Odyssey's 80-byte binary `DEHACKED`
lump, Sepia's `MUSINFO`, 32in24-14's extra maps, and the Legacy of Rust import flow.
