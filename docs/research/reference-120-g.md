# Reference research — Whitemare 2, Solar Struggle, 2022: A Doom Odyssey, Tetanus, Dance on the Water, Return to Hadron, Altars of Madness

**Status:** desk research for D-010 catalog recipes · **Gathered:** 2026-12-12
**Workstream:** spec 120 worker G
**Scope:** the seven `/idgames` releases named below: archive bytes, release text, WAD lumps, and the evidence for base game, complevel and tags. No archive content was executed and no IWAD was downloaded.

Labels used throughout:

- **Confirmed** — verified from the downloaded archive, its release text, a saved DSDA demo page, or a cited DSDA-Doom release note.
- **Proposed** — a DDL interpretation that still needs review.
- **Needs Deck Validation** — must be exercised on a Steam Deck before it is trusted.

## Method

Downloads went to `.scratch/120-g/` (git-ignored, never committed). Each zip was fetched from three hosts already listed in `catalog/hosts.toml`: `www.gamers.org`, `mirrors.lug.mtu.edu` and `ftp.fu-berlin.de`. ZIP members were read as data with Python's `zipfile`. WAD directories, linedef specials, thing types and named lumps were parsed read-only with `struct`. Nothing from an archive was executed.

`youfailit.net` was not fetched. The three hosts above were byte-identical for every package, which is enough for the two-or-three mirror rule. No member path is absolute, contains a backslash, a colon, `..` or a NUL, so none is rejected by `crates/ddl-core/src/downloads/extract.rs`.

DSDA demo pages (`https://dsdarchive.com/wads/<file>`) were saved on 2026-12-12 and counted by engine cell. They support the complevel choice. They are not a substitute for the author's text, and the DSDA-hosted zip (where a page links one) was not downloaded, so it is not claimed byte-identical.

Doomworld and DoomWiki returned HTTP 403. `web.archive.org` connection-timed out. `www.paulcorfiatis.com` did not resolve. Cacowards roles below are taken from `docs/research/cacowards.md`, which cites its own captures. The live year pages were not readable in this session. Each recipe still cites `https://www.doomworld.com/cacowards/YYYY` because that is the citation lint looks for.

