# Reference research — 2002: A Doom Odyssey, Resurgence, Swift Death, Community Chest 2, Capybara, Whispers of Satan and Sepia

**Status:** desk research for D-010 catalog recipes · **Gathered:** 2026-12-12
**Workstream:** spec 120 worker B
**Scope:** the seven `/idgames` releases named below: archive bytes, release text, WAD lumps, and the evidence for each recipe. No archive content was executed and no IWAD was downloaded.

Labels used throughout:

- **Confirmed** — verified from the downloaded archive, its release text, a pinned DSDA-Doom source note already in this repository, or a DSDA demo page read on 2026-12-12.
- **Proposed** — a DDL interpretation that still needs review.
- **Needs Deck Validation** — must be exercised on the physical Steam Deck before it is trusted.

## Method (reproducible)

Downloads went to `.scratch/120-b/` (git-ignored, never committed). ZIP members were read as data with Python's `zipfile`. WAD directories were parsed read-only with `struct`. Nothing was extracted as a program and nothing was executed.

Primary copies came from `https://www.gamers.org/pub/idgames/`. The same paths on `https://mirrors.lug.mtu.edu/idgames/` and `https://ftp.fu-berlin.de/pc/games/idgames/` were downloaded in full. All three hosts are already in `catalog/hosts.toml`. For every title the three files have the same size and the same SHA-256. **Confirmed.**

DSDA pages were read as HTML from `https://dsdarchive.com/wads/<file>`. Engine and complevel are concatenated in table cells, for example `DSDA-Doomv0.30.1cl9`. Counts below are from those pages on 2026-12-12.

ZDoom `MAPINFO` and `GAMEINFO` are inert in the pinned engine. DSDA-Doom v0.30.0 removed ZDoom MAPINFO support; the readers that remain are the legacy, UMAPINFO and Hexen readers. That release note is already quoted in `docs/research/reference-087-a.md`. **Confirmed** (repository citation, not re-fetched this session).

## Screenshots

None of the seven archives contains a JPEG, PNG or GIF member. Author texts do not give a screenshot URL that this session could fetch. `doomworld.com`, `static.doomworld.com` and `doomwiki.org` returned HTTP 403 to `curl`, and Wayback fetches of the Cacowards pages timed out. No screenshot was invented. The recipes omit `[[screenshots]]`. The painted card fallback applies. **Confirmed** as an absence, not as a claim that no picture exists.

## Quick reference

| | 2002: A Doom Odyssey | Resurgence | Swift Death | Community Chest 2 |
| --- | --- | --- | --- | --- |
| Recipe id | `2002-a-doom-odyssey` | `resurgence` | `swift-death` | `community-chest-2` |
| Original release | 2002-07-23 (txt timestamp; wad is 2004-07-30) | 2014-09-22 (final fix 2015-02-03) | 2015-11-11 | 2004-12-06 (text says December 2004) |
| Authors | Paul Corfiatis and seven others | Josh Sealy, Darkwave0000 | franckFRAG, JCD, Memfis | Cadman and the Community Chest 2 authors |
| `/idgames` path | `levels/doom/Ports/megawads/2002ado.zip` | `levels/doom2/Ports/megawads/resurge.zip` | `levels/doom2/Ports/megawads/swideath.zip` | `levels/doom2/Ports/megawads/cchest2.zip` |
| Package bytes / SHA-256 | 4,352,277 / `8a7bcb6f…5e24f` | 13,860,290 / `4d3e4bfe…59aaa` | 1,586,524 / `54f52b19…29125` | 8,915,095 / `db6bbb7f…34b54` |
| Main WAD | `2002ado.wad`, 13,098,973 B | `Resurge.wad`, 41,402,553 B | `swideath.wad`, 5,297,832 B | `Cchest2.wad`, 27,884,804 B |
| IWAD | Ultimate Doom | Doom II | Doom II | Doom II |
| Family / complevel | limit-removing / `vanilla` (3) | Boom / `boom` (9) | Boom / `boom` (9) | Boom / `boom` (9) |
| Maps | 37 (`E1M1`–`E4M9`, `E5M1`) | 32 (`MAP01`–`MAP32`) | 32 (`MAP01`–`MAP32`) | 32 (`MAP01`–`MAP32`) |
| Tags | `challenging`, `megawad` | `cacowards`, `challenging`, `classics`, `megawad` | `cacowards`, `challenging`, `classics`, `megawad` | `cacowards`, `classics`, `community-projects`, `megawad` |

