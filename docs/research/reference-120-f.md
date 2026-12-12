# Reference research — Pagodia, Deus Vult, Bloodstain, Fractured Worlds, Piña Colada, Firefly, In the Doghouse

**Status:** desk research for D-010 catalog recipes · **Gathered:** 2026-12-12
**Workstream:** spec 120 worker F
**Scope:** the seven `/idgames` releases named below. No archive content was executed and no IWAD was downloaded.

Labels used throughout:

- **Confirmed** — verified from the downloaded archive, its release text, a saved DSDA demo page, or pinned DSDA-Doom notes already in this repo.
- **Proposed** — a DDL interpretation that still needs review.
- **Needs Deck Validation** — must be exercised on the physical Steam Deck before it is trusted.

## Method

Downloads went to `.scratch/120-f/` (git-ignored). ZIP members were read with Python's `zipfile`. WAD directories, linedef specials and named lumps were parsed read-only with `struct`. Nothing from an archive was executed.

Each package was downloaded in full from three hosts already in `catalog/hosts.toml`:

- `https://www.gamers.org/pub/idgames/<path>`
- `https://mirrors.lug.mtu.edu/idgames/<path>`
- `https://ftp.fu-berlin.de/pc/games/idgames/<path>`

All three copies of each package were byte-identical (size and SHA-256). Other allowlisted mirrors were not fetched. No host was added.

DSDA demo pages were saved under `.scratch/120-f/web/` on 2026-12-12. Counts below are from those saved pages, not from a later live reload. Cacoward roles are from `docs/research/cacowards.md`. The live `https://www.doomworld.com/cacowards/<year>/` pages returned HTTP 403 in this session, and Wayback fetches timed out, so the canonical URL is cited from that inventory.

Screenshot hunt, same session: `www.doomworld.com`, the idgames API, `doomwiki.org`, `moddb.com` and `static.doomworld.com` returned HTTP 403, including a previously used Doomworld static URL. `web.archive.org` page and CDX fetches timed out. `bloodstain.ic.cz` returned 404. None of the seven zips contain an image. Only Piña Colada had a reachable in-game image, via IGDB URLs linked from `https://ocean-of-games.com/game/269685/pina-colada`. The other six recipes omit `[[screenshots]]` and the UI falls back to painted art (D-024).

## Quick reference

| Recipe | Archive | Package bytes / SHA-256 | IWAD | Family / complevel | Maps kept in progress |
| --- | --- | --- | --- | --- | --- |
| `pagodia` | `levels/doom2/p-r/pagodia.zip` | 4,654,693 / `7be3b98c…a3e9` | Doom II | vanilla / `vanilla` (2) | MAP01–MAP09; MAP10 excluded |
| `deus-vult` | `levels/doom2/Ports/d-f/dv.zip` | 6,346,017 / `754c07bd…590d` | Doom II | limit-removing / `vanilla` (2) | MAP01–MAP05 |
| `bloodstain` | `levels/doom2/Ports/megawads/bstain.zip` | 11,661,669 / `ba5f3d0f…de8a` | Doom II | limit-removing / `vanilla` (2) | MAP01–MAP32 |
| `fractured-worlds` | `levels/doom2/Ports/d-f/fw.zip` | 14,298,788 / `18db2647…99bc` | Doom II | boom / `boom` (9) | MAP01–MAP07, MAP16, MAP31, MAP32 |
| `pina-colada` | `levels/doom2/Ports/megawads/pinacola.zip` | 29,946,482 / `eb6c53f8…387a` | Doom II | boom / `boom` (9) | MAP01–MAP24 |
| `firefly` | `levels/doom2/Ports/d-f/firefly.zip` | 10,690,116 / `b8061bb5…bf3e` | Doom II | mbf21 / `mbf21` (21) | MAP01–MAP08 |
| `in-the-doghouse` | `levels/doom2/Ports/megawads/doghouse.zip` | 22,511,684 / `58b47865…7ca8` | Doom II | boom / `boom` (9) | MAP01–MAP24, MAP31, MAP32; MAP25 excluded |

None of the seven were dropped. Each allows redistribution, uses a zip on the existing allowlist, and targets a DSDA-Doom family.

## 1. Pagodia

