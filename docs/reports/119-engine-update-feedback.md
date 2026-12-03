# 119 — Engine update feedback and honest trust copy

## Changes

- **R1 — trust line per engine.** `crates/ddl/ui/wiring-strings.slint` replaces `trust` with
  `trust-official`, `trust-unreviewed` and `trust-manual`; `crates/ddl/src/runtime.rs` renders
  `Runtime::engine_trust` from the active `dsda::InstalledEngine`: a manual engine
  (`Origin::Manual`) says "Manual engine · not verified by DDL"; any other engine installed with
  `reviewed: true` (pinned or accepted series) says "Official DSDA-Doom release · SHA-256
  verified"; an unreviewed opt-in install says "Unreviewed DSDA-Doom release · SHA-256 verified".
  No engine renders no trust line at all. The old always-shown "Reviewed transfer digest" is gone.
- **R2 — first-run copy.** `engine-ready` is now "Engine installed · SHA-256 verified". The
  existing first-run layout, action and focus are unchanged.
- **R3 — one slot, one state line.** A private `UpdateState` (`NotChecked`, `Checking`,
  `Available(version)`, `UpToDate`, `Failed`) drives both the id-70 label and the single status
  line directly under it; `UpdateState::action` decides what A does. The separate id-72 button
  and the `pre-check` / `no-updates` labels are removed. The states and copy are exactly the R3
  table: prompt / "Checking for updates…" + "Checking…" (inert) / "New version {version}
  available!" (24 px, the next existing size above body) + "Update now" / "DSDA-Doom {active} is
  up to date." / "Could not check for updates. Connect and try again." + "Check for updates".
  With no engine the existing version line, install action and focus are kept, labelled with the
  existing "Install DSDA-Doom" string (the old "Check for updates" label lied about what A did).
- **R4 — after an update.** `Updated to DSDA-Doom {version}` toast, the new version line, "Up to
  date" and the replaced engine on the Roll back row. An update install now returns to Settings
  with focus still on 70 (before, any engine install forced focus 2). A failed or cancelled
  install restores `Available(version)` and keeps the existing error presentation.
- **R5 — state lifetime.** The state lives only in `Runtime::update_state`; it is never persisted.
  Starting an engine install, a selection or a rollback resets it through
  `Runtime::engine_selection_changed`, and R4 then sets the post-update state. Leaving and
  re-entering Settings keeps it (asserted in the journey).
- **R6 — no other "reviewed" wording.** The engine section and first run now only say
  "reviewed" inside the required "Unreviewed DSDA-Doom release…" copy. `reviewed-update`,
  `no-updates`, `pre-check`, `trust` and the unused `update-error` string are deleted from the
  Slint global and from the `Text` enum; `Problem::Update` maps to the new failure line.
  Unrelated uses ("Review base games", the config notice, the Arachno reviewed install) are
  untouched.
- **R7 — nothing else changes.** The engine section is composed top to bottom with 16 px between
  block boxes: version 36–80, trust 96–128, licence + URL 144–200, update button 216–272, status
  line 288–320, Roll back 336–416, catalog label 432–472, catalog check 488–544, catalog toggle
  564–644. The catalog block therefore moved down, but the whole 644 px stack stays inside the
  700 px panel; the catalog toggle remains reachable by the existing focus-follow scroll, as
  before. `assert_engine_spacing` in the journey checks every gap and the panel bound at
  1280×800. When a check runs, the header subtitle now says "Checking for updates…" instead of the
  generic "Checking files…". Spec 118's update list, ordering and install logic are unchanged.
- **R8 — offered version already installed.** `Snapshot::installed_versions` lists every installed
  engine. When the offered version is in it (inactive after a Roll back), A now starts the new
  `Command::SelectEngine` → `EngineManager::select_engine`, which makes the current engine the
  Roll back target; there is no progress screen and no download. Success goes through the same R4
  handler (toast + "Up to date"). `install_reviewed*` is untouched, so other callers (the CLI)
  keep their semantics.

