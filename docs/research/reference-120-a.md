# Reference research — spec 120 worker A

**Status:** desk research for seven catalog recipes, plus one accepted drop · **Gathered:** 2026-12-12
**Scope:** Hell Revealed, Requiem, Icarus: Alien Vanguard, Kama Sutra, Hell Revealed 2,
Eternal Doom, Revolution! and the alternate 32in24-14. No code or host-allowlist
change. Nothing from an archive was executed.

Labels: **Confirmed** = read from the downloaded archive, a release text, or a page fetched
this session. **Proposed** = a catalog interpretation. **Needs Deck Validation** = not exercised
on a Steam Deck.

## Method

Downloads went to `.scratch/120-a/` (git-ignored). ZIP members were read with Python's
`zipfile`. WAD directories were parsed with `struct` (PWAD header, then 16-byte lump rows).
Text files were decoded as Latin-1. SHA-256 is `hashlib.sha256` over the exact bytes.

```sh
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o hr.zip \
  https://www.gamers.org/pub/idgames/combos/hr.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o requiem.zip \
  https://www.gamers.org/pub/idgames/levels/doom2/megawads/requiem.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o icarus.zip \
  https://www.gamers.org/pub/idgames/themes/TeamTNT/icarus/icarus.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o ksutra.zip \
  https://www.gamers.org/pub/idgames/levels/doom2/megawads/ksutra.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o hr2final.zip \
  https://www.gamers.org/pub/idgames/themes/hr/hr2final.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o eternal.zip \
  https://www.gamers.org/pub/idgames/themes/TeamTNT/eternal/eternal.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o tvr.zip \
  https://www.gamers.org/pub/idgames/levels/doom2/megawads/tvr.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o hr-megawad.zip \
  https://www.gamers.org/pub/idgames/themes/hr/hr.zip
curl -fsSL --max-time 300 -A "DoomDeckLauncher catalog review" -o 32in2414.zip \
  https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/32in2414.zip
```

`www.gamers.org` returned HTTP 503 on the first attempt for `hr.zip`, `hr2final.zip` and
`eternal.zip`. A retry fetched all three. `combos/hr.zip` is a real ZIP of 41,153 bytes; it is
not the Hell Revealed megawad (see the drop below).

Mirror check, full downloads, same SHA-256 as the archive master for every kept package:
`https://mirrors.lug.mtu.edu/idgames/<path>` and
`https://ftp.fu-berlin.de/pc/games/idgames/<path>`. Both hosts are already in
`catalog/hosts.toml`. `youfailit.net` was not retried.

DSDA demo pages were fetched as HTML on 2026-12-12 (`https://dsdarchive.com/wads/<file>`).
Engine cells were counted from `class="engine-cell"`. A `clN` suffix is the complevel stored
with that demo. DoomWiki and Doomworld, including Wayback `2026id_` captures, were not readable
from this host (HTTP 403, or a 60-second timeout). Cacowards years below therefore cite
`docs/research/cacowards.md`, which records those Wayback pages from 2026-10-19.

The pinned engine is DSDA-Doom v0.30.1 as already documented in `docs/research/dsda-engine.md`.
The `vanilla` alias resolves to complevel 2 on Doom II. No gameplay was run.

## Dropped

### `hell-revealed` — assigned `combos/hr.zip` is a different file

**Confirmed.** `https://www.gamers.org/pub/idgames/combos/hr.zip` is 41,153 bytes,
SHA-256 `aff585381dd1708eaadcf1dba798f1dbb8a0951e90677deef4b71355e7a95f82`. Its only WAD member
is `Hanging Revenant sprite pack with sounds.wad` (67,371 bytes, 17 lumps, no maps). `HR.txt`
says title "Hanging Revenant (Keen Replacement sprites)", author J-Force, release date
"March, 14 2024", "Primary purpose: No levels included", "New levels: none", "Single Player: No",
tested with GZDoom 4.8.2 and PRBoom+ 2.5.1.4. It is a sprite pack, not Hell Revealed.

