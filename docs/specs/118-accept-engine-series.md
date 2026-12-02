# 118 — Accept any DSDA-Doom v0.30.x release

**Status:** Done (A6 needs Deck) · **Milestone:** M4 · **Depends on:** 004, 010, 116 · **Decision:** D-046
**Origin:** owner, 2026-12-02: DSDA-Doom v0.30.2 was published and "Check for updates" said no
reviewed update was available; the owner asked to accept any v0.30.x.

## Context

Today a discovered release is `Reviewed` only when its tag is pinned in
`crates/ddl-core/data/engines.toml` (`ReviewedList::contains_tag`, `discovery::classify_release`).
The list is embedded at build time and holds only v0.30.1, so v0.30.2 is `Unreviewed`, and
Settings → Engine → Check for updates filters it out (`services.rs`, `Command::Updates`). The UI
install path (`Command::InstallEngine` → `EngineManager::install_reviewed_with_progress`) only
resolves pinned entries, first run and the empty-engine Settings action hard-code `"0.30.1"`
(`runtime.rs`), and progress import is gated on `ReviewedList::audits_stats`, which looks only at
pinned entries.

Upstream v0.30.2 (verified 2026-12-02 with `gh api repos/dsda-org/dsda-doom/releases`): asset
`dsda-doom-0.30.2-linux-x86_64.appimage`, 19,765,752 bytes, digest
`sha256:f2574e2086d44bb09ed99e94dcd3ad9cb7b38fca23591cee8d78b526bb205d0f`; the release also ships
`dsda-doom-0.30.2-linux-x86_64.appimage.zsync`, which the asset pattern already ignores.

## Requirements

- **R1 — Accepted series in the reviewed list.** `engines.toml` gets a `[[series]]` table (schema
  stays loadable; bump `schema_version` only if the parser requires it, and keep every validation
  rule of the existing entries). The one entry: `series = "0.30"`, `stats_version = 1`,
  `license = "GPL-2.0-or-later"`, `validated = false`. Validation rejects a malformed series (must
  be `<digits>.<digits>`), duplicates, and a `stats_version` other than the supported one.
  v0.30.1 stays pinned exactly as it is.
- **R2 — Series membership is strict.** A tag belongs to series `0.30` only when it is exactly
  `v0.30.` followed by one or more ASCII digits (`v0.30.2`, `v0.30.15`); `v0.30.2-rc1`,
  `v0.30`, `v0.300.1`, `v0.31.0` and `0.30.2` do not.
- **R3 — Classification.** `classify_release` returns `Reviewed` for a pinned tag (unchanged) and
  also for a non-draft, non-prerelease series member that has a Linux AppImage **and** a parsable
  SHA-256 `digest`. A series member without a digest stays `Unreviewed` (so it is never offered
  by default). Everything else is unchanged.
- **R4 — Install an accepted release.** Installing a version that is not pinned but is an
  accepted series member resolves it from the discovery result/cache (no extra request when the
  cache has it; otherwise one forced discovery). The request uses size and the API digest as the
  expected SHA-256, `reviewed: true`, and a download URL built as
  `RELEASE_DOWNLOAD_BASE/<tag>/<asset>` (through the manager's `download_base`, as for pinned
  entries) from a bare asset file name, never the API's `browser_download_url` as given. The
  existing smoke test must report the same version. Pinned entries keep using their own values.
  An unknown version, or one whose series membership or digest check fails, returns
  `Error::UnknownVersion` as today. The CLI `ddl engine install <version>` follows the same path.
- **R5 — Progress for the series.** `audits_stats(version)` is true for a pinned entry with
  `stats_version = 1` (unchanged) and for a version that is a member of an accepted series whose
  `stats_version` is 1 (same R2 rule applied to the version string). The strict `stats.txt`
  header check in `progress/parse.rs` stays as it is.
- **R6 — Attribution.** For an accepted-series version, attribution uses the series licence and
  the tag-derived release and source URLs (`RELEASE_TAG_BASE`/`SOURCE_TREE_BASE`).
- **R7 — Update offer.** Check for updates lists the `Reviewed` versions newer than the active
  engine, newest first, compared numerically per dot-separated component (`0.30.10` > `0.30.2`).
  The update button installs the **newest** one and then selects it (as today). When none is
  newer, it shows the existing "No reviewed update available" text. This also fixes today's case
  where the button could target the already installed version.
- **R8 — First install.** First run and the empty-engine Settings action install the newest
  `Reviewed` release from a non-forced discovery (cache honoured); when discovery fails or yields
  nothing, they fall back to the newest pinned entry (`ReviewedList::newest()`). No hard-coded
  version literal remains in `runtime.rs`.
- **R9 — Nothing else changes.** Unreviewed opt-in, manual engine paths, rollback, run guard,
  D-013 extraction fallback and the 24 h throttle behave as before. No new dependency.

## Out of scope

Pinning v0.30.2 by hash, any series other than 0.30, AppImage self-update (`.zsync`), UI copy or
layout changes, Headless Chicken (parked by the owner; do not touch its recipe or status).

## Acceptance criteria

- [x] **A1** (R1, R2) — list parsing tests: the embedded list has the series; malformed and
  duplicate series and a wrong `stats_version` are rejected; membership table test covering
  every example in R2.
- [x] **A2** (R3) — classification tests with a recorded-style v0.30.2 fixture (values above):
  with digest → `Reviewed`; without digest → `Unreviewed`; prerelease skipped; `v0.31.0` →
  `Unreviewed`; v0.30.1 still uses its pinned entry.
- [x] **A3** (R4) — fake-server install of an accepted-series release succeeds with the digest,
  fails on size and hash mismatch with no partial state, builds the URL from the base (a hostile
  `browser_download_url` is ignored), and records `reviewed: true`.
- [x] **A4** (R5, R6) — `audits_stats("0.30.2")` and `audits_stats("0.30.15")` are true;
  `"0.31.0"`, `"0.30.2-rc1"` false; attribution for 0.30.2 has the tag URLs.
- [x] **A5** (R7, R8) — runtime/service tests: with 0.30.1 active and 0.30.1 + 0.30.2 reviewed,
  the button installs 0.30.2; with 0.30.2 active, "no update" shows; numeric ordering; first run
  picks the newest reviewed from discovery and falls back to the pinned newest when offline.
- [ ] **A6** — *Needs Deck Validation:* on the Deck, Check for updates offers 0.30.2, the update
  installs and launches a mapset, and progress still shows.

## Verification

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, focused
`cargo test -p ddl-core engines` / `progress`, then the ordinary test command from
`docs/orchestration.md` once before reporting.
