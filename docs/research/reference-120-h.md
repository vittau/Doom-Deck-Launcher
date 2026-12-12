# Reference research — spec 120 worker H

**Status:** desk research for D-010 catalog recipes · **Gathered:** 2026-12-12
**Workstream:** spec 120 worker H (seven `/idgames` titles, plus Legacy of Rust and Master Levels)
**Scope:** the releases named below, the archive bytes, release text, WAD directories, and the
evidence for base game, complevel and tags. No archive content was executed. No IWAD was
downloaded. Legacy of Rust and Master Levels were not present as local files.

Labels used throughout:

- **Confirmed** — verified from a downloaded archive, its release text, a saved DSDA page, a
  DoomWiki page fetched on this date, or a file already in this repository.
- **Proposed** — a DDL interpretation that still needs review.
- **Needs Deck Validation** — must be exercised on the physical Steam Deck before it is trusted.

## Method

Downloads went to `.scratch/120-h/` (git-ignored). ZIP members were read as data with Python's
`zipfile`. WAD directories and named lumps were parsed read-only with `struct`. Nothing from an
archive was executed.

Each of the seven packages was downloaded in full from three hosts already listed in
`catalog/hosts.toml`, and the three copies of each package were byte-identical (SHA-256):

- `https://www.gamers.org/pub/idgames/<path>`
- `https://mirrors.lug.mtu.edu/idgames/<path>`
- `https://ftp.fu-berlin.de/pc/games/idgames/<path>`

DSDA pages were saved from `https://dsdarchive.com/wads/<short>` on 2026-12-12. Engine cells
below are counts from those saved pages, not a live re-count. DoomWiki articles named in each
section were fetched the same day. `doomwiki.org` image and API requests from this machine
returned HTTP 403 or a Cloudflare challenge, so no screenshot bytes were saved (see Screenshots).

The `vanilla` alias resolves to 3 on `game = "doom"` and 2 on `game = "doom2"`
(`crates/ddl-core/src/catalog/model.rs`, `docs/research/dsda-engine.md`). `boom` is 9 and
`mbf21` is 21. No inspected WAD in this set contains a `COMPLVL` lump, so the alias is the
whole complevel decision.

## Quick reference

| Recipe | Package | SHA-256 | Main WAD | Game / family / alias |
| --- | --- | --- | --- | --- |
| `ultimate-doom-in-name-only` | `udino.zip` 14,864,518 | `8f234c836e332d9ca6114cdef5b99267097d5750f7f59eb2d0cd8e5759d387fb` | `UDINO.wad` 49,613,314 / `d108d4616ce7616b63263fb10853ca2d1067eaadd5427763317d0419d24bc54b` | Doom (Ultimate variants) / limit-removing / vanilla (3) |
| `italo-doom` | `italo.zip` 1,706,048 | `c805451797e4991a373a2ddaf13c87b24a6991577b5069248036ddc979e1288a` | `italo/italo.wad` 5,732,961 / `381d12c6192e4744f2fe4eea077bb5621735ca3900cb699499265010e4bd9755` | Doom II / boom / boom (9) |
| `demonfear` | `dmonfear.zip` 756,547 | `226b40ef8e0d0d691e9ebcff97991dbc752353c5a8100a7cf8445f0e8a7cd71a` | `Dmonfear.wad` 1,938,809 / `6ce8b4b0e602140261a202180dbe7c317453b8f1991985258e503643caf2ee26` | Doom II / vanilla / vanilla (2) |
| `tech-gone-bad` | `e1m8b.zip` 220,162 | `ac2f59b0f7218bad8a3958b87f829191f74f0a1dc327a1c5a9e9ae6fc47bba70` | `e1m8b.wad` 566,157 / `1771ee485a65e1b143032dbbf816ae0aa5c3fdfe56143adfb15ade05432aac5d` | Doom / limit-removing / vanilla (3) |
| `phobos-mission-control` | `e1m4b.zip` 93,472 | `76da2342121be69557c969b866092c00b07514ca69447cd6d09e2a6c9a4b8fa5` | `e1m4b.wad` 237,271 / `c236b55419285421fb62d64f2d6849eebf5e4534dd012590b0342801ee9cf1e3` | Doom / limit-removing / vanilla (3) |
| `neon-overdrive` | `neonover.zip` 31,198,554 | `aacb54e095a84a467a83cdffd642182add72565893b40e6afe7cf8ca8182a2f1` | `NEONOVER.wad` 85,099,703 / `5fb587de7bc6896b587e7893fc662f339b66a7ee85491d2e12c03689bb9bd3a8` | Doom II / mbf21 / mbf21 (21) |
| `formless-mother` | `formless.zip` 36,465,833 | `d55e5b8390f8d742654493626a73de05b8ed805c3d2b15cbecc3ac653726e950` | `Formless.wad` 54,966,351 / `73adcca0e1f8056a2755563bc144e34993ed4082bcf108edc697b5bb7fb3fe49` | Doom II / mbf21 / mbf21 (21) |

