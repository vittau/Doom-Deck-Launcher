#!/usr/bin/env python3
"""Cut the lit panel out of Valve's Steam Deck press render for the website (spec 127).

Design-time tool (Pillow, numpy, cwebp). Source, not committed:
https://cdn.akamai.steamstatic.com/steamdeck/images/press/renderings/rendering07.png
The panel is an exact rectangle in that file; the black bezel around it stays untouched.

    python3 scripts/flatpak/cut-deck.py rendering07.png
"""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "packaging/flatpak/site/scene"
PANEL = (1009, 530, 2191, 1270)   # lit pixels: x0, y0, x1, y1
GLASS = (915, 470, 2285, 1326)    # panel plus the black bezel
BODY = (456, 440, 2744, 1352)     # the console: the CSS .deck box
CROP = (100, 200, 3100, 1760)     # the console with its soft shadow


def crop(array):
    return array[CROP[1]:CROP[3], CROP[0]:CROP[2]]


def main(source):
    image = np.array(Image.open(source).convert("RGBA"))
    if image.shape != (1800, 3200, 4):
        raise SystemExit("unexpected source image")
    shell = image.copy()
    shell[PANEL[1]:PANEL[3], PANEL[0]:PANEL[2]] = 0
    body = crop(shell).astype(float)
    # The shadow reaches the image edge: let it fade out before the crop ends.
    for axis in (0, 1):
        steps = np.arange(body.shape[axis])
        ramp = np.clip(np.minimum(steps, steps[::-1]) / 200, 0, 1)
        body[..., 3] *= ramp[:, None] if axis == 0 else ramp[None, :]
    # Where scene light may fall: the plastic shell, never the glass or the shadow.
    light = np.zeros_like(image)
    light[..., :3] = 255
    light[..., 3] = np.where(image[..., 3] > 250, 255, 0)
    light[GLASS[1]:GLASS[3], GLASS[0]:GLASS[2], 3] = 0
    light = light[BODY[1]:BODY[3], BODY[0]:BODY[2]]
    with tempfile.TemporaryDirectory() as tmp:
        for name, pixels, widths in (("deck", body.round().astype("uint8"), (2200, 1600, 1100)),
                                     ("deck-shell", light, (900,))):
            png = Path(tmp) / f"{name}.png"
            Image.fromarray(pixels).save(png)
            for width in widths:
                subprocess.run(["cwebp", "-quiet", "-q", "86", "-alpha_q", "95", "-m", "6", "-resize", str(width), "0",
                                str(png), "-o", str(OUT / f"{name}-{width}.webp")], check=True)


if __name__ == "__main__":
    main(sys.argv[1])
