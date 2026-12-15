# 124 — Catalog screenshot updates

## Implementation

CI generates a separate schema-1 screenshot index from the linted catalog.
The catalog and index pin the same content commit and serial. Replacing a JPEG
alone triggers publication and advances the same serial used by the release and
Flatpak builds. Older launchers can still consume the original catalog format.

The UI loads the first declared image for each recipe on a background thread.
A manual catalog check retries missing images even at the same serial. The CLI
update also warms the cache. The existing automatic opt-out preserves offline
reads. The UI prefers downloaded art on Home, cards, details and the header.
Installed items take current screenshot metadata without writing install records.

The index is capped at 256 KiB. Only approved repository paths at the pinned
commit are requested. JPEGs must pass SHA-256, format and size checks (192 KiB,
640×360 through 1280×800) before atomic publication under XDG cache. These
hashes verify consistency with the index. The catalog and index are unsigned.
The worker starts at most 64 image transfers within 45 seconds per batch, with
the existing per-request deadlines. Subsequent checks can fill gaps. The batch
limits decoded covers to 256 at 384×240 or smaller. Embedded matches use no
download or thumbnail allocation. Old hash files remain in disposable cache.

## Verification

- Generated the sidecar locally from 175 recipes. Checked all 154 hashes
  against Git blobs at the pinned commit. The index was 14,603 bytes.
- Eight targeted offline tests passed, covering bundled assets, changed and new
  images, mismatched publications, bad inputs, cache repair and reuse, installed
  metadata, catalog adoption, repeat startup, and off-screen Slint rendering.
  Inspected the offline SIGIL detail and header render at 1280×800.
- Formatting, ddl Clippy with warnings denied, YAML parsing and diff checks passed.
  No full workspace run, remote publication or release.

## Dependencies and follow-up

All versions were already locked. The binary directly uses image 0.25.10 for
bounded JPEG decoding and thumbnail generation, tempfile for private staging
and atomic cache files, and the build script uses workspace sha2 for embedded
hashes. The CI script uses Python 3.11+ standard library modules.

Proposed D-024 amendment: allow verified first-image refreshes from the catalog
repository while retaining bundled offline art. Needs Deck Validation after the
first supporting release and real paired publication. The 21 recipes without a
source image remain unchanged.