| | Capybara | Whispers of Satan | Sepia |
| --- | --- | --- | --- |
| Recipe id | `capybara` | `whispers-of-satan` | `sepia` |
| Original release | 2022-09-11 | 2009-09-15 (coop fix through 2009-12-12) | 2023-03-23 (members timestamped 2023-09-21/22) |
| Authors | Nefelibeta and the Capybara contributors | Paul Corfiatis, Kristian Aro | Petyan, with four guest mappers |
| `/idgames` path | `levels/doom2/Ports/megawads/capybara.zip` | `levels/doom2/Ports/megawads/wos.zip` | `levels/doom2/Ports/megawads/sepia.zip` |
| Package bytes / SHA-256 | 12,550,478 / `cf0afbae…189ba` | 11,434,706 / `b9caf90c…9bd21` | 17,843,395 / `07c4d7b7…abb5d` |
| Main WAD | `capybara.wad`, 36,836,195 B | `WOS.wad`, 37,101,320 B | `sepia.wad`, 45,831,728 B |
| IWAD | Doom II | Doom II | Doom II |
| Family / complevel | Boom / `boom` (9) | Boom / `boom` (9) | MBF21 / `mbf21` (21) |
| Maps | 23 (`MAP01`–`MAP21`, `MAP31`, `MAP32`) | 36 (`MAP01`–`MAP35`, `MAP99`) | 34 (`MAP01`–`MAP34`) |
| Tags | `cacowards`, `challenging`, `community-projects` | `cacowards`, `classics`, `megawad` | `cacowards`, `gimmick`, `megawad` |

Full SHA-256 values are in each section and in `crates/ddl-core/tests/catalog_120_b.rs`. Every package uses the three mirrors above. No title was dropped.

---

## 1. 2002: A Doom Odyssey (`2002-a-doom-odyssey`)

### 1.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom/Ports/megawads/2002ado>. **Confirmed.**
- `2002ado.txt`: *"Title: 2002 A DOOM ODYSSEY"*, *"Game: THE ULTIMATE DOOM"*, *"A 4 episode megawad"*, *"4 all new challenging episodes"*, *"Demos Replaced: ALL - All recorded with Doom v1.9"*, *"Minimum: Doom v1.9"*. The text recommends Boom, PRBoom, ZDoom, MBF or Legacy because of visplane and savegame limits. **Confirmed (quoted).**
- The text has no release-date line. The txt member is timestamped 2002-07-23. The wad member is timestamped 2004-07-30. `original_release` uses the earlier public file date. **Confirmed** (ZIP timestamps). The day is **Proposed** as the first public day because the text itself does not name it.
- Authors named in the text: Paul Corfiatis, Chris Hansen, Kristian Aro, VIRGIL (the Doom Poet; the text says this is a nickname), Sam Woodman, Rory Habich, Anthony Soto, Joseph Pallai. **Confirmed.**
- Permission: *"Authors MAY NOT use these levels as a base to build additional levels."* Redistribution is allowed if `2002ado.txt` stays intact. **Confirmed (quoted).**

### 1.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| `www.gamers.org`, `mirrors.lug.mtu.edu`, `ftp.fu-berlin.de` | 4,352,277 | `8a7bcb6f760ddfd9c9c56416ff014fa43bc4ad3fb2b549df14835e981c45e24f` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `2002ado.wad` | 13,098,973 | `da930fbe431441a09c223dd823f412110aa44cf9e378fa2ccecd314631775216` | no |
| `2002ado.txt` | 7,903 | `d1f17d2c914dd1572cf7cb6223b05e2e9ece6ba9624bad725994e82730ad50e5` | yes |

### 1.3 Lumps and complevel

