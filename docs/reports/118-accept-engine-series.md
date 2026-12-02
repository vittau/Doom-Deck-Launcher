# 118 — Accept any DSDA-Doom v0.30.x release

## Changes

- **R1 — accepted series in the reviewed list.** `crates/ddl-core/data/engines.toml` gains one
  `[[series]]` table (`series = "0.30"`, `stats_version = 1`, `license = "GPL-2.0-or-later"`,
  `validated = false`) after the unchanged v0.30.1 pin. `schema_version` stays `1`: the new field
  is optional and the parser needs no bump. `ReviewedSeries` in
  `crates/ddl-core/src/engines/dsda/reviewed.rs` validates the series key as exactly
  `<digits>.<digits>`, rejects duplicate keys and any `stats_version` other than the audited one,
  and requires a licence. Every existing validation rule of `[[version]]` is untouched, and a
  document without a series still loads.
- **R2 — strict membership.** `ReviewedSeries::accepts` strips the series key and one `.`, then
  requires a non-empty remainder of ASCII digits. `ReviewedList::series_for_version`,
  `series_for_tag` and `accepts_tag` expose it. The membership table test covers `v0.30.2`,
  `v0.30.15`, `v0.30.0` (members) and `v0.30.2-rc1`, `v0.30`, `v0.300.1`, `v0.31.0`, `0.30.2`,
  `v0.30.`, `v0.30.2.1`, `v 0.30.2` (not members).
- **R3 — classification.** `discovery::classify_release` returns `Reviewed` for a pinned tag as
  before, and also for a stable release accepted by a series **with** a Linux AppImage and a
  parsable SHA-256 digest. A series member without a digest (or with only another algorithm)
  stays `Unreviewed`; drafts and prereleases are still dropped before classification.
- **R4 — installing an accepted release.** `EngineManager::install_reviewed_with_progress` keeps
  the pinned path byte for byte. Any other version is rejected unless it is a series member, then
  resolved from discovery: a non-forced `discover(false)` first (cache honoured, zero requests
  when the cache has it), and only when that outcome came from the cache or failed is one forced
  discovery made. The request uses the API's size and digest, `reviewed: true`, and a URL built as
  `<download_base>/<tag>/<bare asset name>`; the API's `browser_download_url` is never used, and a
  non-bare asset name or zero size is refused. Unknown versions, failed membership and a missing
  digest return `Error::UnknownVersion`; a failed forced discovery keeps `Error::Discovery`. The
  CLI `ddl engine install <version>` reaches the same method, and the install smoke test still
  requires the reported version to match.
- **R5 — progress.** `ReviewedList::audits_stats` now answers true for a pinned audited entry as
  before, and for any member of a series whose `stats_version` is the audited one. The strict
  `stats.txt` header check in `progress/parse.rs` is unchanged.
- **R6 — attribution.** `EngineManager::attribution` uses the series licence and the tag-derived
  `RELEASE_TAG_BASE`/`SOURCE_TREE_BASE` URLs for an accepted-series version; pinned versions and
  unreviewed installed versions are handled as before.
- **R7 — update offer.** `Command::Updates` filters to `Reviewed` versions strictly newer than the
  active engine, sorts them newest first with the new
  `reviewed::compare_versions` (numeric per dot-separated component, so `0.30.10` > `0.30.2`) and
  de-duplicates. The Settings button now shows when the list is non-empty and targets its first
  element, so it can no longer install the version that is already active; an empty list keeps the
  existing "no reviewed update" text.
- **R8 — first install.** New `Command::InstallNewestEngine` resolves the newest `Reviewed` release
  from a non-forced discovery and falls back to `ReviewedList::newest()` (the newest pinned entry)
  when discovery fails or yields nothing. First run and both empty-engine Settings actions use it;
  no hard-coded version literal remains in the production paths of `runtime.rs`. The shared
  install-and-select code moved into `Services::install_engine_command`, which also selects the
  version the manager actually installed instead of the raw argument (correct for tag arguments).
- **R9 — nothing else.** Unreviewed opt-in, manual engines, rollback, the run guard, the D-013
  extraction fallback and the 24 h throttle are untouched. No dependency was added.

One existing headless guard was adjusted, not removed: `headless_production.rs` asserted that
startup and local actions make zero release requests, and the first install now legitimately makes
one. The scene seeds the fake API with an empty release list (so the install falls back to the
pinned v0.30.1, keeping every screenshot and version unchanged), startup and the settings/local
actions assert the request count is unchanged, `first_run` asserts exactly one request with no
`If-None-Match` for the first install (the retry is served by the 24 h cache), and the later
Check-for-updates count is updated from two to three with a comment naming the first install.

Tests added: the reviewed-list parsing/validation and membership tables, `compare_versions`, the
digest rule in classification with a recorded-style v0.30.2 fixture
(`crates/ddl-core/tests/fixtures/engines/releases-0.30.2.json`: the published size
19,765,752 and digest `sha256:f2574e…05d0f`), cached/forced series installs against a loopback
server (success, hostile `browser_download_url`, size mismatch, hash mismatch, no digest, unknown
series, no request for a non-member), series attribution, the progress gate for `0.30.2` versus
`0.30.2-rc1`/`0.31.0`, and `Services`-level tests for the update offer, the button's target, "no
update" when 0.30.2 is active, first install from discovery and the pinned offline fallback.

## Verification

- `cargo fmt --all --check` — clean.
- `cargo clippy --workspace --all-targets -- -D warnings` — clean.
- `cargo test -p ddl-core` — 687 lib tests passed plus every integration/doctest target.
- `cargo test -p ddl --bin ddl engine_series_tests` — 5 passed.
- `cargo test -p ddl --bin ddl headless::journeys:: -- --skip title_fit_ --skip
  categories_favorites_and_screenshots` — 26 passed, including the adjusted R8 guard.
- `cargo test --workspace --locked -- --skip headless::journeys::title_fit_ --skip
  headless::journeys::categories_favorites_and_screenshots` — all targets passed; see the
  coordinator-facing summary for the totals.
- `main` was merged before the final checks (`Already up to date`).
- No visible window was opened and no screen capture was taken; no UI layout changed.

## Open questions

- Should `ddl engine install` **without** a version also prefer the newest release a cached
  discovery offers, instead of the newest pinned entry? R8 scopes the discovery-based choice to
  first run and the Settings action, so the CLI default was left on `ReviewedList::newest()`.
- The `main` merge is local only (`origin/main` was not fetched); CI fetch/merge remains with the
  coordinator.

## Spec items left open

- **A6** — *Needs Deck Validation:* on the Deck, Check for updates offers 0.30.2, the update
  installs and launches a mapset, and progress still shows. Hardware-only; not run here.

## Proposed documentation changes (coordinator-owned files)

- `docs/specs/004-engine-manager.md` R1/R3: note that D-046 extends `Reviewed` to the accepted
  series, so the "in R1's list" wording is no longer pinned-only.
- `docs/research/upstream-sources.md` §2.1: record the v0.30.2 asset size and digest used by the
  classification test (kept in the fixture only for now).
- `docs/status.md` and `docs/journal.yml`: record spec 118 as merged once you accept it.
