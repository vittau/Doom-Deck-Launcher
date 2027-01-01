#!/usr/bin/env python3
"""Split the Ember Cathedral into the website's moving layers (spec 127).

Design-time tool: it reuses the original vector scene (docs/design/logo/scene.py),
draws the apse and the nave as separate layers and exports them with headless Chrome
and cwebp. Publication and tests only read the committed files.

    python3 scripts/flatpak/generate-site-scene.py --chrome <path to Chrome>
"""
import argparse
import importlib.util
from pathlib import Path
import random
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "packaging/flatpak/site/scene"
LOGO = ROOT / "docs/design/logo"
spec = importlib.util.spec_from_file_location("scene", LOGO / "scene.py")
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
W, H = 3840, 1240
CX, FLOOR, VY, HALF, K, SPRING = W / 2, 1090, 700, 450, 1.35, 600
ROSE = (CX, 352, 118)
NS = 'xmlns="http://www.w3.org/2000/svg"'


SOFT = []  # gradient definitions used by the soft-light overrides below


def falloff(alpha, n, reverse=False):
    """Gradient stops equal to scene.py's n stacked translucent shapes."""
    stops = []
    for i in range(13):
        t = i / 12
        depth = t if reverse else 1 - t
        stops.append(f'<stop offset="{t:.3f}" stop-color="@" stop-opacity="{1 - (1 - alpha / 3) ** (n * depth):.4f}"/>')
    return "".join(stops)


def soft(kind, attributes, color, stops, shape):
    gid = f"soft{len(SOFT)}"
    SOFT.append(f'<{kind} id="{gid}" {attributes}>{stops.replace("@", color)}</{kind}>')
    return f'<path fill="url(#{gid})" d="{shape}"/>'


def glow(cx, cy, rx, ry, color, alpha, steps=8):
    return soft("radialGradient", "", color, falloff(alpha, steps * 3), s.ellipse(cx, cy, rx, ry))


def gloom(w, depth, alpha, steps=8):
    return soft("linearGradient", 'x1="0" y1="0" x2="0" y2="1"', s.DARK, falloff(alpha, steps * 3),
                s.rect(0, 0, w, depth))


def vignette(w, h, cx, cy, rx, ry, color, alpha, steps=8, grow=1.6):
    outer = soft("radialGradient", "", color,
                 f'<stop offset="{1 / grow:.3f}" stop-color="@" stop-opacity="0"/>'
                 f'<stop offset="1" stop-color="@" stop-opacity="{1 - (1 - alpha / 3) ** (steps * 3):.3f}"/>',
                 s.ellipse(cx, cy, rx * grow, ry * grow))
    frame = s.path(s.rect(0, 0, w, h) + s.ellipse(cx, cy, rx * grow, ry * grow), color, True,
                   s.op(1 - (1 - alpha / 3) ** (steps * 3)))
    return outer + frame


# scene.py stacks shapes because the logo masters allow no gradient opacity. A browser
# bands those stacks, and these layers are rasterized here, so use real gradients.
s.glow, s.gloom, s.vignette = glow, gloom, vignette


def document(defs, body, box=(0, 0, W, H)):
    return (f'<svg {NS} viewBox="{" ".join(s.num(v) for v in box)}">'
            f"<defs>{defs}{''.join(SOFT)}</defs>{body}</svg>")


def scaled(points, k):
    return [(CX + (x - CX) * k, VY + (y - VY) * k) for x, y in points]


def apse():
    """Everything seen through the great arch, without the rose and the fires."""
    d, rng = s.Defs("ap"), random.Random(54)
    stone = d.radial([(0, "#7A3A2C"), (.4, s.STONE[5]), (.8, s.STONE[3]), (1, s.STONE[1])], 600, CX, 560)
    opening = s.arch(CX, FLOOR, SPRING, HALF, K)
    b = s.path(s.rect(CX - 760, 0, 1520, H), s.STONE[1])
    b += s.path(s.poly(s.arch_offset(CX, FLOOR, SPRING, HALF, K, 60)), stone)
    for i in range(1, 7):
        tone = (s.mix(s.STONE[2], s.STONE[6], i / 7) if i % 2 else s.mix(s.STONE[1], s.STONE[4], i / 7))
        b += s.path(s.poly(scaled(opening, 1 - i * .045)), tone)
    k = 1 - 7 * .045
    b += s.path(s.poly(scaled(opening, k)), stone)
    by = VY + (FLOOR - VY) * k
    b += s.masonry(CX - HALF * k, 120, CX + HALF * k, by, 22, 70, rng, s.AMBER)
    b += s.glow(CX, 560, 520, 420, "#F08A3C", .05, 10)
    for x, spring, half in ((CX - 150, 640, 50), (CX, 610, 58), (CX + 150, 640, 50)):
        b += s.lancet(d, x, by - 40, spring, half, .95, rng, lights=1)
    for i in range(5):
        t0, t1 = i / 5, (i + 1) / 5
        y0, y1 = FLOOR - (FLOOR - by) * t1, FLOOR - (FLOOR - by) * t0
        w0, w1 = HALF * (1 - .3 * t1) + 20, HALF * (1 - .3 * t0) + 20
        b += s.path(s.poly([(CX - w0, y0), (CX + w0, y0), (CX + w1, y1), (CX - w1, y1)]),
                    s.mix(s.STONE[2], s.STONE[5], .6 - i * .1))
        b += s.path(s.rect(CX - w0, y0, w0 * 2, 3), s.mix(s.STONE[5], s.AMBER, .35))
    b += s.floor_tiles(d, CX - 760, CX + 760, FLOOR, H, CX, VY, rng, CX, 900)
    b += s.gloom(W, 300, .12)
    return d.svg(), b