PWAD, 894 lumps. Map markers: `E1M1`–`E4M9` and `E5M1` (37). `E5M1` has 236 things. Music: 31 `D_*` lumps. No `COMPLVL`, `UMAPINFO`, `ANIMATED` or `SWITCHES`. **Confirmed.**

Two lumps are named `DEHACKED`. The first is 6,581 bytes and begins `Patch File for DeHackEd v3.0`. The second is 80 bytes, binary (it contains the strings `IZNOGOOD`, `PWAD_DIR`, `ORIGINAL` and `DOOM`), SHA-256 `e1986c88cf0951cb7743b7c37b9126406c6ab8d171200af3aa8f5192e7a25fea`. It is not a text patch and is not loaded as a separate file. **Confirmed.** Whether DSDA-Doom applies that second lump is **Needs Deck Validation**.

A 6,645-byte ZDoom `MAPINFO` names the maps and sets `E2M5` `secretnext` to `E5M1`. That lump is inert in DSDA-Doom v0.30.1. **Confirmed** (bytes plus the v0.30.0 citation above).

The text targets Ultimate Doom and records demos on Doom v1.9, while warning that v1.9 hits visplane limits. Family is limit-removing and the complevel alias is `vanilla`, which resolves to 3 on Ultimate Doom. Registered Doom has no episode 4, so the recipe lists the three Ultimate variants used by `no-end-in-sight`. **Confirmed** (text and variant list). Whether the menu still offers `E5M1` is **Needs Deck Validation**.

<https://dsdarchive.com/wads/2002ado> (title "2002 A DOOM ODYSSEY", file `/files/wads/doom/93/2002ado.zip`) had 448 demo rows: 428 at complevel 3, 10 at 17, 8 at 2 and 2 at 9. DSDA-Doom v0.30.1 appears twice, both `cl3`. PRBoom rows are overwhelmingly `cl3`. **Confirmed.** A second page, `/wads/2002ado_2002`, points at `/files/wads/doom/5105/2002ado.zip` and was not hashed. It is not this recipe.

### 1.4 Tags

- `megawad`: 37 map markers, above 30. **Confirmed.**
- `challenging`: the text's "challenging episodes" and "test you're skill". **Confirmed (quoted).**
- Not `classics`. No award page or feature article could be read (`doomwiki.org` returned 403). Demo volume on DSDA is not that citation.
- Not `cacowards`. The Cacowards began in 2004 (`docs/research/cacowards.md`).

---

## 2. Resurgence (`resurgence`)

### 2.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/resurge>. **Confirmed.**
- `Resurge.txt`: *"Author: Josh Sealy with Guest Mapper Darkwave0000"*, *"Release date: 22-09-2014 ('final final' fix updated on 3-02-2015)"*, *"Game: Doom 2"*, *"Advanced engine needed: Boom Compatible Ports"*. Both ZIP members are timestamped 2015-02-02. `original_release` is 2014-09-22. **Confirmed.**
- The text says the wad "is meant to be hard and challenging" and describes "challenging maps" and slaughter set-pieces. Section notes say original Boom or MBF can crash, and recommend GlBoom or PrBoom-plus. "Jump-strafing" in the text means run plus sidestep, not the jump key. **Confirmed (quoted).**
- Permission: authors may not use the contents as a base. Redistribution requires `Resurge.txt` intact. **Confirmed.**

### 2.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 13,860,290 | `4d3e4bfed4a1b6c21a764379fbc394fd660cab602e276102f2feaceb35259aaa` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `Resurge.wad` | 41,402,553 | `b27bf385627303bceebce519eb8063956a4f7278e4f296e09b4d3420150f7b5d` | no |
| `Resurge.txt` | 27,709 | `430924f8731235c349078dd467a48f9cbe96daf6e6aba232a2ae9a207276ce5d` | yes |

The wad filename is case-exact `Resurge.wad`. **Confirmed.**

### 2.3 Lumps and complevel