The megawad's own text is `https://www.gamers.org/pub/idgames/themes/hr/hr.txt` (fetched,
2,551 bytes). It opens "Hell Revealed is a megawad, a 32-level replacement for DooM II, created
by Yonatan Donner and Haggay Niv" and describes "extreme challenge". The directory listing
`https://www.gamers.org/pub/idgames/themes/hr/` also names `hr.zip` beside `hr2final.zip`.
`levels/doom2/megawads/hr.zip` returns HTTP 404 on `www.gamers.org` and `mirrors.lug.mtu.edu`.
`https://dsdarchive.com/wads/hr` is titled "Hell Revealed" (91 demo rows: 51 DooM2 v1.9, 34 cl2).
That shows a DSDA-played Hell Revealed exists. It does not make `combos/hr.zip` that megawad.

**Confirmed** for the byte identity of `combos/hr.zip` and for the text of `themes/hr/hr.txt`.
The coordinator then assigned `themes/hr/hr.zip` under the same id. That archive was
downloaded and is the Hell Revealed recipe below. `combos/hr.zip` is not a recipe.

### `revolution` — `levels/doom2/megawads/tvr.zip` cannot be extracted, and the WAD is unfinished

**Confirmed.** `tvr.zip` is 2,320,775 bytes, SHA-256
`c149997fee296c173899be8b52727ba85784e0dd573637f0aaa5fdba3e7fe2c0`. Local headers use
compression method 6 (implode) for `TVR!.WAD` (uncompressed 5,363,532 bytes), `DEUSF.EXE`,
`DTEXMAN6.TXT` and the icons. Python's `zipfile` raises `NotImplementedError` on those members.
DDL's extractor accepts only stored and deflated members
(`crates/ddl-core/src/downloads/extract.rs`, `CompressionMethod::Stored | Deflated`; anything
else is `UnsupportedCompression`).

`TVR!.TXT` is deflated and readable (5,280 bytes, SHA-256
`3a330b64f6fd42a02fae4223e24fd62f0f21ae1b448edcd34b1e6ba136e616a0`). It says Revolution! is
32 new Doom II levels, and: "If you were to play TVR!.wad right after unzipping you'd run into
TROUBLE. ... the wad-file is not complete! It needs extra information from the original
DOOM2.wad." Installation is `DeuSF -app TVR!.wad`, and `DeuSF.exe` is in the archive. That
program was not run. A recipe cannot point at a member DDL cannot extract, and it cannot
depend on executing an archived tool or merging the player's IWAD.

`https://dsdarchive.com/wads/tvr` is titled "Revolution!" and its demo rows are mostly cl2
(482 of 636) plus DooM2 v1.9 (72), including DSDA-Doom v0.27.1cl2. A playable Revolution!
exists in the demo archive. This `/idgames` ZIP is not a file DDL can install as shipped.
No recipe was written. The coordinator accepted this drop and assigned `32in24-14`
(`levels/doom2/Ports/megawads/32in2414.zip`) in its place.

## Kept recipes

