# Reference research — spec 120 worker D

**Status:** desk research for D-010 catalog recipes · **Gathered:** 2026-12-12
**Workstream:** spec 120 worker D (180 Minutes Pour Vivre, Hardfest 2, Deus Vult II, Stardate 20X7,
Community Chest 4, Reverie, Doom 404)
**Scope:** the `/idgames` releases named in the assignment, their archive bytes, release text,
map/patch lumps, and the evidence for each recipe. No archive content was executed and no IWAD
was downloaded.

Labels used throughout:

- **Confirmed** — verified from the downloaded archive, its release text, or a page read in this
  session.
- **Proposed** — a DDL interpretation that still needs review.
- **Needs Deck Validation** — must be exercised on a Steam Deck before it is trusted.

## Method

Downloads went to `.scratch/120-d/` (git-ignored). ZIP members were read with Python's `zipfile`.
WAD directories were parsed read-only with `struct` (12-byte header, 16-byte directory entries).
Nothing from an archive was executed. `gzdoom.exe` and `fmod.dll` inside the Deus Vult II archive
were not extracted and not run; the catalog extractor only pulls declared members, and that
recipe was dropped before any member was declared.

Package SHA-256 values below were checked against full downloads from `www.gamers.org`,
`mirrors.lug.mtu.edu`, `ftp.fu-berlin.de` and `lethe.chinstrap.org`. All four copies of each kept
archive matched. Recipes list the first three, the same trio used by existing `/idgames` recipes.
`youfailit.net` was not fetched. `www.gamers.org` returned HTTP 503 on the first attempt; the
saved bodies were still valid PK zips whose sizes match `docs/research/cacowards.md`, and the
later mirror pass reproduced the same SHA-256, including a fresh `www.gamers.org` copy of
`reverie.zip` (the first reverie attempt did not save a file; that copy came from MTU and then
matched gamers.org).

DSDA demo rows were read from the server-rendered HTML of `https://dsdarchive.com/wads/<file>`
on 2026-12-12. Each citation names an engine and complevel string that appears in that page's
demo list. The pages were not saved into the repo.

DoomWiki and `www.doomworld.com` both returned HTTP 403 to this session, including with a browser
user agent. No in-game screenshot with a citable source URL was retrieved. The kept recipes
therefore have no `[[screenshots]]` entry. **Confirmed** for the 403; the omission is best effort,
not a claim that no image exists.

Cacowards role and year come from `docs/research/cacowards.md`. Those award pages were **not**
re-read live in this session.

## Dropped: Deus Vult II (`deus-vult-ii`)

**Dropped.** The campaign order is a ZDoom `MAPINFO` lump. DSDA-Doom v0.30.1 does not apply that
lump for a Doom II IWAD. The coordinator accepted the drop and assigned `interception`
(`msg_5b73e09140fd`). No Deus Vult II recipe was written.

### Why the MAPINFO next chain is not applied (pinned v0.30.1)