PWAD, 2,672 lumps. Maps `MAP01`–`MAP32`. Music: 35 `D_*` lumps. Embedded `DEHACKED` 8,972 bytes. Boom `SWITCHES` (860) and `ANIMATED` (694). ZDoom `MAPINFO` 6,684 bytes, including `defaultmap` `nocrouch` `nojump`. No `COMPLVL`. **Confirmed.**

Complevel `boom` (9) follows the author's Boom-compatible line. The crash warning is about the 1998 Boom and MBF executables. The recipe targets DSDA-Doom. **Confirmed** (text). Play on the Deck is **Needs Deck Validation**.

<https://dsdarchive.com/wads/resurge> (file `/files/wads/doom2/2401/resurge.zip`) had 299 demo rows: 291 at complevel 9 and 8 at 17. DSDA-Doom v0.30.1 appears three times, all `cl9`. DSDA-Doom v0.30.0 appears five times, also `cl9`. **Confirmed.**

### 2.4 Tags

- `cacowards`: 2014 Top Ten, page 3, winner. Modern page <https://www.doomworld.com/cacowards/2014/>. The year page used here is `docs/research/cacowards.md`, which cites Wayback `/21years/best3.php` read 2026-10-19. A fresh fetch timed out. **Confirmed** via that secondary source.
- `classics`: first released 2014-09-22, more than five years before this review, and a Cacoward. **Confirmed.**
- `megawad`: 32 maps. **Confirmed.**
- `challenging`: "hard and challenging" and "tough as nails" in the text. **Confirmed (quoted).**

---

## 3. Swift Death (`swift-death`)

### 3.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/swideath>. **Confirmed.**
- `swideath.txt`: *"Author: franckFRAG (guest mappers : JCD & Memfis)"*, *"Release date: 11/11/2015 (M/D/Y)"*, *"Game: Doom II Hell on Earth"*, *"Advanced engine needed: Boom/PrBoom"*. ZIP timestamps are the same day. **Confirmed.**
- *"Swift Death is an extremely hard megawad, calibrated for speedrunners."* Novices are told to play on easy. **Confirmed (quoted).**
- The text says *"Dehacked/BEX Patch: yes"*. That patch is the embedded lump, not a separate `.deh` member. **Confirmed.**
- Permission: authors may not use the contents as a base. Redistribution requires `swideath.txt` intact. **Confirmed.**

### 3.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 1,586,524 | `54f52b19891ed0541c3d26bf1148cf747ab38c24ae38bbe65686058f94429125` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `swideath.wad` | 5,297,832 | `2740fab6a6ff2cd7447c6f372fa5d151ca5f187de9c2060aadf375a85b118db9` | no |
| `swideath.txt` | 3,820 | `06b4c4ebe2e8010090565219e4b250cc6851cca9b6282ab0a1e367c11c8511c5` | yes |

### 3.3 Lumps and complevel

PWAD, 553 lumps. Maps `MAP01`–`MAP32`. Music: 35 `D_*` lumps. Embedded `DEHACKED` 2,754 bytes (map names and story text). ZDoom `GAMEINFO` 85 bytes (`IWAD = "DOOM2.WAD"`). ZDoom `MAPINFO` 3,612 bytes (`defaultmap` `nocrouch` `nojump`). Both metadata lumps are inert in DSDA-Doom v0.30.1. No `COMPLVL`. **Confirmed.**

Complevel `boom` (9) follows "Boom/PrBoom". **Confirmed** (text).

<https://dsdarchive.com/wads/swideath> (file `/files/wads/doom2/2744/swideath.zip`) had 308 demo rows: 303 at complevel 9, 3 at 2 and 2 at -1. DSDA-Doom v0.28.2 accounts for 65 of the complevel 9 rows. No v0.30.1 row was on the page. **Confirmed.**

### 3.4 Tags

- `cacowards`: 2015 Top Ten, page 2, winner. <https://www.doomworld.com/cacowards/2015/>. Secondary source: `docs/research/cacowards.md`, Wayback `/22years/best2.php`. A fresh fetch timed out. **Confirmed** via that source.
- `classics`: released 2015-11-11, more than five years old, and a Cacoward. **Confirmed.**
- `megawad`: 32 maps, and the text calls it a megawad. **Confirmed.**
- `challenging`: "extremely hard" and "calibrated for speedrunners". **Confirmed (quoted).**

