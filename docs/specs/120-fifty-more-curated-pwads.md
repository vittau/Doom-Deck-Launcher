# 120 — Fifty more curated PWADs

**Status:** Done — 2026-12-12. 56 recipes added (catalog 174); Revolution!, Deus Vult II and Master Levels dropped; Legacy of Rust held back (no fitting visible tag). See docs/reports/120-catalog-integration.md.  ·  **Depends on:** 087 (recipe batch conventions)
**Origin:** owner, 2026-12-12: "Eu gostaria de mais uns 50 WADs no catálogo", approving the
coordinator's recommendation to rank Cacowards entries and pre-2004 classics by their
DSDA demo archive activity.

## Goal

Grow the curated catalog from 118 to about 168 recipes with well-known, DSDA-Doom-compatible
mapsets: established classics, Cacowards winners and runners-up, and two of Romero's free
2016 maps. Two official expansions the player already owns (Legacy of Rust and Master Levels)
are added on a best-effort basis through the existing player-supplied flow.

## Selection method (Confirmed, coordinator, 2026-12-12)

- Pool: `docs/research/cacowards.md` entries whose verdict is *Playable* or *Unknown* and that
  have a verified `/idgames` path, plus the most-demoed `dsdarchive.com/wads` entries outside
  the catalog and the Cacowards (the pre-2004 classics).
- Rank: demo count on `https://dsdarchive.com/wads` (5,272 WADs, list read 2026-12-12 at
  one request per ~1.5 s). A DSDA demo shows both that players actually play the WAD and that
  it runs in DSDA-Doom at the complevel recorded with the demo.
- Curation: map sets (episodes or larger), a mix of eras and base games. Excluded: speedmap
  and deathmatch collections, ZDoom/GZDoom/Eternity releases, and anything already in the catalog.
- The demo count is a priority signal only. **It is not compatibility evidence for a recipe**;
  each worker establishes IWAD, complevel and composition from the release bytes and text.

## Requirements

- **R1 — Assigned titles.** Each worker adds one recipe per title in its row of the table
  below, with the given recipe id, from the named `/idgames` archive (the canonical
  `levels/…` path; verify it and list 2–3 byte-identical mirrors already in
  `catalog/hosts.toml`). Do not duplicate or change existing recipes.
- **R2 — Spec 087 R2–R6 apply unchanged:** inspected bytes and SHA-256 for package and members,
  correct base game (Plutonia/TNT/Ultimate Doom where the release says so; DSDA's `iwad`
  column is a hint, not evidence), author-supported complevel, mandatory map/music/DEH order,
  kept credits and permission text, honest tags from `catalog/tags.toml` only (cite the
  Cacowards year and role; `classics` needs ≥5 years and cited recognition), Needs Deck
  Validation limitations, best-effort screenshots under D-024, focused offline tests, offline
  and real-fetch lint, a research file and a report.
- **R3 — Compatibility gate.** Include a title only when its text or contents establish a
  DSDA-Doom family (vanilla, limit-removing, Boom, MBF, MBF21, UMAPINFO). A matching DSDA
  archive demo (engine and complevel shown on `https://dsdarchive.com/wads/<file>`) is
  acceptable supporting evidence and should be cited when present. If a title needs another
  port (ZDoom features, MAPINFO-only progression, DECORATE as a requirement), has no archive on
  allowlisted hosts, uses an archive format DDL cannot extract, or forbids redistribution
  through a launcher, **drop it**: record the reason in the research file and report, and tell
  the coordinator (`ask`) so it can assign an alternate. Never broaden the host allowlist.