def nave():
    """The front wall, side bays, piers and floor, with the great arch cut open."""
    d, rng = s.Defs("nv"), random.Random(54)
    wall = d.radial([(0, s.STONE[6]), (.25, s.STONE[4]), (.6, s.STONE[2]), (1, s.STONE[0])], 2100, CX, 620)
    b = s.path(s.rect(0, 0, W, H), wall) + s.masonry(0, -10, W, FLOOR, 38, 112, rng)
    piers = [(60, 120), (700, 130), (1340, 170), (2500, 170), (3140, 130), (3780, 120)]
    spring = 470
    for (xa, wa), (xb, wb) in zip(piers, piers[1:]):
        if xa == 1340:
            continue
        bc, half = (xa + xb) / 2, (xb - xa) / 2 - (wa + wb) / 4
        heat = max(.25, .85 - abs(bc - CX) / (W / 2) * .7)
        b += s.mouldings(bc, FLOOR, spring, half, 1.7, [
            (46, s.STONE[1]), (34, s.STONE[5]), (24, s.STONE[2]),
            (12, s.mix(s.STONE[5], s.BRONZE_RAMP[2], heat * .6)), (4, s.STONE[1])])
        niche = d.linear([(0, s.STONE[0]), (.55, s.STONE[2]), (1, s.STONE[1])], 0,
                         s.apex(spring, half, 1.7), 0, FLOOR)
        b += s.path(s.poly(s.arch(bc, FLOOR, spring, half, 1.7)), niche)
        b += s.masonry(bc - half, s.apex(spring, half, 1.7), bc + half, FLOOR, 30, 90, rng)
        b += s.path(s.poly(s.arch(bc, FLOOR, spring, half, 1.7)), s.DARK, opacity="0.35")
        b += s.lancet(d, bc, 860, 520, half * .36, heat, rng)
        b += s.shaft_of_light(bc, 860, half * .3, bc + (CX - bc) * .25, FLOOR + 140, half * .9, .03 * heat + .01)
        for i in range(-2, 3):
            ax = bc + i * half * .36
            b += s.path(s.poly(s.arch(ax, FLOOR - 30, FLOOR - 120, half * .15, 2)), s.STONE[4])
            b += s.path(s.poly(s.arch(ax, FLOOR - 34, FLOOR - 116, half * .12, 2)), s.STONE[0])
        b += s.path(s.rect(bc - half, FLOOR - 140, half * 2, 12), s.STONE[5])
        b += s.path(s.rect(bc - half, FLOOR - 128, half * 2, 4), s.STONE[0])
    for x, _ in piers[1:-1]:
        b += s.roundel(x, 150, 82 if abs(x - CX) > 900 else 70)
    b += s.mouldings(CX, FLOOR, SPRING, HALF, K, [
        (110, s.STONE[1]), (92, s.STONE[6]), (78, s.STONE[3]), (64, s.BRONZE_RAMP[2]), (54, s.STONE[2]),
        (40, s.STONE[7]), (28, s.STONE[3]), (16, s.BRONZE_RAMP[3]), (8, s.STONE[1])])
    b += s.dogtooth(CX, FLOOR, SPRING, HALF, K, 59, 6, s.BRONZE_RAMP[4])
    b += s.dogtooth(CX, FLOOR, SPRING, HALF, K, 22, 4, s.STONE[7], 2)
    b += s.floor_tiles(d, 0, W, FLOOR, H, CX, VY, rng, CX, 900)
    b += s.glow(CX, FLOOR + 40, 760, 110, "#E2703A", .05, 8)
    for x in (CX - 150, CX, CX + 150):
        b += s.glow(x, FLOOR + 70, 46, 120, "#F08A3C", .05, 5)
    for x, w in piers:
        dist = (x - CX) / (W / 2)
        light = -max(.15, 1 - abs(dist)) if dist > 0 else max(.15, 1 - abs(dist))
        b += s.pier(d, x, spring if w < 150 else SPRING, FLOOR, w, light)
    # Braziers stand before the great piers. Their fire is drawn live by the page.
    fire, s.FIRE = s.FIRE, s.FIRE[:1]
    b += s.brazier(d, CX - 620, 1120, 84, rng) + s.brazier(d, CX + 620, 1120, 84, rng)
    s.FIRE = fire
    b += s.gloom(W, 300, .2)
    b += s.vignette(W, H, CX, 650, 1500, 760, s.DARK, .09, 9, 1.55)
    hole = s.poly(s.arch(CX, FLOOR, SPRING, HALF, K, 48))
    mask = (f'<mask id="open" maskUnits="userSpaceOnUse" x="0" y="0" width="{W}" height="{H}">'
            f'<path fill="#fff" d="{s.rect(0, 0, W, H)}"/><path fill="#000" d="{hole}"/></mask>')
    return d.svg() + mask, f'<g mask="url(#open)">{b}</g>'


