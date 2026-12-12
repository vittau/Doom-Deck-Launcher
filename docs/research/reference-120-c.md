# Reference — spec 120 worker C

**Gathered:** 2026-12-12. **Tester:** DDL desk research. **Engine pin:** DSDA-Doom v0.30.1 (catalog convention; alias numbers from `docs/research/dsda-engine.md` and D-030). Gameplay is **Needs Deck Validation**. Nothing from these archives was executed.

Labels: **Confirmed** = read from the downloaded bytes, the author's text, or a page fetched in this session. **Proposed** = not used for a recipe decision below.

## Method

Each archive was downloaded in full from `https://www.gamers.org/pub/idgames/` and again from `https://mirrors.lug.mtu.edu/idgames/` and `https://ftp.fu-berlin.de/pc/games/idgames/`. All three copies of each file were byte-identical (size and SHA-256). Those three hosts are already in `catalog/hosts.toml`. No other host was added.

Zip members were listed in memory. Paths were the names stored in the zip. WAD directories were parsed (PWAD magic, lump count, directory). Map markers are `MAP##` lumps. `COMPLVL` bytes were read. Linedef specials above 141 and Boom generalized ranges (`0x2F80`–`0x7FFF`) were counted per map. Sector types above 20 were counted. Text files were extracted and read. No member was executed, including `deutex.exe` inside Epic 2's nested `stuff.zip`.

DSDA demo pages were fetched on 2026-12-12 (HTTP 200). A demo row is supporting evidence of an engine and complevel string already on that page. It does not replace the author's text. Cacowards year and role come from `docs/research/cacowards.md` (Wayback inventory read 2026-10-19). Those year pages were not re-fetched live: `doomwiki.org` returned HTTP 403, and Wayback page fetches and CDX queries timed out.

Embedded `DEHACKED` handling follows `docs/research/dsda-engine.md`: `-deh` patches are applied after the WAD-embedded lump. Where the external patch is byte-identical to the embedded lump, the recipe does not load it a second time. ZDoom `MAPINFO` / `ZMAPINFO` handling follows `docs/research/dsda-stats.md`: arbitrary ZDoom MAPINFO is not authoritative for Doom mapsets.

