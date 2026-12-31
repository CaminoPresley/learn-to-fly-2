"""Extruded block letters for the logo, built from the outlines of Archivo Black."""
import math
from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

from artkit import *

FONT = TTFont(Path(__file__).resolve().parents[2] / "assets/fonts/ArchivoBlack-Regular.ttf")
_glyphs, _cmap = FONT.getGlyphSet(), FONT.getBestCmap()


def contours(ch, steps=9):
    """Flattened outlines of a glyph in font units, Y down."""
    pen = DecomposingRecordingPen(_glyphs)
    _glyphs[_cmap[ord(ch)]].draw(pen)
    out, cur = [], []
    for op, args in pen.value:
        if op == "moveTo":
            cur = [args[0]]
        elif op == "lineTo":
            cur.append(args[0])
        elif op == "qCurveTo":
            p, prev = list(args), cur[-1]
            for i in range(len(p) - 1):
                c = p[i]
                e = p[i + 1] if i == len(p) - 2 else ((p[i][0] + p[i + 1][0]) / 2, (p[i][1] + p[i + 1][1]) / 2)
                for s in range(1, steps + 1):
                    t = s / steps
                    cur.append(tuple((1 - t) ** 2 * prev[k] + 2 * t * (1 - t) * c[k] + t * t * e[k] for k in (0, 1)))
                prev = e
        elif op == "curveTo":
            a, b, c, d = cur[-1], *args
            for s in range(1, steps + 1):
                t = s / steps
                cur.append(tuple((1 - t) ** 3 * a[k] + 3 * t * (1 - t) ** 2 * b[k] + 3 * t * t * (1 - t) * c[k] + t ** 3 * d[k] for k in (0, 1)))
        elif op in ("closePath", "endPath"):
            if cur[0] == cur[-1]:
                cur.pop()
            out.append([(x, -y) for x, y in cur])
    return out


def advance(ch):
    return _glyphs[_cmap[ord(ch)]].width


def mix(a, b, t):
    a, b = [int(a[i:i + 2], 16) for i in (1, 3, 5)], [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(a, b))


def block(ch, warp, depth, front, side, top_col, sw=2.2, seed=1, snow=True):
    """One letter. `warp` maps font units to the page, `depth` is the offset of its back face.

    Returns the silhouette (for the heavy outline) and the letter itself.
    """
    dx, dy = depth
    shapes = [[warp(x, y) for x, y in c] for c in contours(ch)]
    area = sum(a[0] * b[1] - b[0] * a[1] for c in shapes for a, b in zip(c, c[1:] + c[:1]))
    sign = 1 if area > 0 else -1
    quads, edges = [], []
    for c in shapes:
        for a, b in zip(c, c[1:] + c[:1]):
            ex, ey = b[0] - a[0], b[1] - a[1]
            size = math.hypot(ex, ey) or 1
            nx, ny = sign * ey / size, -sign * ex / size  # outward
            if nx * dx + ny * dy > 1e-3:
                light = max(0, -ny)
                quads.append((-(a[0] + b[0]) * dx - (a[1] + b[1]) * dy, [a, b, (b[0] + dx, b[1] + dy), (a[0] + dx, a[1] + dy)], mix(side, top_col, light), size))
            if ny < -.86 and size > 12:
                edges.append((min(a, b), max(a, b)))
    quads.sort(key=lambda q: q[0])
    d = "".join(poly_d(c) for c in shapes)
    out = "".join(poly(q, col, col, .7) for _, q, col, _ in quads)
    out += "".join(line([q[1], q[2]], INK, sw * .6) + line([q[2], q[3]], INK, sw * .6) for _, q, _, size in quads if size > 14)
    out += path(d, front, INK, sw, fill_rule="nonzero")
    sil = path(d, INK, INK, sw * 5.4) + "".join(poly(q, INK, INK, sw * 5.4) for _, q, _, _ in quads)
    caps = ""
    if snow:
        r = rng(seed)
        ledge = [e for e in edges if e[1][0] - e[0][0] > 16]
        ledge.sort(key=lambda e: e[0][1])
        for i, (a, b) in enumerate(ledge[:3]):
            if i and r.random() < .35:
                continue
            w = b[0] - a[0]
            u0, u1 = (0, 1) if w < 60 else sorted((r.uniform(0, .25), r.uniform(.6, 1)))
            pa, pb = (a[0] + w * u0, a[1] + (b[1] - a[1]) * u0), (a[0] + w * u1, a[1] + (b[1] - a[1]) * u1)
            caps += cap(pa, pb, depth, w * .2 + 7, seed * 7 + i)
    return sil, out + caps


def cap(a, b, depth, drop, seed):
    """Snow lying on a top face and sagging over its front edge."""
    r = rng(seed)
    k = max(3, int((b[0] - a[0]) / 9))
    back = [(a[0] + (b[0] - a[0]) * i / k + depth[0] * .8, a[1] + (b[1] - a[1]) * i / k + depth[1] * .8 - r.uniform(1, 5)) for i in range(k + 1)]
    front = [(b[0] - (b[0] - a[0]) * i / k, b[1] - (b[1] - a[1]) * i / k + drop * (r.uniform(.25, 1.15) if 0 < i < k else .1)) for i in range(k + 1)]
    return blob(back + front, lin("#ffffff", "#ffffff", "#d5d8dc"), INK, 1.5, tension=.45)


def word(s, warp, depth, colors, size=1., track=0, seed=1, snow=True, sw=2.2):
    """Letters left to right, each with its own snow; right ones overlap left ones' depth."""
    x, sil, art = 0, "", []
    for i, ch in enumerate(s):
        if ch != " ":
            a, b = block(ch, lambda px, py, x=x: warp(px + x, py), depth, *colors, seed=seed + i, snow=snow, sw=sw)
            sil += a
            art.append(b)
        x += (advance(ch) if ch != " " else 280) + track
    return sil + "".join(art), x


def width(s, track=0):
    return sum((advance(ch) if ch != " " else 280) + track for ch in s) - track
