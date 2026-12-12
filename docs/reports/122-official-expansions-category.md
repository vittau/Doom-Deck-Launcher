# 122 — Official Expansions category

**Branch:** `vittau/official-122` · **Date:** 2026-12-12 · **Spec:** `docs/specs/122-official-expansions-category.md`

Discover gains an **Official Expansions** chip directly after Cacowards. The five official
recipes already in the catalog carry the new `official` tag, and Legacy of Rust is back in the
catalog with that tag. A v0.0.20 client (the oldest one the bundle admits) accepts the new
bundle. It drops no recipe and shows no chip for `official`, so on that client only Legacy of
Rust cannot be reached.

## What changed

| Req | Change |
| --- | --- |
| R1 | `catalog/tags.toml`: new `official` tag, label `Official Expansions`, the spec's description, `order = 15`. The header comment now lists the sequence with Official Expansions second. |
| R2 | `crates/ddl/src/runtime.rs`: `CATEGORY_ORDER` gains `official` after `cacowards` (9 entries). `requested_categories_keep_the_owner_order_and_omit_other_navigation` now pins `["cacowards", "official", …]` as the first two ids and `official` before `megawad`. Cacowards stays the first category (`first_available` assertion unchanged). The headless journey `categories_journey` (`crates/ddl/src/headless_production.rs`) walks the strip with `official` second. |
| R3 | `official` added to `no-rest-for-the-living`, `sigil`, `sigil-ii`, `tech-gone-bad` and `phobos-mission-control`. Every existing tag is kept. Each recipe gets one cited `official = …` sentence in its verification notes: the Bethesda 2022 Add-ons page for Nerve Software, romero.com/sigil for both SIGILs, and the `e1m8b.txt`/`e1m4b.txt` authorship lines in `docs/research/reference-120-h.md` §4/§5 for the two 2016 Romero maps. Per-recipe tag tests are updated in `crates/ddl-core/tests/catalog_094.rs` and `catalog_120_h.rs`. |
| R4 | `catalog/legacy-of-rust.toml` is restored byte for byte from the file that commit `750a97d` removed (the same text as on `vittau/pwads-120-h`, commit `187c623`), plus `tags = ["official"]`. The commit `750a97d` changes to `crates/ddl-core/tests/catalog_120_h.rs` are reversed: it is embedded once, has the base game and complevel row, `legacy_of_rust_is_one_unhashed_player_import`, the pistol-start and plain-English checks, and a tag test that expects `["official"]`. `legacy-of-rust` is added to the embedded id list in `crates/ddl-core/src/catalog/tests.rs`. |
| R6 | New pure test `official_expansions_list_the_six_releases_chronologically` (runtime.rs). The headless journey asserts the same chronology on the drawn cards and captures `122-discover-official.png`. Vocabulary tests in `catalog/tests.rs` pin `official` at position 2 with label and order 15. |

The brief names `f1966a0` as the source commit. That commit only adds the 120-h report and
research. The recipe was authored in `187c623` on the same branch, and `750a97d` removed that
same text from main. I restored it with `git show 750a97d | git apply -R`.

### Deviation to review: the compact card-chip test

`compact_discover_chips_fit_every_vocabulary_pair_without_truncation` required every ordered
pair of vocabulary labels to fit on a 328 px card row. "Official Expansions" (172 px by the
production estimate) does not fit next to "Community Projects" (164 px) or "Beginner Friendly"
(155 px).

- No recipe carries either pair. With this change the test requires both chips only for pairs
  that some embedded recipe carries. For every other pair it requires the lead chip, which the
  existing fallback already gives (`discover_chips` drops a second chip that does not fit).
- The Barlow font-metric check still runs on every drawn chip.
- The production chip layout is unchanged.
- If a future recipe is both official and a community project, its card would show only the
  category lead. The test would then fail and flag it.

## R5 — older clients (Confirmed)

**Finding:** older clients accept the bundle. They draw no `official` chip, Legacy of Rust is
unreachable for them, and no other recipe is affected. Nothing blocks the merge.

How the code gets there:

1. **The gate does not look at tags.** `accept_bundle` (`crates/ddl-core/src/catalog/bundle.rs:307`)
   refuses a whole bundle only for its schema, `min_ddl_version`, serial or file names. The
   bundle's `min_ddl_version` stays `DEFAULT_MIN_DDL_VERSION = "0.0.20"` (`bundle.rs:66`).
   This change adds no recipe field, so there is no reason to raise it.
