# Decisions in force

Complements the decision table in `OVERVIEW.md` §2; entries here win where they differ.
Status: **Accepted** (decided) or **Proposed** (default until evidence or the owner says otherwise).

**D-034 authoring exception (owner, 2026-10-20; spec 062):** the owner subsequently requested
agent-written Flatpak packaging files and GitHub Actions builds. This authorizes an experimental
CI package with explicit AI-assisted provenance, overriding the human-only file-authoring
restriction for that package. It does not authorize a Flathub submission or make the generated
manifest eligible under Flathub's current policy. The Flathub submission restrictions below remain.

**D-035 — Signed self-hosted Flatpak channel (Accepted, owner, 2026-10-21).** Publish a dedicated
GPG-signed Flatpak repository and project page at
`https://www.vitormach.dev/Doom-Deck-Launcher/`, backed by this repository's `gh-pages` branch.
The owner agreed this with the Flatpak worker while the coordinator was unavailable and
confirmed the URL on resumption. D-039 subsequently replaces this original URL. Specs 062–063 implement the experimental build/install channel;
the existing GitHub tarball stays available. Flathub is a later option subject to its policies,
not the destination of these AI-assisted manifests. Spec 065 will replace the provisional page
with a launcher-themed page based on README, featuring a prominent `.flatpakref` install link.

**D-036 — Direct Play and base-game artwork (Accepted, owner, 2026-10-21).** Home Continue and
the main game-detail action launch the remembered/selected profile directly; Edit opens setup.
Red is reserved for actions that launch a game, superseding spec 060's red primary actions.
The owner explicitly requests DoomWiki menu/title artwork for base-game cards, a narrow
exception to D-020's no-id-assets rule; source/credit and image limits still apply. Spec 064
also records UI spacing/copy changes and automatic engine aspect with detected fullscreen
resolution; external-display behavior remains Needs Deck Validation.

**D-037 — Hardware renderer default (Accepted, owner, 2026-10-21).** Use DSDA-Doom's hardware
renderer for new/defaulted managed configurations, preserving player choices on migration.
The owner accepts the visual-fidelity tradeoff and reports a Deck measurement at 1080p/120 fps
on a TV: software CPU power around 4–5 W, hardware around half or less. This is owner-reported
CPU power for that scenario, not a total-system-power or battery-life claim. Confirm the engine
setting from pinned upstream source; implementation/tests are part of spec 064.

**D-038 — Independent catalog checked at each startup (Accepted, owner, 2026-10-21).**
Check the existing GitHub catalog source at every application opening, updating automatically
in the background while retaining the opt-out and safe offline cache/fallback. This replaces
D-025/spec 019's once-per-24-hour cadence. Discover shows a small effective-catalog source
timestamp in English UTC (for example `October 21, 2026 at 13:39 (UTC)`), rather than device
fetch time. Catalog publication stays independent of app releases; version gates only advance
when the catalog genuinely requires a newer client capability. Spec 077.

**D-039 — Dedicated domain and Flatpak identity (Accepted, owner, 2026-10-21).**
Use `https://doomdecklauncher.com/` as the canonical website and installation endpoint,
backed by the existing GitHub Pages publication. Use Flatpak ID
`com.doomdecklauncher.DoomDeckLauncher`. The owner explicitly authorizes replacing the old
ID and endpoint without a migration or compatibility alias because only the owner installed
that package. This replaces D-035's original URL and D-034's original ID; hosting, signing,
upstream downloads and unrelated state-schema/release compatibility checks stay in scope as
before. README recommends the signed Flatpak and points to the website for installation.
Spec 079.

**D-049 — The website is a walk through the cathedral, on Valve's Deck render (Accepted, owner,
2027-01-01).** The site opens on the project's cathedral art in layers, with scroll-linked motion
that is decoration only: content never depends on it. The owner chose Valve's press render of the
Steam Deck to show the launcher and approved publishing it knowing that no explicit licence was
found; it is credited to Valve and is replaced if Valve objects. Spec 127.

