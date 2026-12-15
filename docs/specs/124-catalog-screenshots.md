# 124 — Refresh catalog screenshots independently of launcher releases

Owner request: deliver new and replacement screenshots with catalog updates.
This extends the bundled-only behavior of D-024. Sourcing missing art is separate.

- Publish a versioned screenshot hash index beside the unchanged catalog JSON.
  Include image-only changes in catalog serials across CI, tarball and Flatpak.
  Do not raise the minimum version or change recipe or install identity.
- After adopting an updated catalog, load its first declared screenshot per
  mapset, including installed ones. Use the existing automatic check preference
  and manual check. Network and JPEG decoding stay off the UI thread. Retry
  missing images on later checks. Keep offline cache access with updates disabled.
- Only use approved repository paths at the accepted source commit. Bound
  index, transfer, pixel and work sizes. Check SHA-256, JPEG and dimensions.
  Skip identical embedded files. Cache atomically under XDG cache. A failed
  image must not reject a catalog or prevent use of bundled or painted art.
- Use the refreshed image in cards, Home, details and header, with source credit.
  Verify with offline fixtures, including same-name replacements, opt-out,
  invalid data, cache reuse, and a headless render. No publishing in this task.