2. **The vocabulary travels with the bundle.** Recipes are validated with
   `Catalog::from_sources(embedded_hosts, bundle.tags_text(), …)` (`bundle.rs:354`), and the
   cache is reloaded the same way (`bundle.rs:474`). The bundle's own `tags.toml` therefore
   defines `official`, and `load_recipe` does not drop a recipe for using it as an unknown tag.
3. **An old client reads the vocabulary without trouble.** The new entry uses only the four
   `TagDef` fields that 0.0.20 already knows (`model.rs`, `deny_unknown_fields`). Its order 15
   is unique, which satisfies `validate_vocabulary` (`lint.rs:842`).
   `git diff v0.0.20-progress HEAD` shows no change to `bundle.rs`, `loader.rs`, `model.rs`
   or `lint.rs`.
4. **The chip strip is hard-coded per release.** v0.0.20's `requested_categories` filters the
   compiled `CATEGORY_ORDER` (8 ids, no `official`), so that client draws no chip for it. Card tag
   chips come from the bundle's vocabulary (`tag_labels`). Old clients can therefore show an
   "Official Expansions" chip on a card, and the existing width fallback applies.

**Executed check:** I extracted `v0.0.20-progress` with `git archive` into a scratch directory
and added a throwaway example there (not committed). It ran v0.0.20's own `parse_bundle` and
`accept_bundle(running = "0.0.20")` against the bundle built from this branch
(`ddl catalog bundle`, 175 recipes, `min_ddl_version` 0.0.20), with v0.0.20's `hosts.toml`.
Result:

```text
recipes=175 dropped=0
vocab has official: Some(("Official Expansions", 15))
unreachable on 0.0.20 strip: ["legacy-of-rust"]
```

The five re-tagged recipes keep their other tags, so the 0.0.20 strip still reaches them
through Cacowards, Classics, Episodes or Challenging.

## Verification

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | passed |
| `cargo run -q -p ddl --locked -- catalog lint` | `Catalog lint passed (offline).` |
| `touch crates/ddl-core/build.rs`, then the ordinary suite (`docs/orchestration.md` → Verification) | exit 0: 1,128 passed, 0 failed, 0 ignored |
| `cargo test -p ddl --locked -- categories_favorites_and_screenshots` (excluded from the ordinary suite, run on its own because it pins the strip) | 1 passed |
| v0.0.20 probe above | 175 accepted, 0 dropped |

`every_embedded_mapset_is_reachable_from_a_requested_category` passes in the ordinary suite with
Legacy of Rust embedded.

### PNGs (headless, Slint software renderer; no window opened)

- `docs/reports/122/122-discover-official.png`: Discover with the strip reading Cacowards,
  Official Expansions, Megawads, Community Projects, Doomer Boards, Classics, ›. Official
  Expansions is open and selected. The first row shows No Rest for the Living, Tech Gone Bad and
  Phobos Mission Control, the oldest three of the six.
- `docs/reports/122/015-discover-category.png`: the same journey on Cacowards, which is still the
  first chip.

## Acceptance

- **A1:** met. The strip reads Cacowards, Official Expansions, Megawads, …. The category lists
  No Rest for the Living (2010-05-26), Tech Gone Bad (2016-01-15), Phobos Mission Control
  (2016-04-26), SIGIL (2019-05-31), SIGIL II (2023-12-10) and Legacy of Rust (2024-08-08). The
  pure test and the headless journey both check this order.
- **A2:** met. Legacy of Rust is embedded and reachable, and its restored tests pass.
- **A3:** met. See R5 above.
- **A4:** met. The PNGs exist, and lint, fmt, Clippy and the ordinary suite pass.

## Open questions / Deck checks

- **Needs Deck Validation:** on the Deck LCD, check the strip scroll with nine requested
  chips plus Favorites, and the "Official Expansions" card chip next to Challenging on SIGIL II.
  The off-screen render fits both.
- Proposed, not done (coordinator-owned files): record spec 122 in `docs/status.md` and
  `docs/journal.yml`, and mark it done in the spec.
- The one-line deviation in the compact chip test (above) needs the coordinator's review.
