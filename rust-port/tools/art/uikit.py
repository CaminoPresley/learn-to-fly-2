"""Panels, papers and buttons shared by the menu and shop drawings."""
import math

from artkit import *

PAPER, PAPER_LO = "#fffdf4", "#ece2c8"
WOOD = ("#b58657", "#7d5633")
STATES = ("idle", "over", "down", "disabled")


def wood_grain(x, y, w, h, seed=1, plank=46, tones=WOOD, vertical=False):
    r = rng(seed)
    out = ""
    k = math.ceil((w if vertical else h) / plank)
    for i in range(k):
        a, b = tones
        px, py, pw, ph = (x + i * plank, y, plank, h) if vertical else (x, y + i * plank, w, plank)
        out += rect(px, py, pw, ph, lin(a, b, a=0 if vertical else 90), None)
        out += rect(px, py, pw, ph, "#000" if r.random() < .5 else "#fff", None, opacity=round(r.uniform(.02, .09), 3))
        for _ in range(3):
            t = r.uniform(.15, .85)
            if vertical:
                xx = px + pw * t
                out += curve([(xx, y), (xx + r.uniform(-4, 4), y + h * .35), (xx + r.uniform(-4, 4), y + h * .7), (xx, y + h)], "#4b301a", .9, opacity=.32)
            else:
                yy = py + ph * t
                out += curve([(x, yy), (x + w * .3, yy + r.uniform(-3, 3)), (x + w * .7, yy + r.uniform(-3, 3)), (x + w, yy)], "#4b301a", .9, opacity=.32)
        out += line([(px, y), (px, y + h)], "#3c2614", 1.6) + line([(px + 1.5, y), (px + 1.5, y + h)], "#fff", .8, opacity=.2) if vertical else \
            line([(x, py), (x + w, py)], "#3c2614", 1.6) + line([(x, py + 1.5), (x + w, py + 1.5)], "#fff", .8, opacity=.2)
    return out


def rr(x, y, w, h, r):
    return f"M{n(float(x + r))} {n(float(y))}H{n(float(x + w - r))}Q{n(float(x + w))} {n(float(y))} {n(float(x + w))} {n(float(y + r))}V{n(float(y + h - r))}Q{n(float(x + w))} {n(float(y + h))} {n(float(x + w - r))} {n(float(y + h))}H{n(float(x + r))}Q{n(float(x))} {n(float(y + h))} {n(float(x))} {n(float(y + h - r))}V{n(float(y + r))}Q{n(float(x))} {n(float(y))} {n(float(x + r))} {n(float(y))}Z"


def board(x, y, w, h, seed=1, r=8, tones=WOOD, plank=46):
    d = rr(x, y, w, h, r)
    return shadow(path(d, tones[1], INK, 3), dx=0, dy=3, sd=3) + clip(d, wood_grain(x, y, w, h, seed, plank, tones), rect(x, y, w, 3, "#fff", None, opacity=.3)) + path(d, None, INK, 3)


def frame(x, y, w, h, t=12, tones=("#a87848", "#6c4727")):
    """Mitred wooden picture frame, open in the middle."""
    p = ""
    for q, a in ((((x, y), (x + w, y), (x + w - t, y + t), (x + t, y + t)), 90), (((x + w, y), (x + w, y + h), (x + w - t, y + h - t), (x + w - t, y + t)), 180),
                 (((x + w, y + h), (x, y + h), (x + t, y + h - t), (x + w - t, y + h - t)), 270), (((x, y + h), (x, y), (x + t, y + t), (x + t, y + h - t)), 0)):
        p += poly(q, lin(*tones, a=a), "#3c2614", 1)
    return p + rect(x, y, w, h, None, INK, 2.6, 2) + rect(x + t, y + t, w - 2 * t, h - 2 * t, None, INK, 1.8)


def cork(x, y, w, h, seed=2):
    r = rng(seed)
    specks = "".join(oval(x + r.uniform(0, w), y + r.uniform(0, h), r.uniform(.7, 2.4), r.uniform(.6, 1.5), r.choice(("#9b6c3c", "#e3bd8a", "#7f5429")), None, opacity=round(r.uniform(.3, .7), 2)) for _ in range(int(w * h / 210)))
    d = f"M{x} {y}h{w}v{h}h{-w}Z"
    return clip(d, rect(x, y, w, h, lin("#cf9f66", "#b98850"), None), specks)


def paper(x, y, w, h, r=0, fill=None, curl=True, lines=0, sd=2.4):
    d = f"M{x} {y}H{x + w}V{y + h}H{x}Z" if not curl else f"M{x} {y}L{x + w} {y + 1}L{x + w - 1} {y + h}Q{x + w * .6} {y + h - 2} {x + 2} {y + h + 1}Z"
    p = shadow(path(d, fill or lin(PAPER, PAPER_LO), "#8b8066", 1), dx=1, dy=2, sd=sd, op=.4)
    for i in range(lines):
        p += line([(x + 8, y + 24 + i * 14), (x + w - 8, y + 24 + i * 14)], "#a9c4d8", .7, opacity=.7)
    return at(x + w / 2, y + h / 2, g(p, tf=f"translate({n(-x - w / 2)} {n(-y - h / 2)})"), r=r) if r else p


STICKY = {"yellow": ("#fff59a", "#f3dc5a"), "pink": ("#ffb9cf", "#f58fb0"), "blue": ("#b5e4ff", "#86c8ee"), "green": ("#ccf5a0", "#a2dc6c")}


