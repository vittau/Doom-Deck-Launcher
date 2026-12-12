# 122 — Official Expansions category

**Status:** Done — 2026-12-12 (released in v0.0.24-official)  ·  **Depends on:** 015, 072, 073, 120
**Origin:** owner, 2026-12-12 ("Pode criar"), approving the coordinator's proposal after spec 120
held Legacy of Rust back: none of the eight visible Discover tags fits a sixteen-map official
expansion, so its recipe would be unreachable.

## Goal

Discover gains an **Official Expansions** category that gathers releases by id Software, its
partner studios and Doom's original designers, and Legacy of Rust joins the catalog through it.

## Requirements

- **R1 — Tag.** Add `official` to `catalog/tags.toml`: label `Official Expansions`, description
  "Released by id Software, a studio working with it, or one of Doom's original designers (for
  example John Romero's SIGIL); the recipe cites the release.", order `15` (after Cacowards,
  before Megawads). Update the header comment that lists the owner's Discover sequence.
- **R2 — Category order.** `CATEGORY_ORDER` in `crates/ddl/src/runtime.rs` gains `official`
  directly after `cacowards`. Cacowards stays the first category and the default one Discover
  opens. Update the tests that pin the owner's relative order and the visible chip labels.
- **R3 — Assignments.** Add `official` to the tags of `no-rest-for-the-living` (Nerve Software
  for id Software), `sigil` and `sigil-ii` (John Romero), `tech-gone-bad` and
  `phobos-mission-control` (John Romero's 2016 E1M8b/E1M4b), each with one cited sentence in the
  recipe's verification notes. Keep every existing tag. Update per-recipe tag tests.
- **R4 — Legacy of Rust.** Restore `catalog/legacy-of-rust.toml` from `vittau/pwads-120-h`
  (commit `f1966a0`) with `tags = ["official"]`, and restore its assertions in
  `crates/ddl-core/tests/catalog_120_h.rs` (they were removed in commit "Hold Legacy of Rust
  back until an official category exists" on main); the tag test expects `["official"]`.
  Add it to the embedded id list in `crates/ddl-core/src/catalog/tests.rs`. No other recipe
  change. `every_embedded_mapset_is_reachable_from_a_requested_category` must pass.
- **R5 — Older clients.** Confirm from the code (bundle carries `tags.toml`; spec 025/098 gate)
  whether an older DDL accepts a remote catalog that uses the new tag. Expected: it accepts it and
  simply has no chip for `official` (Legacy of Rust unreachable there, other recipes unaffected).
  If instead the gate would reject the bundle, stop and report before merging: older clients must
  not lose the spec 120 catalog.
- **R6 — Verification.** Headless render of Discover showing the category strip with the new chip
  and the Official Expansions category open (PNG in `docs/reports/122/`); fmt, workspace Clippy,
  `touch crates/ddl-core/build.rs`, then the ordinary test command in `docs/orchestration.md`;
  offline catalog lint.

## Out of scope

Other new tags, renaming categories, Master Levels, app release (the coordinator tags it).

## Acceptance criteria

- [ ] **A1** (R1–R3) — Discover's strip reads Cacowards, Official Expansions, Megawads, …; the
  category lists the six recipes in chronological order.
- [ ] **A2** (R4) — Legacy of Rust is embedded, reachable and its tests pass.
- [ ] **A3** (R5) — the report states, with code references, how an older client treats the bundle.
- [ ] **A4** (R6) — PNGs, lint and the ordinary suite pass.
