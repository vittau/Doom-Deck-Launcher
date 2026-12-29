# Orchestration playbook

How DDL is built: one **orchestrator** agent coordinates **worker** agents through Orca ADE.
Read this before taking over as orchestrator. Workers only need `AGENTS.md` and their brief.

## Roles

- **Owner** (human): sets direction, tests release builds on a physical Steam Deck LCD. Wants an
  autonomous end-to-end flow: escalate only questions that change the project's direction
  (scope, platform or engine, legal/licensing risk, conflict with an explicit owner request).
  Decide everything else, record it (`docs/decisions.md`, `docs/journal.yml`), and report it in
  the next status update. Talk to the owner in Brazilian Portuguese; repository text stays English.
  State decisions in plain language (spec/decision ids after the statement, never instead of it).
  - **Asking for input:** play `afplay /System/Library/Sounds/Ping.aiff`, mark the ask in the reply
    with `> 🔴 **PRECISO DE VOCÊ** — <one-line ask>` (where things stand, the ask with a
    recommendation, what proceeds without them), and — when the ask arises during autonomous work
    while the owner may be away — send it on Telegram through the Make MCP connector: scenario
    "Integration Telegram Bot", id `6660765` (team 3207272, zone us2), `scenarios_run` with
    `responsive: true` and data `{question, context, options, request_id}` (Portuguese). Skip
    Telegram when answering a question the owner just asked in chat. Never use it for routine status.
  - When the owner says they are away, keep working autonomously and use Telegram only for real asks.
  - Release testing (owner, 2026-12-02): verify on the Mac (tests, headless renders, live CLI
    checks), then publish; the owner tests on the Deck straight from the Flatpak release. Mark a
    release full/Latest only when the owner asks.
- **Orchestrator** (Claude Opus 5.5, effort high, running in an Orca terminal): turns research
  into specs, writes task briefs, dispatches and monitors workers, reviews and merges their
  branches, pushes, tags pre-releases, and owns `docs/status.md`, `docs/journal.yml`,
  `docs/decisions.md` and `OVERVIEW.md`. It does not do bulk implementation itself.
- **Workers**: implement one task each on their own branch and report with `worker_done`.

## Worker routing

