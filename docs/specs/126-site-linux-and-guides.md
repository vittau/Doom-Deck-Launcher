# 126 — Website: other Linux devices, guides, current test status

**Status:** Implemented · **Depends on:** 083, 125
**Origin:** owner, 2027-01-01, after a search and AI-answer check: correct the site, make clear DDL
also works on Linux devices other than the Steam Deck, add pages (never mapset pages), update the
GitHub metadata.

## Facts

- **Observed (2027-01-01, one run each).** Six neutral questions through OpenAI's web search
  (Codex CLI). DDL was recommended first for two launcher questions and third for a GZDeck
  replacement; it was absent for "play WADs on a Steam Deck", a Legion Go S question and a
  how-to-play question. Two answers repeated the site's outdated "still need testing on a
  physical Deck".
- **Confirmed.** The owner validated install, update, find owned games, play and return on a
  Steam Deck LCD (`docs/deck-testing.md`, `docs/outreach.md` G1/G4).
- **Confirmed (repository).** Only x86-64 Linux builds exist. The Flatpak declares
  `--require-version=1.16.0`, because `--device=input` arrived in
  [Flatpak 1.16](https://github.com/flatpak/flatpak/blob/1.16.0/NEWS). CI installs every signed
  build on an Ubuntu 26.04 x86-64 runner and runs `ddl --version`.
- **Confirmed.** [Ubuntu 24.04 ships Flatpak 1.14](https://packages.ubuntu.com/noble/flatpak). The
  engine AppImage needs glibc 2.34 or newer on the host (`docs/research/dsda-engine.md`).
- **Not tested.** Any handheld or PC other than the owner's Deck LCD.

## Requirements

- **R1 — Current test status.** The site says the core flow works on a Steam Deck LCD and that
  newer features may still await a hardware pass. It never says the Deck is untested.
- **R2 — Other Linux devices.** Site, README, guide, `llms.txt` and structured data say DDL works on
  other x86-64 Linux handhelds and PCs (SteamOS, Bazzite, desktop distributions), name the
  requirements, and say plainly that the Deck LCD is the only device tested so far. No ARM,
  Windows or macOS support is claimed.
- **R3 — Guides.** Static pages under `/guides/<slug>/`, sharing one layout, linked from the home
  page, in the sitemap and in `llms.txt`: playing WADs on Steam Deck, other Linux devices, finding
  your IWADs. Self-canonical, readable without JavaScript, one analytics tag, no new event (D-040).
- **R4 — No third-party content pages.** No page about a mapset, and no page reviewing another
  launcher. Other projects are named only where a reader must choose, in neutral facts with a link.
- **R5 — Publication.** Both publishers keep the guides; the page-only publisher accepts
  `guides/*` and still rejects signed repository files.
- **R6 — GitHub.** Description and topics name SteamOS, Linux handhelds and megawads.
- **R7 — IndexNow (after Bing Webmaster Tools recommended it).** When the page publisher changes the
  site, it sends the sitemap's URLs to [IndexNow](https://www.indexnow.org/documentation) after
  verifying the deployment. The key is public by design. A failure is a warning, never a failed
  publication.

## Acceptance

Offline site tests cover the sitemap, links, canonical URLs, analytics count, the removed claim and
the publisher allowlist. Headless renders are checked at desktop and phone widths. After
publication every URL answers 200.
