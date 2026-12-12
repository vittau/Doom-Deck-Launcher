# Reference 120-E — seven curated PWAD archives

Desk research for spec 120 worker E, gathered 2026-12-12. No gameplay was run.
Labels: **Confirmed** means a byte, lump or sentence read from the downloaded
archive or from a page fetched the same day. **Needs Deck Validation** is
anything the Deck still has to show.

## Method

Each archive was downloaded into `.scratch/120-e/` (gitignored) and never
executed. Package size and SHA-256, every zip member, and the WAD directory
(map markers, music lumps, `DEHACKED`, `UMAPINFO`, `COMPLVL`, `MAPINFO`) were
hashed locally. The author's text was read in full for the base game, the
engine sentence, the map count and the copyright block.

Mirrors already in `catalog/hosts.toml` were fetched in full and compared by
SHA-256. The three that matched for every title are:

- `https://www.gamers.org/pub/idgames/<path>`
- `https://mirrors.lug.mtu.edu/idgames/<path>`
- `https://ftp.fu-berlin.de/pc/games/idgames/<path>`

`h_phobia.zip` first returned HTTP 503 from `www.gamers.org`. The copy used
for inspection came from `mirrors.lug.mtu.edu`. A later `www.gamers.org` copy
and the FU Berlin copy hash to the same bytes. The other six primaries came
from `www.gamers.org` and match both mirrors. One hash per title, three hosts.