**D-048 — Other Linux devices are supported; the site never covers mapsets (Accepted, owner,
2027-01-01).** Public text says DDL also works on x86-64 Linux devices other than the Steam Deck
("deixe claro que vai funcionar tb em outros dispositivos que não sejam Steam Deck, desde que sejam
Linux") and states that the Deck LCD is the only device tested so far. The Deck stays the design
and validation target; Windows and macOS order is unchanged. The website may have guide pages but
no page about a mapset: the owner does not want the site to discuss third-party content. Spec 126.

**D-040 — Website events measure intent, never outcomes (Accepted, owner, 2026-10-22).**
The website reports `page_view` automatically and exactly two custom events, `donate_click` and
`install_click` (specs 085–086), both parameter-free and declared in markup. They record a click,
not a result: the site cannot see Discover installing the Flatpak, and it cannot see Buy Me a
Coffee receiving money. They are therefore **not** marked as key events in GA4, and no report,
README line or status entry may call them installs or donations. The real outcome figures are the
donation/supporter counts in the Buy Me a Coffee dashboard; installations are not measured at all,
because the no-launcher-telemetry rule (spec 082) stands and a request-count proxy was not
pursued. Reading the two events next to the dashboard numbers, as a click-to-donation rate, is the
only supported interpretation. Adding any other event, parameter, identifier or an in-app
measurement needs a new decision.

**D-041 — Curated discovery first; archive browsing deferred (Accepted, owner, 2026-10-23).**
The existing Discover catalog already covers enough important mapsets for the current product
scope. `/idgames` browse/search and unverified installation (specs 051–053) remain in the
backlog without priority; do not treat them as the default next development step. Occasional
other DSDA-compatible content uses the existing manual custom-setup and profile extra-files
flows (D-026). Preserve the existing index tooling; this decision neither removes it nor
requests changes to its scheduled workflow. Focus near-term work on Deck validation and
supported improvements to the existing journey. The owner will perform Deck validation soon;
UX proposals require evidence and a spec before implementation.

**D-042 — Experimental phase allows breaking changes (Accepted, owner, 2026-10-23).**
While DDL is experimental and the owner is the only user, releases may change on-disk layouts,
drop compatibility code and otherwise break previous state. Do not spend work on migration or
backwards compatibility unless the owner asks for it; instead name the break in the release
notes so a reinstall is expected. Applies to install-layout changes such as spec 109. The owner
will say when this rule changes.

**D-043 — Discover lists installed and favorite mapsets first (Accepted, owner, 2026-10-23).**
Within every Discover category, in Cards and List, items sort by the tuple (installed,
favorite), descending: installed favorites, then other installed mapsets, then favorites that
are not installed, then the rest. Inside each group the existing chronological browsing order
(release date, then title and id) is kept. This supersedes spec 102's "Discover retains its
chronological ordering"; Library already follows the same rule (installed only, favorites
first). Spec 112.

