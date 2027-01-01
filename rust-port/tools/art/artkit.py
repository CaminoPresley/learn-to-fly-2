"""Small SVG drawing kit shared by every `draw_*.py` module.

Coordinates are Flash stage pixels. Each asset is drawn in its own space whose (0, 0) is the
asset's anchor, so parts that belong together (dummy, sleigh, glider, boost) can all be drawn
around the same origin and stacked by the game without per-part offsets.
"""
import math
import random
from dataclasses import dataclass, field

INK = "#1f1f21"
SNOW_HI, SNOW_LO = "#ffffff", "#c9cbd6"

ASSETS = {}
SCENES = {}


@dataclass
class Asset:
    path: str
    w: float
    h: float
    body: list  # one SVG fragment per frame
    anchor: tuple
    use: str
    cols: int
    scale: float
    extra: dict = field(default_factory=dict)

    def svg(self):
        rows = math.ceil(len(self.body) / self.cols)
        W, H = self.w * self.cols, self.h * rows
        out = [f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
               f'width="{n(W)}" height="{n(H)}" viewBox="0 0 {n(W)} {n(H)}">']
        ax, ay = self.anchor
        for i, frag in enumerate(self.body):
            x, y = (i % self.cols) * self.w, (i // self.cols) * self.h
            inner = f'<g transform="translate({n(x + ax)} {n(y + ay)})">{frag}</g>'
            if len(self.body) > 1:
                cid = f"cell{i}"
                inner = (f'<clipPath id="{cid}"><rect x="{n(x)}" y="{n(y)}" width="{n(self.w)}" '
                         f'height="{n(self.h)}"/></clipPath><g clip-path="url(#{cid})">{inner}</g>')
            out.append(inner)
        out.append("</svg>")
        return "\n".join(out)


def asset(path, w, h, body, use, anchor=(0, 0), cols=None, scale=2, **extra):
    """Registers an asset. `body` is one fragment, or a list of fragments for a sprite strip."""
    frames = body if isinstance(body, list) else [body]
    assert path not in ASSETS, path
    ASSETS[path] = Asset(path, w, h, frames, anchor, use, cols or len(frames), scale, extra)


# --- numbers, points ---------------------------------------------------------------------------

def n(v):
    return f"{v:.2f}".rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


def pts(points):
    return " ".join(f"{n(float(x))},{n(float(y))}" for x, y in points)


def poly_d(points, close=True):
    return "M" + " L".join(f"{n(float(x))} {n(float(y))}" for x, y in points) + ("Z" if close else "")


def smooth_d(points, close=True, tension=0.5):
    """Catmull-Rom curve through the points, as cubic beziers."""
    p, k = list(points), len(points)
    d = f"M{n(float(p[0][0]))} {n(float(p[0][1]))}"
    for i in range(k if close else k - 1):
        if close:
            a, b, c, e = p[i - 1], p[i], p[(i + 1) % k], p[(i + 2) % k]
        else:
            a, b, c, e = p[max(i - 1, 0)], p[i], p[i + 1], p[min(i + 2, k - 1)]
        t = tension / 3 * 2
        c1 = (b[0] + (c[0] - a[0]) * t / 2, b[1] + (c[1] - a[1]) * t / 2)
        c2 = (c[0] - (e[0] - b[0]) * t / 2, c[1] - (e[1] - b[1]) * t / 2)
        d += f"C{n(float(c1[0]))} {n(float(c1[1]))} {n(float(c2[0]))} {n(float(c2[1]))} {n(float(c[0]))} {n(float(c[1]))}"
    return d + ("Z" if close else "")


# --- paint -------------------------------------------------------------------------------------

_ids = [0]


def uid(prefix="g"):
    _ids[0] += 1
    return f"{prefix}{_ids[0]}"


class Paint(str):
    """A `url(#id)` paint that carries its own definition; `el` puts both in the output."""
    defs = ""


def _stops(stops):
    out = ""
    for i, s in enumerate(stops):
        if isinstance(s, str):
            s = (i / (len(stops) - 1), s)
        off, col, *op = s
        out += f'<stop offset="{n(float(off))}" stop-color="{col}"' + (f' stop-opacity="{op[0]}"' if op else "") + "/>"
    return out


def lin(*stops, a=90, box=None):
    """Linear gradient. `a` is the direction in degrees (0 right, 90 down); `box` = x1,y1,x2,y2."""
    i = uid("l")
    if box:
        geo = f'gradientUnits="userSpaceOnUse" x1="{box[0]}" y1="{box[1]}" x2="{box[2]}" y2="{box[3]}"'
    else:
        c, s = math.cos(math.radians(a)) / 2, math.sin(math.radians(a)) / 2
        geo = f'x1="{n(.5 - c)}" y1="{n(.5 - s)}" x2="{n(.5 + c)}" y2="{n(.5 + s)}"'
    p = Paint(f"url(#{i})")
    p.defs = f'<linearGradient id="{i}" {geo}>{_stops(stops)}</linearGradient>'
    return p


def rad(*stops, at=(.5, .5), r=.6, box=None):
    """Radial gradient. `box` = cx,cy,r in user space."""
    i = uid("r")
    if box:
        geo = f'gradientUnits="userSpaceOnUse" cx="{box[0]}" cy="{box[1]}" r="{box[2]}"'
    else:
        geo = f'cx="{at[0]}" cy="{at[1]}" r="{r}"'
    p = Paint(f"url(#{i})")
    p.defs = f'<radialGradient id="{i}" {geo}>{_stops(stops)}</radialGradient>'
    return p


def el(tag, attrs, inner="", **kw):
    defs = ""
    for k, v in kw.items():
        if v is None:
            continue
        if isinstance(v, Paint):
            defs += v.defs
        elif isinstance(v, float):
            v = n(v)
        attrs += f' {k.rstrip("_").replace("_", "-")}="{v}"'
    return f"{defs}<{tag} {attrs}>{inner}</{tag}>" if inner else f"{defs}<{tag} {attrs}/>"


def _style(fill, stroke, sw, kw):
    kw = dict(kw)
    kw["fill"] = fill or "none"
    if stroke and sw:
        kw |= {"stroke": stroke, "stroke_width": n(float(sw))}
        kw.setdefault("stroke_linejoin", "round")
        kw.setdefault("stroke_linecap", "round")
    return kw


def path(d, fill=None, stroke=INK, sw=2.0, **kw):
    return el("path", f'd="{d}"', **_style(fill, stroke, sw, kw))


def poly(points, fill=None, stroke=INK, sw=2.0, close=True, **kw):
    return path(poly_d(points, close), fill, stroke, sw, **kw)


def blob(points, fill=None, stroke=INK, sw=2.0, close=True, tension=.5, **kw):
    return path(smooth_d(points, close, tension), fill, stroke, sw, **kw)


def line(points, stroke=INK, sw=2.0, **kw):
    return path(poly_d(points, False), None, stroke, sw, **kw)


def curve(points, stroke=INK, sw=2.0, **kw):
    return path(smooth_d(points, False), None, stroke, sw, **kw)


def rect(x, y, w, h, fill=None, stroke=INK, sw=2.0, r=0, **kw):
    return el("rect", f'x="{n(float(x))}" y="{n(float(y))}" width="{n(float(w))}" height="{n(float(h))}" rx="{r}"',
              **_style(fill, stroke, sw, kw))


def circ(x, y, r, fill=None, stroke=INK, sw=2.0, **kw):
    return el("circle", f'cx="{n(float(x))}" cy="{n(float(y))}" r="{n(float(r))}"', **_style(fill, stroke, sw, kw))


def oval(x, y, rx, ry, fill=None, stroke=INK, sw=2.0, **kw):
    return el("ellipse", f'cx="{n(float(x))}" cy="{n(float(y))}" rx="{n(float(rx))}" ry="{n(float(ry))}"',
              **_style(fill, stroke, sw, kw))


# --- grouping ----------------------------------------------------------------------------------

def g(*parts, tf=None, **kw):
    a = f'transform="{tf}"' if tf else ""
    return el("g", a, "".join(parts) or " ", **kw)


def at(x, y, *parts, s=1, r=0, sx=None, sy=None, **kw):
    """Places parts at (x, y), scaled then rotated clockwise by `r` degrees."""
    tf = f"translate({n(float(x))} {n(float(y))})"
    if r:
        tf += f" rotate({n(float(r))})"
    if s != 1 or sx is not None or sy is not None:
        tf += f" scale({n(float((sx or 1) * s))} {n(float((sy or 1) * s))})"
    return g(*parts, tf=tf, **kw)


def clip(d, *parts):
    i = uid("c")
    return f'<clipPath id="{i}"><path d="{d}"/></clipPath><g clip-path="url(#{i})">{"".join(parts)}</g>'


def blur(sd, *parts, sy=None):
    i = uid("b")
    dev = n(float(sd)) if sy is None else f"{n(float(sd))} {n(float(sy))}"
    return (f'<filter id="{i}" x="-60%" y="-60%" width="220%" height="220%">'
            f'<feGaussianBlur stdDeviation="{dev}"/></filter><g filter="url(#{i})">{"".join(parts)}</g>')


def shadow(*parts, dx=3, dy=4, sd=3, op=.35, color="#000"):
    """Soft drop shadow under the parts."""
    i = uid("s")
    return (f'<filter id="{i}" x="-20%" y="-20%" width="150%" height="150%">'
            f'<feDropShadow dx="{dx}" dy="{dy}" stdDeviation="{sd}" flood-color="{color}" flood-opacity="{op}"/>'
            f'</filter><g filter="url(#{i})">{"".join(parts)}</g>')


def rough(*parts, freq=.045, amount=.16, seed=3, octaves=4, tile=None):
    """Lays the pack's lumpy packed-snow shading over the parts, keeping their silhouette."""
    i = uid("t")
    lo = 1 - amount
    region = 'x="0%" y="0%" width="100%" height="100%"'
    if tile:  # x, y, w, h of a repeating tile
        region = 'filterUnits="userSpaceOnUse" x="{}" y="{}" width="{}" height="{}"'.format(*tile)
    stitch = ' stitchTiles="stitch"' if tile else ""
    return (f'<filter id="{i}" {region} color-interpolation-filters="sRGB">'
            f'<feTurbulence type="fractalNoise" baseFrequency="{freq}" numOctaves="{octaves}" seed="{seed}"{stitch} result="n"/>'
            f'<feDiffuseLighting in="n" surfaceScale="2.6" diffuseConstant="1.12" lighting-color="#fff" result="l">'
            f'<feDistantLight azimuth="235" elevation="62"/></feDiffuseLighting>'
            f'<feComponentTransfer in="l" result="m"><feFuncR type="linear" slope="{n(amount * 1.6)}" intercept="{n(lo - amount * .45)}"/>'
            f'<feFuncG type="linear" slope="{n(amount * 1.6)}" intercept="{n(lo - amount * .43)}"/>'
            f'<feFuncB type="linear" slope="{n(amount * 1.4)}" intercept="{n(lo - amount * .22)}"/></feComponentTransfer>'
            f'<feBlend in="SourceGraphic" in2="m" mode="multiply" result="b"/>'
            f'<feComposite in="b" in2="SourceGraphic" operator="in"/></filter>'
            f'<g filter="url(#{i})">{"".join(parts)}</g>')


# --- text --------------------------------------------------------------------------------------

FONTS = {
    "head": "Anton", "ui": "Barlow Condensed", "hand": "Patrick Hand", "note": "Gochi Hand",
    "type": "Courier Prime", "black": "Archivo Black", "omega": "GFS Didot",
    "lcd": "DSEG7 Classic", "lcd14": "DSEG14 Classic",
}
_WEIGHT = {"ui": 600, "type": 700, "lcd": 700, "lcd14": 700}


def text(x, y, s, size, font="ui", fill=INK, anchor="start", weight=None, **kw):
    s = str(s).replace("&", "&amp;").replace("<", "&lt;")
    kw = _style(fill, kw.pop("stroke", None), kw.pop("sw", 0), kw)
    if "stroke" in kw:
        kw["paint_order"] = "stroke"
    return el("text", f'x="{n(float(x))}" y="{n(float(y))}" font-size="{n(float(size))}"', s,
              font_family=FONTS[font], font_weight=weight or _WEIGHT.get(font, 400), text_anchor=anchor, **kw)


def omega(x, y, size, fill=None, **kw):
    """The Omega logo used on every OMEGA item."""
    fill = fill or lin("#ffe04a", "#f2a900")
    return text(x, y, "Ω", size, "omega", fill, "middle", stroke=fill, sw=size * .035, **kw)


# --- shared shapes -----------------------------------------------------------------------------

def rng(seed):
    return random.Random(seed)


def wobble(points, amount, seed):
    r = rng(seed)
    return [(x + r.uniform(-amount, amount), y + r.uniform(-amount, amount)) for x, y in points]


def ring(cx, cy, rx, ry, k, jitter=0, seed=0, a0=0):
    r = rng(seed)
    out = []
    for i in range(k):
        t = math.radians(a0 + 360 * i / k)
        m = 1 + r.uniform(-jitter, jitter)
        out.append((cx + rx * m * math.cos(t), cy + ry * m * math.sin(t)))
    return out


def star(cx, cy, r1, r2, k, a0=-90, jitter=0, seed=0):
    r = rng(seed)
    out = []
    for i in range(k * 2):
        rr = (r1 if i % 2 == 0 else r2) * (1 + r.uniform(-jitter, jitter))
        t = math.radians(a0 + 180 * i / k)
        out.append((cx + rr * math.cos(t), cy + rr * math.sin(t)))
    return out


def gloss(d, *parts, op=.28):
    """White highlight parts clipped to a shape."""
    return clip(d, g(*parts, opacity=op))


def image(href, x, y, w, h, **kw):
    """Embeds a PNG of the author's pack (path relative to `assets/art`)."""
    return el("image", f'xlink:href="{href}" x="{n(float(x))}" y="{n(float(y))}" width="{n(float(w))}" height="{n(float(h))}"', **kw)


# --- layout entries for the index --------------------------------------------------------------

def slot(x, y, w, h, font, size, color=INK, align="left", valign="top", **kw):
    """Box the game fills with text. `rotation` is in degrees around the box centre."""
    return {"rect": [x, y, w, h], "font": font, "size": size, "color": color, "align": align, "valign": valign} | kw


def shift_slots(slots, dx, dy):
    out = {}
    for k, v in slots.items():
        v = dict(v)
        x, y, w, h = v["rect"]
        out[k] = v | {"rect": [x + dx, y + dy, w, h]}
    return out