**Confirmed.** Authors in `pagodia.txt`: Aurelius, Bobby, Egg Boy, Juza, Skronkidonk, T.WILL, ZeMystic. Both text files say release date 04/28/2022. The idgames file date 2022-05-23 is a later upload. `original_release` is 2022-04-28.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `pagodia.wad` | 13,070,465 | `63ab0f44907c6ce40360ad7476c9d15aa7a366d66ff53d6d238a8feacc55907d` | yes |
| `pagodia.txt` | 2,908 | `7835895c72e412c01aa73bc574285931d6c901d1fcadb5e91850565afa98a8d0` | kept |
| `README.TXT` | 17,640 | `e947cd6616352c6113bda4027332d80fd4ebec981377d5f1ef8cafc9a7b2236d` | kept |

`pagodia.txt` is CC BY-NC-SA 4.0. `README.TXT` is CC BY 4.0. Both allow redistribution with credit. They disagree on commercial use and share-alike, so both files are kept unmodified.

Map markers: MAP01–MAP10. `README.TXT` lists MAP01–MAP09. MAP10 has five things (a player start and four pillars) and no exit line. It is excluded from progress. No `COMPLVL`, `UMAPINFO` or `MAPINFO` lump. Embedded `DEHACKED` is 8,702 bytes and byte-identical to the external `pagodia.deh` (`734c3bea81d6cdae6c5a31e515b211605787601e8f0e8e9ed3ffc7bffe74bf1a`), so the external file is not a member.

**Complevel.** The authors say the set was designed for Chocolate Doom and DSDA-Doom at complevel 2. The saved DSDA page `https://dsdarchive.com/wads/pagodia` has 79 demos, all marked cl2 (65 DSDA-Doom, 14 PRBoom; the most common engine tag is DSDA-Doom v0.24.3cl2). Family vanilla, alias `vanilla`, which resolves to 2 on Doom II. MAP06 has six linedefs of special 1023. The authors still name Chocolate Doom, so the family stays vanilla; those lines are a Deck check.

**Tags.** Episode: the authors' list is nine maps. Cacowards: 2022 runner-up (`docs/research/cacowards.md` §2022, `https://www.doomworld.com/cacowards/2022/`). Community projects: seven named mappers. Not classics (under five years). Not megawad.

## 2. Deus Vult

**Confirmed.** Author Huy Pham. `DV.txt` says release date May 25th, 2004. `original_release` is 2004-05-25.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `DV.wad` | 15,579,841 | `7590204a40e84051e351700b41b87e01a9ddfadd5541498a0114173b74b97deb` | yes |
| `DV.txt` | 13,641 | `629f47e4a38529aee943f178c7de2bdcb9f73ea91d2121b09661a5b8c8ec8a10` | kept |

The zip also contains demo `.lmp` files. They are not members and are not loaded. Permission: no map reuse without permission; redistribute with `DV.txt` intact.

Map markers: MAP01–MAP05. MAP05 is MAP01–MAP04 joined (41,467 sidedefs, 4,195 monsters). No `DEHACKED`, `COMPLVL`, `UMAPINFO` or `MAPINFO`. No linedef special above 141.

**Complevel.** `DV.txt` asks for a limit-removing port for maps 01–04 and a port that can hold 65,536 sidedefs for map 05. Family limit-removing, alias `vanilla` (2 on Doom II). The saved wad page `https://dsdarchive.com/wads/dv` mixes older PRBoom demos, a few ZDoom v2.0.63 demos, and DSDA-Doom demos at cl2 and cl9 (six of the DSDA-Doom demos are v0.29.4cl2). The map 05 page has DSDA-Doom v0.29.4 demos at cl9 (two) and cl2 (one). The 2004 sentence that map 05 ran only in ZDoom is older than those demos. **Needs Deck Validation:** performance of MAP05, and whether the 2004 PrBoom sound caveat still applies.

**Tags.** Episode: five maps. Cacowards: 2004 runner-up (`https://www.doomworld.com/cacowards/2004/`). Classics: 2004 plus that award. Challenging: the author writes that difficulty holds up to the extremes of Hell Revealed and that skill 4 needs knowledge of the map. Not megawad. Not community-projects.

## 3. Bloodstain

