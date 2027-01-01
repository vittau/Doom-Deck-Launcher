# Report 127 — Website: the cathedral journey

## What changed

The home page opens on the project's cathedral in layers, with Valve's Steam Deck render showing the
launcher. The Deck stays beside a five-step tour. Guides and questions come before the
technical details, and guide pages share the same header and artwork. See the
[spec](../specs/127-site-cathedral-journey.md).

## Design review

Reviewer: GPT-6.3 Astra, high effort, read-only, given renders, the generated site, the live page and
Lighthouse results.

| Category | Round 1 | Round 2 |
| --- | ---: | ---: |
| Visual quality | 8.8 | 9.1 |
| Usability | 7.8 | 8.5 |
| Readability | 7.5 | 8.7 |
| Motion | 8.2 | 8.9 |
| Responsive behaviour | 8.3 | 7.9 |
| SEO and indexability | 8.7 | 9.3 |
| **Overall** | **8.0** | **8.6** |

Both rounds ended in "publish after fixes". All six findings of round 2 were then fixed: clipped install steps on
phones (the cause of the lower responsive score), contrast of inactive labels, focus on the
Deck's screen, one transition under reduced motion, a tight margin, and first-launch wording that differed from the guide. The
reviewer has not scored the page after those fixes.

Not applied: a deployment concern already covered by the publisher's checks, and a copy button
(one click selects the whole command).

## Verification

- 48 offline site tests pass.
- Headless renders at ten widths from 320 to 1920 pixels and the three guides at 360: no text,
  link or image crosses the window edge. Also rendered with reduced motion and with JavaScript off.
- Lighthouse 12.8.2, mobile preset, same local server with gzip, three runs each: 96–98 and LCP
  2.5–2.8 s, against 90 and 3.4–3.5 s for the page live on 2027-01-01. Measured before the round 2 fixes.
  Accessibility and SEO scored 100 in the earlier full runs.

## Open

- **Needs Deck validation:** smoothness in the Deck's own browser. Only still frames were reviewed.
- No explicit licence was found for Valve's press render; it is credited to Valve. Owner's decision.
- Publication waits for the owner's approval.