---

## 4. Community Chest 2 (`community-chest-2`)

### 4.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/cchest2>. **Confirmed.**
- `cchest2.txt`: *"Author: Various Authors"*, *"Release date: December 2004"*, *"Game: DOOM2"*, *"Advanced engine needed: Boom compatible"*, team leader Cadman. The text does not name a day. Both ZIP members are timestamped 2004-12-06, which supplies the day. **Confirmed.** The day is **Proposed** relative to the month-only sentence.
- The text names 26 map authors under "Level Names and Authors". **Confirmed.**
- *"May Not Run With... Non-Boom compatible source ports"* because of voodoo dolls. Map 32 can hit a segment limit in ports that have not raised it. Map 23 has mandatory HOMs in Eternity. **Confirmed (quoted).**
- The text says *"Dehacked/BEX Patch: No"*. The wad still contains a 1,363-byte embedded `DEHACKED` lump (WhackEd2, `Engine config = boom.cfg`, map-name strings). It is not a separate file and the recipe does not load it twice. **Confirmed.**
- Permission: authors may not use the contents as a base. Redistribution requires `cchest2.txt` intact. **Confirmed.**

### 4.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 8,915,095 | `db6bbb7f25ae6cc9ea420c60745dc11c6d408029f11ed84d06182f17ce434b54` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `Cchest2.wad` | 27,884,804 | `e6374138a727c538871f7eb8410a142c75b4f91b0874689f423b2eb50a4ca47a` | no |
| `cchest2.txt` | 3,652 | `de0b908b7cfdb58a52a7b10d82d79da3c5d1643c4e53ccace2c49f9f6a52ede7` | yes |

The wad filename is case-exact `Cchest2.wad`. **Confirmed.**

### 4.3 Lumps and complevel

PWAD, 616 lumps. Maps `MAP01`–`MAP32`. Music: 17 `D_*` lumps. Embedded `DEHACKED` 1,363 bytes. Boom `ANIMATED` 530 bytes. No `COMPLVL`, `UMAPINFO` or `MAPINFO`. **Confirmed.**

Complevel `boom` (9) follows the author's Boom line. **Confirmed** (text).

<https://dsdarchive.com/wads/cchest2> (file `/files/wads/doom2/632/cchest2.zip`) had 272 demo rows: 242 at complevel 9, 20 at -1 and 10 at 2. DSDA-Doom v0.27.5 appears eight times at complevel 9. No v0.30.1 row was on the page. The author statement wins over the minority vanilla rows. **Confirmed.**

### 4.4 Tags

- `cacowards`: 2004 Top Ten, page 3, winner. <https://www.doomworld.com/cacowards/2004/>. Secondary source: `docs/research/cacowards.md`, Wayback `/11years/best3.php`. **Confirmed** via that source.
- `classics`: December 2004, more than five years old, and a Cacoward. **Confirmed.**
- `community-projects`: Cadman's team and the named mappers. **Confirmed.**
- `megawad`: 32 maps, and the text calls it a megawad. **Confirmed.**
- Not `challenging`. The text does not aim the set at experienced players.

---

## 5. Capybara (`capybara`)

### 5.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/capybara>. **Confirmed.**
- `capybara.txt`: *"Release date: 2022/9/11"*, *"Author: Various"*, *"Game: Doom 2"*, *"Advanced engine needed: Boom-compatible (+UMAPINFO support)"*. The description also says *"Boom-compatible (cl9)"*. ZIP timestamps are the same day. **Confirmed.**
- `capybara_info.txt` calls it a *"speed slaughtermap" community project*, says maps were made within 24 hours and that *"this is not a strict rule"*, and says *"This wad is balanced around pistol-starting"*. *"Nefarious"* is *"Served for experienced players only"*. **Confirmed (quoted).**
- The guide lists map authors, including Nefelibeta. The recipe author line is "Nefelibeta and the Capybara contributors", matching the Cacowards credit "@Nefelibeta et al." in `docs/research/cacowards.md`. **Confirmed.**
- Licence: Creative Commons Attribution 4.0 International. The recipe quotes that permission. **Confirmed.**

