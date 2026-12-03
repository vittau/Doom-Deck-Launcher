# 119 — Engine update feedback and honest trust copy

**Status:** Done (A4 needs Deck) · **Milestone:** M4 · **Depends on:** 010, 019, 118 · **Decision:** D-046
**Origin:** owner, 2026-12-02 (asked to rethink the flow and apply something better), after updating to DSDA-Doom 0.30.2 on the Deck with 0.0.22: "a UI
é um pouco estranha, pois fala que a versão é revisada" and "ao clicar em check for updates não
tem nenhum feedback óbvio, aparece um botão embaixo".

## Context

Since D-046, a DSDA-Doom 0.30.x release is accepted because it belongs to the series and its
download matches GitHub's SHA-256 digest; nobody reviewed that individual release. The
Settings → Engine copy still says "reviewed" (`crates/ddl/ui/wiring-strings.slint`):
`trust` "Reviewed transfer digest" (always shown under the version, `runtime.rs` ~L3577, even for
a manual or unreviewed engine), `reviewed-update` "Install reviewed update", `no-updates` "No
reviewed update available. …", and `engine-ready` "Engine installed · reviewed digest" (first
run).

Check for updates (`Command::Updates`) usually finishes in under a second; the only visible change
is a new button (id 72) appearing below Roll back, or the small `no-updates` line replacing
`pre-check`. Focus stays on Check for updates. The catalog check next to it already reports its
result with a toast (`Event::Catalog` → `invoke_show_toast`, spec 019 R5).

## Requirements

- **R1 — Trust line per engine.** The line under the version describes the active engine:
  - an engine DDL installed with `reviewed: true` (pinned or accepted series):
    `Official DSDA-Doom release · SHA-256 verified`;
  - an engine installed through the unreviewed opt-in:
    `Unreviewed DSDA-Doom release · SHA-256 verified`;
  - a manually registered engine: `Manual engine · not verified by DDL`;
  - no engine: the line is not shown.
- **R2 — First-run copy.** `engine-ready` becomes `Engine installed · SHA-256 verified`.
- **R3 — One update slot, one status line (owner: "new version XXX available!" + "Update
  now").** The engine section has a single update action in the slot of today's Check for
  updates button (focus id 70) and one status line directly beside or under it. The separate
  button that appears below Roll back (id 72) and the `pre-check` / `no-updates` lines go away.
  The slot and line follow one state machine:

  | State | Status line | Button (id 70) | A does |
  | --- | --- | --- | --- |
  | Not checked yet | `Check whether a newer DSDA-Doom is available.` | `Check for updates` | start the check |
  | Checking | `Checking for updates…` | `Checking…`, inert | nothing |
  | Update found | `New version {version} available!` (emphasised) | `Update now` | install `{version}` and select it (spec 118 R7) |
  | Up to date | `DSDA-Doom {active} is up to date.` | `Check for updates` | check again |
  | Check failed | `Could not check for updates. Connect and try again.` | `Check for updates` | retry |
  | No engine | (existing first-install copy) | (existing install action) | unchanged |

  Emphasis uses the existing type sizes and colours only (D-020/D-036: amber is focus only, red
  is for game-launch actions); `Update now` is a normal button. Focus stays on id 70 through
  every transition, so the player sees the label change under the cursor and can press A again.
- **R4 — After an update.** The existing progress screen runs as today; on success DDL returns
  to Settings → Engine with the toast `Updated to DSDA-Doom {version}`, the version line shows
  the new engine, the state is "Up to date", and Roll back offers the previous version. A failed
  or cancelled install returns to "Update found" with the existing error toast.
- **R5 — State lifetime.** The state lives in the runtime only (not persisted). Leaving and
  re-entering Settings keeps it for the session; installing, rolling back or selecting an engine
  resets "Update found"/"Up to date" to "Not checked yet" unless R4 sets it.
- **R6 — No other wording says "reviewed" in the engine section.** Search the engine section,
  first run and their toasts/sheets for "review" and adjust only engine-trust wording; leave
  unrelated uses ("Review base games", config review) alone. Every new string is `@tr`; remove
  strings that become unused (`reviewed-update`, `no-updates`, `pre-check`, `trust` if replaced).
- **R7 — Nothing else changes.** The catalog check row, Roll back row and the rest of Settings
  keep their behaviour; move them only if the removed id-72 button frees space, and keep every
  node inside its panel at 1280×800. Spec 118's update logic is unchanged.

- **R8 — Offered version already installed (found 2026-12-02, owner about to roll back).** After
  Roll back from 0.30.2 to 0.30.1, 0.30.2 is still installed but inactive, so Check for updates
  offers it and today's install fails with `Error::AlreadyInstalled`. When the version behind
  `Update now` is already installed, A selects it (`select_engine`, which keeps the current one as
  the Roll back target) instead of downloading, then follows R4 (toast `Updated to DSDA-Doom
  {version}`, state "Up to date"). The status line and button stay as in R3. Applies to the CLI
  only if it shares the code path; do not change `install_reviewed*` semantics for other callers.

## Out of scope

Engine logic, D-046 policy, catalog check copy, any other screen's layout, Headless Chicken.

## Acceptance criteria

- [x] **A1** (R1, R2, R6) — headless tests read the trust line for each engine kind and the
  first-run copy; a test asserts no node in the engine section/first run contains "reviewed".
- [x] **A2** (R3–R5) — runtime tests drive every row of the R3 table (including a check that
  stays in flight), assert the line, button label and that focus stays on 70; A on `Update now`
  installs the newest version; success returns with the toast and "Up to date"; a failed install
  returns to "Update found"; rollback resets the state; with the offered version already
  installed but inactive, A selects it without a download and reaches "Up to date" (R8).
- [x] **A3** — headless PNGs of Settings → Engine for each R3 state at 1280×800, plus first run
  with an engine; the coordinator reviews them before merging.
- [ ] **A4** — *Needs Deck Validation:* Check for updates gives obvious feedback in both outcomes
  and the copy reads correctly at arm's length.

## Verification

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, focused
headless/runtime tests, then the ordinary test command from `docs/orchestration.md` (this change
touches production UI nodes).