def rose():
    d, (x, y, r) = s.Defs("rs"), ROSE
    body = s.rose(d, x, y, r, 1, 16)
    return document(d.svg(), body, (x - r * 1.2, y - r * 1.2, r * 2.4, r * 2.4))


def flame(layers):
    """Two flame images, so the page can move them on the compositor."""
    size, out = 88, ""
    for i in layers:
        k = 1 - i * .17
        shape = "".join(s.flame(50 + dx * size, 150, size * .2 * k, size * h * k, size * lean)
                        for dx, h, lean in ((-.3, .9, -.12), (0, 1.35, .05), (.28, 1, .14), (-.12, .7, .2)))
        out += s.path(shape, s.FIRE[i + 1])
    return f'<svg {NS} viewBox="0 0 100 160">{out}</svg>'


def emblem():
    """The small-tier emblem in two parts, so the compass star can turn in its frame."""
    text = (LOGO / "emblem-small.svg").read_text()
    defs = re.search(r"<defs>.*?</defs>", text, re.S).group()
    paths = re.findall(r"<path[^>]*/>", text)
    first = next(i for i, p in enumerate(paths) if "#FBF1E1" in p) - 1
    head = f'<svg {NS} viewBox="0 0 256 256">{defs}'
    return head + "".join(paths[:first]) + "</svg>", head + "".join(paths[first:]) + "</svg>"


def wordmark():
    """The DDL lettering of the horizontal logo without its dark panel, for use over the scene."""
    text = (ROOT / "crates/ddl/ui/assets/logo/horizontal.svg").read_text()
    letters = re.search(r'<g transform="translate\(152 30\)".*</g>', text, re.S).group()
    return f'<svg {NS} viewBox="150 28 176 72">{letters}</svg>'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome", required=True)
    args = parser.parse_args()
    OUT.mkdir(exist_ok=True)
    frame, star = emblem()
    (OUT / "compass-frame.svg").write_text(frame)
    (OUT / "compass-star.svg").write_text(star)
    (OUT / "wordmark.svg").write_text(wordmark())
    (OUT / "rose.svg").write_text(rose())
    (OUT / "flame-outer.svg").write_text(flame((0, 1)))
    (OUT / "flame-inner.svg").write_text(flame((2, 3, 4)))
    with tempfile.TemporaryDirectory() as tmp:
        for name, (defs, body), widths in (("apse", apse(), (2560, 1280)), ("nave", nave(), (2560, 1280))):
            page = Path(tmp) / f"{name}.html"
            page.write_text("<!DOCTYPE html><style>*{margin:0}svg{display:block;width:3840px}</style>"
                            + document(defs, body))
            png = Path(tmp) / f"{name}.png"
            subprocess.run([args.chrome, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                            "--default-background-color=00000000", f"--user-data-dir={tmp}/profile",
                            f"--window-size={W},{H}", f"--screenshot={png}", page.as_uri()],
                           check=True, capture_output=True)
            encode = ["cwebp", "-quiet", "-q", "82", "-alpha_q", "90", "-m", "6"]
            for width in widths:
                subprocess.run([*encode, "-resize", str(width), "0", str(png),
                                "-o", str(OUT / f"{name}-{width}.webp")], check=True)
            # Phones see only the apse: the middle 40% of the stage, sharper and lighter.
            subprocess.run([*encode, "-crop", str(int(W * .3)), "0", str(int(W * .4)), str(H),
                            "-resize", "1000", "0", str(png), "-o", str(OUT / f"{name}-phone.webp")], check=True)


if __name__ == "__main__":
    main()