## 1. Plutonia Revisited Community Project (`plutonia-revisited-community-project`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/Ports/megawads/prcp.zip` | Spec 120. **Confirmed** bytes below. |
| Package | 5,180,022 bytes, SHA-256 `f4c836d17edf5842ae22bb52a92649b31cd102b92b0640845150d2dd528bce6f` | Three mirrors, byte-identical. |
| Title / author / date | Plutonia: Revisited Community Project; Various; `19/04/2011` | `PRCP.txt`. Day/month: month 19 is impossible. First public release 2011-04-19. |
| Base game | **Plutonia** | `PRCP.txt` `Game: Plutonia`. `PRCPINFO.txt`: "Plutonia.wad is a definite prerequisite" and a `chocolate-doom -iwad plutonia.wad` example. The `/idgames` `levels/doom2/` path is not evidence. |
| Family / complevel | vanilla / `vanilla` (4 on Plutonia) | `PRCPINFO.txt`: "designed to be vanilla compatible". No `COMPLVL` lump. |
| Maps | 32: `MAP01`–`MAP32` | WAD directory and `PRCP.txt` `New levels: 32`. |
| DEHACKED | Embedded 5,396 bytes, SHA-256 `f6baf7e68c6999a41ac1e918bbe31c0b0f2c9efdee824e489eb5c0d946a1a397` | Byte-identical to external `PRCP.deh`. Not loaded twice. |
| Other lumps | `MAPINFO` 4,998 bytes (ZDoom; comment says it is based on Plutonia 2's MAPINFO). No `UMAPINFO`, `COMPLVL`, `DECORATE`. | WAD directory. |
| Linedefs | No special above 141 | Map scan. |
| DSDA | 247 demos, including `DSDA-Doom v0.29.4cl4` and `v0.25.6cl4` | <https://dsdarchive.com/wads/prcp> read 2026-12-12. The page's file link is under `/files/wads/plutonia/`, which matches the text and is not itself the evidence. |

Kept members: `PRCP.txt` (2,041 / `e92c192f78ead663178dec70daef992d5dd251f8ddc3ecd5b6f8a76b69cd0c8c`), `PRCPINFO.txt` (50,103 / `27fd3e0c1176b3fd2980135c71dc1a8498092f858b1f46736213860f2f1a5e01`). Map WAD: `PRCP.wad` 15,409,097 / `42225da303861573cf70752be6e3f374e5fcb09a084763cbb40b95705a0e523b`.

Permission (**Confirmed**, `PRCP.txt`): no use as a base for modification; redistribution allowed if `PRCP.txt` is included unmodified. Two `.ico` files in the zip are icons, not in-game views, and are not recipe members.

`PRCPINFO.txt` warns that MAP05's yellow-key area may cause a visplane overflow. Map names in section 4.1 run from Stonewall and Temple of Cetza through Slaughter Zone and Wicked Garden to In the Eye of the Beholder.

Tags: `cacowards` 2011 Top Ten winner, <https://www.doomworld.com/cacowards/2011/>; `megawad` (32); `classics` (2011 plus that award); `community-projects` (Author: Various and the PRCPINFO contributor list).

## 2. 1x1 (`1x1`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/Ports/megawads/1x1.zip` | Spec 120. |
| Package | 45,414,309 / `2c26583c8de1d0e699dbc2764f381456c2abd0d74a1bc138ad67c38d3616ff0f` | Three mirrors. |
| Title / date | 1x1; final `9/24/2023` (RC1 `8/12/2023`) | `1x1.txt`. Month/day: the same file's `8/12/2023` is only valid as month/day. |
| Authors | The 23 names in the `Author` line of `1x1.txt` | **Confirmed**. |
| Base game | Doom 2 | `1x1.txt` `Game: Doom 2`. |
| Family / complevel | mbf21 / `mbf21` (21) | `COMPLVL` lump is the five bytes `mbf21`. The text says "MBF21 Compatible Port" and "MBF21 (-complevel 21)", and "May Not Run With: Anything not MBF21 or UMAPINFO compatible". |
| Maps | 25 markers: `MAP01`–`MAP22`, `MAP31`–`MAP33` | WAD directory. The text counts 24 maps (`Map01-21, 31-33`) plus one credits map. |
| UMAPINFO | 4,852 bytes | Level names, intermission text, secret exits. No `episode` blocks. `MAP22` is "Thanks for Playing!" and its `next` is `map22`. |
| DEHACKED | Embedded 16,470 bytes. No external patch. | WAD directory. |
| DSDA | 241 demos; 240 of the listed rows are DSDA-Doom at complevel 21, including `DSDA-Doom v0.29.4cl21` | <https://dsdarchive.com/wads/1x1>. |

Kept: `1x1.txt` (4,069 / `6dbf001576a63e4fa4bcdc727b6425ff7e4f0b5efe7a5d6a504ea7bca43d0530`), `1x1_extra_info.txt` (42,635 / `13f4a9228c60bb7a381b7a9abbd261c311df8b732ecc9ff0ea0a0e92303f2505`). Map WAD: `1x1.wad` 108,047,266 / `7b8c4b72f9815971ed35a7a6c6c9f7784a718d2e654b59d7c8639f1a329a1305`.

Permission (**Confirmed**): Creative Commons Attribution-NonCommercial 4.0. Copying and redistribution are allowed with credit, a link to the license, and a note of changes. Commercial use is not allowed. That allows a non-commercial launcher redistribution; it does not forbid redistribution. <http://creativecommons.org/licenses/by-nc/4.0/>.

The extra text says episodes are "very loosely defined, only really separated by intertexts". The UMAPINFO lump has intertexts and no episode blocks, so the recipe does not prescribe a warp. Pistol starts are "intended but not required" (`1x1.txt`); the recipe records that as the profile suggestion.

Tags: `cacowards` 2023 runner-up, <https://www.doomworld.com/cacowards/2023/>; `community-projects` (the text calls it a community project); `gimmick` ("the maps only use 1 texture and 1 flat, with the exception of a single switch texture and F_SKY"); `challenging` ("from around early Sunlust difficulty to absolutely batshit crazy"). Not `classics`: 2023-09-24 is under five years before 2026-12-12. Not `megawad`: 25 slots, below 30.

## 3. Community Chest 3 (`community-chest-3`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/Ports/megawads/cchest3.zip` | Spec 120. |
| Package | 12,386,203 / `d23c6ad4a59e48e89b914510d783e767bc1fd92f74d85bd2b0aad0769faaedb1` | Three mirrors. |
| Dates | Original `11/22/2007`, rerelease `11/26/2007` | `cchest3.txt`. The archive is the rerelease (`changes.txt`, "Second Release"). First public release is 2007-11-22. Month/day: day 22 cannot be a month. |
| Base game | Doom 2 | `Game: Doom 2`. |
| Family / complevel | boom / `boom` (9) | "Advanced engine needed: Boom (and any Boom-compatible engine)". No `COMPLVL` lump. Demos in the text were recorded with Boom 2.02. |
| Maps | 32: `MAP01`–`MAP32` | WAD directory and the credits' map list. |
| DEHACKED | Embedded 13,133 bytes, SHA-256 `5d0da91b7aa35bb9c41486066914ac737b027bc4aac373192b0af1e004277f5f` | Byte-identical to `cchest3.bex`. The text says the external file is for Boom 2.02 and is unnecessary when the port reads the internal lump. Not loaded. |
| Linedefs | Generalized Boom specials are present (floors, ceilings, doors, locked doors, lifts, stairs, plus extended numeric types) | Map scan. Consistent with the Boom statement. |
| DSDA | 230 demos, including `DSDA-Doom v0.25.6cl9` | <https://dsdarchive.com/wads/cchest3>. |

Kept: `cchest3.txt` (13,501 / `3c8d490a6547e4eac238db3e6f301d87aea7595ac995ffd162846f032c71925d`), `changes.txt` (1,570 / `b1f84ba87b7872fac2ad0fc4b8895fdfb38a17d05cc33767df8c2d98cb5b9bbc`). Map WAD: `cchest3.wad` 42,056,792 / `9d1791ed52424a7ae6f7979cf437cf4e9d5c0d5df37d24569bf378c9ff4c136b`.

Permission: the standard "may not use as a base; may distribute with this text unmodified" block, plus a GothicDM texture credit. Project leader Andy Leaver; 20 mappers are named in the credits.

Author limitations kept in the recipe: sky transfers that do not work in Boom (cosmetic); MAP28's bridge is an intentional software effect that shows as a hall of mirrors in OpenGL; a ZDoom 2.1.7 voodoo-doll bug in MAP03 "does not occur in any other source port".

Tags: `cacowards` 2007 Top Ten, <https://www.doomworld.com/cacowards/2007/>; `megawad`; `classics`; `community-projects`.

## 4. Unholy Realms (`unholy-realms`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/megawads/ur.zip` | Spec 120. |
| Package | 9,292,587 / `44db4e81a785031cbad4b32531debf9e51847515ff8a1103592dc6f87b93b117` | Three mirrors. |
| Author / date | Brian Knox; November 16, 2013 | `ur.txt`. Five guest mappers are mentioned; the author field is one person. |
| Base game | DOOM2 | `Game: DOOM2`. |
| Family / complevel | limit-removing / `vanilla` (2 on Doom II) | "Advanced engine needed: Limit-Removing". "Tested With: PrBoom+ with -complevel 2". "May Not Run With: Doom2.exe, Chocolate Doom, etc." |
| Maps | 32: `MAP01`–`MAP32` | WAD directory. The loaded file is `ur_final.wad`, not the `ur.wad` name in the text. |
| DEHACKED | Embedded 6,256 bytes. No external `.deh` in the zip. | WAD directory. |
| Linedefs | One generalized floor special, 24720, on one `MAP31` linedef. No other special above 141. | Map scan. Complevel 2 does not activate generalized floors. The author's stated test remains complevel 2. |
| DSDA | 230 demos, including `DSDA-Doom v0.25.6cl2` | <https://dsdarchive.com/wads/ur>. |

Kept: `ur.txt` (2,869 / `e1512543fe9b8adc25682c3e513f4b7cd426a216ddcdcde5eeb482f449ab8f03`), `urinfo.txt` (19,921 / `61ebb325400a08f57905548bd9da98a9ff9493e34335ffbfc2cbee955aa9013f`), `cc4-tex.txt` (1,092 / `343865bb496efa59adac928ff313572e58c7e732c777c80ec1be16ebd2242b42`, Community Chest 4 texture credits, which `ur.txt` points at). Map WAD: `ur_final.wad` 29,236,097 / `a1fdde9c087b700f24ed6f7911ef910ce09eb748ac21aaf75c5e962f42c368ed`.

`urinfo.txt` describes 32 mid-sized maps: MAP01–MAP11 at a Plutonia-like difficulty, MAP12–MAP20 outdoors for "grizzled, veteran Doomers", MAP21–MAP30 highly difficult without pushing into slaughter except for one or two maps. Music is credited to PRIMEVAL. Textures come from the Community Chest 4 resource wad.

Tags: `cacowards` 2013 Top Ten, <https://www.doomworld.com/cacowards/2013/>; `megawad`; `classics`; `challenging` (the sentence quoted above). Not `community-projects`: one author plus guests, not a community-team release.

## 5. Congestion 1024 (`congestion-1024`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/Ports/megawads/1024.zip` | Spec 120. |
| Package | 3,757,369 / `20a96780cf6162036170aa82a3c3513e13e0747516d5bb5b320b7b821d856765` | Three mirrors. |
| Date | 25th November, 2005 | `1024.txt`. |
| Base game | Doom2 | `Game: Doom2`. |
| Family / complevel | limit-removing / `vanilla` (2) | The text does not give a complevel number. It says the maps use "Doom2.exe linedef actions, sector specials" and were tested with ZDoom 2.0.98 and PRBoom 2.02, and "May not run with: Anything apart from PrBoom and Zdoom compatible ports." No `COMPLVL` lump. No linedef special above 141. Five sectors use type 21. The limit-removing convention supplies `vanilla`. |
| Maps | 32: `MAP01`–`MAP32` | WAD directory and "Levels Replaced: MAP01 - MAP32". No `DEHACKED`. |
| DSDA disagreement | DSDA-Doom rows on the demo page are complevel 9, including `DSDA-Doom v0.21.3cl9` (49 of the listed rows) | <https://dsdarchive.com/wads/1024>, 218 demos. Cited as supporting evidence that the set runs in DSDA-Doom, not as a reason to override the text. **Needs Deck Validation** which complevel matches the authors' PRBoom 2.02 test. |

Kept: `1024.txt` (15,121 / `e9a6fa20b87ca30c23b8904de3e419fe7e3c10b5c00b1b738cf32ce1a947e951`). Map WAD: `1024.WAD` 11,469,954 / `6d3cd2475642fa483830722c5657b39d58962594d96e4cce3e6aa60a6fc22a35`.

The design constraint (**Confirmed**): "32 maps no bigger than 1024 X 1024. Some maps have areas outside the 1024 X 1024 block but they are not part of the playing area." "The idea was to focus on quick and fun gameplay." Pistol starts: "These maps are all playable from pistol start. To enjoy the utmost 1024 experience this is recommended." The recipe sets the profile suggestion.

Permission: the standard redistribution block. Team leader Thomas "Lutrov71" Lutrov; the mapper list is in `1024.txt`. "Some minor bugs may occur if using PRBoom."

Tags: `cacowards` 2005 Top Ten, <https://www.doomworld.com/cacowards/2005/>; `megawad`; `classics`; `community-projects`; `gimmick` (the 1024 constraint). Not `challenging`: the set is described as quick and fun, even though a few individual maps are called hard.

## 6. Jenesis (`jenesis`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/Ports/megawads/jenesis.zip` | Spec 120. |
| Package | 6,665,129 / `8ab8f60fc3a92bdd7d819932abfe9eacb8e3bdbe0cf2dfc38ce70fe6fa0a26c0` | Three mirrors. |
| Author / date | James "Jimmy" Paddock; "This megawad was released on 28 November 2011" | `jenesis.txt`. The same file says this is the final part of a series and does not date the earlier partial releases. The recorded date is the complete megawad's stated day. |
| Base game | Doom 2 | `Game: Doom 2`. |
| Family / complevel | boom / `boom` (9) | "a 32-level megawad for Boom" and "May Not Run Well With... Any complevel below 9". No `COMPLVL` lump. |
| Maps | 32: `MAP01`–`MAP32` | WAD directory. |
| DEHACKED | Embedded 9,007 bytes. No external patch in the zip. | WAD directory. The text credits a new monster and a new boss to DEHACKED work. |
| Other lumps | `ZMAPINFO` 4,752 bytes begins `defaultmap { nojump nocrouch }`. `EMAPINFO` 4,377 bytes is commented "Eternity MAPINFO" and carries level names. No `UMAPINFO` or `COMPLVL`. | Lump bytes. |
| Linedefs | Generalized Boom specials are present | Map scan. Consistent with complevel 9. |
| DSDA | 207 demos, including `DSDA-Doom v0.27.5cl9` | <https://dsdarchive.com/wads/jenesis>. |

Kept: `jenesis.txt` (18,476 / `4b06ca94cdec6b66a78725683923e93a2c18395a832fa452f27ef8e3a5e7bf94`). Map WAD: `jenesis.wad` 21,026,425 / `0d7d8705515aa7316ee7d8b09dfb93cad2b2607564b0bf03ef3fb6dfe7d89620`.

Permission (**Confirmed**): authors may modify or reuse the contents, but "You MAY NOT include any of these maps in your own megawads." Redistribution is allowed if `jenesis.txt` is included unmodified. That still allows this launcher to download the unmodified archive.

The opening maps in the level list are a Phobos treatment plant, a canal, an oasis facility, a garden terminal, a submerged refinery and a waystation, written as a homage to Memento Mori, Hell Revealed, Alien Vendetta, Requiem and Scythe. The author says MBF and Eternity were not fully tested.

Tags: `cacowards` 2011 Top Ten, <https://www.doomworld.com/cacowards/2011/>; `megawad`; `classics`. Not `community-projects` (solo).

## 7. Epic 2 (`epic-2`)

| Field | Value | Evidence |
| --- | --- | --- |
| Archive | `levels/doom2/megawads/epic2.zip` | Spec 120. |
| Package | 17,293,561 / `678c6dc804687f1bd68f82b739ed75ae3fde0c867be4abbf3311908ee945de4c` | Three mirrors. |
| Author / date | Alexander "Eternal" S.; November 25, 2010 | `epic2.txt`. |
| Base game | DOOM2 | `Game: DOOM2`. |
| Family / complevel | vanilla / `vanilla` (2) | "All levels are designed for vanilla Doom2. Recommended engines: prBoom-plus with -complevel 2". Tested with glboom-plus 2.5.0.7 and chocolate-doom. No linedef special above 141. No `COMPLVL` lump. |
| Maps | 32: `MAP01`–`MAP32` | WAD directory. |
| DEHACKED | Embedded 3,526 bytes | WAD directory. |
| ZMAPINFO | 5,637 bytes, with `clearepisodes` and `nojump` / `nocrouch` | Not used as the DSDA progression source. The markers are ordinary `MAP01`–`MAP32`. |
| Not loaded | `epic2gl.wad` 1,034,848 / `bc335abf4aaf2198245f439d5db88354e21c9ee262de920276173046ffd48773` | The text says to add it after `epic2.wad` for hi-res skies on OpenGL ports. Its only notable lump is `GLDEFS` (87 bytes). Optional and not part of the DSDA load. |
| Not loaded | `stuff.zip` 82,081 / `dfdc5e2a4c0a6a21cc28de87173d0833a3e9b553de7c13c43412f4ea583f257b` | Nested authoring files, listed below. Not a recipe member. |
| DSDA | 200 demos, including `DSDA-Doom v0.29.4cl2` | <https://dsdarchive.com/wads/epic2>. |

Kept: `epic2.txt` (4,413 / `c7fd2e4c07cb2ead8ccc0c2ee01c9c5eeccf57b48193dd891c77eea16fd9335a`). Map WAD: `epic2.wad` 37,243,712 / `d0a0b34fb6f718f381a77b883bdf248395eea1c9291f59b498431488f159f35a`.

`stuff.zip` members, hashed and not executed:

| Member | Size | SHA-256 |
| --- | --- | --- |
| `original_water.wad` | 32,940 | `76f82f9118b8ebc4c0117b70435920facedb4a85a0ef32a6ba04157ac6d4beb7` |
| `doom2.txt` | 77 | `d40e4923e78e1fbe1038073b574ea4c0131e9cc0f77003548498092de1242cdc` |
| `epic2.deh` | 6,372 | `d4994a51d088f08c02960dedec421b0a91079a052fbbbd19b062905f343a99e9` |
| `deutex.exe` | 177,727 | `27ce7ad5c2fbb17e80032e961d714cc3542f2dbb4107d89b94332dc52bba94ed` |

`deutex.exe` was not run. `epic2.deh` is larger than the embedded `DEHACKED` lump and is not loaded. `doom2.txt` is the 77-byte line `Before using with doom2.exe you need to append sprites: deutex -as epic2.wad`. That is a build note stored beside the tool, not the player instructions: `epic2.txt` says no other files are required. The recipe follows `epic2.txt` and does not run deutex. The released `epic2.wad` already has an `SS_START`/`SS_END` sprite block (2,690 lumps total), so the build note is not a missing player step.

Known bugs in `epic2.txt`: savegame buffer overflows on maps 14, 26, 28, 29 and 31, and disappearing sprites on maps 26 and 29, with DOOM2.EXE. Permission is the standard redistribution block.

Tags: `cacowards` 2010 Top Ten, <https://www.doomworld.com/cacowards/2010/>; `megawad`; `classics`. Not `community-projects` (one author).

## Screenshots

No compliant in-game screenshot was saved. `doomwiki.org` returned HTTP 403. Wayback fetches of the seven Cacowards pages (60 second timeout each) and CDX queries for the old `NNyears/images/` directories and for `static.doomworld.com/pages_media/*1x1*` (35 second timeout each) all timed out. The archives contain no in-game JPEG or PNG. PRCP's `.ico` files are icons. `TITLEPIC` lumps were not used: a title picture is not an in-game view. The recipes omit `[[screenshots]]`. The painted fallback remains. This is **Confirmed** as an absence of a retrieved image, not as a claim that no image exists.

## Dropped titles

None. All seven releases state a DSDA-Doom family (vanilla, limit-removing, Boom, or MBF21 with UMAPINFO), use zip archives on hosts already in `catalog/hosts.toml`, and allow redistribution with the credits text kept. 1x1's CC BY-NC 4.0 allows non-commercial redistribution.

## Open Deck checks

- Every recipe: IWAD selection, complevel, load order, music, graphics and whether the embedded DEHACKED names appear.
- Plutonia Revisited: MAP05 visplane warning; ZDoom MAPINFO must not be required to start the 32 maps.
- 1x1: complevel 21 and UMAPINFO secret exits; whether MAP22 (credits, `next` loops to itself) should count as a finished map; pistol starts are intended but not required.
- Community Chest 3: Boom sky transfers stay cosmetic; MAP28's OpenGL hall of mirrors.
- Unholy Realms: the single MAP31 generalized floor at complevel 2; Map27 node-builder note.
- Congestion 1024: DSDA demo rows use complevel 9 while the recipe uses the vanilla alias (2). Confirm which matches the authors' PRBoom 2.02 test. Five sectors use type 21. Pistol starts are the recommendation.
- Jenesis: map titles if they live only in ZMAPINFO/EMAPINFO; the author did not fully test MBF or Eternity.
- Epic 2: DOOM2.EXE savegame overflows on five maps; play from `epic2.wad` alone, without `epic2gl.wad`.