Read from tag `v0.30.1` on 2026-12-12. The tree
[`prboom2/src/dsda/mapinfo/`](https://github.com/dsda-org/dsda-doom/tree/v0.30.1/prboom2/src/dsda/mapinfo)
contains only `legacy.c`, `u.c` (UMAPINFO) and `hexen.c`. There is no ZDoom MAPINFO reader.

[`dsda_LoadMapInfo`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo.c#L454-L459)
calls three loaders, in order: `dsda_HexenLoadMapInfo`, `dsda_ULoadMapInfo`, `dsda_LegacyLoadMapInfo`.

[`dsda_HexenLoadMapInfo`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo/hexen.c#L391-L420)
returns immediately when `hexen` is false, before `SC_OpenLump("MAPINFO")`. `hexen` is initialized
false ([`global.c:154`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/global.c#L154))
and set only by `-hexen` or a detected `hexen.wad`
([`global.c:669-680`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/global.c#L669-L680),
[`AddIWAD`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/d_main.c#L1105-L1108)).
A Doom II IWAD takes the `gamemission = doom2` path
([`d_main.c:1137-1138`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/d_main.c#L1137-L1138))
and does not set that flag. The Hexen parser that would run for Hexen expects `MAP` plus a number
([`hexen.c:420-429`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo/hexen.c#L420-L429)),
not a ZDoom `map MAP03 "…" { next = "MAP12" }` block.

[`dsda_ULoadMapInfo`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo/u.c#L537-L547)
opens lumps named `UMAPINFO` only. This wad has none.

[`dsda_NextMap`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo.c#L74-L81)
asks Hexen, then UMAPINFO, then the hardcoded Doom II table.
[`dsda_HexenNextMap`](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/dsda/mapinfo/hexen.c#L176-L178)
returns false when `hexen` is false. With no UMAPINFO entry, MAP03's exit follows
`dsda_LegacyNextMap`, not the lump's `next = MAP12`. **Confirmed** as source reading. The drop
stands.

- Archive `levels/doom2/Ports/d-f/dvii-1i.zip`, 79,416,381 bytes, SHA-256
  `616863b4b9fac45cfa0992a1192ec4e17abab6c121c79de96825099738407209`. **Confirmed.**
- Playable wad `data/DVII-1i.wad`, 177,678,822 bytes, SHA-256
  `40c9e5f1048f088d74d7540bcb0bb73af190d56ab0c0ea350fef05397856953c`. Text
  `data/DVII-1i.txt`, 125,927 bytes, SHA-256
  `81f53abcc91cb7ea0f029ec4a33982fec3f39ebcf9815c6f7a9a3e2f09977823`. **Confirmed.**
- `DVII-1i.txt` title block: Title *Deus Vult II*, Author *Huy Pham*, Game *Doom II*, version
  string *2008-02-25c*. Copyright allows distribution with the text intact. **Confirmed.**
- MAPINFO (7,467 bytes) sets MAP03's next map to MAP12. MAP04–MAP11, MAP14–MAP18, MAP24–MAP28 and
  MAP15 are titled *Skip Map* and their THINGS lumps are 80 bytes. Real maps include MAP01, MAP02,
  MAP03, MAP12, MAP13, MAP19–MAP23, MAP29–MAP32. There is no UMAPINFO and no COMPLVL lump.
  **Confirmed.** Warp is forbidden, so the skip cannot be expressed another way.
- The text says the maps use Boom features and names `prboom-plus complevel 9` as the demo port.
  It also recommends ZDoom 2.2.0 for a first play because of MP3s. Music lumps are `O_*` and are
  assigned with MAPINFO `music` keys, so a Boom port plays IWAD music. **Confirmed** for the text;
  the music assignment is why the drop is the progression, not the Boom features alone.
- `https://dsdarchive.com/wads/dvii-1i` (HTTP 200 on 2026-12-12) includes DSDA-Doom v0.29.4cl9.
  `dvii` and `dvii_1i` returned 404. The demo shows the wad can run at complevel 9; it does not
  restore the MAPINFO next chain. **Confirmed.**
- The zip also contains `gzdoom.exe`, `fmod.dll`, `gzdoom.pk3`, `brightmaps.pk3`, a nested
  PrBoom-Plus archive and batch files. Nothing was executed. A batch file names `dvii-1u.wad`,
  which is not the wad in this archive. **Confirmed.**
- 2008 Cacowards Top Ten and the 2008 Mordeth Award
  (`https://www.doomworld.com/15years/best1.php`, `docs/research/cacowards.md`). Not used, because
  the title was dropped. **Confirmed** via the inventory; the live page was not re-read.

## Quick reference (kept)

| | 180 Minutes Pour Vivre | Hardfest 2 | Community Chest 4 |
| --- | --- | --- | --- |
| Recipe | `180-minutes-pour-vivre` | `hardfest-2` | `community-chest-4` |
| First release | 2020-08-19 | 2023-10-14 | 2012-08-17 |
| Author line | The French Doom Community & friends | Various; lead finnks13 | Various; leader The Green Herring |
| Path | `levels/doom2/Ports/megawads/180mpv.zip` | `levels/doom2/Ports/megawads/hardfest2.zip` | `levels/doom2/Ports/megawads/cchest4.zip` |
| Package | 10,032,263 / `6dab268edd19bb78…` | 39,377,906 / `795e64adc0d26c8a…` | 23,538,160 / `a696d7ce189ea612…` |
| Main WAD | `180mpv.wad` 27,109,683 | `hardfest2.wad` 141,367,270 | `cchest4.wad` 72,442,794 |
| IWAD | Doom II | Doom II | Doom II |
| Family / complevel | limit-removing / `vanilla` (2) | boom / `boom` (9); COMPLVL `boom` | boom / `boom` (9) |
| Maps | MAP01–MAP32; optional replacement MAP30 | 40 real maps; MAP30 and MAP41 excluded | MAP01–MAP32 plus hidden MAP35 |
| DSDA page | `180mpv`, DSDA-Doom v0.27.4cl2 | `hardfest2`, DSDA-Doom v0.27.5cl9 and v0.30.0cl9 | `cchest4`, DSDA-Doom v0.24.2cl9 |

| | Reverie | Stardate 20X7 | Doom 404 |
| --- | --- | --- | --- |
| Recipe | `reverie` | `stardate-20x7` | `doom-404` |
| First release | 2011-11-14 | 2017-05-24 | 2018-12-01 |
| Author | Michael Jan Krizik | Ribbiks | Adam Windsor / Capellan |
| Path | `levels/doom2/megawads/reverie.zip` | `levels/doom2/Ports/s-u/sd20x7.zip` | `levels/doom2/megawads/doom404.zip` |
| Package | 4,249,440 / `0e81809597c91191…` | 7,900,619 / `d3c4e31327348fea…` | 1,097,423 / `a06be54cb8c0885e…` |
| Main WAD | `REVERIE.wad` 12,871,032 | `sd20x7/sd20x7.wad` 31,255,679 | `doom404.wad` 4,065,440 |
| IWAD | Doom II | Doom II | Doom II |
| Family / complevel | vanilla / `vanilla` (2) | boom / `boom` (9) | vanilla / `vanilla` (2) |
| Maps | MAP01–MAP32 | MAP01–MAP10, MAP31, MAP32 | MAP01–MAP32 |
| DSDA page | `reverie`, DSDA-Doom v0.27.5cl2 | `sd20x7`, DSDA-Doom v0.18.0cl9 | `doom404`, DSDA-Doom v0.29.4cl2 |

Full SHA-256 values are pinned in `crates/ddl-core/tests/catalog_120_d.rs` and in each recipe.

## 1. 180 Minutes Pour Vivre

- `180mpv.txt`: Title *180 Minutes Pour Vivre*, Release date *19th of August, 2020*, Author *The
  French Doom Community & friends*, Game *Doom II*, *32* maps in `180mpv.wad` plus one extra MAP30
  in `180mpv_b.wad`. Advanced engine: *Limit-removing port*. **Confirmed.**
- `180mpv_info.txt`: *should work with any Limit Removing port*; *PrBoom is the recommended port
  (with compatibility level set to 2)*. The three-hour rule *was more of a guidance than an
  enforced restriction*. Difficulty: *harder than your typical Doom II levelset*; the second
  episode is close to The Plutonia Experiment. **Confirmed.**
- `180mpv_b.txt`: *Coeur de Haine*, 24 October 2020, a replacement MAP30. It will not run on
  Chocolate Doom. The author says to load `180mpv.wad` and then `180mpv_b.wad`. **Confirmed.**
- GAMEINFO contains `IWAD = "DOOM2.WAD"`. ZMAPINFO (5,708 B) chains MAP01 through MAP30 in order.
  MAP15's secret next is MAP31; MAP31 and MAP32 return to MAP16. That matches Doom II's built-in
  secret exits, so the inert ZMAPINFO (removed in DSDA-Doom v0.30.0) does not strand the run.
  No COMPLVL, no UMAPINFO. All 32 markers have real THINGS lumps. **Confirmed.**
- Embedded DEHACKED equals `180mpv_deh.deh` (12,308 B, SHA-256
  `5a0b1ba82e00f2805ee523abe156e8c2b721bd56630afe60e59614200cf7ace9`). The header says Doom version
  19; the author's complevel is 2, and the author wins. The Heresiarch replaces the Spider
  Mastermind. The external file is not a component. The bonus wad has its own DEHACKED (14,776 B)
  and a 238-byte DECORATE actor, which is inert on DSDA-Doom. **Confirmed** for the bytes;
  gameplay of the replacement monster is **Needs Deck Validation**.
- Kept text: `180mpv.txt` (3,297), `180mpv_info.txt` (43,069), `180mpv_b.txt` (13,286). Permission:
  no reuse as a base; distribute with `180mpv.txt` unmodified; no commercial use. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/180mpv> includes DSDA-Doom v0.27.4cl2 and PRBoom v2.5.1.3cl2.
  **Confirmed** (page read 2026-12-12).
- Tags: 2020 runner-up (`cacowards/2020/best3/`, inventory only); megawad (32 maps); classics
  (2020-08-19 plus the Cacoward); community project; challenging from the difficulty paragraph.
  Not `gimmick`. **Proposed** as the tag reading of that evidence.

## 2. Hardfest 2

- `hardfest2.txt`: Title *Hardfest 2*, Release date *14/10/2023* (read as 14 October 2023), Author
  *Various*, project lead *finnks13*, *40 maps by 24 designers*, *New levels: 40 (+1 credits map)*,
  *Map # Map01 - 41*, Game *DOOM2*. Advanced engine: *Boom-compatible (-cl 9)*. Tested with
  *DSDA-Doom v0.26.2, Woof v0.11.40*. Opening line: *not having the shit kicked out of you*.
  **Confirmed.**
- COMPLVL is exactly `boom` (4 bytes, SHA-256
  `81f52337ebb4cb1669bb802c708807dde0519d15cb102a6313d26ad5cd821713`). UMAPINFO (6,311 B, SHA-256
  `ff05be052d932cfd3f5aa326de6cc2ab13de90c8c383d457adf045c30bd0d936`) names MAP30 *You shouldn't
  be here.* (next MAP30, THINGS 10 bytes) and MAP41 *Credits* (next MAP41). Both are excluded from
  progress. MAP99 *Sunset Configuration* (THINGS 102,420 B, next MAP31) is a real secret. MAP29's
  next is MAP31, which skips the dummy MAP30 when UMAPINFO applies. **Confirmed.**
- ZSCRIPT is 529 bytes and, in its own comment, only nudges a vertex on map 25 for GZDoom
  (checksum noted in the lump as `18DB931BB661B295DDB2C78E74CDDB66`). Inert on DSDA-Doom. Embedded
  DEHACKED is 5,327 B; no external patch. **Confirmed.**
- Permission allows reuse and distribution with the text intact. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/hardfest2> includes DSDA-Doom v0.27.5cl9 and DSDA-Doom
  v0.30.0cl9. **Confirmed.**
- Tags: 2023 Top Twelve winner (`cacowards/2023/best2/`); megawad; community project; challenging.
  Not classics (October 2023 is under five years before 2026-12-12). **Proposed.**

## 3. Community Chest 4

- `cchest4.txt`: Title *Community Chest 4*, first release *August 17, 2012*, then 9 September, a
  12 September hotfix, and *October 19, 2012 (second release +)*. The pinned text describes that
  last hotfix (MAP17 100% kills, MAP29 coop, MAP18 trap). Author *Various*, project leader *The
  Green Herring*, *32 maps* by *20* authors, Game *Doom 2*. Engine: *Boom-compatible source ports
  with an increased SEGS limit (PrBoom+ 2.5.1.3 -complevel 9…)*. May not run with Doom2.exe or
  original Boom.exe. DeHackEd *included inside the WAD*. Other files required: *None*.
  **Confirmed.**
- No COMPLVL and no UMAPINFO. MAPINFO, ZMAPINFO and EMAPINFO are present and inert. OPTIONS is an
  Eternity death-exit force. One unnamed level requires the player to die to exit. MAP01–MAP32 and
  MAP35 have real geometry. MAP32's marker lump is 413 bytes of prose; THINGS follows at 27,570
  bytes. MAP35 is a hidden extra (*Midnight Tek Frenzy* in MAPINFO) and is not excluded.
  **Confirmed.**
- Nested `cc4-tex.zip` is 3,775,461 bytes, SHA-256
  `135ea7d912ce037291191e36cdf41f8a274ec0ca7f0843427a3134463e23f972`. Its inner wad has textures
  and no maps. Not declared. **Confirmed.**
- Kept: `cchest4.txt` (21,417) and `changes.txt` (3,986). Distribute with `cchest4.txt` intact; no
  reuse as a base without permission. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/cchest4> is mostly complevel 9 (DSDA-Doom v0.24.2cl9, PRBoom
  v2.5.1.3cl9). A minority of rows say cl17. The recipe follows the author's complevel 9.
  **Confirmed.**
- Tags: 2012 Top Ten as *Community Chest IV*. The recipe cites
  `https://www.doomworld.com/cacowards/2012/` because the catalog linter requires that URL
  shape; the inventory's captured page is `https://www.doomworld.com/19years/best2.php`.
  Megawad, classics, community project. No set-wide difficulty quote, so not challenging.
  **Proposed.**

## 4. Reverie

- `REVERIE.txt`: Title *Reverie*, Release Date *11/14/11* (14 November 2011; month 14 is
  impossible), Author *Michael Jan Krizik*, *32-level megawad for Vanilla Doom 2.exe*, Game
  *Doom 2*. Known bugs: savegame buffer on MAP08 and MAP15, possible HOM on MAP15, possible VPO
  on MAP32. *The .deh file is for vanilla and the .bex is for Boom*. **Confirmed.**
- No COMPLVL, UMAPINFO or MAPINFO. 32 real MAP01–MAP32 maps. Embedded DEHACKED is 2,921 B, SHA-256
  `6bcfbc85792a9cf69fd61d4f30c5dc8546d8580c2157f89c1ccfffdaf475b98b`, a BEX `[STRINGS]` block
  (WhackEd engine config `boom.cfg`) carrying the level names (*stratos gate*, *sewer system*, and
  the rest). External `reverie.deh` is 6,279 B, SHA-256
  `15f6521890dc677eb91429ec5b66c0eb42981134da768465db078b219cca87cb`, a different vanilla `Text`
  patch. There is no `.bex` file in the zip. The recipe loads only the wad so the embedded lump
  is not applied twice. **Confirmed.**
- Distribute with `REVERIE.txt` intact; levels may not be reused as a base. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/reverie> includes DSDA-Doom v0.27.5cl2 and PRBoom
  v2.5.0.9cl2. **Confirmed.**
- Tags: 2011 Top Ten. The recipe cites `https://www.doomworld.com/cacowards/2011/`; the
  inventory's captured page is `https://www.doomworld.com/18years/best2.php`. Megawad and
  classics. One author, and no set-wide difficulty claim. **Proposed.**

## 5. Stardate 20X7

- `sd20x7/sd20x7.txt`: Title *Stardate 20x7*, Release date *05/24/2017* (24 May 2017), Author
  *Ribbiks*, Game *Doom 2*. Advanced engine: *pr-boom+ / zdoom / equivalent*. Description: *9
  Boom-compatible maps (i.e. prb+ cl9)*, *These maps are really god damn hard*, HMP is the intended
  skill, UV is for *hardcore sadomasochists*. *New levels: 11*. *Map #: 01-09 + 31-32*. Licence:
  CC BY-NC-ND 4.0, redistribution allowed with credit, no commercial use, no derivatives.
  **Confirmed.**
- No COMPLVL or UMAPINFO. Real markers: MAP01–MAP10, MAP31, MAP32. MAP10's THINGS lump is 160
  bytes (16 things). MAPINFO sends MAP09 and MAP32 to MAP10 and is inert on DSDA-Doom, so the run
  falls through to ordinary Doom II order, which also reaches MAP10. MUSINFO only changes MAP32's
  music. Embedded DEHACKED is 6,603 B; no external patch. **Confirmed.**
- The author's "9 maps" sentence and the "11 new levels" line disagree with the extra MAP10.
  The recipe does not drop the map and does not tag `episode` (more than nine) or `megawad`
  (fewer than thirty). **Proposed.**
- DSDA: <https://dsdarchive.com/wads/sd20x7> includes DSDA-Doom v0.18.0cl9 and PRBoom
  v2.5.1.4cl9. **Confirmed.**
- Tags: 2017 Top Ten. The recipe cites `https://www.doomworld.com/cacowards/2017/`; the
  inventory's captured page is `https://www.doomworld.com/24years/best3.php`. Classics and
  challenging. **Proposed.**

## 6. Doom 404

- `doom404.txt`: Title *Doom 404*, Release date *1 Dec 2018*, Author *Adam Windsor / Capellan*,
  Game *DOOM2*. *Advanced engine needed: None (complevel 2)*. *Every map was built with 404 lines
  or fewer*. 32 maps. DeHackEd is *included in the wad* and also shipped as a separate file.
  Demos exist *to stop Doomguy navigating maps that aren't there*. Two maps have death exits.
  *May Not Run With: The original German IWAD*. Tested with PrBoom+ 2.5.1.3. Pistol start is *a
  bit more difficult*. **Confirmed.**
- No COMPLVL, UMAPINFO or MAPINFO. 32 real MAP01–MAP32 maps. Embedded DEHACKED equals
  `doom404.deh` (2,739 B, SHA-256
  `27263e91c4e62d62622c4f87349b164d3ffac8160beb129fb44ba7f10085fff5`), strings only. The external
  file is not loaded. **Confirmed.**
- Kept: `doom404.txt` (5,364), `D404MAPS.txt` (21,009), `D404MUS.txt` (1,162). Reuse as a base is
  allowed; distribute with `doom404.txt` unmodified. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/doom404> includes DSDA-Doom v0.29.4cl2 and PRBoom
  v2.5.1.5cl2. **Confirmed.**
- Tags: 2018 runner-up (`cacowards/2018/best3/`); megawad; classics; gimmick from the 404-line
  rule. Not challenging. **Proposed.**

## 7. Interception (alternate for Deus Vult II)

Assigned by the coordinator after the drop (`msg_5b73e09140fd`).

- `intercep.txt`: Title *Interception*, Author *The Interceptors*, Release date *1/16/2013*
  (16 January 2013), *vanilla-compatible megawad for DOOM II*, Game *Doom 2*, 32 maps. The story
  is a distress call from an archaeology site, then military bases, an underground necropolis and
  Hell. Licence CC BY-NC 4.0. **Confirmed.**
- The same file's changelog leads with Version 1.7, which *Added a COMPLVL lump to specify vanilla
  compatibility.* No separate date is given for 1.7, so `original_release` stays 2013-01-16 and the
  `release` label names Version 1.7 without inventing a day. **Confirmed.**
- Archive 3,900,355 bytes, SHA-256
  `07b6a762bec739378fb56b12283e5e3f00d1e14d9aa4d6da1beddc603cb8a35d`. `intercep.wad` 13,246,604 /
  `72f4f8b9121efa32b149b4ce9de50856979de4010587b3daa740910dd72160b4`. `intercep.txt` 29,508 /
  `b2323173a47e03f26908f8872b9b735ede797b6c7a3fa85b6e7086afc479dc0b`. Byte-identical on
  gamers.org, MTU, Berlin and Lethe. **Confirmed.**
- COMPLVL is exactly `vanilla` (7 bytes, SHA-256
  `5296c024e03e439ba3d72c8e432d4f890b3cd0d2c36d67d428aa1e401e675b69`). No UMAPINFO. 32 real
  MAP01–MAP32 maps. ZDoom MAPINFO follows MAP01–MAP30, with MAP15's secret exit to MAP31 and
  MAP31/MAP32 returning to MAP16. That is the built-in Doom II order, so the inert lump does not
  strand the campaign. **Confirmed.**
- Embedded DEHACKED equals `intercep.deh` (6,615 B, SHA-256
  `be62b53f0d17fa85f29e6f10bd4f4f668797a8b65df5666606be958c8d1acd19`). The external file is not
  loaded. **Confirmed.**
- DSDA: <https://dsdarchive.com/wads/intercep> includes DSDA-Doom v0.21.3cl2 and PRBoom
  v2.5.1.3cl2. A few rows use other complevels; the recipe follows the COMPLVL lump.
  **Confirmed** (page read 2026-12-12).
- Tags: 2013 runner-up. The recipe cites `https://www.doomworld.com/cacowards/2013/`; the
  inventory's captured page is `https://www.doomworld.com/20years/best1.php`. Megawad, classics,
  community project. Not challenging. **Proposed.**
- Version 1.7 says visplane crashes were fixed, except rare arch-vile jumps on MAP16 and MAP19.
  **Needs Deck Validation.**

## Screenshots

No `[[screenshots]]` block was added. DoomWiki's API and the Doomworld Cacowards pages returned
HTTP 403, and the `/idgames` text files do not embed an in-game image. A screenshot without a
source URL and permission note would violate D-024, so the files were left out rather than
invented. **Confirmed** for the failed fetches.

## Deck checks still open

Every kept recipe: Doom II IWAD, the named complevel, embedded DEHACKED, load order, gameplay,
audio and map selection on DSDA-Doom 0.30.1. In addition:

- 180 Minutes Pour Vivre: MAP15 secret exit to MAP31 without ZMAPINFO; the optional bonus map
  replaces MAP30 only when enabled; its DECORATE actor does nothing.
- Hardfest 2: UMAPINFO sends MAP29 to MAP31 and MAP99 to MAP31; MAP41 loops; the GZDoom vertex
  nudge on map 25 does not apply. The author tested v0.26.2.
- Community Chest 4: segs limit versus original Boom; one death-exit level whose OPTIONS lump is
  Eternity-only; MAP14's bridge on a hardware renderer; MAP35 still reachable without MAPINFO.
- Reverie: BEX level names at complevel 2; the author's vanilla savegame, HOM and visplane bugs.
- Stardate 20X7: MAP10, which the map-number line omits, and MUSINFO's MAP32 music change.
- Doom 404: the original German IWAD, and the two death exits.