Kept text, all `keep = true`:

| Member | Size | SHA-256 |
| --- | --- | --- |
| `UDINO.txt` | 12,358 | `7ed6669936f05472e68c61cb10e6b844d315506d3a19c8e8025d0bcdcd83a58d` |
| `italo/italo.txt` | 2,384 | `7b7bd92067d538860148052430ff69aef53280ab72fd1d6a94a622507fc9fc56` |
| `Dmonfear.txt` | 2,645 | `56db06c6e65b54ca12d474f56f15a0bd7eabf0a6c184991660667d9e46079d59` |
| `Dfearlvl.txt` | 7,617 | `7e4bc1c7bfc0ecb973b98fce9e265cbc66790c403e6cd3baa24f7476496d4ade` |
| `e1m8b.txt` | 2,967 | `6ac2f31058837de368a47d5f64426b64ff95f78a864ade0896c1607a885cdca1` |
| `e1m4b.txt` | 3,060 | `9646de92d04f5183084c556089dafca553c2186265c1eaa097df2505d333f902` |
| `NEONOVER.txt` | 10,545 | `2de8b2b8c0ed512b5bd11cc54786680b641350537a1f72969470c1098ddf2229` |
| `Formless.txt` | 4,706 | `db1c6e6a3d5905e64450e6492b8793972aa7c90bf37e9902e721617d5618e55a` |

No title was dropped. All seven are in a DSDA-Doom family and ship as ordinary zips on the
allowlisted mirrors, with redistribution allowed by the bundled text (non-commercial for Neon
Overdrive; no sale for Demonfear).

## 1. Ultimate Doom in Name Only

**Confirmed.** `udino.zip` contains `UDINO.wad` (PWAD, 560 lumps) and `UDINO.txt`. ZIP timestamps
are 2023-11-29 (WAD) and 2023-11-30 (text). Map markers are E1M1–E4M9 (36). About 40 music-like
`D_*` lumps. Named lumps: `GAMEINFO` 99 B, `MAPINFO` 3,865 B (ZDoom `defaultmap` / `nocrouch` /
`nojump` and per-map music), `UMAPINFO` 915 B. No `DEHACKED` or `COMPLVL`.

`UMAPINFO` sets `D_E4M1`–`D_E4M8` music and `E4M2` `Nextsecret = "E4M9"`. `UDINO.txt` also says
to load a separate `E4_MUS` file on ports without MAPINFO. That file is not in the zip. DSDA-Doom
uses the UMAPINFO entries. The ZDoom `MAPINFO` lump is inert on DSDA-Doom v0.30.0 and later.

`UDINO.txt`: advanced engine "Limit removing"; game "DOOM"; maps "E1M1 to E4M9"; "May Not Run
With: Vanilla due to limits being exceeded"; tested with "DSDA Doom, Crispy Doom"; "All maps are
designed for PISTOL START"; the set is marked difficult and names Resurgence and Scythe 2 as the
preparation. Authors may reuse the contents. Redistribution requires the unmodified text.
`Dehacked/BEX Patch: No`.

**Base game.** E4 requires Ultimate Doom. The recipe uses `game = "doom"` and the three Ultimate
variants already used by other Doom recipes (`doom-1.9ud` and the two KEX Ultimate ids). The
`/idgames` path is under `levels/doom/`, which agrees with the text.

**Complevel.** Limit-removing family, alias `vanilla`, which is 3 on Doom. Supporting demos at
<https://dsdarchive.com/wads/udino> (saved page, 12 engine cells, all DSDA-Doom cl3: v0.27.5,
v0.28.2, v0.29.3, v0.25.6).