### 5.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 12,550,478 | `cf0afbaef16408fff42f28bd4f7aa0ac531cc31619cde01307c88a22e11889ba` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `capybara.wad` | 36,836,195 | `95000daf90595f540c4f7266c788cd5a00374197c7181c7215d9f5a402e2c6bc` | no |
| `capybara.txt` | 4,132 | `e171cbcc3a0d1e6155b66774141e4f8b470a48abef6998b1f3c74dda3eb12da9` | yes |
| `capybara_info.txt` | 8,375 | `8bf0e49fa1efaa331a1ac610b77482fa6b606d1246d97eb5cbe52a488e69d8c5` | yes |

### 5.3 Lumps and complevel

PWAD, 880 lumps. Maps `MAP01`–`MAP21`, `MAP31` and `MAP32` (23). `MAP21` is the credit map in the guide and still has 130 things, so it is not excluded from progress. `MAP31` has 2,728 things and `MAP32` has 2,719. Music: 27 `D_*` lumps, including `D_GROOVE`. **Confirmed.**

`UMAPINFO` is 213 bytes. It sets skies, sets `MAP03` music to `D_GROOVE`, and sets `MAP32` `next` to `map21`. One embedded `DEHACKED` lump is 6,767 bytes (WhackEd4). Three further `DEHACKED` lumps are empty. Boom `SWITCHES` (1,040) and `ANIMATED` (1,174). No `COMPLVL`. **Confirmed.**

Complevel `boom` (9) follows "Boom-compatible (cl9)". `pistol_start = true` follows the guide's pistol-start sentence. **Confirmed** (text).

<https://dsdarchive.com/wads/capybara> (file `/files/wads/doom2/3862/capybara.zip`) had 299 demo rows, all complevel 9. DSDA-Doom v0.30.1 appears six times. DSDA-Doom v0.29.4 appears 158 times. **Confirmed.**

### 5.4 Tags

- `cacowards`: 2022 runner-up. <https://www.doomworld.com/cacowards/2022/>. Secondary source: `docs/research/cacowards.md`, Wayback `https://web.archive.org/web/20221210051456id_/https://www.doomworld.com/cacowards/2022/best2/`. **Confirmed** via that source.
- `community-projects`: the text calls it a community project. **Confirmed.**
- `challenging`: "challenging slaughtery gameplay" and "experienced players only". **Confirmed (quoted).**
- Not `megawad`: 23 maps, under 30. The guide's "22-level" count also stays under 30.
- Not `classics`: 2022-09-11 is under five years before 2026-12-12.
- Not `gimmick`: the capybara hunt and the 24-hour rule are extras, and the guide says the time limit is not strict.

---

## 6. Whispers of Satan (`whispers-of-satan`)

### 6.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/wos>. **Confirmed.**
- `WOS.txt`: *"Author: Paul Corfiatis and Kristian Aro"*, *"Release Date: September 15, 2009"*, *"Game: Doom 2"*, *"Advanced engine needed: Boom compatible"*, *"New levels: 30 levels, 5 secret levels"*, *"Map #: 01-35 including 3 Zdoom only secret maps (32 levels in Boom / PrBoom)"*. **Confirmed (quoted).**
- `wos_changelog.txt` says *"15 SEP 2009 - Original Release"* and lists fixes through 12 DEC 2009. The wad member is timestamped 2009-12-07. `original_release` is 2009-09-15. **Confirmed.**
- `WOS_Readme.txt` says it will not run under `doom2.exe`, recommends ZDoom for extra animations, and says it works with Boom or PrBoom. Secret exits: `MAP15` to `MAP31`, `MAP31` to `MAP32`, `MAP32` to `MAP35` (ZDoom only), `MAP35` to `MAP34` (ZDoom only). `MAP33` is reached only by warp. **Confirmed (quoted).**
- `MAP99` (14 things) is the ZDoom `MAPINFO` secret from `MAP01`. The readme does not name it. **Confirmed** (lump plus MAPINFO).
- Permission: levels and music may not be reused as a base, except map 22's music, which the text says is a remix of an id track and free to use. Other contents may be reused. Redistribution requires `WOS.txt` intact. **Confirmed (quoted).**