| | Hell Revealed II | Kama Sutra | Icarus: Alien Vanguard | Eternal Doom | Requiem |
| --- | --- | --- | --- | --- | --- |
| Recipe | `hell-revealed-2` | `kama-sutra` | `icarus-alien-vanguard` | `eternal-doom` | `requiem` |
| Archive | `themes/hr/hr2final.zip` | `levels/doom2/megawads/ksutra.zip` | `themes/TeamTNT/icarus/icarus.zip` | `themes/TeamTNT/eternal/eternal.zip` | `levels/doom2/megawads/requiem.zip` |
| Bytes / SHA-256 | 2,552,449 / `df1ae9f8…022d2` | 5,033,142 / `d4dd21e4…6ee65` | 2,849,657 / `446c5aac…95fee` | 9,465,652 / `aa71d0be…84854` | 3,987,788 / `36c5e5a6…36c17` |
| Main WAD | `hr2final.wad` 6,588,096 / `e0ef0403…b1a3` | `ksutra.wad` 15,954,937 / `beec7878…812c0` | `ICARUS.WAD` 8,397,168 / `53421c85…dab43` | `ETERNALL.WAD` 25,855,356 / `ef6d1608…51b3` | `REQUIEM.WAD` 11,464,486 / `c05dc4b4…b2383` |
| Other loaded member | — | — | — | — | `REQMUS.WAD` 855,889 / `716da6be…92e03` (35 `D_` lumps, no maps) |
| Kept text | `hr2final.txt` 2,461 / `edfa33c2…ce3ef` | `ksutra.txt` 18,631 / `59c37e7c…3ca4f` | `ICARUS.TXT` 7,519 / `0b7eacca…e87f7` | `ETERNAL.TXT` 16,996 / `3e87baf0…04e0e`; `CREDITS.TXT` 2,541 / `bf0df087…33f12` | `REQUIEM.TXT` 27,324 / `91fb3b15…d5a15` |
| Maps | MAP01–MAP32 | MAP01–MAP32 | MAP01–MAP32 | MAP01–MAP32 in `ETERNALL.WAD` | MAP01–MAP32 |
| Special lumps | none of DEHACKED, COMPLVL, UMAPINFO, MAPINFO | same | same | same | same (music is the second WAD) |
| IWAD | Doom II | Doom II | Doom II | Doom II | Doom II |
| Family / complevel | limit-removing / `vanilla` (2) | limit-removing / `vanilla` (2) | vanilla / `vanilla` (2) | vanilla / `vanilla` (2) | vanilla / `vanilla` (2) |
| First public date | 2003-12-31 | 2005-03-25 | 1996-03-22 | 1996-08-01 | 1997-07-05 |

All five packages were byte-identical on `www.gamers.org`, `mirrors.lug.mtu.edu` and
`ftp.fu-berlin.de`. **Confirmed.**

### Hell Revealed II

`hr2final.txt` (**Confirmed**, quoted): title Hell Revealed II, filename HR2.WAD, release date
12/31/03, game DooM2, maps 1–32, "Dehacked/BEX Patch: No", music and graphics yes. "Difficulty
Settings: Yes, so I don't want to hear any whining about it being too difficult." Known bugs:
"Savegame Buffer Overflow on many of the later levels. Use a port if you intend to save."
Possible VPO on MAP07, MAP08, MAP26, and occasional HOM. Copyright: authors may not reuse the
file as a base; "You MAY distribute this file, provided you include this text file, with no
modifications."

ZIP timestamps on `hr2final.wad` and `hr2final.txt` are 2003-12-31, the same day as the text.
That is the first public date used for `original_release`. **Confirmed.**

The save-buffer note is a vanilla engine limit. The WAD has no Boom, MBF or UMAPINFO marker.
**Proposed** family `limit-removing`, complevel `vanilla`. DSDA support (**Confirmed** as a
demo listing, not as a gameplay test): 568 rows on
<https://dsdarchive.com/wads/hr2final>, 410 tagged cl2, 132 DooM2 v1.9, including
`DSDA-Doom v0.28.3cl2`. Five rows are cl9.

Tags (**Proposed**, evidence in the recipe notes): 2004 Cacowards Top Ten from
`docs/research/cacowards.md` (Wayback of `11years/best3.php`); 32 maps; the Cacoward is the
lasting-recognition cite; the "too difficult" sentence is the challenging cite; the named
team is the community-project cite. The live Cacowards URL in the notes is
`https://www.doomworld.com/cacowards/2004/` and was not re-fetched this session.

### Kama Sutra