**Dates.** The text's release date is 30/11/2023, which matches the inspected text timestamp and
is the final build. DoomWiki *Ultimate Doom In Name Only* (fetched 2026-12-12) dates the first
public release 7 July 2023 and the final idgames upload 6 December 2023. `original_release` is
2023-07-07.

**Tags.** `megawad` (36 maps). `community-projects` (the text credits the UDINO team).
`challenging` (the text's own difficulty warning). `cacowards`: 2023 winner, DoomWiki and
`docs/research/cacowards.md` Top Twelve, page <https://www.doomworld.com/cacowards/2023/>. The
live year page was not re-read; the inventory and DoomWiki were.

**Needs Deck Validation.** Ultimate Doom IWAD, complevel 3, UMAPINFO episode-4 music, the renamed
skill pictures DoomWiki describes, load, gameplay and audio.

## 2. Italo-Doom

**Confirmed.** `italo.zip` contains the directory `italo/` plus `italo/italo.wad` (PWAD, 492
lumps) and `italo/italo.txt`. ZIP timestamps are 2016-01-12. Maps are MAP01–MAP20. About 23
music-like lumps. `DEHACKED` is 719 B and is only a BEX `[STRINGS]` block of map titles (SHA-256
`a2f7fd4c9d075343a162d6ff636cebd9c4b3ae1c8351a1e721fe9800534fb973`). `MAPINFO` is 2,448 B of
ZDoom `nocrouch` / `nojump` map blocks and is inert on DSDA-Doom. No `COMPLVL` or `UMAPINFO`.
There is no external DEH file. The embedded strings travel with the WAD, so the recipe does not
load a second patch.

`italo.txt`: "Boom-compatible"; game "Doom 2"; "MAP01 - MAP20"; "Difficulty Settings: Not
implemented"; tested with "prb+ 2.5.1.4"; release date "01/01/2016"; reuse allowed if the text
travels unmodified.

**Complevel.** Family `boom`, alias `boom` (9). Demos at <https://dsdarchive.com/wads/italo>
(saved page, 398 engine cells) are cl9, including DSDA-Doom v0.30.1cl9 (11 of the saved rows) and
many earlier DSDA-Doom and PRBoom rows.

**Dates.** DoomWiki *Italo-Doom* (fetched 2026-12-12) says "released in January 2016" with no
day. The text's 01/01/2016 is not corroborated by the wiki or by the 2016-01-12 ZIP timestamps,
so `original_release` is year 2016, month 1, with no day.

**Tags.** Not a megawad: 20 maps is under the 30-map rule in `catalog/tags.toml`, even though
DoomWiki calls it a megawad. Not an episode: more than nine maps. `challenging`: DoomWiki says
only Ultra-Violence is usable because MAP01 is filled with cyberdemons on other skills, and
quotes xvertigox (19 June 2019), "each map is brutally crushing and will take a lot of grinding
to beat." `classics`: January 2016 is more than five years before this review, and that DoomWiki
passage is the cited recognition. No `gimmick` tag: the text does not state a play constraint
beyond the unimplemented difficulty settings.

**Needs Deck Validation.** Doom II, boom/9, the embedded title strings, and the MAP01 skill
behaviour.

## 3. Demonfear

**Confirmed.** `dmonfear.zip` contains `Dmonfear.wad` (PWAD, 353 lumps), `Dmonfear.txt` and
`Dfearlvl.txt`. ZIP timestamps are 1999-12-19 (WAD) and 1999-12-18 (both texts). Maps are
MAP01–MAP32. No music-like lumps. No `DEHACKED`, `COMPLVL`, `UMAPINFO` or `MAPINFO`.

`Dmonfear.txt`: author Adam Windsor; "32 short, sharp shocks for Doom 2"; engine "Doom 2";
"MAP01 ---> MAP32"; authors may not build on the levels; redistribution is allowed with the
unmodified text, and the WAD may not be sold. `Dfearlvl.txt` is the level guide. It is kept and
not loaded. DoomWiki notes a 2019 fan music pack that is not in this archive.

**Complevel.** Family `vanilla`, alias `vanilla` (2 on Doom II). DoomWiki *Demonfear* (fetched
2026-12-12) lists port "Vanilla Doom". Demos at <https://dsdarchive.com/wads/dmonfear> (saved
page, 492 engine cells) include Doom II v1.9 and DSDA-Doom cl2 (v0.25.6, v0.28.2 and others).
`https://dsdarchive.com/wads/demonfear` is a 404; the archive short name is `dmonfear`.