### 6.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 11,434,706 | `b9caf90c6cb0a7e16d4834042a0b374765a1cc9015acc7a849553020ba19bd21` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `WOS.wad` | 37,101,320 | `2bae5d4b7632c7ab76fb3515a8819b7b95ffab744af295f8b5ec6f4d1df331c7` | no |
| `WOS.txt` | 6,844 | `d0844c6bb7f3e88115f5cf8d59d9a4fe47a2e305e579dcb185cb606f6c5d6d5a` | yes |
| `WOS_Readme.txt` | 12,105 | `0a520f5dc35c9b3eaabdacdc114627c4070d019531609d29d5508453549a3066` | yes |
| `wos_changelog.txt` | 318 | `61b302a6aa403bc1937e2f62682521a74b6e536df34e19d25a84e73aae1e76ac` | yes |

### 6.3 Lumps and complevel

PWAD, 845 lumps. Maps `MAP01`–`MAP35` and `MAP99` (36). Thing counts: `MAP33` 79, `MAP34` 833, `MAP35` 318, `MAP99` 14. Music: 39 `D_*` lumps. Embedded `DEHACKED` 4,707 bytes (WhackEd2, `boom.cfg`, including a custom cyberdemon). ZDoom `MAPINFO` 7,347 bytes (`defaultmap` `nojump` `nocrouch`; `MAP01` `secretnext` `MAP99`). No `COMPLVL` or `UMAPINFO`. **Confirmed.**

Complevel `boom` (9) follows the author's Boom line. The ZDoom secret links are inert in DSDA-Doom v0.30.1. The map lumps remain. None are excluded from progress, because each has things and the menu may still list them. Which of `MAP33`, `MAP34`, `MAP35` and `MAP99` are finishable is **Needs Deck Validation**.

<https://dsdarchive.com/wads/wos> (file `/files/wads/doom2/3151/wos.zip`) had 252 demo rows: 234 at complevel 9, 16 at -1, one at 11 and one at 2. DSDA-Doom v0.28.2 and v0.25.6 are among the complevel 9 rows. No v0.30.1 row was on the page. **Confirmed.**

### 6.4 Tags

- `cacowards`: 2009 Top Ten, page 3, winner. <https://www.doomworld.com/cacowards/2009/>. Secondary source: `docs/research/cacowards.md`, Wayback `/16years/best3.php`. **Confirmed** via that source.
- `classics`: first released 2009-09-15, more than five years old, and a Cacoward. **Confirmed.**
- `megawad`: 36 map markers. The text's "30 levels, 5 secret levels" is also at least 30. **Confirmed.**
- Not `challenging`. "challenging enjoyment" in the readme is not a statement that the set is for experienced players.

---

## 7. Sepia (`sepia`)

### 7.1 Release identity

- **Canonical page:** <https://www.doomworld.com/idgames/levels/doom2/Ports/megawads/sepia>. **Confirmed.**
- `sepia.txt`: *"Author: Petyan"*, *"Release date: 23.03.23"*, *"Game: DOOM2"*, *"Advanced engine needed: MBF21, UMAPINFO"*, *"Map #: MAP01-MAP34"*, *"34 brown colored maps that range from lighter shade of brown to darker shade of brown."* Guest mappers: Master Medi, Meowgi, brendondle, Ravendesk. **Confirmed (quoted).**
- `23.03.23` is day.month.year (month 23 is impossible). `original_release` is 2023-03-23. The inspected members are timestamped 2023-09-21 (txt) and 2023-09-22 (wad and credits). **Confirmed.** The March date is the author's release line; the September stamps are the archive that was hashed.
- Tested with DSDA-Doom 0.24.3, DSDA-Doom 0.25.6 and GZDoom 4.10.0. *"May Not Run With: DSDA-Doom versions prior to 0.24.x"*. **Confirmed (quoted).**
- Permission: *"Authors MAY use the contents of this file as a base"*. Redistribution requires `sepia.txt` intact. **Confirmed (quoted).**