**D-044 — Games always open at DSDA-Doom's menu; DDL has no skill setting (Accepted, owner,
2026-10-28).** Every ordinary launch (catalog mapsets, base games, custom setups, Home Continue)
starts DSDA-Doom at its title screen and menu, where the player picks New Game, the episode and
the skill, or loads a save. DDL removes its skill setting and never passes `-skill` or `-warp`
for ordinary play, because either flag makes DSDA-Doom start the first map at once
([d_main.c:1616–1623, 1995–2000 at v0.30.1](https://github.com/dsda-org/dsda-doom/blob/v0.30.1/prboom2/src/d_main.c#L1995-L2000)).
Pistol start stays a per-profile toggle passed as `-pistolstart`; it still applies to a game
started from the menu, since DSDA-Doom copies it into its game modifiers at startup and re-reads
them when a new game sets the skill (`skill_info.c:170–241`, `g_game.c:1229–1232, 3083`).
Recipes may no longer prescribe a starting map (`compatibility.runtime.warp`); no catalog
recipe used it. Spec 114.

**D-045 — Read-only per-mapset progress from DSDA-Doom's stats (Accepted, owner, 2026-10-28).**
DDL shows progress read from the `stats.txt` that DSDA-Doom writes in each profile's `-data`
directory, never writing, repairing or deleting it. Owner choices: a map counts as completed
only when DSDA recorded a skill for it (`best_skill > 0`, which excludes no-monsters exits);
the total is DSDA's detected map list for the loaded PWADs, minus maps a recipe lists in an
optional `progress.exclude_maps` (for ending or test maps, e.g. Abandon's MAP18); Mapset detail
shows a simple per-map table (map ID, completed, exits, highest recorded skill) without time,
kills, items or secrets columns; progress is per selected profile, never merged across
profiles. No playtime, last map or run history: the file does not record them. Research in
`docs/research/dsda-stats.md` and report 115; spec 116.
Amended by the owner the same day: progress counts also get a progress bar (Library card and
Mapset detail summary), and a map earns a **UV-Max** trophy mark in the table when its recorded
skill is UV or higher (`best_skill >= 4`), its best kills reach the recorded total
(`best_kills >= max_kills`) and its best secrets reach the recorded total
(`best_secrets >= max_secrets`), with both totals known (`>= 0`). DSDA keeps each best
independently, so the mark means "all kills and all secrets at UV", possibly across separate
runs; it never claims a verified single-run UV-Max demo.
A second amendment the same day adds **Kills %** and **Secrets %** columns to the per-map table:
`floor(100 × best ÷ recorded total)`, shown as `—` when the total is unknown (`-1`) or zero;
kills above 100% (resurrected or spawned monsters) are shown as computed, never capped. Like the
trophy, these are the bests at the highest recorded skill, kept independently by DSDA. Items
stay out.

**D-046 — Any DSDA-Doom v0.30.x release is accepted by default (Accepted, owner, 2026-12-02).**
Amends D-007. The owner asked to accept every release of the 0.30 series ("aceitar qualquer
versão minor, isto é, qualquer v0.30.x") after v0.30.2 came out on 2026-12-02 and DDL did not
offer it. The reviewed list (`engines.toml`) gains an **accepted series** `0.30`: a stable
(non-draft, non-prerelease) upstream release tagged exactly `v0.30.<digits>` with a Linux
AppImage **and** a GitHub SHA-256 `digest` is offered by default like a pinned release, without
waiting for a DDL release. Its download is verified against that API digest and the expected
size; this proves transfer integrity from GitHub, not an independent review, which the owner
accepts for this series. Pinned entries keep precedence (their own size and hash). The series
also carries the audited `stats.txt` format (`stats_version = 1`, D-045): DDL's parser already
rejects any other format header, so a format change degrades to "progress unavailable", never a
misread. Any other series (e.g. 0.31) stays unreviewed until the owner extends the rule. Spec 118.

**D-047 — doomdecklauncher.com stays DNS-only on Cloudflare (Accepted, owner, 2026-12-02).**
The site and the signed Flatpak remote are served straight from GitHub Pages; the Cloudflare
proxy stays off (grey cloud). The owner wanted Cloudflare caching for latency but does not
accept any risk to the Flatpak remote: a stale cached `summary`/`summary.sig` after a failed
purge, or GitHub Pages failing to renew its HTTPS certificate behind the proxy, would break
`flatpak install`/`update`. GitHub Pages already serves through its own CDN. The purge
configuration (`CLOUDFLARE_CACHE_PURGE_TOKEN` secret, `CLOUDFLARE_ZONE_ID` variable) was removed,
so the Flatpak workflow takes its documented skip path and verifies served files with a
cache-busting query (specs 063 R6, 079 R5). Amended the same day (owner: "Acho que pode apagar de vez"): the purge step,
`scripts/flatpak/purge_cloudflare_cache.py` and its tests were deleted from both publishing
workflows; they always verify with a cache-busting query. Re-enabling the proxy needs a new
owner decision, a new scoped purge implementation and a Cache Rule plan for `/repo/`. Zone id for that case:
`24139bdf04cdc3a8d068c0839a47a2dd`.

| ID | Decision | Status |
| --- | --- | --- |
| D-001 | **License GPL-3.0-or-later.** Slint is used under its GPLv3 option, so no Slint attribution badge is required. | Accepted |
| D-002 | **Build and release on GitHub Actions.** Release binaries are built inside a pinned Steam Linux Runtime SDK container image. The owner tests on a physical **Steam Deck LCD** by downloading GitHub Release assets; there is no device access from development machines. | Accepted |
| D-003 | **Maximize work that needs no hardware.** Hardware-dependent behaviour sits behind traits with fakes; Deck checks are collected in `docs/deck-testing.md`. | Accepted |
| D-004 | **Docs in-repo only** (`docs/`, Markdown + `journal.yml`), spec-driven, no external trackers. | Accepted |
| D-005 | **Cargo workspace:** `crates/ddl-core` (logic, no UI deps) and `crates/ddl` (binary, Slint UI). | Accepted |
| D-006 | **Data formats:** TOML for hand-authored data (recipes, catalog, config templates), JSON for machine-written state. `serde_yaml` is unmaintained and not used. | Accepted |
| D-007 | **Engine versions:** by default DDL offers only DSDA-Doom releases whose SHA-256 is in DDL's reviewed list. Installing a newer unlisted release is an advanced action with a visible "not validated" warning. GitHub's asset digest proves transfer integrity, not independent trust. | Proposed |
| D-008 | **UI language:** English for the MVP, with every user-facing string translatable (Slint `@tr`). | Proposed |
| D-009 | **Pointer input inside DDL:** Steam Input layouts apply per shortcut, so a gyro/trackpad-as-mouse layout also drives DDL's own UI. DDL hides the cursor and ignores pointer motion without a click; navigation is gamepad-first. | Proposed — Needs Deck Validation |
| D-010 | **Community-contributable catalog.** Each mapset is one self-contained, human-readable TOML recipe under `catalog/` in this repository: sources (one or more packages from allowlisted hosts, with SHA-256), files to load and their explicit order, IWAD, complevel, DEH/BEX, credits and verification evidence. Adding a mapset is a pull request touching only that file (plus optional images with stated permission). CI validates every recipe with a `ddl` lint command (schema, hosts, hashes, order, references) and a `CONTRIBUTING.md` + PR template guide authors. Recipes may declare **optional components** (e.g. an add-on WAD), shown as per-profile toggles in the UI with their own load-order position. The UI must make it obvious which components are enabled and the resulting load order (e.g. main PWAD, then add-on) before launch. Every recipe declares its **base game** (required IWAD and accepted IWAD versions, e.g. Ultimate DOOM for SIGIL); the UI shows it on the mapset card and detail page together with whether the user has a matching IWAD. **Play is blocked** while the required IWAD is missing; the UI says which IWAD is needed and how to add it (install may still be allowed). Packages are usually archives (ZIP first): DDL downloads, verifies, safely extracts only the files the recipe names (paths inside the archive, case-exact), and arranges the load order itself — the user never unzips or orders files. End users see only the curated result: Install & Play. Required reference recipes: **AUGER;ZENITH** (Doomer Boards Project 37) with its optional add-on PWAD, and John Romero's **SIGIL** and **SIGIL II**. | Accepted |
| D-011 | **DSDA launch contract** (from `research/dsda-engine.md`). Every launch passes, as separate argv tokens: absolute `-iwad`; **one** `-file` list and **one** `-deh` list (DSDA keeps only the last occurrence of a repeated flag); explicit `-complevel` (omitting it falls back to a COMPLVL lump or MBF21); `-skill`; `-noautoload`; `-config <DDL-owned file>`; per-profile `-save`, `-data` and `-shotdir` directories created beforehand; a DDL-owned working directory. Pistol start is a per-launch `-pistolstart` (never combined with `-record`). The engine smoke test is `-v`. | Accepted |
| D-012 | **DSDA config ownership.** DSDA rewrites its whole config non-atomically on quit (and after a timedemo). DDL never writes the active config while DSDA runs; it provisions, backs up and merges only between runs, against a stored copy of the baseline it last applied (three-way merge). Per-profile scalar overrides use transient `-assign key=value`. | Accepted |
| D-013 | **Engine acquisition:** DDL downloads the unmodified official AppImage straight from upstream GitHub Releases into user storage, verifies size and SHA-256, and runs it as a separate program. If FUSE mounting fails, it falls back to `--appimage-extract` once and runs the full extracted AppDir's `AppRun`. DDL never mirrors or bundles the engine (GPL-2.0-or-later obligations would apply). | Accepted — Needs Deck Validation |
| D-014 | **User-supplied components.** A recipe component may be marked `user_supplied` (e.g. the paid SIGIL Buckethead and SIGIL II THORR soundtracks): DDL never downloads it, lets the user import the file from a controller-friendly picker, identifies it by SHA-256 when the recipe lists known hashes, and shows it as "not provided" until then. Free content is always fetched from its official source (romero.com, /idgames) with its bundled permission text kept in the install. | Accepted |
| D-015 | **Catalog downloads use direct file URLs**, never the /idgames API: the API sits behind a Cloudflare challenge that blocks automated clients. Each package lists its canonical /idgames path plus 2–3 allowlisted mirrors (e.g. gamers.org, dsdarchive.com) and the SHA-256 computed at review time. Engine releases are matched by tag + OS/arch pattern, since upstream asset names have changed twice, and then checked against the reviewed list (D-007). | Accepted |
| D-016 | **AUGER;ZENITH recipe shape:** `-iwad doom2.wad -file DBP37_AUGZEN.wad [add-on]`, complevel `vanilla` (2 on Doom II; D-030). The add-on is an exclusive choice: none (default), `DBP37_AlternateBlaster.wad` (the add-on linked in the release thread), or `DBP37_DeckardBlaster.wad`. Both come from `DBP37_Addons.zip` inside the canonical archive and load after the main PWAD. The EDGE-only add-on is not offered. | Accepted |
| D-017 | **IWAD identity and launch name.** IWADs are identified by content: published MD5/SHA-1 tables (identification, not security) first, lump heuristics second, the user decides when ambiguous. DDL stores each file's SHA-256 once computed. Because DSDA-Doom derives the game *mission* (Doom II vs TNT vs Plutonia vs NERVE) from the **filename**, every launch passes the IWAD through a DDL-owned symlink with the canonical name (`<data>/iwads/<variant>/<canonical>.wad` → the user's file). Launch complevels are always numeric; a recipe's `vanilla` is resolved by DDL from the identified family (doom 3, doom2 2, tnt/plutonia 4). | Accepted |
| D-018 | **Gamepad library: `gilrs`** (pure Rust, evdev on Linux) instead of SDL3 for DDL's own UI. Steam Input exposes its virtual controller as a normal evdev pad, which gilrs reads, and avoiding SDL keeps the build free of a C dependency. Revisit if Deck testing shows missing devices or double input. Update 2026-12-22: gilrs does not honour SDL's controller ignore list, so DDL applies it and merges all pads into one controller itself (spec 125). | Proposed — Needs Deck Validation |
| D-019 | **Catalog is embedded in the binary** for the MVP (`crates/ddl-core/build.rs` compiles every `catalog/*.toml` in): contributors still add one TOML file, and a release can never ship without its catalog. A new or changed recipe reaches users with the next DDL release; fetching catalog updates without a release is a later, separate decision. Installed mapsets resolve from their install manifest, never from the live catalog. | Accepted |
| D-020 | **Visual identity v2: unmistakably DOOM, tasteful and detailed** (owner request 2026-10-16, supersedes the restrained "furnace / steel" look of `design/ui.md`). Reference for *mood* is UZDeck (DOOM display lettering, hellish red/brown palette, wall-texture atmosphere), but the bar is higher: richer, more detailed and more polished than UZDeck. Rules that stay: **no id Software assets** (textures, sprites, the DOOM logo or fonts derived from them) — all art is original, generated or drawn for DDL, and every font has a verified open licence (OFL or similar); the themed display face is for titles, logo and big labels, while body text stays in a legible UI face; text sits on solid or darkened panels with ≥4.5:1 contrast, never directly on busy texture; amber focus rings stay obvious. | Accepted |
| D-021 | **Visual direction: Ember Cathedral, intensified** (owner pick 2026-10-16 from `design/visual-v2/`). Carved oxblood wall, bronze trim, bone-coloured Pirata One display titles, Barlow body text, amber focus ring. Implementation goes further than the mockup, per the owner's "more detailed" request: the wall texture visible around panels, thicker carved stone/bronze 9-slice frames, an art band at the top of content screens, and a legible DDL logotype (blackletter "DDL" at small size reads poorly). Supersedes the v1 tokens in `design/ui.md` §2; the interaction contract stays. | Accepted |
| D-022 | **Uninstalling a mapset** removes its install files; a checkbox in the confirm dialog (unchecked by default) also deletes its profiles and saves. Nothing outside DDL's library and profile dirs for that recipe is touched; the download cache and IWADs stay. (Owner decision 2026-10-17.) | Accepted |
| D-023 | **Logo v2: Rose Compass** (owner pick 2026-10-17 from `design/logo-v2/`): an octagonal rose window that becomes a compass around a single ember, with the upright hand-drawn DDL wordmark. Replaces the Ember Gate everywhere spec 013 placed the logo; SVG master rules of spec 013 R2 stay. | Accepted |
| D-024 | **Every mapset card shows a real screenshot** (owner, 2026-10-17: players must see screens in Discover; not showing them out of caution is overkill). Screenshots are **bundled** with DDL: one or more representative in-game shots per recipe, taken from public official or community sources (author/release pages, /idgames, ModDB, project repositories, Doomworld/DoomWiki), resized for the card/band, committed under `crates/ddl/ui/assets/screenshots/` with source and credit recorded beside them and shown in the UI. The painted concept art is only a fallback for a recipe that truly has none yet. A screenshot is removed on request of its author. The owner also allowed pointing at the image URL instead, provided the image shows as soon as Discover opens; bundling was kept because only it guarantees that offline and when a source host blocks automated clients. Each bundled file still records its source URL. | Accepted |
| D-025 | **Catalog updates without a release** (spec 019): DDL checks automatically (≤ once per 24 h, opt-out, plus a manual button) for `catalog.json` on the CI-maintained `catalog` branch, fetched over HTTPS from raw.githubusercontent.com; accepted only if newer than the embedded catalog and every recipe passes the same lint, with hosts taken from the binary's own allowlist. Installed mapsets still resolve from their install record (D-019); signing is a later hardening step. | Accepted |
| D-026 | **Local content: run anything the player brings** (owner, 2026-10-17: "é crucial que rode qualquer coisa arbitrária que a pessoa queira, e que seja possível ajustar a ordenação… adicionar PWADs em cima de coisas baixadas pelo DDL"). DDL launches **arbitrary user files** (whatever DSDA-Doom's `-file`/`-deh` accept) with a **player-adjustable load order**, both as standalone *custom setups* (IWAD + ordered files) and as **extra files layered on top of an installed catalog mapset**. User files are never executed, only passed as separate arguments; they are referenced in place (not copied) and identified by SHA-256 so a moved or changed file is reported, never silently used. Catalog recipes stay curated and verified; custom setups and layered extras are labelled "Custom — not verified". Lutris discovery is deferred (owner: "não precisa ainda"). | Accepted |
| D-027 | **Base games are playable without a mapset** (owner, 2026-10-19 Deck test: "tem que ser fácil de jogar só o base se a pessoa quiser"). Every base game DDL identifies among the player's IWADs (Ultimate Doom, Doom II, TNT, Plutonia, …) is a Library entry with its own profiles, saves and extras, launched at DSDA's vanilla complevel for that IWAD; one entry per game, classic `base/` copy preferred over KEX. No download or recipe is involved, and IWADs are still never bundled or downloaded. Settings → IWAD folders lists automatic sources alongside the player's folders. Spec 032. | Accepted |
| D-028 | **Dropbox as a fallback download host** (owner, 2026-10-19: "Pode, mas se conseguir achá-los no idgames seria ideal"). Catalog recipes prefer /idgames mirrors; a Dropbox shared link (`?dl=1`, with its `dl.dropboxusercontent.com` redirect target) is allowed only when the mapset is not on /idgames. The pinned SHA-256 and size limits still apply, so a replaced or vanished file fails cleanly. Prompted by the Doomer Boards catalog (spec 037). Extended the same day (owner: "pode"): **archive.org** (the DBP WAD archive item) and **doomshack.org** are allowed on the same terms, only for mapsets with no /idgames, dsdarchive or Dropbox source; Google Drive is not used. | Accepted |
| D-029 | **Logo v3: Rose Compass · Stained Glass** (owner, 2026-10-19: "Está ótimo, pode seguir"), from `docs/design/logo-v3/stained-glass/` (round 2). It evolves D-023's Rose Compass: octagonal bronze frame, a lead-came stained-glass rose in red and deep amber with small amber jewels, the bone compass star leading the read and a small amber ember; a simplified small tier for 32–64 px (app and window icon). The wordmark is the solid DDL on a dark tablet the owner approved. SVG only (gradients allowed, no raster or filters). Replaces D-023 everywhere the logo appears; applied by spec 039. | Accepted |
| D-030 | **Complevel by common sense, written as DSDA aliases** (owner, 2026-10-19: "Prefira os aliases"; "Remova essa info de verificação de complevel, vamos pelo bom senso"). A recipe's complevel comes from what the author states (TXT, `COMPLVL` lump, UMAPINFO) and otherwise from the port family by the community convention: vanilla/limit-removing → `vanilla`, Boom → `boom`, MBF → `mbf`, MBF21 → `mbf21`. Recipes use the alias whenever one names the level (DSDA v0.30.1 accepts `vanilla`, `boom`, `mbf`, `mbf21`; `vanilla` resolves by IWAD to 2, 3 or 4) and a number only for a level no alias names. There is no complevel verification status: `complevel_status` leaves the recipe schema and the player UI shows the level without process labels. Gameplay evidence in `[verification]` is unchanged. Spec 046. | Accepted |
| D-031 | **/idgames browse through DDL's own index, crawled very slowly** (owner, 2026-10-19: "Vamos pelo índice próprio, mas vamos bem devagar para não cair em limit/bloqueio"; "Tem como ordenar pelos mais relevantes?"). The Doomworld idGames API stays unused while Cloudflare challenges non-browser clients (HTTP 403 `cf-mitigated: challenge`, rechecked 2026-10-19). A CI job builds a facts-only index (path, size, date, title, author, game, port class; no descriptions, credits or txt bodies) from a mirror's `ls-laR.gz` and the per-file `.txt`, and publishes it on a branch like the catalog bundle (D-025). The crawl is deliberately slow: one request at a time with a pause between requests, a daily request budget so the first full pass spans several days, most relevant directories first (Cacowards winners, `megawads/`, then episodes, then single maps), and it stops for the day on 403/429/5xx. Entries are labelled **Unverified** in the UI, never claim compatibility, and are ranked by text match plus quality signals (Cacoward winner, already curated in the catalog, megawad/episode size, newest version). The owner approved publishing the derived index on 2026-10-20 ("Pode. Monitore e garanta que não estamos causando problemas para o idgames"): every crawl run reports its request telemetry and backs off after any 403/429/5xx (spec 050 R9). Specs 050–053. | Accepted |
| D-032 | **Controller defaults from the owner's 0.0.7 Deck test** (owner, 2026-10-20). New profiles and custom setups start on skill 4, labelled "(UV)"; skill 5 is labelled "(Nightmare)". Existing saved profiles keep their stored skill: DDL cannot tell a chosen 3 from the old default, and silently changing a player's choice is worse than one extra tap. Tabs are Home, Library, Discover, Settings. At a root screen B opens the quit dialog, B again closes it, and its left, initially focused button is Quit. The right stick scrolls scrollable views. Spec 057. | Accepted |
| D-033 | **DSDA template v4** (owner, 2026-10-20): VSync on with uncapped (interpolated) frame rate kept, so the Deck stops rendering far above its refresh rate; DSDA's horizontal and vertical look sensitivity preset to 5 for gyro-as-mouse. The owner's Steam Input gyro settings (Gyro to Mouse, 25000 px per 360°, gyro speed deadzone 0, Yaw conversion) go only into the Steam Deck guide — still no Steam Input code. Player edits survive the v3 → v4 migration. Spec 056. | Accepted |
| D-034 | **Flatpak on Flathub, submitted directly** (owner, 2026-10-20: "Quanto ao flatpak, quero no Flathub direto."). App id `io.github.vittau.Doom-Deck-Launcher`, runtime `org.freedesktop.Platform`, built from source with vendored Cargo crates. The engine stays the official DSDA-Doom AppImage downloaded at runtime (D-001, D-013 unchanged); inside the sandbox DDL always extracts it and runs `AppRun`, never FUSE. No in-app self-update when sandboxed; catalog and engine downloads stay in-app. The GitHub tarball remains the offline/advanced channel. **Flathub's Generative AI policy** (read 2026-10-20) forbids AI-generated or AI-assisted manifest content and AI-run submission PRs, and requires disclosure of AI-generated application code: the **owner** writes the manifest, the AppStream metainfo, the desktop entry and every submission/review text by hand, and discloses that the application code is AI-assisted. Agents make the application sandbox-ready (spec 059), research, and test builds the owner wrote; they never author or edit those packaging files or post to Flathub. The proposed `finish-args` in `docs/research/flatpak.md` §5.3 are research notes, not manifest text to copy. | Accepted |