**Dates.** DoomWiki dates the idgames release 17 March 2000 and says the set is listed among the
1999 Top 100 WADs of All Time because it compiles Demonfear 1–6 (1995–1999). `original_release`
is the public compilation date 2000-03-17, not the 1999 ZIP timestamps.

**Tags.** `megawad` (32 maps). `classics` (2000 public release, plus that Top 100 listing).

**Needs Deck Validation.** Doom II, vanilla/2, load, gameplay and audio. The guide file is not a
loaded component.

## 4. Tech Gone Bad

**Confirmed.** `e1m8b.zip` contains `e1m8b.wad` (PWAD, 11 lumps, the standard single-map set) and
`e1m8b.txt`. ZIP timestamps are 2016-01-15. The only map marker is E1M8. No music lumps. No
`DEHACKED`, `COMPLVL`, `UMAPINFO` or `MAPINFO`.

`e1m8b.txt`: John Romero; "Limit-removing source ports"; "Jan 15, 2016"; one new level; "Other
files required: Doom1.wad or Doom.wad"; "May Not Run With: Doom2.exe"; authors may not reuse the
map as a base; redistribution requires the unmodified text. The description is the Phobos Anomaly
with the door shut and cracks from hell through the lab.

Local SHA-1 of `e1m8b.zip` is `b66f68a15b8c8f02fd8d92a23040757eae706440`, which matches the
checksum DoomWiki *Tech Gone Bad* publishes (fetched 2026-12-12). DoomWiki dates the release
15 January 2016 and records it as a 2016 Cacowards winner (the 23rd Annual Cacowards). The same
award is in `docs/research/cacowards.md` §2016, with the archived year page under `/23years/`
rather than `/cacowards/2016/`. The recipe cites <https://www.doomworld.com/cacowards/2016/> as
the stable year URL and records that the live page was not re-read.

**Base game and complevel.** `game = "doom"` with empty variants: E1M8 runs on registered Doom
and Ultimate Doom. Shareware stays unplayable through the IWAD table, not through this recipe.
Family `limit-removing`, alias `vanilla` (3). Demos at <https://dsdarchive.com/wads/e1m8b>
(6 engine cells) are PRBoom cl3 and one Crispy Doom row. No DSDA-Doom engine cell is on the
saved page. The readme's "drag onto ZDoom" line is a convenience, not the port requirement.

**Tags.** `episode` (one map). `cacowards` as above. `classics` (2016-01-15 plus that Cacoward).

**Needs Deck Validation.** Doom IWAD selection, vanilla/3, load, gameplay and audio.

## 5. Phobos Mission Control

**Confirmed.** `e1m4b.zip` contains `e1m4b.wad` (PWAD, 11 lumps) and `e1m4b.txt`. ZIP timestamps
are 2016-04-26. The only map marker is E1M4. No music lumps and no `DEHACKED`, `COMPLVL`,
`UMAPINFO` or `MAPINFO`.

`e1m4b.txt`: John Romero; "Limit-removing source ports"; "April 26, 2016"; tested with "ZDoom
2.7.1, PrBoom, Doomsday, Crispy Doom"; "May Not Run With: Doom2.exe"; no reuse as a base;
redistribution requires the unmodified text. The description is the Command Control remake whose
rooms change as the computers wake up.

Local SHA-1 of `e1m4b.zip` is `562245983caf0d1f4efddda7b83e4b68e132f79e`, which matches DoomWiki
*Phobos Mission Control* (fetched 2026-12-12). DoomWiki dates the release 26 April 2016. It does
not give this map its own Cacoward; the 2016 award named in the Tech Gone Bad article is for
that map.

**Base game and complevel.** Same as Tech Gone Bad: `game = "doom"`, empty variants,
limit-removing, `vanilla` (3). Demos at <https://dsdarchive.com/wads/e1m4b> (8 engine cells)
include PRBoom cl3, DSDA-Doom v0.19.7cl3, DSDA-Doom v0.27.5cl3 and one Crispy Doom row.