Embedded `DEHACKED` is applied by DSDA-Doom from the WAD itself (`docs/research/dsda-engine.md`). An external `.deh` that matches the lump is not loaded a second time. ZDoom `MAPINFO` / `ZMAPINFO` support was removed in DSDA-Doom v0.30.0 ([release note](https://github.com/dsda-org/dsda-doom/releases/tag/v0.30.0): "Removed ZDoom MAPINFO support"). The `vanilla` alias resolves to 2 on Doom II and 3 on Doom (`docs/research/dsda-engine.md`). Where an alias names the level, the recipe writes the alias.

## Screenshots

No jpeg or png member exists in any of the seven zips. `2022readme.pdf` (not a loaded member) contains twelve JPEGs: two at 355×200 and ten at 96×96. The screenshot rule requires at least 640×360, and `scripts/lean-image.sh` only shrinks. Those pictures are not bundled. No other image could be fetched (Doomworld and DoomWiki HTTP 403, `web.archive.org` timeout, author site DNS failure). Every recipe omits `[[screenshots]]`. The UI uses the painted fallback (D-024). **Confirmed** absence. A later image would need `SOURCES.toml` provenance and an update to `catalog_120_g`.

## Mirrors

All seven packages were byte-identical on the three hosts. Recipes list gamers.org first.

| File | Bytes | SHA-256 |
| --- | --- | --- |
| `white2.zip` | 43,518,449 | `cb42223ddfa3fbe8099e049dfdf41da18522a2083361f2aeabece6aca3cd55ac` |
| `sstruggle.zip` | 10,930,592 | `58dc0d2dd4b27cc646704eeb1b3f26f1e8d1065799b31fe2651a8dd47e352d2f` |
| `2022ado.zip` | 14,156,946 | `51dc7b099279fe58716bcac4f18f7565a2a8e2bbe68e3c9c860a040c3113919a` |
| `ttns.zip` | 5,199,017 | `43b46b175ef1bc80ff58e434c10b6604c095fee78859a290aab75a50c236f59f` |
| `dotw.zip` | 14,304,260 | `6244b66f3b038df9f90c971438a436a63fad7dd08c0f313f8413c9cbca511d47` |
| `hadron.zip` | 1,013,020 | `cb1186dd06735c223abc52a12a4edadbe80b610c5258514be26c0a7ab4d47c6c` |
| `aom.zip` | 8,895,790 | `0d5ed85db0e97341e4cf91babbb3e67d27e1cc8713f4a6299d703d9edb49b68b` |

## Quick reference

| Recipe | IWAD | Family / complevel | Maps | Tags |
| --- | --- | --- | --- | --- |
| `whitemare-2` | Doom II | boom / `boom` (9) | 32 | cacowards, megawad, classics, community-projects |
| `solar-struggle` | Doom (Ultimate) | limit-removing / `vanilla` (3) | 36 | cacowards, megawad, community-projects |
| `2022-a-doom-odyssey` | Doom (Ultimate) | boom / `boom` (9) | 50 | cacowards, megawad, community-projects |
| `tetanus` | Doom II | vanilla / `vanilla` (2) | 11 slots, 10 listed | cacowards, community-projects |
| `dance-on-the-water` | Doom II | boom / `boom` (9) | 10 | cacowards, challenging |
| `return-to-hadron` | Doom | limit-removing / `vanilla` (3) | 9 | cacowards, episode, classics |
| `altars-of-madness` | Doom II | boom / `boom` (9) | 13 slots, 12 listed | cacowards |

No title was dropped. Each archive is a zip on an allowlisted host, the author's permissions allow redistribution of the unmodified file, and the target port is in the DSDA-Doom family.

Classics uses a five-year line before the review date 2026-12-12 (about 2021-12-12) plus cited recognition. Only Whitemare 2 (2014) and Return to Hadron (2015) qualify. Episode is nine maps or fewer: only Return to Hadron. Megawad is thirty or more: Whitemare 2, Solar Struggle and 2022: A Doom Odyssey.

## 1. Whitemare 2

**Confirmed.** `white2.txt`: title Whitemare 2, release date 02.03.2014, authors Russian Doom Community, game Doom 2, maps 01–32 (32 levels), advanced engine prboom-plus, may not run with vanilla, tested with prboom-plus 2.5.0.7 and GZDoom 1.6.0. The same file dates the build 06.01.2013–03.02.2014, so 02.03.2014 is read as 2 March 2014. Zip members are stamped 2014-03-09, a later package of that release. `original_release` is 2014-03-02.

`white2.wad` is 81,645,310 bytes, SHA-256 `9460a152f6e6d82c6556b127978cc968d54c061c42b2520b0584c5e02cadb3e0`. `white2.txt` is 7,314 bytes, SHA-256 `44b3eacbe90bb6ad5f1ae19d77f48b8bde7a10cf462c3a7cc361b6c098d6f61d` (kept). 32 doom-format maps, 35 `D_*` music lumps. Embedded `DEHACKED` 3,394 bytes, SHA-256 `c45fb11faaba614bc7d6ad4b43d4094a594628d83c23d2d2a50cbea72ce6bbb8` (map names and cluster text; WhackEd2 `boom.cfg` is editor config). `ZMAPINFO` 6,498 bytes, SHA-256 `b7b47d8ebc33fbdb63ffaef1ffe56bcf2eb5406422f7ae3a0194f587ac18d20d`. No `COMPLVL`, no `UMAPINFO`. Linedefs: 916 specials above 141, 269 generalized (≥ `0x2F80`). Boom is required. No map has zero monsters, so nothing is excluded from progress.

The `ZMAPINFO` next-chain matches ordinary Doom II, including MAP15 `secretnext` MAP31, except MAP12 `secretnext` MAP01. DSDA-Doom does not read `ZMAPINFO` (v0.30.0). MAP15's secret exit should still reach MAP31 under Doom II rules. MAP12's secret exit to MAP01 exists only in that lump. **Needs Deck Validation.**

[DSDA demos](https://dsdarchive.com/wads/white2): 68 demos, 4:09:29.63. DSDA-Doom rows are all cl9 (v0.18.0, v0.19.3, v0.19.7, v0.23.0, v0.24.3). Most rows overall are PRBoom v2.5.1.4cl9 (43). No v0.30.1 demo. Supporting evidence for complevel 9. The author does not name a number; family `boom` and complevel `boom` follow the port and the generalized specials.

Story, from the text: a marine's New Year; monsters steal the winter; mountains, castles, a flooded city, a lonely island, the edge of hell. The maps grew out of 2013 speedmapping contests. Permission: levels may not be reused as a base; redistribution is allowed with `white2.txt` unmodified.

Tags: 2014 Cacowards runner-up (`docs/research/cacowards.md`, `21years/best2.php`); megawad (32 maps); classics (2014 plus that award); community-projects (the named community and the per-map credits).

## 2. Solar Struggle

**Confirmed.** `sstruggle.txt`: community project led by ViolentBeetle, Ultimate Doom, limit-removing (Complevel 3), 36 maps E1M1–E4M9, no DeHackEd, may not run with vanilla or Chocolate Doom, tested with DSDA-Doom and gzDoom. Release date 07.07.2022. `credits.txt` is stamped that day; the WAD member is 2022-07-17. `original_release` is 2022-07-07. CC BY 4.0. Balanced for pistol-start primarily, so the recipe sets `pistol_start`. Episodes 1–3 are comparatively easy and short; episode 4 ramps up. The author notes a possible graphical glitch on E4M2.

`sstruggle.wad` is 36,469,633 bytes, SHA-256 `6fefe1454c820e7243d29d8afecae7c4bda73e4650899d9617647786c1803631`. `sstruggle.txt` is 3,656 / `9350b99ffc00f203c14ea4a7c8ef7040e6c6f8a317c5d290bbcc93256e5e069e` (kept). `credits.txt` is 3,454 / `f6d33eb3734df5550d5825cabb162d26f07bce63055be3e2ca0accdf52c2063f` (kept). 36 doom-format maps, 39 `D_*` lumps, `UMAPINFO` 6,915 bytes (names, episode titles, intermission text and pictures). No `DEHACKED`, `COMPLVL` or `MAPINFO`. `UMAPINFO` has no complevel keyword. Episode titles include "Titan Terror", "Ceres Carnage", "Moon Madness" and "Venusian Violence". E4M1 has one linedef special 213 and one 261. No generalized Boom special (none ≥ `0x2F80`). **Needs Deck Validation** that 213 and 261 behave at complevel 3. The author's stated Complevel 3 is the `vanilla` alias on Doom, so family is limit-removing and complevel is `vanilla`. The author says `UMAPINFO` should not affect gameplay.

[DSDA demos](https://dsdarchive.com/wads/sstruggle): 61 demos. 44 on DSDA-Doom v0.29.3cl3, 10 on v0.25.6cl3, plus v0.21.3cl3, v0.27.5cl3 and v0.29.4cl3. One demo is DSDA-Doom v0.27.5cl2.

Story: a convict on Titan escapes during a demon invasion of the solar system. Tags: 2022 Cacowards runner-up (`cacowards.md`, best1); megawad (36); community-projects (the text and the roster). Not classics (July 2022).

## 3. 2022: A Doom Odyssey

**Confirmed.** `2022ado.txt` titles the file "2022 A Doom Odyssey" (no colon). The recipe title keeps the spec's colon. Author line "2002ado team". Release 31 October 2022. Game Ultimate Doom. Maps E1M1–E5M10, 50 new levels. Advanced engine "Limit removing / Boom". Other lumps: MAPINFO, UMAPINFO. DeHackEd yes. Minimum Ultimate Doom plus Boom. Recommended PrBoom-Plus 2.62, ZDoom or GZDoom. May not run in vanilla. Tested with PrBoom-Plus 2.62, ZDoom and GZDoom. CC BY-NC 4.0. Levels may not be reused as a base; music may, with credit. Zip: text 2022-10-30, WAD 2022-10-31, readme text 2022-10-26. `original_release` is 2022-10-31.

`2022ado.wad` is 46,921,748 bytes, SHA-256 `dc0077d682a85a807d86a6750099a148aec191f9a155935f1026015c5f5349fe`. `2022ado.txt` is 4,440 / `87f82b9472d638d4340b33d77e4047ce41a19e04b380a7a12088e31268846fd3` (kept). `2022readme.txt` is 29,294 / `a0431db0c7efb6508bc1a6ec1e23da09fd371a080c2ef2b4a7b20a7a2c2ace57` (kept). `2022readme.pdf` is 157,526 / `9505ee6e5108b98924fcb801e18a6e7db9da2766aedf61fee7fae4b42298b332` and is not a declared member.

50 doom-format maps, including E1M10–E5M10. 56 music lumps. `UMAPINFO` 4,464 bytes: episode 5 is `M_EPI5`, "Incendio Crucio"; secret exits include E1M8→E1M10 and the other episode secret maps named in the readme (E1M3→E1M9, E2M5→E2M9, E3M6→E3M9, E4M2→E4M9, E5M4→E5M9, plus the E*M9→E*M10 links). No complevel keyword in `UMAPINFO`. `MAPINFO` 7,005 bytes, SHA-256 `52758b1849d0b841b6ded510a2206de4d1933fe481df809425b2352394783898`, ZDoom syntax. Embedded `DEHACKED` 3,130 bytes, SHA-256 `af60dea24dbc46b332d1f4147a20aa17b6921b884ad12fdbccb4f730fb57051f` (story text and flat names). Linedefs include Boom generalized specials. Family `boom` and complevel `boom` follow the author's Boom target. The `MAPINFO` lump is inert under DSDA-Doom v0.30.0.

The readme says the bonus maps are "only accessible in MAPINFO ports" and that E1M8→E1M10 "works only in Zdoom". The `UMAPINFO` bytes also set those `nextsecret` links. **Needs Deck Validation** which source DSDA-Doom follows. The readme calls the difficulty medium and similar to the original id maps, so `challenging` is not claimed. Level counts in the readme: Paul Corfiatis 37, Kristian Aro 9, Christian N. Hansen 3, Richie Skarj Gay 1.

Episode names from the readme: 1 STARBASE ANTIPATHY, 2 GATEWAY TO JIGOKU, 3 AL DANTE, 4 TORMENTED SUFFERING, 5 INCENDIO CRUCIO.

[DSDA demos](https://dsdarchive.com/wads/2022ado): 61 demos. DSDA-Doom: 27 on v0.27.5cl9, 5 on v0.25.6cl9, 3 on v0.19.7cl9, 3 on v0.28.2cl9, 1 on v0.29.4cl9; also cl3 rows (3 on v0.19.7cl3, 1 on v0.25.6cl3, 1 on v0.28.2cl3). Majority cl9.

Tags: 2022 Cacowards runner-up (`cacowards.md`, best2); megawad (50); community-projects. Not classics (October 2022).

## 4. Tetanus

**Confirmed.** `TTNS.txt` and `README.TXT`: vanilla-compatible Doom 2, "New levels: 10 + 1", map list Map01–Map10, tested with Chocolate Doom and "DSDA-Doom (Complevel 2)". Authors: AD_79, Bobby (lolmcswagger), Egg Boy, myolden, Skronkidonk, T.Will, uber, Yugiboy85, ZeMystic. Both texts say release date 02/03/2023. That string does not say which field is the month. Zip stamps are later: `TTNS.deh` 2023-05-10, texts and demos 2023-08-09, `TTNS.wad` 2023-08-10. `original_release` is the year 2023 only. **Confirmed** that a month would be a guess.

`ttns.zip` members that are kept: `TTNS.wad` 13,799,811 / `c89db9dd8494141ef57b1dd32843c66031d228f670c2197db5494be241bab6e7`; `TTNS.txt` 4,323 / `8ea135e4b8985ee7d75165213feb50b7c3e47793735ebd2b1419674483f6f539`; `README.TXT` 21,561 / `10725a415108b7b791f326362d28f3eb41f09f6d3551b78d23512b0268ed7bbf`. The `Demos/` tree and `TTNS.deh` are not loaded. `TTNS.deh` is 1,497 bytes, SHA-256 `d09a1ba11dfab4ac5cdfe434b8edd90b68be51db39d6dbd99f48d763bc434e8b`, byte-identical to the embedded `DEHACKED` lump.

11 doom-format maps. No special above 141. No `UMAPINFO`, `COMPLVL` or `MAPINFO`. MAP11 has 11 things and no monsters. The patch renames it from the Doom II slot to "Thank You!" (`level 11: 'o' of destruction!Thank You!`). It is excluded from the progress total. Doom II's ordinary next-map table still enters it after MAP10 and then continues into the IWAD's MAP12. **Needs Deck Validation.** Family `vanilla` and complevel `vanilla` (2) follow Complevel 2.

`TTNS.txt` is CC BY-NC-ND 4.0. `README.TXT` also says authors may not use the levels as a base and that redistribution is allowed with that text unmodified. The unmodified archive may be redistributed. Not a drop.

Map names: Infiltrate, Rush, Rust, Asphyxiate, Salvage, Dehydrate, Corrode, Desaturate, Circulate, Engorge. Story: a rusting seaside facility, readable layouts, a look drawn from source-engine facilities and a steam garden, mostly original music.

[DSDA demos](https://dsdarchive.com/wads/ttns): 61 demos, all cl2. 24 on DSDA-Doom v0.25.6cl2, 24 on v0.26.2cl2, 7 on v0.26.0cl2, plus single rows on v0.27.3cl2, v0.27.4cl2 and v0.27.5cl2. Woof rows are also cl2.

Tags: 2023 Cacowards runner-up (`cacowards.md`, best3); community-projects (nine named authors). Not episode: the author calls it an episode, but the tag is nine maps or fewer and the WAD has eleven slots. Not megawad, not classics (2023), not challenging (the text does not aim it at experts).

## 5. Dance on the Water

**Confirmed.** `dotw.txt`: author El Inferno, Doom 2, 10 maps (1–7, 31–33), "boom-compatible", "featuring challenging combat and platforming", most maps short or medium except map 3, may not run with gzdoom, tested with dsda-doom. Release date 6/4/2022. Text members are stamped 2022-06-24 and the WAD 2022-06-27, so 6/4/2022 is read as 4 June 2022, not 6 April. Map01 had existed as a standalone by February 2021 (`dotw_extra.txt`); the set's date is the June release. `original_release` is 2022-06-04. CC BY-NC-ND 4.0.

Credits in both texts: KineticBeverage for map 32, David Asaad for the map 33 fight. They are listed as authors. That is two credited maps inside one person's set, not a community project, so `community-projects` is not applied (same judgement as Arrival's two authors).

`dotw.wad` 42,520,867 / `fa30a4eb20e671c57a3ac55fc50101dbb2012f71cf0c39de3de6668f1bb15b1b`. `dotw.txt` 3,071 / `fa1172248a7d1e0bb2c103f5f35cfb796b21f9ed4d7f71f6245c117b13ba3b09` (kept). `dotw_extra.txt` 4,272 / `555dc7602086e1cad17a0232f8b87c741941705d880af241288edbf42bfa7f18` (kept).

10 doom-format maps, all with monsters. Nothing excluded from progress. Linedefs: 3,925 specials above 141, 2,458 generalized. `UMAPINFO` 941 bytes: MAP04 `next` MAP06 and `nextsecret` MAP05 (the extra text: fight leads to map 05, platforming to map 06); MAP05 and MAP06 go to MAP07; MAP07 `levelname` "-", `next` MAP31, `endgame` true; MAP31→MAP32→MAP33→MAP07; MAP33 `music` `M33MIDI`. `M33MIDI` exists, 103,316 bytes. No `COMPLVL`, no `MAPINFO`.

`dotw_extra.txt`: "Format: complevel 9 + umapinfo support, tested on dsda-doom." "Maps are very difficult." Playable from pistol starts or continuously, so no pistol-start default. Embedded `DEHACKED` 1,222 bytes. Active `[CODEPTR]` lines: `FRAME 900 = Explode`, `FRAME 901 = Explode`, `FRAME 771 = KeenDie`. A `VileChase` block is commented out. Those pointers are MBF-style. The author and every recorded demo still say complevel 9, so the recipe does not move to `mbf`. **Needs Deck Validation** that the pointers apply at complevel 9, that MAP07's `endgame` does not hide MAP31–MAP33, and that MAP31's software-rendering requirement holds. The author says not to use GZDoom (performance, and incorrect DEHACKED behavior on maps 3 and 6).

[DSDA demos](https://dsdarchive.com/wads/dotw): 59 demos, 15:58:52.89. Every DSDA-Doom row is cl9, including 6 on DSDA-Doom v0.30.1cl9, 10 on v0.29.4cl9 and 10 on v0.24.3cl9.

Map names from `UMAPINFO` and the extra text: Dance on the Water, Another Red Nightmare, Watershed (the very long one), Among the Seas, Sojourn in Aether, Caves and Embers, "-" , Faithfully Flat Descent, No Shot, Balls of steel dancing.

Tags: 2022 Cacowards runner-up (`cacowards.md`, best3); challenging (the two quoted sentences). Not episode (10 maps), not megawad, not classics, not gimmick (only MAP31 is built around a rendering trick).

## 6. Return to Hadron

**Confirmed.** `Hadronf.txt`: title Return to Hadron, author Matt "cannonball" Powell, game DOOM, maps E1M1–E1M9, nine levels, advanced engine "Limit removing", may not run with vanilla, tested with PrBoom-plus 2.5.1.3. Release date 19/06/2015. Day 19 forces day/month, so 19 June 2015. The file's `*Update 03/01/2016` matches zip stamps of 2016-01-03 (red key on E1M9 had been UV-only; E1M3 secret-exit lines could stick the player; an extra monster was stuck on HNTR and HMP). `original_release` is 2015-06-19. The inspected bytes are the bugfix package. The text names `hadron.wad`; the member is `hadronf.wad`.

`hadronf.wad` 2,894,011 / `555688edf0a383e2b097405dcb7eb3c181d8bba65e56f23fb1ec7e7ce65837e1`. `Hadronf.txt` 6,024 / `a39d47dad82d6fd66eea692a0e001bdafb3a53e6ed758cf281b80a48453a8594` (kept). Nine doom-format maps, all with monsters. No special above 141. No `COMPLVL`, `UMAPINFO` or `MAPINFO`. Embedded `DEHACKED` 831 bytes: BEX `[STRINGS]` map names and `E1TEXT` only. WhackEd2 `Engine config = boom.cfg` is editor metadata, not a Boom requirement. Family limit-removing and complevel `vanilla` (3 on Doom) follow the author's "Limit removing" line. E1 is not Ultimate-only.

The checklist says "Music: No". The WAD disagrees. Music lumps: `D_E1M1` 25,933, `D_E1M2` 7,667, `D_E1M3` 20,504, `D_E1M4` 24,741, `D_E1M5` 54,768, `D_E1M6` 7,283, `D_E1M7` 49,106, `D_E1M9` 60,489, `D_VICTOR` 74,944, `D_INTER` 12,110. There is no `D_E1M8`. The map note keeps the IWAD "Sign of Evil" for that slot. **Needs Deck Validation** that E1M8 plays that IWAD track.

Map names from the patch: The Breach, Nukage disaster, Toxic Treatment, Withered Gardens, The IMP Crowd, Gateway lab, CB reactor inc., Collider control, Prototype. Story: a return to the facility from Concerned, now flooding with nukage, to close a portal. Permission: authors may use the contents as a base; redistribution requires the text file unmodified.

[DSDA demos](https://dsdarchive.com/wads/hadron): page title "hadron", 45 demos, 1:53:01.27, maps E1M1–E1M9. `https://dsdarchive.com/wads/hadronf` is HTTP 404. Engines are overwhelmingly cl3: PRBoom v2.5.1.4cl3 (20), DSDA-Doom v0.22.5cl3 (6), v0.20.1cl3 (5), v0.25.6cl3 (5), plus Crispy and Woof cl3. The DSDA zip was not hashed.

Tags: 2015 Cacowards Top Ten, page 3 (`cacowards.md`, `22years/best3.php`) — a winner, not a runner-up; episode (9); classics (June 2015 plus that award). Not community-projects.

## 7. Altars of Madness

**Confirmed.** `aom.txt`: author myolden, "a set of 12 Doom 2 maps in Boom format", target port prboom+, tested with prboom, dsda doom and GZDoom. Release date 7/6/2022. Zip stamps are 2022-07-06, so this is 6 July 2022, not 7 June. `original_release` is 2022-07-06. "Each map is designed to be pistol started, and a death exit is placed at the end of each map to force this." Maps "are relatively small and can be beaten in under 10 minutes." CC BY 4.0. Beta testers are not co-authors.

`aom.wad` 27,956,359 / `ba8b9e8dd721ed49852fd95bc1a17d3d0db05b02205fb4ce3a773b41c0d76ef1`. `aom.txt` 3,506 / `fed3bdbcd31a3ea076d5be2331801e13f93f33d9a34ee6ee1803cc1cf08244e7` (kept). 13 doom-format maps. MAP13 has 21 things and no monsters; the patch names it "The End". It is excluded from progress. Ordinary Doom II progression still reaches it after MAP12 and then continues into the IWAD's MAP14. **Needs Deck Validation.** Linedefs: 1,293 specials above 141, 835 generalized. No `COMPLVL`, no `UMAPINFO`. `MAPINFO` is 35 bytes: `defaultmap { nocrouch nojump }`, ZDoom syntax, inert under DSDA-Doom v0.30.0. The author names no complevel number. Family `boom` and complevel `boom` follow "Boom format" plus the generalized specials. `pistol_start` is set from the death-exit sentence. Embedded `DEHACKED` 1,371 bytes: map-name strings, cluster text, and a frame loop for thing 116 (yellow torch, frames 763–766). No MBF code pointers.

Map names: Anisette, Daymare, Morningstar, Path to Ground, Where the Slime Live, Streamline, Immortal Corruptor, Obscura, Anxiety Hangover, Ecstasy of Unbecoming, Old Thunder, Hyperventilationsystem, The End.

[DSDA demos](https://dsdarchive.com/wads/aom): 41 demos, 2:48:42.62, all cl9. 27 on DSDA-Doom v0.24.3cl9, 8 on v0.27.5cl9, 4 on v0.28.3cl9, plus v0.26.2cl9 and v0.29.3cl9.

Tags: 2022 Cacowards runner-up (`cacowards.md`, best1). Not episode (12 listed maps), not megawad, not classics (July 2022), not challenging (the author describes short maps), not community-projects.

## Dropped titles

None. No alternate was requested.