**Confirmed.** Author Pavel Tvrzník. `BStain.txt` and `BStainfo.txt` both say 01/01/2016, and the zip timestamps are that day. `original_release` is 2016-01-01.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `BStain.wad` | 32,573,881 | `78515ea8a0e95eab3baeeafcc13741bd4953875b192c7df1143196a04e5599a1` | yes |
| `BStain.txt` | 2,462 | `3b46548914545627e61ad908b87c005e8c8920bdb8c596ea438a9226ecac93db` | kept |
| `BStainfo.txt` | 35,711 | `35f879ba8cbe3f86a0b0173f3d9d724476fb56be7456dd2b5b8326dfa03aeffa` | kept |

Permission: no reuse as a base; redistribute with `BStain.txt` intact.

Map markers: MAP01–MAP32. No linedef special above 141, no sector special above 18, vanilla nodes. No `COMPLVL` or `UMAPINFO`. ZDoom `MAPINFO` is 6,808 bytes (titles, skies, music) and is inert in DSDA-Doom v0.30.1 (`docs/research/dsda-engine.md`). Embedded `DEHACKED` is 8,649 bytes and is not loaded a second time.

**Complevel.** The author first says MAP30 would be Boom, then writes that the idea was abandoned and the map stayed limit-removing. The bytes agree with the later sentence. `BStainfo.txt` recommends complevel 2 and says other levels were not fully tested. Family limit-removing, alias `vanilla` (2). The saved page `https://dsdarchive.com/wads/bstain` has 57 cl9 demos and 14 cl2 demos (54 PRBoom, 17 DSDA-Doom). The recipe follows the author's tested level. **Needs Deck Validation:** MAP32's sky, which the author says is red in PrBoom without MAPINFO.

The soundtrack compiles tracks from other sources. The licence text says permissions were obtained.

**Tags.** Megawad: 32 maps. Cacowards: 2016 runner-up (`https://www.doomworld.com/cacowards/2016/`). Classics: 2016 plus that award. Not challenging. Not community-projects.

## 4. Fractured Worlds

**Confirmed.** Lead author Nirvana. Secret maps by Scotty (MAP31) and Insane_Gazebo (MAP32). `FW.txt` says 19/10/2021. Day 19 cannot be a month, so this is 19 October 2021. The idgames file date 2021-11-28 is later. `original_release` is 2021-10-19, which is more than five years before 2026-12-12.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `FW.wad` | 40,185,265 | `d5fbaa34d0bf0f7980806d0e8666349958633419a1d81d5d08a666bf00d58ddf` | yes |
| `FW.txt` | 4,761 | `dacfd9d61f5b48eb7c4a1ac95d10f47338961c9a14c39eec6c94b41856b32261` | kept |
| `FW_Extra_Info.txt` | 17,716 | `c32dcd5bc41e2177ca4e5b1cbe28eab28374c6175f1356d3b12fb55333b65245` | kept |

Licence: CC BY-NC 4.0. Redistribution with credit is allowed.

Map markers: MAP01–MAP07, MAP16, MAP31, MAP32. The author counts nine maps and says MAP16 is the same as MAP07. The two markers match on thing and sidedef counts. Both are large maps with exit special 271, so neither is excluded. No `COMPLVL`. Embedded `DEHACKED` is 5,899 bytes. `DECORATE` is 74 bytes and only replaces the lost soul with a no-kill-count copy (`actor LostSoul_NoKillCount`). It is not a requirement. ZDoom `MAPINFO` is 1,597 bytes and is inert. Extended linedef specials are present (highest seen 32209).

**Complevel.** `FW.txt`: "Boom compatible (cl9)". Tested with PrBoom-Plus and DSDA-Doom 21.3. "May Not Run With: ZDaemon, ZDoom" — not the engine DDL launches. The saved page `https://dsdarchive.com/wads/fw` has 72 demos, all cl9, including DSDA-Doom v0.30.1cl9 (one) and v0.21.3cl9 (six). Family boom, alias `boom` (9).

**Tags.** Episode: nine distinct maps. Cacowards: 2021 Top Twelve page 2 winner (`https://www.doomworld.com/cacowards/2021/`). Classics: 2021-10-19 plus that award. Not community-projects: one lead plus two guest secret maps. Not challenging: the text only mentions some challenging set pieces. Not megawad.

## 5. Piña Colada

