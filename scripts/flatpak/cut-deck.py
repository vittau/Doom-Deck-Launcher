#!/usr/bin/env python3
"""Cut the lit panel out of Valve's Steam Deck press render for the website (spec 127).

Design-time tool (Pillow, numpy, cwebp). Source, not committed:
https://cdn.akamai.steamstatic.com/steamdeck/images/press/renderings/press_oled_front_brazilian.png
The panel is an exact rectangle in that file; the black bezel around it stays untouched.

    python3 scripts/flatpak/cut-deck.py press_oled_front_brazilian.png
"""
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "packaging/flatpak/site/scene"
PANEL = (761, 235, 1743, 849)   # lit pixels: x0, y0, x1, y1
GLASS = (715, 205, 1790, 874)   # panel plus the black bezel
CROP = (300, 165, 2205, 940)    # the console and its contact shadow


def crop(array):
    return array[CROP[1]:CROP[3], CROP[0]:CROP[2]]


def main(source):
    image = np.array(Image.open(source).convert("RGBA"))
    if image.shape != (980, 2500, 4):
        raise SystemExit("unexpected source image")
    shell = image.copy()
    shell[PANEL[1]:PANEL[3], PANEL[0]:PANEL[2]] = 0
    body = crop(shell).astype(float)
    # Let the contact shadow fade at the crop edges.
    across = np.arange(body.shape[1])
    body[700:, :, 3] *= np.clip(np.minimum(across, across[::-1]) / 90, 0, 1)
    body[..., 3] *= np.clip((body.shape[0] - 1 - np.arange(body.shape[0])) / 12, 0, 1)[:, None]
    # Where scene light may fall: the plastic shell, never the glass or the shadow.
    light = np.zeros_like(image)
    light[..., :3] = 255
    light[..., 3] = np.where(image[..., 3] > 250, 255, 0)
    light[GLASS[1]:GLASS[3], GLASS[0]:GLASS[2], 3] = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name, pixels, widths in (("deck", body.round().astype("uint8"), (1800, 900)),
                                     ("deck-shell", crop(light), (900,))):
            png = Path(tmp) / f"{name}.png"
            Image.fromarray(pixels).save(png)
            for width in widths:
                subprocess.run(["cwebp", "-quiet", "-q", "86", "-alpha_q", "95", "-m", "6", "-resize", str(width), "0",
                                str(png), "-o", str(OUT / f"{name}-{width}.webp")], check=True)


if __name__ == "__main__":
    main(sys.argv[1])