### 7.2 Archive

| Host | Bytes | SHA-256 |
| --- | --- | --- |
| three mirrors, byte-identical | 17,843,395 | `07c4d7b722104d70f40286d66c34a08c870f60848d02fcbe0bc85965206abb5d` |

| Member | Bytes | SHA-256 | Keep |
| --- | --- | --- | --- |
| `sepia.wad` | 45,831,728 | `a0ec30147fcb722ff8f26b9da35c1f3de869b05a719fcbfe4fea151cba3576de` | no |
| `sepia.txt` | 3,084 | `ef829989cbe7f38bf6b56499ea8a22e9a69455765ceeb013a1bbda4682f8c2e2` | yes |
| `sepia_extended_credits.txt` | 30,624 | `5474eb0a99a5b4609c0b4709d888fd7cd7efba98a46cd6ed26b2af143b059b77` | yes |

### 7.3 Lumps and complevel

PWAD, 1,138 lumps. Maps `MAP01`–`MAP34` (34). `MAP29` has 6 things. `MAP33` has 21,815 things. Music: 39 `D_*` lumps. **Confirmed.**

`COMPLVL` is exactly the five bytes `mbf21`, SHA-256 `c4a1ae0a1646c496a000b54ef58f22539f1c74e1f8432eeff3a56f6c90ed1280`. `UMAPINFO` is 4,037 bytes and defines five episodes. `MAP29` is episode `"E5TITLE", "Appendix"`, so it is not a blank ending and is not excluded from progress. Embedded `DEHACKED` is 3,478 bytes (WhackEd4 1.2.4, Doom version 21). `MUSINFO` is 14 bytes: `MAP13` then `1 D_OBJ`. Whether DSDA-Doom v0.30.1 reads `MUSINFO` was not confirmed from source this session. **Needs Deck Validation.** Boom `SWITCHES` and `ANIMATED` are also present. **Confirmed.**

Complevel `mbf21` (21) is both the `COMPLVL` lump and the author's statement. **Confirmed.**

<https://dsdarchive.com/wads/sepia> (file `/files/wads/doom2/4500/sepia.zip`) had 260 demo rows, all complevel 21, including DSDA-Doom v0.27.5 (98), v0.25.6 (54), v0.29.3 (37) and v0.29.4 (10). No v0.30.1 row was on the page. **Confirmed.**

### 7.4 Tags

- `cacowards`: 2023 Top Twelve, page 3, winner. <https://www.doomworld.com/cacowards/2023/>. Secondary source: `docs/research/cacowards.md`, Wayback `https://web.archive.org/web/20231210011902id_/https://www.doomworld.com/cacowards/2023/best3/`. **Confirmed** via that source.
- `megawad`: 34 maps. **Confirmed.**
- `gimmick`: the whole set is "34 brown colored maps". **Confirmed (quoted).**
- Not `classics`: March 2023 is under five years before this review.
- Not `community-projects`: Petyan is the author, with four guests, and the text does not call it a community project.
- Not `challenging`: slaughter is one ingredient, not a statement that the set is for experienced players.

## Open Deck checks

Every title still needs a Deck pass for IWAD selection, complevel, embedded `DEHACKED`, load order, gameplay, audio and map selection. In addition:

- `2002-a-doom-odyssey`: the 80-byte binary `DEHACKED` lump, and whether `E5M1` is offered once ZDoom `MAPINFO` is ignored.
- `resurgence`: maps the author says crash on original Boom or MBF, on DSDA-Doom rather than those executables.
- `community-chest-2`: map 32's segment count and map 23's HOMs.
- `capybara`: UMAPINFO skies and music, and the pistol-start suggestion.
- `whispers-of-satan`: which of `MAP33`, `MAP34`, `MAP35` and `MAP99` the menu offers, and whether they finish.
- `sepia`: complevel 21, UMAPINFO episodes, and the `MUSINFO` change on `MAP13`.