def sticky(w, h, color="yellow"):
    a, b = STICKY[color]
    d = f"M0 0H{w}V{h - 14}Q{w - 6} {h - 4} {w - 16} {h}H0Z"
    return shadow(path(d, lin(a, b), None), dx=1, dy=3, sd=2.6, op=.4) + clip(d, rect(0, 0, w, 12, "#000", None, opacity=.06)) \
        + path(f"M{w} {h - 14}Q{w - 14} {h - 13} {w - 16} {h}Q{w - 5} {h - 4} {w} {h - 14}Z", lin("#fff", b, a=45), None)


def pin(x, y, color="#e2352b"):
    return oval(x + 2.4, y + 4.6, 4, 2, "#000", None, opacity=.3) + circ(x, y, 5, rad("#fff", color, "#5e0d08", at=(.35, .3), r=.8), INK, 1) + circ(x - 1.5, y - 1.6, 1.4, "#fff", None, opacity=.8)


def tape(x, y, w, r):
    return at(x, y, poly([(-w / 2, -6), (w / 2, -5.4), (w / 2 - 1.6, 5.6), (-w / 2 + 1.4, 5.2)], "#f6f1d8", "#c4ba95", .6, opacity=.8), r=r)


BTN = {
    "blue": ("#8fd0ff", "#2f86d8", "#1b559c"), "green": ("#a9ec6f", "#4bb02c", "#2a7417"), "red": ("#ff9384", "#dd3a2a", "#94190e"),
    "yellow": ("#ffee9a", "#f5b81f", "#b0780a"), "grey": ("#f3f5f7", "#b9c1c9", "#7c858e"), "black": ("#6a6d73", "#2c2e32", "#0d0e10"),
}


def button_body(w, h, state, color, r=9):
    hi, mid, lo = BTN[color] if state != "disabled" else ("#c9ccd0", "#a5a9ae", "#7f8389")
    if state == "over":
        hi, mid = "#ffffff", hi
    dy = 2 if state == "down" else 0
    p = path(rr(0, 4, w, h, r), INK, INK, 2.6) + path(rr(0, dy, w, h, r), lin(hi, mid) if state != "down" else lin(mid, hi), INK, 2.6)
    p += path(rr(3, dy + 3, w - 6, h * .42, r - 3), "#fff", None, opacity=.38 if state != "down" else .16)
    return p + path(rr(2, dy + h - 6, w - 4, 4, 2), lo, None, opacity=.55)


LABEL = {"blue": "#ffffff", "green": "#ffffff", "red": "#ffffff", "yellow": "#3a2606", "grey": "#2b2d31", "black": "#ffce2e"}


def button(path_, w, h, color, use, label=None, icon=None, states=STATES[:3], size=None, stage=None):
    """States side by side. The label is drawn in, or left to the game when None."""
    size = size or h * .52
    ink = LABEL[color]
    frames = []
    for s in states:
        dy = 2 if s == "down" else 0
        p = button_body(w, h, s, color)
        if label:
            tx = w / 2 + (h * .36 if icon else 0)
            kw = dict(stroke=INK, sw=size * .16) if ink == "#ffffff" else {}
            col = ink if s != "disabled" else "#eceef0"
            if s == "over" and ink == "#ffffff":
                kw["stroke"] = "#0e2c52"
            p += text(tx, dy + h / 2 + size * .37, label, size, "head", col, "middle", letter_spacing=.4, **kw)
        if icon:
            p += at(h * .55 if label else w / 2, dy + h / 2, icon(s), s=h / 40)
        frames.append(p)
    lay = {"states": list(states)}
    if stage:
        lay["stage"] = stage
    if not label:
        lay["label"] = slot(6, 0, w - 12, h, "head", size, ink, "center", "middle")
    asset(path_, w + 6, h + 9, frames, use, anchor=(3, 2.5), scale=2, layout=lay)


def lock(s=1):
    return at(0, 0, path("M-6 -2V-6A6 6 0 0 1 6 -6V-2", None, INK, 5) + path("M-6 -2V-6A6 6 0 0 1 6 -6V-2", None, "#c9ccd1", 2.4) + rect(-9, -3, 18, 14, lin("#ffe07a", "#c98a14"), INK, 1.8, 2.5)
              + circ(0, 2.6, 2.1, INK, None) + rect(-1, 3, 2, 4.6, INK, None), s=s)


def ice_block(x, y, w, h, r=7):
    d = rr(x, y, w, h, r)
    return path(d, lin("#eefaff", "#a9d6e9", a=70), "#6d9cb0", 2) + clip(d, poly([(x, y), (x + w * .5, y), (x + w * .2, y + h), (x, y + h)], "#fff", None, opacity=.3), poly([(x + w * .6, y), (x + w * .72, y), (x + w * .42, y + h), (x + w * .3, y + h)], "#fff", None, opacity=.25))


def snowcap(x0, x1, y, depth=7, seed=1):
    """Lumpy snow lying on a ledge."""
    r = rng(seed)
    k = max(3, int((x1 - x0) / 16))
    top = [(x0 - 2, y + 2)] + [(x0 + (x1 - x0) * i / k, y - depth * r.uniform(.55, 1)) for i in range(k + 1)] + [(x1 + 2, y + 2)]
    low = [(x1 - (x1 - x0) * (i + .5) / (k + 2), y + depth * r.uniform(-.05, .95) * (1 if i % 2 else .4)) for i in range(k + 2)]
    return blob(top + low, lin("#ffffff", "#dbe6ef"), "#8fa9ba", 1, tension=.5)