- **R4 — Official expansions (worker H, best effort).** `legacy-of-rust` (id Software and
  Nightdive Studios, 2024; `id1.wad` from the player's own *DOOM + DOOM II* installation) and
  `master-levels` (*Master Levels for DOOM II*) use the existing player-supplied component
  flow exactly as `catalog/no-rest-for-the-living.toml` does: no download, no bundled bytes,
  known hashes only from inspected primary evidence. Legacy of Rust has DSDA archive demos
  recorded with DSDA-Doom v0.30.1 at complevel 21 (`https://dsdarchive.com/wads/id1`);
  establish from DSDA-Doom source/release notes which files and engine version it needs
  (e.g. ID24 resources). If the current recipe schema or import flow cannot express either
  expansion without code changes, do not change code: write the findings in the research
  file and stop for that item.
- **R5 — Isolation.** Each worker owns only the files in its row; no runtime, UI, schema,
  engine or dependency changes. The coordinator owns recipe-count/registration fixes, this
  spec, `docs/status.md` and `docs/journal.yml`.

## Assignment

Wave 1 (A–D) runs first; wave 2 (E–H) starts as wave-1 workers finish (at most four workers
at once). Paths are relative to `https://www.gamers.org/pub/idgames/`.

| Worker | Recipe id | Title | `/idgames` archive |
| --- | --- | --- | --- |
| A | `hell-revealed` | Hell Revealed | `themes/hr/hr.zip` |
| A | `requiem` | Requiem | `levels/doom2/megawads/requiem.zip` |
| A | `icarus-alien-vanguard` | Icarus: Alien Vanguard | `themes/TeamTNT/icarus/icarus.zip` |
| A | `kama-sutra` | Kama Sutra | `levels/doom2/megawads/ksutra.zip` |
| A | `hell-revealed-2` | Hell Revealed 2 | `themes/hr/hr2final.zip` |
| A | `eternal-doom` | Eternal Doom | `themes/TeamTNT/eternal/eternal.zip` |
| A | `revolution` | Revolution! | `levels/doom2/megawads/tvr.zip` |
| B | `2002-a-doom-odyssey` | 2002: A Doom Odyssey | `levels/doom/Ports/megawads/2002ado.zip` |
| B | `resurgence` | Resurgence | `levels/doom2/Ports/megawads/resurge.zip` |
| B | `swift-death` | Swift Death | `levels/doom2/Ports/megawads/swideath.zip` |
| B | `community-chest-2` | Community Chest 2 | `levels/doom2/Ports/megawads/cchest2.zip` |
| B | `capybara` | Capybara | `levels/doom2/Ports/megawads/capybara.zip` |
| B | `whispers-of-satan` | Whispers of Satan | `levels/doom2/Ports/megawads/wos.zip` |
| B | `sepia` | Sepia | `levels/doom2/Ports/megawads/sepia.zip` |
| C | `plutonia-revisited-community-project` | Plutonia Revisited Community Project | `levels/doom2/Ports/megawads/prcp.zip` |
| C | `1x1` | 1x1 | `levels/doom2/Ports/megawads/1x1.zip` |
| C | `community-chest-3` | Community Chest 3 | `levels/doom2/Ports/megawads/cchest3.zip` |
| C | `unholy-realms` | Unholy Realms | `levels/doom2/megawads/ur.zip` |
| C | `congestion-1024` | Congestion 1024 | `levels/doom2/Ports/megawads/1024.zip` |
| C | `jenesis` | Jenesis | `levels/doom2/Ports/megawads/jenesis.zip` |
| C | `epic-2` | Epic 2 | `levels/doom2/megawads/epic2.zip` |
| D | `180-minutes-pour-vivre` | 180 Minutes Pour Vivre | `levels/doom2/Ports/megawads/180mpv.zip` |
| D | `hardfest-2` | Hardfest 2 | `levels/doom2/Ports/megawads/hardfest2.zip` |
| D | `deus-vult-ii` | Deus Vult II | `levels/doom2/Ports/d-f/dvii-1i.zip` |
| D | `stardate-20x7` | Stardate 20X7 | `levels/doom2/Ports/s-u/sd20x7.zip` |
| D | `community-chest-4` | Community Chest 4 | `levels/doom2/Ports/megawads/cchest4.zip` |
| D | `reverie` | Reverie | `levels/doom2/megawads/reverie.zip` |
| D | `doom-404` | Doom 404 | `levels/doom2/megawads/doom404.zip` |
| E | `hadephobia` | Hadephobia | `levels/doom2/Ports/megawads/h_phobia.zip` |
| E | `simulacrum` | Simulacrum | `levels/doom2/Ports/megawads/simulacrum.zip` |
| E | `cydonia` | Cydonia | `levels/doom2/Ports/megawads/cydonia.zip` |
| E | `struggle-antaresian-legacy` | Struggle: Antaresian Legacy | `levels/doom2/Ports/megawads/strg.zip` |
| E | `hellbound` | Hellbound | `levels/doom2/Ports/megawads/hellbnd.zip` |
| E | `machete` | Machete | `levels/doom2/Ports/megawads/machetefinal.zip` |
| E | `base-ganymede-complete` | Base Ganymede: Complete | `levels/doom/megawads/bgcomp.zip` |
| F | `pagodia` | Pagodia | `levels/doom2/p-r/pagodia.zip` |
| F | `deus-vult` | Deus Vult | `levels/doom2/Ports/d-f/dv.zip` |
| F | `bloodstain` | Bloodstain | `levels/doom2/Ports/megawads/bstain.zip` |
| F | `fractured-worlds` | Fractured Worlds | `levels/doom2/Ports/d-f/fw.zip` |
| F | `pina-colada` | Piña Colada | `levels/doom2/Ports/megawads/pinacola.zip` |
| F | `firefly` | Firefly | `levels/doom2/Ports/d-f/firefly.zip` |
| F | `in-the-doghouse` | In the Doghouse | `levels/doom2/Ports/megawads/doghouse.zip` |
| G | `whitemare-2` | Whitemare 2 | `levels/doom2/Ports/megawads/white2.zip` |
| G | `solar-struggle` | Solar Struggle | `levels/doom/Ports/megawads/sstruggle.zip` |
| G | `2022-a-doom-odyssey` | 2022: A Doom Odyssey | `levels/doom/Ports/megawads/2022ado.zip` |
| G | `tetanus` | Tetanus | `levels/doom2/s-u/ttns.zip` |
| G | `dance-on-the-water` | Dance on the Water | `levels/doom2/Ports/d-f/dotw.zip` |
| G | `return-to-hadron` | Return to Hadron | `levels/doom/Ports/g-i/hadron.zip` |
| G | `altars-of-madness` | Altars of Madness | `levels/doom2/Ports/a-c/aom.zip` |
| H | `ultimate-doom-in-name-only` | Ultimate Doom in Name Only | `levels/doom/Ports/megawads/udino.zip` |
| H | `italo-doom` | Italo-Doom | `levels/doom2/Ports/megawads/italo.zip` |
| H | `demonfear` | Demonfear | `levels/doom2/megawads/dmonfear.zip` |
| H | `tech-gone-bad` | Tech Gone Bad (John Romero's E1M8b) | `levels/doom/Ports/d-f/e1m8b.zip` |
| H | `phobos-mission-control` | Phobos Mission Control (John Romero's E1M4b) | `levels/doom/Ports/d-f/e1m4b.zip` |
| H | `neon-overdrive` | Neon Overdrive | `levels/doom2/Ports/megawads/neonover.zip` |
| H | `formless-mother` | Formless Mother | `levels/doom2/Ports/d-f/formless.zip` |
| H (R4) | `legacy-of-rust` | Legacy of Rust | player-supplied |
| H (R4) | `master-levels` | Master Levels for DOOM II | player-supplied |

**Alternates**, assigned by the coordinator in this order when a title is dropped (R3):
`interception` (`levels/doom2/megawads/intercep.zip`), `32in24-14`
(`levels/doom2/Ports/megawads/32in2414.zip`), `coffee-break-episode-i`
(`levels/doom2/Ports/a-c/cafebrk1.zip`), `cyberdreams` (`levels/doom2/megawads/cydreams.zip`),
`zone-300` (`levels/doom2/megawads/zone300.zip`), `epic` (`levels/doom2/Ports/d-f/epic.zip`),
`mutiny` (`levels/doom2/Ports/megawads/mutiny.zip`), `sleepwalking`
(`levels/doom2/Ports/s-u/sleepwalking.zip`), `atmospheric-extinction`
(`levels/doom2/Ports/v-z/vel_aex.zip`), `axolotl-regenerated`
(`levels/doom2/Ports/megawads/axodius.zip`), `doom-2-in-city-only`
(`levels/doom2/Ports/megawads/d2ico.zip`).

Per worker X (A–H) the owned files are: the `catalog/<id>.toml` files of its rows (plus any
alternate the coordinator assigns), the matching `crates/ddl/ui/assets/screenshots/<id>/`
directories, `docs/research/reference-120-x.md`, `docs/reports/120-x.md` and
`crates/ddl-core/tests/catalog_120_x.rs`.

## Acceptance criteria

- [x] **A1** (R1–R3) — about 50 new recipes embedded (target 168 total), every new recipe
  passes `ddl catalog lint` offline and with `--fetch`; each dropped title has a recorded reason.
- [x] **A2** (R2) — per-worker tests pin package/member hashes, base game, complevel, load order
  and tags; no network in tests.
- [x] **A3** (R2) — screenshots pass image/provenance lint, or the report records why none.
- [x] **A4** (R4) — Legacy of Rust and Master Levels each have a recipe or a research finding
  explaining what blocks them.
- [x] **A5** — merged result passes `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` and the ordinary test command in
  `docs/orchestration.md`.
- [x] **A6** — a coordinator integration report lists added and dropped titles with reasons.

## Out of scope

New features, schema or UI changes, new tags, new hosts, engine changes, an app release.
Catalog publication follows the normal `catalog` branch flow (D-025) after merge.

## Open questions

None. Routine archive, version and mirror choices follow evidence-based review.