**Confirmed.** Authors in `pinacola.txt`: myolden, Weird Sandwich, Death Bear, Shawny, ViolentBeetle, Peccatum Mihzamiz, LordEntr0py, Steve88, Muumi, BluePineapple72, Danlex. The text says 10/01/2023. The author's Doomworld thread "Piña Colada - Now on idgames!" is dated 1 October 2023 (`https://www.doomworld.com/forum/topic/140427-pina-colada-now-on-idgames/`), so the date is US month/day. DoomWiki records a first version on 2 October 2023 and the idgames upload on 5 November 2023. `original_release` is 2023-10-01. The live thread returned HTTP 403; the date and the design quote below are from the indexed post, repeated on the Ocean of Games page.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `pinacola.wad` | 94,669,498 | `3d2cc918c17b69b07115c18bdb7f162de5dfce68839f0282524c5f0e10638830` | yes |
| `pinacola.txt` | 3,015 | `c46b6e6312ea97c039e67ee8cdd4866a08e0a2a9e8253d663cc0a975d42ea65f` | kept |

Licence: CC BY 4.0, including commercial use with credit.

Map markers: MAP01–MAP24. Embedded strings name MAP24 "Credits". It has a player start, monsters (including cyberdemons) and an exit, so it is not excluded. No `COMPLVL`. Embedded `DEHACKED` is 2,328 bytes: WhackEd header `Doom version = 21`, `Patch format = 6`, `[STRINGS]`, pink-torch frames, and `FRAME 766 = NULL`. `GAMEINFO` is 109 bytes (`STARTUPTYPE = "Hexen"`) and is a GZDoom startup block. `MUSINFO` is 29 bytes (`MAP24` / `D_THEDA3` / `PMPCSONG`). DSDA-Doom v0.30.1 MUSINFO support was not confirmed from source in this session. **Needs Deck Validation.**

**Complevel.** `pinacola.txt`: "Boom format", "May Not Run With: Ports that don't support Boom format", "Tested With: DSDA Doom". The saved page `https://dsdarchive.com/wads/pinacola` has 70 demos, all cl9, including one DSDA-Doom v0.30.0cl9. The recipe follows that Boom evidence, not the DEHACKED header's version 21. Extended linedef specials are present. Family boom, alias `boom` (9).

**Tags.** Cacowards: 2023 Top Twelve page 1 winner (`https://www.doomworld.com/cacowards/2023/`). Community projects: the Pineapple Under the Sea team. Gimmick: the 1 October 2023 post states three requirements — no more than 75 monsters per map; maps should be short, dense and interconnected; maps should contain a death exit on Ultra-Violence. `pinacola.txt` also mentions death exits. Thing counts in this inspection were not filtered by skill, so they are not a check of the 75 cap. Not episode, not megawad (24 maps), not classics.

**Screenshots.** Two in-game views, resized with `scripts/lean-image.sh` to 1280×720 JPEG (112,784 and 114,868 bytes, both under 192 KiB):

| File | Source URL | Page | Credit |
| --- | --- | --- | --- |
| `01.jpg` | `https://images.igdb.com/igdb/image/upload/t_1080p/scot5b.png` | `https://ocean-of-games.com/game/269685/pina-colada` | Piña Colada team |
| `02.jpg` | `https://images.igdb.com/igdb/image/upload/t_1080p/scot5a.png` | same page | Piña Colada team |

Originals were 1920×1080. The pink torches in `01.jpg` match the Danlex credit in `pinacola.txt`. No separate image licence was found. Provenance is in `crates/ddl/ui/assets/screenshots/pina-colada/SOURCES.toml`.

## 6. Firefly

**Confirmed.** Author eater29. `firefly.txt` says 14/11/24. Day 14 cannot be a month, and the zip timestamp is 2024-11-14. `original_release` is 2024-11-14.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `firefly.wad` | 30,713,252 | `57d8a6ce730f08468bec63c6292aab43e9e614ed20f717a88bab26ca2c5bec00` | yes |
| `firefly.txt` | 3,381 | `e86970b7710cd10c410e39a159d5bfb524bb138fc1254f61bf1cee665ee09c37` | kept |
| `firefly_credits.txt` | 12,239 | `dfbad4ac9bf42bf0814e0859fc8212e54616aec9a1f05ed226fcfe56a5faf6b0` | kept |

Licence: CC BY-NC-SA 4.0.