`ksutra.txt` (**Confirmed**): authors Adolf "Gusta" Vojta and Jakub "_Method_" Razak,
"Date released: 25.03.2005". Both authors' addresses are Czech (seznam.cz, volny.cz), so
25.03.2005 is 25 March 2005, and the ZIP timestamps are 2005-03-25. "Heh..we made 32 maps,
finally, so you all HR-skilled players let's go and beat them." Map list MAP01–MAP32.
"KS was made for original doom2.exe, it wasn't tested on the ports." "We focused on gameplay
on Skill 4." Bugs: "A port is needed in order to not override the save game buffer in the
majority of the levels." Slight HOM left in on purpose; visplanes were hunted but not promised
gone. "You may distribute this WAD, provided you include this file, with no modifications."

The readme lists texture and MIDI sources (Heretic, Hexen, Final Doom, Ultimate Doom, Alien
Vendetta, TNT, and several commercial-game tracks). Those resources are already inside
`ksutra.wad` (`TEXTURE1`, `PNAMES`, 35 music lumps). The base game stays Doom II because the
authors targeted `doom2.exe`. **Confirmed** for the lump presence; the recipe does not fetch
those other games.

**Proposed** family `limit-removing`, complevel `vanilla`, for the same save-buffer reason as
Hell Revealed II, plus the authors' own `doom2.exe` sentence. DSDA
(<https://dsdarchive.com/wads/ksutra>): 661 rows, 407 cl2, 208 DooM2 v1.9, including
`DSDA-Doom v0.28.2cl2`. Four are cl9.

Tags: 2005 Cacowards Top Ten (`docs/research/cacowards.md`, Wayback of `12years/best2.php`;
live URL `https://www.doomworld.com/cacowards/2005/` not re-fetched). A separate 2005 Mockaward
row in that inventory is not what the tag uses; the Top Ten row is. Megawad from 32 maps.
Classics from the 2005 date plus the Cacoward. Challenging from the "HR-skilled" line and the
skill-4 focus. Not a community project: two authors.

### Icarus: Alien Vanguard

`ICARUS.TXT` (**Confirmed**): "ICARUS: ALIEN VANGUARD text file 22 March 1996." TeamTNT,
"32 never before seen levels", "All new music", "Over 200 completely new textures",
"Cohesive theme and storyline", "Designed for DOOM version 1.9". Uploaded to ftp.cdrom.com
at 12:01 AM on Friday, March 22, 1996. The text member is stamped 1996-03-22. Legalities:
copyrighted 1996, free but not public domain; do not take material out of the levels or levels
out of Icarus; the authors did not want it on a CD compilation. The announcement says the set
was made by 25 TeamTNT members and does not list them, so the recipe author is TeamTNT.

No DEHACKED / COMPLVL / UMAPINFO / MAPINFO. **Proposed** family and complevel `vanilla`.
DSDA (<https://dsdarchive.com/wads/icarus>): 794 rows, 558 cl2, 165 DooM2 v1.9, including
`DSDA-Doom v0.25.6cl2`.

Tags: megawad (32), community-projects (TeamTNT). No Cacoward (the awards start in 2004).
Classics: sixth of the ten 1996 entries, in page order, on Doomworld's 2003 Top 100 WADs of
All Time. See the citation section below. Challenging was not applied: the text does not aim
the set at experienced players.

### Eternal Doom

`ETERNAL.TXT` (**Confirmed**): the download contains `ETERNALL.WAD` and "everything you need
except a working DOOM II installation." The story is a marine sent through a time gate after
Hell slips into Earth's past. Limited distribution: keep the WAD intact, do not extract from
it, do not bundle it into other levels, point people at `ETERNAL.ZIP` on idgames. The file
closes "August 1st, 1996. / Revised Jan 31,1997 / Revised Oct 26,1997". `original_release`
is 1996-08-01. The pinned archive is the later full package: `ETERNALL.WAD` is stamped
1997-11-14.

`INSTALL.TXT` tells Doom II owners to run the shell, and command-line players to use
`DOOM2 -file X:\Eternal\ETERNAL.WAD`. The ZIP does not contain `ETERNAL.WAD`. It contains
`ETERNALL.WAD`, which the lump directory shows is already a complete PWAD (1,778 lumps,
MAP01–MAP32, `TEXTURE1`, `PNAMES`, flats, patches, 35 music lumps, DEMO1–DEMO4, ENDOOM).
The low-memory "Make Iwad" path runs `PATCHER MER` against the player's `DOOM2.WAD`. That
program was not run, and the recipe does not do that merge. Source ports load the PWAD with
`-file`. **Proposed:** the loaded member is the archive's `ETERNALL.WAD`, which is the file
the shell renames to `ETERNAL.WAD`.

`ETERNAL.LEV` lists MAP01–MAP32 as the campaign and MAP33 CyberSweeper / MAP34 Credits.
`CSWEEPER.WAD` and `CREDITS.WAD` each contain only MAP01 and MAP02. `FILE_ID.DIZ` calls them
bonus levels the shell starts separately. They are not loaded, because they would replace the
campaign's opening maps. Their hashes are in the scratch inspection and are not recipe members.
The archive also contains `ESHELL.EXE`, `PATCHER.EXE`, `WELCOME.EXE`, `CWSDPMI.EXE` and
`RANCY.EXE`. None was executed and none is a recipe member.

`INSTALL.TXT` also documents Final Doom (TNT or Plutonia) for players who do not have Doom II.
The recipe selects Doom II because the package text and the command line do. **Needs Deck
Validation** if a Final-Doom-only player should be offered another base game; that would be a
second recipe or a variant, and was not added.

No DEHACKED / COMPLVL / UMAPINFO / MAPINFO. **Proposed** family and complevel `vanilla`.
DSDA (<https://dsdarchive.com/wads/eternal>, title "Eternal Doom"): 346 rows, 217 cl2, 107
DooM2 v1.9, including `DSDA-Doom v0.24.3cl2`. There is no `/wads/eternall` page (HTTP 404).
The demo page does not publish a SHA-256, so it supports complevel, not byte identity with
`ETERNALL.WAD`.

Tags: megawad (32 in the loaded WAD), community-projects (CREDITS.TXT and ETERNAL.LEV).
No Cacoward. Classics: second of the ten 1997 entries on Doomworld's 2003 Top 100, which
files this 1996 release under 1997. See the citation section below.

### Requiem

`REQUIEM.TXT` is the mission guide and credits. It has no calendar date and no redistribution
clause. It also does not forbid redistribution. The kept text is the credits file. ZIP
timestamps: `REQUIEM.WAD` and `REQUIEM.TXT` 1997-07-05, `REQMUS.WAD` 1997-07-01. The header
calls the upload "something like a public beta" and says that if nobody reports a bug it is
the final version. `original_release` uses the 1997-07-05 stamp because the text gives no
earlier public date. **Confirmed** for the stamps; **Proposed** that this archive is the
first public release.

`REQUIEM.BAT` is `doom2 -file requiem.wad reqmus.wad` (34 bytes). `REQNOMUS.BAT` is `doom2 -file requiem.wad`. The recipe follows
the first file: maps, then music. `REQMUS.WAD` is exactly the 35 Doom II music names (`D_RUNNIN`
through `D_DM2INT`) and no maps. `REQUIEM.WAD` has the 32 maps and no `D_` lumps.

Map authors in the credits block: Adelusion, Dario Casali, Orin Flaharty, Anthony Galica,
Florian Helmberger, Iikka Keranen, Bill McClendon, Thomas Möller, Jens Nielsen, Ian Quick,
Michael Rapp, Eric Sambach, Adam Williamson, Adam Windsor, Matthias Worch. Chris Thornton is
credited for moderation and the info file. Music: Jeremy Doyle, Mark Klem, David Shaw.
The opening mission blurb says "First map out of thirty"; the mission list and the WAD both
run MAP01–MAP32. The megawad count is the WAD's 32 markers.

No DEHACKED / COMPLVL / UMAPINFO / MAPINFO. **Proposed** family and complevel `vanilla` from
the `doom2` command line. DSDA (<https://dsdarchive.com/wads/requiem>): 878 rows, 626 DooM2
v1.9, 207 cl2, including `DSDA-Doom v0.24.3cl2`. One row's note, quoted from the page:
"Recorded in -complevel 9 but plays back in -complevel 2."

Tags: megawad, community-projects (the Requiem team). No Cacoward. Classics: first of the
ten 1997 entries on Doomworld's 2003 Top 100. See the citation section below. Challenging
withheld: the tips say to drop a skill level or "play pacman",
which is a joke, not a statement that the set is for experienced players.

### Hell Revealed (`themes/hr/hr.zip`)

**Confirmed.** Package 2,322,399 bytes, SHA-256
`0b353a4ba6f5fb5bb06d1484e737fbf7422bbc5894d8a648921844c4042583b3`, byte-identical on
`www.gamers.org`, `mirrors.lug.mtu.edu` and `ftp.fu-berlin.de`. Members, all deflated:

| Member | Bytes | SHA-256 | Stamp |
| --- | --- | --- | --- |
| `HR.WAD` | 7,027,154 | `cab1b83c53c053077a30af8855f55c15621e95910c3e8fa6f02c178c3553661f` | 1997-05-03 |
| `HRMUS.WAD` | 519,357 | `7e325aac8b3de0e2b333ba9966fb670b2139a6d48fa9b6df91eca2bf59d3d420` | 1997-05-02 |
| `HR.TXT` | 2,551 | `2d7c36d0b5a6a74bb3b6f31e18c9e3940b3eb31ef35b83b876bfa3559f3b7d7c` | 1997-05-03 |
| `HR.BAT` | 30 | `1aa1a7bd7600e45681b3ebc15aff139e89a7e2d8f6e803e07fa8cbf82004338d` | 1997-05-03 |

`HR.BAT` is the bytes `doom2 -file hr.wad hrmus.wad` plus CR LF. It is not a loaded member.
The recipe loads `HR.WAD` then `HRMUS.WAD`.

`HR.WAD` is a PWAD of 456 lumps: MAP01–MAP32, `TEXTURE1`, `PNAMES`, no `D_` lumps, and no
DEHACKED, COMPLVL, UMAPINFO or MAPINFO. No linedef special is above 141. `HRMUS.WAD` is 26
lumps, all `D_` music names, and no maps.

`HR.TXT` (**Confirmed**, quoted): "Hell Revealed is a megawad, a 32-level replacement for
DooM II, created by Yonatan Donner and Haggay Niv" and "extreme challenge". Cooperative play
adds weapons and enemies. "The new musics are currently taken from Rise of the Triad" and are
already inside `HRMUS.WAD`. Legal: "freeware but is not public domain. You can distribute it
freely, but only in it's entirety. Don't modify the wad file or any part of hr.zip." The text
has no calendar date. `original_release` is the 1997-05-03 stamp of `HR.WAD` and `HR.TXT`.

**Proposed** family and complevel `vanilla` from the `doom2` command line and the absence of
Boom specials. DSDA (<https://dsdarchive.com/wads/hr>, title "Hell Revealed"): 91 rows, 51
DooM2 v1.9, 34 cl2, including `DSDA-Doom v0.28.3cl2`. One row is cl9. The page does not
publish a SHA-256.

Tags: megawad (32), challenging ("extreme challenge"). Not community-projects (two authors).
No Cacoward (the feature began in 2004). Classics: eighth of the ten 1997 entries on
Doomworld's 2003 Top 100. See the citation section below.

### 32in24-14

**Confirmed.** Package 14,169,778 bytes, SHA-256
`5be5d47e87048a751c976a55be1ce68400ff8a9de9e4a9ad071e3d361cf8c962`, byte-identical on the
same three hosts. Members, both deflated:

| Member | Bytes | SHA-256 | Stamp |
| --- | --- | --- | --- |
| `32in24-14.wad` | 51,086,393 | `c1b02cbba17ae268f921fc4823318818c79c24cf226202d2403db684aa098ea8` | 2015-01-31 |
| `32in24-14.txt` | 15,550 | `ec778eeba8690643aae0e2ab2fd1d2a364cac40a0c1bce5a5c7935a8223f5add` | 2024-03-13 |

The WAD is a PWAD of 2,784 lumps: MAP01–MAP42, `TEXTURE1`, `PNAMES`, 45 music lumps,
DEMO1–DEMO3, a 4,534-byte DEHACKED lump and a 6,736-byte MAPINFO lump. No COMPLVL and no
UMAPINFO. DEHACKED opens "Patch File for DeHackEd v3.0" / "Created with WhackEd4 1.0.2" and
its only section is `[STRINGS]` level names. It is embedded; there is no external patch
member. MAPINFO is ZDoom syntax: episode "How the Hamburglar Stole Christmas" at MAP01,
episode "A Cockmas Carol with Eweinezer Splooge" at MAP33, `next` on every map, MAP02
`secretnext` MAP33, and MAP33–MAP42 chained to an end screen. Linedef specials above 141
occur on the maps (968 of them), including special 271, which this catalog already treats
as Boom sky transfer.

`32in24-14.txt` (**Confirmed**): title "32in24-14: How the Hamburglar Stole Christmas",
"Release date: 1/18/2015", "Author: The 32in24 Team!", "Advanced engine needed: Boom
compatible", "Game: Doom 2", "Map #: MAP01-MAP42", "New levels: 42", "Dehacked/BEX Patch:
Yes", "Other: MAPINFO recommended". Header: "Final v1.1 edition. Please update."
"Build Time: One day for layouts, a week for refining, followed by a couple lazy weeks of
bugfixes." "Difficulty Settings: Halfheartedly Implemented, Sometimes." "Other files
required: lunchables.wad (available at your local supermarket)" is a joke, not a download.
Copyright: authors may not use the file as a base; "You MAY distribute this file, provided
you include this text file, with no modifications." GothicDM / Gothic2 textures are credited
and are already inside the WAD.

`1/18/2015` is January 18 because 18 cannot be a month, and the WAD stamp is 2015-01-31.
That printed date is `original_release`. The 2024-03-13 stamp is the v1.1 text update, not
a new map WAD. **Confirmed** for those stamps; **Proposed** that 2015-01-18 is the first
public release.

**Proposed** family and complevel `boom` from the authors' "Boom compatible" line and the
Boom specials. No COMPLVL lump. DSDA (<https://dsdarchive.com/wads/32in2414>, title
"32in24-14: How the Hamburglar Stole Christmas"): 77 rows, all cl9, including
`DSDA-Doom v0.24.2cl9`. <https://dsdarchive.com/wads/32in24-14> returned HTTP 404.

ZDoom MAPINFO is inert in DSDA-Doom v0.30.1 (same reading as the Vanguard recipe: the
engine has no ZDoom MAPINFO reader). Episode screens, the MAP02 secret exit to MAP33, the
MAP33–MAP42 exit chain and the per-map music names in that lump do not apply. The menu
still selects each map. MAP01–MAP32 follow the hardcoded Doom II next-map table. Music
lumps that reuse standard Doom II names still replace those IWAD tracks. **Needs Deck
Validation** for which track plays on MAP33–MAP42.

Tags: cacowards = 2015 runner-up in `docs/research/cacowards.md` (Wayback of
`22years/best3.php`; the live `https://www.doomworld.com/cacowards/2015/` was not
re-fetched); megawad = 42; classics = 2015 plus that Cacoward; community-projects = The
32in24 Team and one credited mapper per map; gimmick = the one-day layout sentence.
Challenging withheld: the difficulty line is not aimed at experienced players.

## Classics citations (2003 Top 100)

Doomworld's own site returns HTTP 403 from this host. `web.archive.org` replay (port 443 and
port 80) timed out on 2026-12-12. The Internet Archive availability API still named raw
snapshots:

- 1996 page: `https://web.archive.org/web/20251112135306id_/https://www.doomworld.com/10years/bestwads/1996.php`
- 1997 page: `https://web.archive.org/web/20260112013814id_/https://www.doomworld.com/10years/bestwads/1997.php`

The pages were read from arquivo.pt raw `id_` captures of the same Doomworld URLs, taken
2009-07-17. **Confirmed.** Neither page prints numerals. Rank below is the order of the ten
entries on the page. The index of the feature says the list is ten WADs per year.

| Recipe | Page order | Quote from the capture |
| --- | --- | --- |
| `icarus-alien-vanguard` | 6th of the 1996 ten | "Icarus is TeamTNT's second megawad after Evilution, their commercialized freshman effort that became half of Final Doom." (Ling) |
| `requiem` | 1st of the 1997 ten | "Requiem is another one of those 'givens' that pretty much was on the list before we even thought of the list." (Cyb) |
| `eternal-doom` | 2nd of the 1997 ten | "Eternal Doom remains famous for one thing: the massive, massive maps." (Cyb). The capture files this 1996 release under 1997. |
| `hell-revealed` | 8th of the 1997 ten | "If I could pick one word to describe Hell Revealed, it would have to be 'hard'." (Cyb) |

Captures read:

- `https://arquivo.pt/wayback/20090717104937id_/http://www.doomworld.com/10years/bestwads/1996.php`
- `https://arquivo.pt/wayback/20090717095552id_/http://www.doomworld.com/10years/bestwads/1997.php`

The 1996 page order is Memento Mori, Memento Mori 2, Dystopia 3, All Hell is Breaking Loose,
AOD-DOOM, Icarus, Polygon Base, 99 Ways to Die, Trooper's Playground, Hidden Mountain Factory.
The 1997 page order is Requiem, Eternal Doom, Gothic DM, STRAIN, Mordeth, Talosian Incident,
Dawn of the Dead, Hell Revealed, Hell's Eventide, Chord_ng.

The 1998 "5 Years of Doom" index at `https://5years.doomworld.com/topten/winners/` is a poll
of level makers, not a WAD ranking. It was not used. All four titles are on the 2003 list, so
none was left without `classics`.

## Artwork

DoomWiki returned HTTP 403. Wayback `2026id_` captures of the 2004 and 2005 Cacowards pages
and of the DoomWiki articles timed out at 60 seconds. No in-game image was downloaded.
All seven recipes omit `[[screenshots]]` and use the painted fallback. This is recorded
rather than invented. **Confirmed** for the failed fetches. The 32in24-14 and Hell Revealed
passes did not repeat those fetches.

## Open Deck checks

For every kept recipe: Doom II IWAD selection, the recipe complevel, gameplay, audio and
the map menu. Complevel 2 for the six vanilla-alias sets. Complevel 9 for 32in24-14.
Hell Revealed: `HR.WAD` then `HRMUS.WAD`.
Hell Revealed II and Kama Sutra: saves on the later maps, and the authors' VPO/HOM notes.
Eternal Doom: `ETERNALL.WAD` loads as a PWAD without the DOS shell; the two bonus WADs stay
out of the campaign; Final Doom as an alternate IWAD is not selected.
Requiem: `REQUIEM.WAD` then `REQMUS.WAD`.
32in24-14: the ZDoom MAPINFO lump does not chain MAP33–MAP42 or the MAP02 secret exit;
those maps are chosen from the menu. Confirm their music.