**Tags.** `episode` only. No `cacowards` tag. No `classics` tag: 2016 is old enough, and the
sources read here do not cite a separate honor beyond the map's own article.

**Needs Deck Validation.** Doom IWAD selection, vanilla/3, load, gameplay and audio.

## 6. Neon Overdrive

**Confirmed.** `neonover.zip` contains `NEONOVER.wad` (PWAD, 2,611 lumps) and `NEONOVER.txt`.
The text timestamp is 2025-05-02. The WAD timestamp is 2025-12-16. Maps are MAP01–MAP16. About
20 music-like lumps.

Named lumps, hashed from the WAD bytes:

| Lump | Size | SHA-256 |
| --- | --- | --- |
| `DEHACKED` | 14,947 | `b1512983fd76ae1e6104f6e1a749ecfa42da8db7903c453afe4a5b61853e436e` |
| `UMAPINFO` | 3,126 | `3aa509d5b3fee368441e6a1584e7eda1a1ad0bba9e937423fa6cc01c8faf2a64` |
| `DECORATE` | 454 | `3ec92b85207043c5a5f60f1cb346565e345fe0433f3f66df445c2a4d2ab9b674` |
| `SNDINFO` | 134 | `ef5de34adaaeffd9e50beef81f71d2357ffef00e8038a5d8f42d636c95933c4b` |

`DEHACKED` declares Doom version 21. `UMAPINFO` names MAP15 "End Credits" (`next = "MAP16"`) and
MAP16 "Deja Vu" (`next = "MAP15"`). No `COMPLVL`. `DECORATE` and `SNDINFO` are GZDoom extras.
The monster changes the text describes live in `DEHACKED`, which DSDA-Doom applies from the
loaded WAD. The recipe does not load an external patch and does not depend on DECORATE.

`NEONOVER.txt`: "MBF21 + UMAPINFO Compatible Source port"; "April 20, 2025"; "15 meticulously
crafted maps" by eight mappers, plus the secret the WAD actually contains; "Designed for pistol
start"; tested in "DSDA, Nugget Doom, and GZDOOM"; custom palette "Synthaze"; CC BY-NC 4.0.
Authors named in the recipe are the eight mappers DoomWiki lists: AshtralFiend, Wo0p, Daniel M.
Hill, Colton Murchison, Treehouseminis, stochastic, Djoga, mancubian_candidate.

**Complevel.** Family `mbf21`, alias `mbf21` (21). This is the author's requirement, the
DEHACKED version, and the demo record. Demos at <https://dsdarchive.com/wads/neonover> (32 engine
cells) are all DSDA-Doom cl21 (v0.29.4, v0.29.3, v0.28.2). The saved page has no v0.30.1 row.
DECORATE being present is not a drop: the port the author requires, and the port the demos use,
is DSDA-Doom at cl21.

**Dates.** DoomWiki *Neon Overdrive* (fetched 2026-12-12) dates the first release 18 April 2025
and the final idgames upload 22 December 2025. The text says April 20, 2025. `original_release`
is 2025-04-18. The inspected WAD timestamp is the later build.

**Tags.** `cacowards`: 2025 winner, DoomWiki and `docs/research/cacowards.md` §2025,
<https://www.doomworld.com/cacowards/2025/>. `community-projects`: the eight mappers. Not a
megawad (16 maps). Not an episode (more than nine).

**Needs Deck Validation.** Doom II, mbf21, embedded DEHACKED, UMAPINFO progression, and the
custom palette. The text asks GZDoom players to use the software renderer for that palette.

## 7. Formless Mother

**Confirmed.** `formless.zip` contains `Formless.wad` (PWAD, 425 lumps) and `Formless.txt`. The
text timestamp is 2024-10-22. The WAD timestamp is 2024-11-05. Maps are MAP01–MAP04 and MAP31.
About 7 music-like lumps.

`DEHACKED` is 6,592 B, SHA-256
`c7fbbcbaa5b9f8b1c5ac90aac254711bc45b0f45cec4b00dd09d40926f80c6ef`, and declares Doom version
21. `UMAPINFO` is 428 B, SHA-256
`e4dda693a953648d4d9a5d10a30b56c32bf653fc9f3ffc6abc813dda915ae76b`. It names the five maps and
sets MAP04 `nextsecret = "MAP31"`, with MAP31 `next = "MAP04"`. No `COMPLVL`, `MAPINFO`,
`DECORATE` or `ZSCRIPT`.