Map markers: MAP01–MAP08. The author counts "7 + 1 exit map". MAP08 ("The Boundless Burning Sea") has 114 things, no monsters, one exit line (special 271) and 12,044 sidedefs. It is an intended finish, so it is not excluded. `COMPLVL` is exactly the five bytes `mbf21` (SHA-256 `c4a1ae0a1646c496a000b54ef58f22539f1c74e1f8432eeff3a56f6c90ed1280`). Embedded `DEHACKED` is 2,767 bytes and gives the cyberdemon that replaces the spiderdemon 1,000 health. No external `.deh`. ZDoom `MAPINFO` is 993 bytes and is inert. Extended specials include MBF21 lines (highest seen 29208).

**Complevel.** `firefly.txt`: "MBF21-compatible (-cl 21)", tested dsda-doom 0.27.0+ at complevel 21. The saved page `https://dsdarchive.com/wads/firefly` has 70 demos, all cl21, including two DSDA-Doom v0.30.1cl21. Family mbf21, alias `mbf21` (21). The author says every map is meant to be played from a pistol start, so the recipe sets that typed suggestion.

**Tags.** Episode: eight maps. Cacowards: 2024 runner-up (`https://www.doomworld.com/cacowards/2024/`). Challenging: "difficult, chaotic slaughter", UV intended, later maps "quite abusive". Not classics. Not community-projects.

**Needs Deck Validation:** MAP07 is described as performance-heavy ("Use OpenGL!"). Conveyor speed on other ports is a known bug in the text.

## 7. In the Doghouse

**Confirmed.** Author line: "Arbys550 (Donovan Myers)". The recipe uses Donovan Myers. `doghouse.txt` says 05/01/2025. `Info.txt`'s zip date is 2025-05-01, the WAD is 2025-05-07 and `doghouse.txt` is 2025-05-13, so 5 January does not fit. `original_release` is 2025-05-01.

| Member | Bytes | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `doghouse.wad` | 53,559,313 | `a928aab84574c84ad781fc34178ebe86ef2b30efc94fa1e42294e5f35e3b9f2f` | yes |
| `doghouse.txt` | 4,018 | `1c34883e2b08bf8e9e55687558186d3457f59f361ce9073b30509d2b3928098f` | kept |
| `Info.txt` | 21,991 | `d1a2577321aef05cd4f674f71a74db464f93830be79b400eddedf29da78879ce` | kept |

Permission: authors may reuse the contents; redistribution requires `doghouse.txt` unmodified. The music list in `doghouse.txt` names existing classic-rock recordings. The licence says permissions were obtained.

Map markers: MAP01–MAP25, MAP31, MAP32 (27). The author calls MAP25 the credits map. Embedded `HUSTR_25` is "CONGRATS!". The map has three things (a player start, a Romero head, and one other) and an exit. It is excluded from progress. The other 26 maps stay. No `COMPLVL`, `UMAPINFO` or `MAPINFO`. Embedded `DEHACKED` is 3,096 bytes of map names and intermission text. Extended Boom specials are present (highest seen 27784). MAP20 has about 16,069 monsters and 65,410 sidedefs. MAP18 has 65,528 sidedefs. MAP21 has 10,775 things.

**Complevel.** `doghouse.txt`: "Boom (complevel 9)". Tested DSDA-Doom 0.27.5, Zandronum 3.1 and GZDoom 4.10.0. "May Not Run With: Chocolate Doom". The saved page `https://dsdarchive.com/wads/doghouse` has 70 demos, all cl9, including four DSDA-Doom v0.30.1cl9 and 42 v0.29.4cl9. Family boom, alias `boom` (9).

**Tags.** Cacowards: 2025 Top Twelve page 1 winner (`https://www.doomworld.com/cacowards/2025/`). Challenging: `Info.txt` says the set "starts easy but gradually ramps up into hardcore slaughter", that maps 20–24 "will probably be inaccessible to most players on hard", and that hard "is intended for expert players who have already beaten the WAD on medium". Not megawad (26 campaign maps). Not episode. Not classics. Not community-projects.

**Needs Deck Validation:** performance of MAP18 and MAP20.

## Dropped titles

None. Every assigned archive is a zip, is byte-identical on three allowlisted mirrors, allows redistribution, and names a DSDA-Doom family that the saved demo pages also use.