Both production test seams grew: the headless scene's reviewed list now carries the same
`0.30` series the shipped list has, its loopback engine server serves a synthetic v0.30.2 script,
and the journey really checks, installs, fails and selects 0.30.x releases through the production
commands.

## Verification

- `cargo fmt --all --check` — clean.
- `cargo clippy --workspace --all-targets -- -D warnings` — clean.
- `cargo test --workspace --locked -- --skip headless::journeys::title_fit_
  --skip headless::journeys::categories_favorites_and_screenshots` — **exit 0**: 273 ddl tests
  (10 filtered), 687 ddl-core tests and every integration/doctest target pass.
- New tests:
  - `runtime::engine_update_feedback_tests::trust_copy_describes_each_engine_kind_honestly`
    (A1/R1, R2, R6): reads the trust line for reviewed, unreviewed, manual and no engine, reads the
    first-run copy, and asserts no engine-section/first-run node says "reviewed" for a reviewed
    engine.
  - `runtime::engine_update_feedback_tests::the_update_slot_follows_one_state_machine`
    (A2/R3–R5, R8): every R3 row including an in-flight check, the id-70 label and focus on 70
    each time, newest-version action, failed install back to "Update found", success toast +
    "Up to date", failed check, reset on engine change, and the R8 `update_needs_selection` rule.
  - `headless::journeys::engine_updates_reset_and_remove_folder`: the real flow — failed check
    (no focus-stealing panel), up to date, checking frame (with the header asserted to read
    "Checking for updates…"), update found, real install to 0.30.2 with toast/rollback target,
    session persistence across section switches, failed install back to "Update found", rollback
    reset, and R8 selecting the installed 0.30.2 without opening Progress. It also asserts
    `assert_engine_spacing` (16 px between every block and the 700 px panel bound, at not-checked
    and update-found) and the API request count (no extra discovery, no download on select).
  - `headless::journeys::settings_rows_and_about` and `first_run_and_engine_setup` assert the
    official trust line and the first-run copy and capture the new frames.

## PNGs (1280×800, own frames)

| File | State |
| --- | --- |
| `docs/reports/119/119-engine-no-engine.png` | No engine: existing install slot, no trust line |
| `docs/reports/119/119-engine-not-checked.png` | Not checked yet |
| `docs/reports/119/119-engine-checking.png` | Checking, focus still on the inert slot |
| `docs/reports/119/119-engine-update-found.png` | Update found + "Update now" |
| `docs/reports/119/119-engine-up-to-date.png` | Up to date |
| `docs/reports/119/119-engine-check-failed.png` | Check failed, retryable in place |
| `docs/reports/119/119-engine-updated.png` | After a real update to 0.30.2, Roll back 0.30.1 |
| `docs/reports/119/119-engine-update-install-failed.png` | Failed install back to Update found |
| `docs/reports/119/119-engine-update-selected.png` | R8: 0.30.2 selected again after rollback |
| `docs/reports/119/119-first-run-engine.png` | First run with an engine, new R2 copy |

## Open questions / notes

- **"Inert" checking button.** The node stays `actionable` (no dimmed state) so `sync` cannot move
  focus off id 70 and the amber ring stays under the player's cursor while the label changes; A is
  ignored because the state action is `Inert` and the check holds the busy gate. If the coordinator
  prefers the visibly disabled treatment, the focus guarantee needs a different implementation.
- **No-engine slot label.** R3 says the no-engine row keeps the existing install action; the
  action is unchanged, but the label now reuses the existing "Install DSDA-Doom" string instead of
  "Check for updates", because the slot must describe what A does.
- **Failed check presentation.** A failed check no longer raises the `Problem::Update` panel (that
  panel takes focus 800, contradicting "focus stays on 70"); the slot line is the only feedback,
  which is what A2 requires. The old `update-error` string was therefore removed.
- **A4 — Needs Deck Validation:** obvious feedback and arm's-length legibility on the Deck still
  need the owner.