`Formless.txt`: "MBF21"; "10-22-2024"; author Treehouseminis; five maps; "dark, very red"; UV
"can also get oppressive" and players who struggle with late Sunlust on UV should start on HMP;
"There is a path in MAP04 that leads to MAP31"; tested with "DSDA 0.281, nugget doom 3.2.0"
(the text's own spacing); CC BY 4.0. The text also asks GZDoom players to enable an MBF21
compatibility option. That note is for GZDoom. DSDA-Doom's mbf21 complevel is the level the
demos use.

**Complevel.** Family `mbf21`, alias `mbf21` (21). Demos at <https://dsdarchive.com/wads/formless>
(28 engine cells) are DSDA-Doom cl21, mostly v0.29.x, plus four rows labelled v0.19.7cl21.

**Dates.** DoomWiki *Formless Mother* (fetched 2026-12-12) dates the first release 22 October
2024 and the final idgames upload 10 November 2024. `original_release` is 2024-10-22, which
matches the text.

**Tags.** `episode` (five maps). `cacowards`: 2024 runner-up, DoomWiki and
`docs/research/cacowards.md` §2024, <https://www.doomworld.com/cacowards/2024/>. `challenging`:
the author's UV / late-Sunlust note. No pistol-start flag: the text does not ask for one.

**Needs Deck Validation.** Doom II, mbf21, embedded DEHACKED, the MAP04 secret exit, load,
gameplay and audio.

## 8. Legacy of Rust (player-supplied)

**Confirmed from pages, not from bytes.** No `id1.wad` was on this machine (Steam `common` and
`~/Downloads` were searched; the only nearby commercial add-ons were SIGIL files).
`docs/research/iwad-identification.md` §1.5 lists `id1.wad` as the Legacy of Rust PWAD in the
DOOM + DOOM II layout and records no SHA-256 for it. The recipe therefore follows
`catalog/no-rest-for-the-living.toml` with one difference: `known_sha256` is empty, so an import
is accepted only with the unknown-hash warning. DDL does not download or bundle the file.

DoomWiki *Legacy of Rust* (fetched 2026-12-12):

- Authors: id Software, Nightdive Studios, MachineGames. Spearheaded by Xaser Acheron. Released
  8 August 2024 with DOOM + DOOM II.
- IWAD: Doom II. Ports: "ID24-compatible, MBF21-compatible".
- Sixteen maps in two sections of eight. Lump names are MAPxx. The Vulcan Abyss is MAP01–MAP07
  plus secret MAP15. Counterfeit Eden is MAP08–MAP14 plus secret MAP16. MAP99 is "Test Map
  Please Ignore".
- Files: `id1.wad` (PWAD), `id1-mus.wad`, `id1-res.wad`, `id1-tex.wad`, and `id1-weap.wad`
  ("DEHACKED patch for the Legacy of Rust weapons").
- Notes: "The intermission screens and animated skies only work in source ports that are
  ID24-compliant. All other features work in MBF21-compliant source ports."
- The 2024 Cacowards mention is a "special feature", not a winner or runner-up. The recipe
  does not use the `cacowards` tag. Sixteen maps is neither an episode nor a megawad, and 2024
  is not five years old, so there is no `classics` tag either.

DSDA <https://dsdarchive.com/wads/id1> (saved page, title "Legacy of Rust", 254 engine cells) is
overwhelmingly DSDA-Doom cl21. One row is DSDA-Doom v0.30.1cl21: Map 99 UV Max by -Lambda-,
0:34.86, file `lor99m034.zip`, demo id 132741. `docs/research/dsda-engine.md` records accepted
complevel words through `mbf21` (21) and does not document an ID24 complevel. The recipe
therefore uses `game = "doom2"`, family `mbf21`, alias `mbf21`, and excludes MAP99 from the
progress total because DoomWiki names it a test map.

The import instructions name `id1.wad` only. The weapons file is a separate DEHACKED patch.
Loading it would be a second component, and this desk did not inspect its bytes, so it is not
part of the recipe. The same is true of `id1-mus.wad`, `id1-res.wad` and `id1-tex.wad`.

**Needs Deck Validation.** Import flow, Doom II, mbf21 gameplay, missing ID24 intermission
screens and animated skies, and the fact that the new weapons are not in the imported file.
No redistribution is claimed.

## 9. Master Levels for DOOM II — no recipe

**Finding.** The current player-supplied flow, as `catalog/no-rest-for-the-living.toml` uses it,
is one user-supplied file with one `maps` member and optional known hashes from inspected bytes.
Master Levels does not fit that shape on the evidence available here, and the task forbids a
schema or code change. No `master-levels.toml` was written.

What the sources actually say:

- DoomWiki *Master Levels for Doom II* (fetched 2026-12-12): released 26 December 1995. The CD
  contains twenty WAD files and 21 levels, because `TEETH.WAD` holds two maps (The Express
  Elevator to Hell and Bad Dream). Most PC slots are map 1. The original DOS release has no
  single progression; DOOM-IT, and later port menus, load one WAD at a time. The level table
  names `ATTACK`, `CANYON`, `CATWALK`, `FISTULA`, `COMBINE`, `SUBSPACE`, `PARADOX`, `SUBTERRA`,
  `GARRISON`, `BLACKTWR`, `VIRGIL`, `MINOS`, `NESSUS`, `GERYON`, `VESPERAS`, `MANOR`, `TTRAP`,
  `TEETH` (two maps), `BLOODSEA` and `MEPHISTO`.
- The same article describes later single-file presentations (`MASTERLEVELS.WAD` in Crispy Doom
  and Classic RBDOOM 3 BFG, and a Master Levels episode in the Unity and KEX ports). It does not
  publish a SHA-256, and it does not say whether the KEX menu is UMAPINFO (which DSDA-Doom
  reads) or a port-specific MAPINFO.
- `docs/research/iwad-identification.md` §1.5 and §4 list both the 20 classic PWADs and a KEX
  `masterlevels.wad`, and record no hash for either. No copy of either form was on this machine.
- <https://dsdarchive.com/wads/masterlevels> is a 404 (saved page, 2026-12-12). There is no demo
  row to show a DSDA-Doom complevel for a single file.

A recipe that imported one unhashed `masterlevels.wad` would claim a file this desk has not
opened. A recipe with twenty exclusive user-supplied components would not be the NERVE shape the
spec requires, and there are still no inspected hashes. Both stop here.

## Screenshots

No screenshot was committed. D-024 wants an in-game frame with `SOURCES.toml` provenance.
DoomWiki's page images for Ultimate Doom in Name Only, Italo-Doom, Demonfear, Neon Overdrive,
Formless Mother and Legacy of Rust are title screens (`UDINO_title.png`, `Italo-Doom_title.png`,
`Demonfear-title.png`, `Neon_Overdrive_title.png`, `Formless_Mother_title.png`,
`Legacy_of_Rust_title.png`). Title screens are the wrong frame even if the bytes had downloaded.

Two in-game page images were identified and then refused:

- Tech Gone Bad: <https://doomwiki.org/w/images/e/e1/E1m8b-start.png>
- Phobos Mission Control: <https://doomwiki.org/w/images/1/15/E1m4b-start-arena.png>
  (DoomWiki caption "Start of Phobos Mission Control")

`curl` to both URLs, with a browser user agent and a DoomWiki referer, returned HTTP 403 on
2026-12-12. The DoomWiki API responses saved under `.scratch/120-h/web/` are Cloudflare
challenge pages, not image metadata. No permission to redistribute a screenshot was invented,
and no substitute image was drawn.

## Open Deck checks

Every kept recipe is **Needs Deck Validation** for IWAD selection, the recorded complevel, load
order, gameplay and audio. In addition:

- Ultimate Doom in Name Only: UMAPINFO episode-4 music, and the renamed skill pictures.
- Italo-Doom: MAP01 on skills below Ultra-Violence.
- Neon Overdrive: custom palette, and inert `DECORATE` / `SNDINFO`.
- Formless Mother: MAP04 secret exit to MAP31.
- Legacy of Rust: unknown hash, ID24 cosmetics absent on DSDA-Doom, weapons file not imported,
  MAP99 excluded from progress.
- Master Levels: no recipe, for the reason in §9.