Complevel follows the author text, then a `COMPLVL` lump, then the family
convention in `CONTRIBUTING.md`. `vanilla` resolves to 2 on Doom II, 3 on
Doom and 4 on Plutonia (`Game::vanilla_complevel`). DSDA-Doom v0.30.0 removed
ZDoom `MAPINFO` support
(<https://github.com/dsda-org/dsda-doom/releases/tag/v0.30.0>). An embedded
`DEHACKED` lump is applied by the port, so a byte-identical external
`.deh` or `.txt` is not a second load.

Demo pages were read on <https://dsdarchive.com> the same day. `doomworld.com`,
the DoomWiki API and ModDB returned HTTP 403. Wayback Machine fetches of the
Cacowards pages timed out, so the award role is taken from
`docs/research/cacowards.md` and the year URL is cited beside it. That is not
a live reading of the award page.

## 1. Hadephobia — `hadephobia`

**Confirmed.** `levels/doom2/Ports/megawads/h_phobia.zip`, 7,304,646 bytes,
`76a7a1c88e3ef2b784e3e3685ee114a0c200da5e53336931e8f2ee05a2425801`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `h_phobia.wad` | 22,222,384 | `c6124ada3b551bfc473840c12f46b03552a253255ff6e8dda3d43a998ad239b6` | maps |
| `h_phobia.txt` | 4,104 | `c7c53c4177f0966200236326427d08e9bd97e8f2f608a7cb78f5d7eb8816e871` | kept |
| `credits.txt` | 2,579 | `92ec626617394c4277a44b6e4154c10e18fd0f10b38cfdd171ba0e1b2c785b00` | kept |
| `story.txt` | 38,233 | `aaf7df6f517011463282fd22febfda2f4dad90a83ccf8c463be9430a95773748` | not declared |

`h_phobia.txt` says Game: Doom 2, 35 new levels, Map # 1-32 plus 33-35, and
"Advanced engine needed: PRBoom+ (comp level 9) recommended". First release
date in the text is 28 February 2013. The text file inside the zip is dated
27 May 2013, which is the update this archive pins. The WAD has MAP01–MAP35,
32 music lumps and an embedded `DEHACKED` lump of 4,581 bytes
(`0aa308cc633dbab413cdd5e9c0bc1fb9ce9f1dac0da534c29801f1aaa4d8c395`, WhackEd
`boom.cfg`). No `COMPLVL`, `UMAPINFO` or `MAPINFO`.

Family `boom`, complevel alias `boom` (resolves to 9). The text allows
redistribution when `h_phobia.txt` is included unmodified, and forbids reuse
as a base without each map author's permission.

<https://dsdarchive.com/wads/h_phobia>: 142 demos. 135 are cl9, including
DSDA-Doom v0.29.4cl9. Seven are cl-1.

Tags: `cacowards` (2013 runner-up, `docs/research/cacowards.md` §2013),
`megawad` (35 maps), `classics` (2013, Cacoward), `community-projects` (the
text calls it the Progressive Fiction Community Project by Team Progfic).
Not `challenging`: the author grades MAP01–05 as easy.

Screenshot: the One Man Doom review
(<https://onemandoom.blogspot.com/2013/06/hadephobia-hphobiawad.html>) hosts
in-game shots on Dropbox, including
`https://dl.dropboxusercontent.com/s/pm2f4jd91n00hir/h_phobia01.png`, measured
at 600×480. That is under the 640×360 minimum, and the lean script does not
enlarge. No larger in-game frame was retrieved. DoomWiki returned 403.

## 2. Simulacrum — `simulacrum`

**Confirmed.** `levels/doom2/Ports/megawads/simulacrum.zip`, 40,979,073 bytes,
`f08373e4e18330985c78048e76d112bae8ac1cbab7e20dda34beefb6f36aafe0`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `Simulacrum.wad` | 148,177,980 | `406b58723a870d8622e9334f24a225b09e89bd43f8f47d8fe702d7e0ee00fa81` | maps |
| `Simulacrum.txt` | 3,824 | `7f063d326b3caf613fceb225709fe29517d6643151bfb2b55f4bab0d89ae98e4` | kept |

Both zip members are dated 2024-07-03. The text says release date 6/6/24,
which is `original_release`. The text says Game: Doom 2, 32 maps, MBF21,
target port DSDA-Doom. The `COMPLVL` lump is the five bytes `mbf21`
(`c4a1ae0a1646c496a000b54ef58f22539f1c74e1f8432eeff3a56f6c90ed1280`).
`UMAPINFO` is 4,561 bytes
(`7582e768da7503ea645f472b1d1a8368591bd98e1956da4247bb4db52edfe52e`) and points
MAP01–MAP32 at `01MUS`–`32MUS`. Music also includes four `D_` lumps. No
`DEHACKED` lump, despite the template line that says a Dehacked patch is
included. No `MAPINFO`.

Family `mbf21`, complevel alias `mbf21` (resolves to 21). Licence in the
text: Creative Commons Attribution 4.0.

<https://dsdarchive.com/wads/simulacrum>: 142 demos, all DSDA-Doom at cl21,
71 of them DSDA-Doom v0.29.4cl21.

Tags: `cacowards` (2024 Top Twelve, `docs/research/cacowards.md` §2024),
`megawad` (32 maps), `challenging` (the author writes that the set climbs
into challenge and slaughter territory). Not `classics`: June 2024 is under
five years before this review.

Screenshot: DoomWiki, Kotaku and the Doomworld release thread were not
readable from this machine (HTTP 403). No in-game image was downloaded.

## 3. Cydonia — `cydonia`

**Confirmed.** `levels/doom2/Ports/megawads/cydonia.zip`, 1,409,566 bytes,
`12c521f4fcb1c5bae6453e2b27dbc8f71144a809cb8c5c97fe43489abeb71ff1`.
The idgames path says Doom II. The text says Game: Plutonia, so the recipe
uses Plutonia.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `Cydonia.wad` | 4,357,140 | `bdfe38c7dcd5f660b0b99d68252ed43f847546c74bebddfae4ffd680d47512f7` | maps |
| `Cydonia.txt` | 5,023 | `4aa16aa4e9f3001524d72e7da0514c7cae5e1933ea3f859fb9f4776811c4733c` | kept |

Text release date 17/06/2021. The WAD timestamp inside the zip is 2021-12-27.
The text says "New levels: 22" and "Map #: MAP01-MAP21", then lists those 21
maps plus MAP31 and MAP32. The WAD has 23 markers: MAP01–MAP21, MAP31, MAP32.
26 music lumps. Embedded `DEHACKED` 2,681 bytes
(`1bcb817daaa7f6448628d4572a45570d1cd849f7503ecba633f0898b4078d3ff`) sets
level-name strings. ZDoom `MAPINFO` 3,793 bytes
(`f0150bd6fb31f4ca1377e954c5f1714df1de26e1be3d994c89d2c65fa63e3791`) is inert
in DSDA-Doom v0.30.1. The text's MAP13/MAP15 names do not match that lump's
order; the recipe does not depend on either naming. No `COMPLVL` or
`UMAPINFO`. Tested With includes DSDA-Doom 0.2.3. Advanced engine needed:
Limit Removing.

Family `limit-removing`, complevel alias `vanilla` (resolves to 4 on
Plutonia). Redistribution is allowed when `Cydonia.txt` is included
unmodified. Reuse as a base is not allowed.

<https://dsdarchive.com/wads/cydonia>: 129 demos. 124 are cl4, including
DSDA-Doom v0.28.1cl4. Five have no complevel suffix (Crispy Doom, XDRE).

Tags: `cacowards` (2021 runner-up, `docs/research/cacowards.md` §2021),
`classics` (17 June 2021 is more than five years before 12 December 2026).
Not `megawad` (23 slots). Not `episode` (more than nine maps).

Screenshot: **Confirmed** in-game view, not a title card. Source page
<https://blog.leebigh.cz/?p=6396> labels
<https://blog.leebigh.cz/wp-content/uploads/2022/10/Cydonia-01A.png> as
MAP 01 Quetzalcoatl. Original 1920×1080, retrieved 2026-12-12, resized with
`scripts/lean-image.sh` to `crates/ddl/ui/assets/screenshots/cydonia/01.jpg`
(1280×720 JPEG, 134,664 bytes). Provenance is in that directory's
`SOURCES.toml`. No separate image licence was on the page.

## 4. Struggle: Antaresian Legacy — `struggle-antaresian-legacy`

**Confirmed.** `levels/doom2/Ports/megawads/strg.zip`, 20,710,259 bytes,
`a742467fbd6ed4b274acd5902597469ab8c5e4723cfb3e86aa2c8e5fbfe8603a`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `STRG.wad` | 61,670,357 | `fb69e8af93909dbd0f4ea5d40c7557170b6831c4abd9b1bd0c9284f2ca10c565` | maps |
| `STRG.txt` | 17,745 | `4d31c3d417c04d47ac929d3819976ffb38d91f6f9a9c28a26b834afa0ca368fc` | kept |
| `STRG_M28.wad` | 1,662,913 | `c5389a9ad83fa0a1b9400a679a5535200b6f35bcad355930cdbb18718094e51c` | not loaded |

Text and WAD zip dates are 2018-08-19, which matches "Release date: August 19.
2018" and the idgames release line. Earlier lines are labelled betas and are
not used as the first public release. The text says Doom 2, limit-removing,
and "Tested With: PrBoom+ 2.5.1.5 w/ complevel 2". The author counts 32
levels. The WAD also has MAP33, titled "At the Entrance (2006)" in the ZDoom
`MAPINFO` lump (4,400 bytes,
`70bc6f3e67ed379fe76f016c29f1150f74172ea92d53ce8e92da3932ab9bbb24`). `LANGUAGE`
is 257 bytes
(`2fe436872e1381258618b1cbd70d57e76f56dfbd645305cd0e38c94c7722d1ec`). Both
ZDoom lumps are inert in v0.30.1. Embedded `DEHACKED` is 44,033 bytes
(`c24ae0f5eca1e432860b30b39903012e8899c40fbd30fc62d8dcfe5ace0c774a`). No
`COMPLVL` or `UMAPINFO`. `STRG_M28.wad` is the author's optional lighter MAP28
for framerate trouble. It is not loaded.

Family `limit-removing`, complevel alias `vanilla` (resolves to 2). Licence,
`STRG.txt` lines 520–531: Creative Commons Attribution-NonCommercial 4.0
(<http://creativecommons.org/licenses/by-nc/4.0/>). Redistribution and
adaptation are allowed with credit. Commercial use is not.

<https://dsdarchive.com/wads/strg>: 98 demos. 97 are cl2, including DSDA-Doom
v0.29.4cl2 (20 of them). One has no complevel suffix.

Tags: `cacowards` (2018 Top Ten, `docs/research/cacowards.md` §2018),
`megawad` (32 campaign maps), `classics` (2018, Cacoward).

Screenshot: ModDB's image index and the Doomworld release thread returned
403. No in-game image was downloaded.

## 5. Hellbound — `hellbound`

**Confirmed.** `levels/doom2/Ports/megawads/hellbnd.zip`, 17,469,632 bytes,
`04484acefb12ee496f662b085660c9f3fad92b519a29bc4a6814de3433d695fd`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `Hellbnd.wad` | 59,606,366 | `c4732076a797e4b918d062013ea9e5970f1d26a818c88f85eba3e755ed56cfe6` | maps |
| `Hellbnd.txt` | 23,888 | `7dcd113f76141b76a76b3808fe8673077e01546ecdaffcce89dc97ff71b31c2c` | kept |
| `DEHACKED.txt` | 9,088 | `a16a38f2dac7d1d25ec1ecae3b7592aad777cea96cc79d63b5885fd99417376b` | not loaded |
| `HBFM29.wad` | 7,302,387 | `ab2c9efe7e5e398459318676246d25ed34e11d108e03db540f12651e10903126` | not loaded |

`DEHACKED.txt` matches the embedded `DEHACKED` lump byte for byte (WhackEd2
`boom.cfg`). The text says that lump is only needed for map names. `HBFM29.wad`
is one MAP29 marker; the text calls it an optional heavier version with
barely any gameplay difference. Neither is loaded. The main WAD has MAP01–MAP32
and 35 music lumps. No `COMPLVL`, `UMAPINFO` or `MAPINFO`. Zip dates for the
WAD, the text and `HBFM29.wad` are 2013-06-29, matching the text.

The text says Game: DOOM2, "Advanced engine needed: Limit Remover", and
"May Not Run With: Vanilla Doom, or engines which keep limitations". It does
not name a complevel number. Family `limit-removing`, complevel alias
`vanilla` (resolves to 2). The copyright block says authors may reuse the
contents and that permissions were obtained for included resources. It has
no separate "you may distribute" sentence and it does not forbid
redistribution, so the title is kept.

<https://dsdarchive.com/wads/hellbnd>: 90 demos. 46 are cl2 (including
DSDA-Doom v0.29.4cl2), 37 are cl9, 4 are cl17, and 3 are GZDoom v1.7.01 with
no complevel suffix. The recipe follows the author's limit-removing sentence
and the cl2 recordings, not the cl9 set.

Tags: `cacowards` (2013 runner-up, `docs/research/cacowards.md` §2013),
`megawad` (32 maps), `classics` (2013, Cacoward). Not `challenging`: the
author says difficulty is medium, sometimes hard, but not insane.

Screenshot: One Man Doom
(<https://onemandoom.blogspot.com/2013/12/hellbound-hellbndwad.html>) Dropbox
shots, including
`https://dl.dropboxusercontent.com/s/3ctgkj7lhoeajek/hellbnd01.png`, are
600×480. `hellbndt.png` on the same page is the title treatment and was not
used. Doomworld's file page and Wadbot returned 403.

## 6. Machete — `machete`

**Confirmed.** `levels/doom2/Ports/megawads/machetefinal.zip`, 7,143,009 bytes,
`d7dba584a9f773e0759e6ca815ea5c1fe41548cab85c58c221d8d3cd6dc2147f`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `macheteFinal.wad` | 26,072,735 | `b063f75a6bc3a3a8a59f015b684b8554ebd829e4ba10f5fa08aeed847f492b3e` | maps |
| `macheteFinal.txt` | 8,298 | `10aab2a9a7907e1bbc3646b5998bb2972a07bbc199093625709c511a9fde08f3` | kept |
| `DEHACKED.deh` | 10,674 | `132a03d2fb3ba5092981864837ef14cc8a13b239817e65deb13a2e8125d3eb43` | not loaded |
| `machete_wide.wad` | 17,502 | `ef5af2e3a17d92dc8cfdd2af56eaf82be3690e543597ccf0c44cf75e70dfc8ce` | not loaded |

`DEHACKED.deh` matches the embedded `DEHACKED` lump. It is not loaded twice.
`machete_wide.wad` is the widescreen status bar the text says breaks in some
ports. It is not loaded. The WAD has MAP01–MAP32, 35 music lumps and two
`ANIMDEFS` lumps (2,466 bytes
`d7cc32f6324c2f93acb3bf76cf705618001a0da597d48b43088fd8bc228659bd` and 2,505
bytes `b9af394d494300b39992d9e5aa9f27890b73ffc1fb14850620e2154d551c0998`).
Those are a ZDoom feature. The author tested DSDA-Doom. No `COMPLVL`,
`UMAPINFO` or `MAPINFO`.

Text: Game Doom 2, "Requires Boom compatible source port", "Complevel - 9",
"All levels were designed for pistol starts", "Won't Run With: Limit removing
source ports such as Crispy or Vanilla Doom". Release date 12/29/2022. The
inspected WAD, text and Dehacked file are dated 2023-01-30. Family `boom`,
complevel alias `boom` (resolves to 9). `pistol_start = true` because the
author states it. Licence: Creative Commons Attribution-NonCommercial-NoDerivatives
4.0 (<http://creativecommons.org/licenses/by-nc-nd/4.0/>).

<https://dsdarchive.com/wads/machete> returned 404. The file page is
<https://dsdarchive.com/wads/machetefinal>: 83 demos, all cl9, including
DSDA-Doom v0.27.4cl9 (20) and v0.25.6cl9 (30).

Tags: `cacowards` (2023 runner-up, `docs/research/cacowards.md` §2023),
`megawad` (32 maps). Not `classics` (29 December 2022 is under five years).
Not `challenging` (no such sentence).

Screenshot: the Doomworld release thread and DoomWiki returned 403. No
in-game image was downloaded.

## 7. Base Ganymede: Complete — `base-ganymede-complete`

**Confirmed.** `levels/doom/megawads/bgcomp.zip`, 2,157,227 bytes,
`d1c6259cfadb2f26016f14dec868f5a8391a4adcdf300bf218c2ce6c515fbbbc`.

| Member | Size | SHA-256 | Loaded |
| --- | --- | --- | --- |
| `BGComp.wad` | 6,281,097 | `2f46a4be96983fe97d2399dd1524fb8d3451379431a58714e119c7d5ec964962` | maps |
| `BGComp.txt` | 3,419 | `efcb151f7d5235359bf3155c6c48c5370024646553424a020b9176063f42b906` | kept |

The text says Game: Doom, Map # E1M1–E3M9, 27 maps, "A 3 episode vanilla
megawad for Doom 1", no Dehacked patch, release date 18/1/2012. Zip stamps
are 2012-01-19. The WAD has those 27 markers and 27 music lumps. No
`DEHACKED`, `COMPLVL`, `UMAPINFO` or `MAPINFO`. The author name in the text
is Adam "Khorus" Woodmansey. DoomWiki was not readable (HTTP 403), so the
recipe keeps the name printed in `BGComp.txt`.

Family `vanilla`, complevel alias `vanilla` (resolves to 3). `variants` is
empty: the shareware IWAD is not a playable target in `iwads.toml`, and the
text does not restrict a registered variant. Redistribution is allowed when
`BGComp.txt` is included unmodified. Authors may reuse the contents.

<https://dsdarchive.com/wads/bgcomp>: 80 demos. 64 are cl3, including
DSDA-Doom v0.29.4cl3 (27). Engines with no complevel suffix include Chocolate
Doom and Doom v1.9 (2 demos). A following request to `/wads/BGComp` returned
404 and, on the case-insensitive disk, would have overwritten the lowercase
page; that 404 was discarded and the lowercase page was read again.

Tags: `cacowards` (2012 Top Ten, `docs/research/cacowards.md` §2012). The
2010 runner-up was Base Ganymede ep2, file `bge2.zip`, a different archive.
`classics` (2012, Cacoward). Not `megawad`: the author uses the word, and the
WAD has 27 maps, which is under thirty. Not `challenging`: the text spans
"the humble newbie to veteran speedrunner". Not `episode`: 27 maps.

Screenshot: One Man Doom
(<https://onemandoom.blogspot.com/2012/05/base-ganymede-bgcompwad.html>)
links Dropbox shots. The in-game frames that were measured
(`bgcomp101.png`, `bgcomp103.png`) are 600×480. `bgcompt.png` is 1200×960
and is a title card (the words BASE GANYMEDE over a moon), so it was not
used. DoomWiki returned 403.

## Dropped titles

None. All seven archives are zip, are on the host allowlist, allow
redistribution (Machete and Struggle under a non-commercial Creative Commons
licence; Hellbound's text does not forbid it), and name a port family
DSDA-Doom v0.30.1 can select.

## Open Deck checks

Every recipe's limitations start with **Needs Deck Validation**: IWAD
selection, the resolved complevel, load order, gameplay and audio. Extra
checks that are not a substitute for that:

- Hadephobia MAP33–MAP35 are in the WAD. The recipe does not prescribe a warp.
- Simulacrum's readme claims a Dehacked patch the WAD does not contain.
- Cydonia's ZDoom `MAPINFO` does not drive DSDA-Doom v0.30.1.
- Struggle's ZDoom `MAPINFO` and `LANGUAGE` are inert. `STRG_M28.wad` stays unloaded.
- Hellbound's heavier MAP29 and the duplicate `DEHACKED.txt` stay unloaded.
- Machete's widescreen bar and the duplicate `DEHACKED.deh` stay unloaded.
  The two `ANIMDEFS` lumps are ignored. Pistol start is only a profile suggestion.
- Base Ganymede is Doom, not Doom II, despite living under a megawads path.
  It is not tagged `megawad`.