**Current (owner, 2026-12-12): no OpenCode workers.** Route by the owner's current global
agent-spawning rules; spec 120's workers run Grok 4.7 high at the owner's explicit request
(`worker-start --agent grok --model grok-4.7 --effort high`). On its first start in a worktree,
Grok Build asks whether to trust the main repository path; answer `y` in that terminal (it is
this project's own repository) and Orca then types the brief. The OpenCode rows and the
"Launching opencode" section below are historical.

Follow the owner's current agent-spawning instructions. Through 2026-11-01 inclusive, use
GPT-6.1 Sol medium for medium-complexity work normally assigned to DeepSeek Flash high only
when Codex short-window usage is below 50%; otherwise use the normal routing below. Existing
workers keep their current conversations for the same task and review corrections.

| Work | Agent | Fallback at usage/token usage ≥90% |
| --- | --- | --- |
| High complexity or extensive context | Codex, GPT-6.1 Sol, medium | OpenCode, DeepSeek V4.1 Flash, high |
| Medium complexity, average task | OpenCode, DeepSeek V4.1 Flash, high | — |
| Simple parallel work | Claude Haiku 5.5, high | OpenCode, DeepSeek V4.1 Flash, medium |

The former OpenCode-only and unconditional one-day Codex preferences are superseded. Orca
skills remain the authority on dispatch, recovery and cleanup.

## Task lifecycle

1. **Spec first.** The contract is `docs/specs/NNN-*.md` (or, for research, the brief itself).
2. **Brief** — self-contained: Target, Change, Constraints, Ownership (files the worker may
   touch; it never edits the orchestrator-owned docs), Observable acceptance. Point to
   `AGENTS.md` and the spec rather than restating them. Always include: "never open visible
   windows or capture the screen — headless renders only"; which other workers are editing
   which files, and "merge `main` before your final checks"; iterate with focused checks for
   affected behavior, using one authoritative full suite only when needed (see Verification
   below); report at `docs/reports/NNN-*.md`; heartbeat per milestone. Briefs
   live in the orchestrator's session scratchpad and are **lost between sessions** — the spec is
   the durable contract; rebuild a brief from it.
3. **Placement** — one Orca worktree per task, top-level from `main`
   (`--no-parent --base-branch main`); the branch is `vittau/<task-name>`.
4. **Launch** — one Orca Run holds all tasks (reuse it across sessions with `run-use`) (`run-create` once; pass
   `--run <id>` to every `worker-start`). Confirm on screen that the brief landed and a turn
   started, and read the model and effort from the TUI footer.
5. **Monitor** (three Claude Code Monitors, re-armed every 30 minutes):
   - inbox: `orca orchestration check --wait --types "worker_done,escalation,question" --run <id> --json`
     (ack each delivery with `--ack <delivery_id>`, then re-arm);
   - health every 5 minutes: `scripts/orchestration/worker_health.py NAME=HANDLE …` — screen
     state, stalls, prompts, context and token usage.
   - GUI guard: `scripts/orchestration/gui_guard.sh` kills any worker-launched `ddl` window or
     `screencapture` (the owner works on this machine; see AGENTS.md).
   Heartbeats need no action.
6. **Review** the branch: scope limited to its ownership, tests and lint pass, claims cited
   (spot-check one or two against the source), acceptance criteria met, headless PNGs looked at.
   Send fixes back to the **same** terminal *before* releasing: `worker-release` of a
   worker-started Codex/Claude dispatch closes its terminal (`closed_agent_terminal`).
7. **Merge** with `git merge --no-ff`; resolve test-list conflicts (embedded recipe
   ids, item counts) as the union; verify the merge result proportionately before pushing
   (see Verification below). Worktrees share the local `main` ref, so merge on a scratch
   branch (`git switch -c verify/<task>`), check there, then fast-forward `main`
   (`git switch main && git merge --ff-only verify/<task>`). Use network e2e only as an
   opt-in diagnostic for relevant downloader/archive/engine integration changes or an
   investigation: `gh workflow run e2e.yml --ref main`. It is not a metadata, copy,
   catalog-only or UI release gate; upstream failures must remain visible, with download
   hashes, allowlists, timeouts and cases intact.
   Then `worker-release`, close the terminal, `worktree rm`, and update `docs/status.md` and
   `docs/journal.yml`. Keep merged task branches on the remote unless the owner asks
   (deleting remote refs needs the owner's OK).
8. **Pause / resume.** To stop a worker mid-task: snapshot its tree (`git stash create` →
   `git update-ref refs/keep/<name>`), have it commit a WIP and a handoff section in its report,
   push the branch, release it. To resume: a new worktree with `--base-branch <wip branch>` and a
   brief that starts with "read the handoff in the report".
9. **Release for the Deck** when a build is worth testing: push a `v0.0.N-<label>` tag (release
   workflow, spec 001) and add the checks to `docs/deck-testing.md`. After tagging, a worker adds
   the tag's saved-state fixture tree (`tests/fixtures/state/generate.py <tag>`, spec 055) and
   its name to the release guard test, so the next release must still read it.
   Then run `scripts/prune-target.py` in the main checkout (see Machine load): each version
   bump strands the previous version's build artifacts.

## Verification

Choose checks from the behavior that changed. Routine source CI keeps fmt, denied-warning
workspace Clippy, offline tests and catalog lint in one job. The ordinary test command is:

```sh
cargo test --workspace --locked -- --skip headless::journeys::title_fit_ --skip headless::journeys::categories_favorites_and_screenshots
```

Only the nine title-fit matrix cases and the category/favorites screenshot journey are
excluded; focused headless, navigation, model and persistence tests remain. For exhaustive
visual changes or another reason to run everything, choose one authoritative full-suite run
(`cargo test --workspace --locked` locally, or CI → Run workflow → `full_tests=true`).
Do not repeat it on macOS and Linux by habit. Manual full-suite runs cannot publish a catalog;
manual catalog publication uses `publish_catalog=true` with `full_tests=false` on `main`.

**UI geometry changes need the ordinary suite before merge.** Spec 111's worker ran only
focused filters; two ordinary headless journeys that hard-code card geometry
(`cards_keep_roomy_insets_and_one_tag_row`, `discover_and_detail`'s rail check) failed in CI
after the merge. When a change moves or resizes production nodes, require the ordinary test
command in the brief (or run it on the verify branch) before fast-forwarding `main`. Also:
a `[skip ci]` head commit skips CI for every commit in that push, so push a source merge on
its own or dispatch CI manually.

After documentation, workflow, metadata or test-only follow-ups that cannot invalidate a
previous full-suite result, check only affected behavior rather than rerunning that suite.
For workflow-only changes use `actionlint`, YAML parsing and static command/trigger checks;
for packaging metadata use the existing offline helper tests, XML parsing and first release
version check in `metadata.yml`. No Cargo or SDK build is needed for those edits. Source or
fixture changes still need appropriate focused tests; explain any untested requirement.

Keep the required Linux release build/smoke checks in `release.yml` and every signed Flatpak
publication gate in `flatpak-remote.yml`. Artifact-only `flatpak.yml` is an explicit manual
validation tool when a packaging build is useful. Website publication remains independent.
Duration savings from the lean workflow have not yet been measured; record relevant run
results before claiming a speedup.

## Machine load

All workers share the owner's Mac. Cold Rust/Slint builds are heavy: five in parallel pushed the
load average to ~170. Keep at most **four** code workers at once, and tell workers to iterate
with `cargo test -p ddl-core` / `cargo clippy -p ddl-core` (no Slint), using workspace
checks only when the affected behavior warrants them (see Verification).

**Disk.** Cargo never deletes old artifacts: the main checkout's `target/` had reached 80 GB on
2026-12-29, against under 4 GB for a fresh test build. `scripts/prune-target.py` (`--dry-run` to
preview) removes only workspace-crate artifacts abandoned for 7 days and keeps everything the
next build reuses. Run it after each release. After a Rust toolchain change or a large dependency
update, old third-party artifacts are dead too: run `cargo clean --profile dev` once instead. Do
not run a bare `cargo clean` for routine cleanup; it also deletes `target/headless` and
`target/vector-frames`. Task worktrees need nothing: `orca worktree rm` removes their `target/`.

## Launching opencode

`worker-start --agent opencode` can lose the first prompt, and the opencode TUI takes no
`--model` flag. Instead:

```sh
orca worktree create --repo id:<repo-id> --name <task> --no-parent --base-branch main --json
orca terminal create --worktree path:<worktree> --title opencode-<task> \
  --command "env OPENCODE_CONFIG_CONTENT='{\"model\":\"opencode-go/deepseek-v4.1-flash\"}' opencode --standalone" --json
orca terminal wait --terminal <handle> --for tui-idle --timeout-ms 90000 --json   # footer: "DeepSeek V4.1 Flash … · high"
orca orchestration worker-start --run <run> --spec "$(cat brief.md)" --task-title "<title>" \
  --terminal <handle> --worktree path:<worktree> --json
```

Owner instruction: avoid the V4.1 Flash Free model; use the paid Flash provider when
routing work to OpenCode. Close the fallback shell that a bare `worktree create` opens after
confirming it is idle. When an opencode task is settled: `worker-release` (it stays `retained`),
`opencode api session.list` → `opencode api session.interrupt --param sessionID=<id>` for its
session, then close the terminal.

## Known stalls

- A worker mid-turn may not read an `orchestration send` until its next checkpoint. For urgent
  corrections, type the instruction straight into its terminal (`terminal send --text … --enter`;
  opencode queues it).

- opencode **"Allow OpenCode to search the web?"** prompt: send Enter (option 1, allow).
- opencode ends a turn without `worker_done`: a plain `terminal send --text "continue" --enter`.
- Codex **"Update available"** menu fails `worker-start` at `agent_readiness`, but the terminal
  survives. Send `3` ("Skip until next version"), wait for `› Ask Codex`, then retry on that
  terminal with `worker-start --task <id> --retry-of <failed dispatch> --terminal <handle>
  --worktree path:<wt>`. Tell the owner an update is pending.
- An Orca or Codex restart can orphan workers; recover per the Orca `orchestration` skill.
- **Closing an opencode terminal does not stop its turn**, even with `--standalone`: the session
  keeps running headless in the shared `opencode serve` and keeps editing the worktree. Before
  handing that worktree to another agent: `opencode api session.list` (match
  `location.directory`), `opencode api session.interrupt --param sessionID=<id>`, and confirm its
  tool processes are gone. Never kill the shared service.
- opencode transient provider errors (`Upstream request failed … rank … not connected`, HTTP
  4xx/5xx) end the turn: nudge with `terminal send --text "continue …" --enter`. If opencode
  itself needs reconnecting the owner does it; then check the screen for the brief.
- Codex `worker-start` failing `agent_readiness` / `terminal_handle_stale` while Codex sits idle:
  `worker-release` that dispatch, then `worker-start --task <id> --retry-of <failed dispatch>
  --worktree path:<wt> --agent codex …` (a `failed` Task needs `--retry-of`; a `ready` one must
  not have it).
- The orchestrator resumed in a **new terminal** is fenced from its Run: `orca orchestration
  run-use --id <run>` first.
- `worker_health.py` decides "working" from the last 8 screen lines; Claude Code's spinner sits
  above a tip line. A false `IDLE` → read the screen before acting.
- doomworld.com and doomwiki.org return Cloudflare 403 to automated fetches; workers fall back
  to search snippets. Label such evidence secondary and spot-check it (the 2014 Cacoward of
  BTSX E2 was missed that way).

## Push and release policy

The orchestrator may push `main` and task branches and create pre-release tags without asking.
Ask the owner first before a force-push, before deleting remote refs, and before any
non-prerelease release.

## Product direction the orchestrator must keep

These come from the owner and are recorded in `OVERVIEW.md` / `docs/decisions.md`; the points
below are the ones most easily lost between sessions.

- **Platform order:** everything working and fully validated on the Steam Deck first; then
  Windows; macOS last (owner, 2026-10-19). Do not start port work or port research before the Deck
  validation is done, but keep new code portable (OS specifics behind `cfg`/traits).
- **Distribution:** GitHub pre-releases and the experimental signed self-hosted Flatpak remote
  at `https://doomdecklauncher.com/` (D-039; replaces D-035's original endpoint).
  The owner explicitly authorized agent-written packaging for this channel (specs 062–063).
  Flathub is a later, policy-bound option: do not submit these AI-assisted manifests or automate
  submission/review interactions. Spec 065 will replace the provisional page with a launcher-themed
  page and a prominent signed `.flatpakref` install link.
- **UI:** unmistakably DOOM, tasteful and detailed (D-020), better than UZDeck; UI work goes to
  Codex, and large visual changes are shown to the owner as headless renders before merging.
  Amber means focus only; only actions that launch a game are red (D-036/spec 064 supersedes
  spec 060's primary-action rule). Base-game menu/title art is an explicit owner-authorized
  exception to D-020; retain source/credit. The owner's hardware-renderer default is D-037.
- **Catalog:** community-contributable TOML recipes via PR (D-010); AUGER;ZENITH (with add-on),
  SIGIL and SIGIL II are reference mapsets.
- **Tracking** lives only in `docs/` (no Linear, no GitHub Issues except the automated
  `catalog-health` / `idgames-crawl` issues opened by workflows).

## Operational lessons (Orca 1.4.232, Codex 0.162, opencode 2.0.x)

- `orca worktree rm` **deletes the local task branch**: push the branch (or merge it) first.
- A task worktree may contain nested `git worktree`s a worker made (e.g. tag checkouts under
  `.scratch/` or its scratchpad): `git worktree remove --force` them, then `orca worktree rm`;
  finish with `git worktree prune`.
- Closing a worker-started terminal whose Dispatch is still running turns the Dispatch `failed`
  and the Task back to `ready`: restart it with `worker-start --task <id> --worktree path:<wt>`
  **without** `--retry-of`. `worker-start --terminal <h>` with `--spec` on a settled opencode
  terminal is how to dispatch a post-review fix to the same agent.
- Orca self-updates mid-run; afterwards a worker's heartbeat can be rejected ("not the exact
  process owning the dispatch") — later messages usually work again; keep the worker going.
- The typed inbox wait also returns heartbeats on this Orca version: read every message's `type`,
  ack the batch, re-arm.
- Running workers' typed inputs land mid-turn: for urgent corrections use
  `orca terminal send --text … --enter` on the worker's terminal, plus an `orchestration send` to
  `dispatch:<id>` for the record.
- `git ls-remote --heads origin <name>` matches by suffix (it found `vittau/idgames-index` for
  `idgames-index`); always use `refs/heads/<name>`.
- Never start a background `cargo test` on a tree with unresolved merge conflicts; resolve, commit,
  then verify.
- Codex budget: two concurrent GPT-6.1 Sol medium workers (one implementation, one research)
  took the 5h window from ~3% to ~93% in about 25 minutes (2026-10-28). Check usage before each
  Codex dispatch and expect one wide Codex task per window; route the rest per the fallback.
- `engine_install_reports_a_host_runtime_failure_actionably` can fail on Linux CI with
  `Text file busy (os error 26)` (parallel tests exec a freshly written fake AppImage); rerun the
  failed job before investigating (seen once, 2026-12-03, passed on rerun).
- After merging catalog or screenshot changes, `touch crates/ddl-core/build.rs` before the
  verification suite: on 2026-12-12 an incremental local build kept a stale embedded catalog, so
  three catalog tests passed on the Mac and failed in CI (spec 120 integration).
- An opencode worker may end its turn while its own background `cargo test` still runs; it
  usually resumes when the shell finishes. Check for the test process before nudging.

## Open follow-ups (keep this list current)

- Published app: `v0.0.26-any-screen` (`8fa9f19`, full release, Latest at the owner's request before Deck testing):
  one controller from all pads and a layout independent of the window size (125); Deck checks TV1–TV3
  pending. Before it, `v0.0.25-screenshots` (`f950698`, full release): catalog covers and readiness
  (123, 124); SC1–SC3 pending. Before it, `v0.0.24-official` (`04cb0d9`, full release): Official Expansions category and Legacy of
  Rust (122); Deck checks OE1–OE3 pending. Before it, `v0.0.23-update-flow` (`6231974`, full release): engine update flow (119);
  the owner validated UF1–UF3 on the Deck (2026-12-02). Before it, `v0.0.22-engine-series` (`9fe8e3f`, also full): any DSDA-Doom v0.30.x is accepted
  (118, D-046); Deck checks ES1–ES3 pending. The site stays DNS-only on Cloudflare and the
  purge step is deleted from the workflows (D-047); never enable the proxy without the owner. Before it, `v0.0.21-polish` (`927275f`): progress polish (117) on top of 0.0.20's
  per-mapset progress (116, D-045) and 0.0.19's menu launch (114, D-044). The owner validated
  PG1–PG6 and MM1–MM4 on the Deck (2026-11-03); PP1–PP3 pending. Catalog floor is 0.0.20;
  Arrival MAP10 and Haste MAP17 are excluded in the catalog.
- Outreach: plan in `docs/outreach.md`; repository gates done, owner did a fresh `.flatpakref`
  install. r/DoomMods and Doomworld (Source Ports) posted 2026-10-26; r/DoomMods removed it and
  Doomworld warned the account for "AI slop" (posting restricted). Outreach is on hold until the
  owner picks the next channel; every post is written by the owner, never from an agent draft.
- Saved-state fixtures (spec 055) exist through `v0.0.15-local`; 0.0.16–0.0.18 have none.
  D-042 allows breaking state while experimental, so add fixtures only if the owner wants them.
- Pending Deck checks that need the owner's own WAD folder: LC2, LC4–LC6, the remaining parts
  of LC7 and RV3 (custom/blocked setups). No SD card on the owner's Deck (SD steps N/A).
- Headless Chicken is known broken on Linux with DSDA-Doom 0.30.1 (report 110, status). The
  maintainer closed the owner's fix and issues on 2026-10-31: dsda-org/dsda-doom does not
  review AI-generated PRs or issues. Never open or draft an upstream contribution there; any
  report to that project is written by the owner. Forcing a newer host SDL2 with `LD_PRELOAD`
  avoids the crash in CI; the owner parked the case on
  2026-11-05; do not raise or work on it (recipe text included) until the owner reopens it.
- Codex was at 74% of its 5h window on 2026-10-23 evening; check usage before routing per the
  temporary override (through 2026-11-01).
- CI follow-up (owner deferred on 2026-10-23): cache the Flatpak build dir and `target/`
  (~5.5 of 6.6 minutes are recompilation). Measure before claiming a speedup.
- D-041: specs 051–053 stay deferred without priority; preserve the index tooling.

## Where state lives

`docs/status.md` (now), `docs/journal.yml` (history), `docs/decisions.md` (decisions in force),
`docs/specs/` (contracts), `docs/research/` (evidence), `docs/reports/` (worker reports),
`docs/deck-testing.md` (owner's Deck checklist and results), `docs/outreach.md` (community posts).
An orchestrator taking over starts by
reading these and this file, then `orca orchestration run-use --id <run>` (needed whenever the
coordinator runs in a new terminal) and `orca orchestration worker-list --run <id> --json` for live
workers, and `orca worktree list --repo id:<repo-id> --json` for leftover worktrees.

Current identifiers: repo id `7bde2174-d352-4dd8-9057-f2b433ecbbf2`; current Run
`run_c6621f6a7e08` (created 2026-12-02 for spec 118; `run_705f06678595` is no longer usable). Monitors (inbox wait, `worker_health.py`, `gui_guard.sh`)
are Claude Code Monitors that expire every 30 minutes and must be re-armed while workers run;
stop them when no worker is active. Published branches written by CI: `catalog` (catalog bundle,
spec 019) and `idgames-index` (daily /idgames index, spec 050; first publish 2026-10-20, 10,885
entries).
