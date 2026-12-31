"""Flight displays: instrument panels, bonus HUD, meters, indicator, pop-ups and system buttons.

Panels sit in the bottom left corner: their (0, 0) is stage (0, 480). Needles point up at rotation
0; `layout` gives the pivot and the angles for the first and last frame that `runHUD` (L7646) uses.
"""
import math

from artkit import *

A0, A1 = -135, 135


def polar(cx, cy, r, a):
    t = math.radians(a - 90)
    return cx + r * math.cos(t), cy + r * math.sin(t)


def arc(cx, cy, r, a, b):
    (x0, y0), (x1, y1) = polar(cx, cy, r, a), polar(cx, cy, r, b)
    return f"M{n(x0)} {n(y0)}A{r} {r} 0 {int(b - a > 180)} 1 {n(x1)} {n(y1)}"


FACES = {
    # face paint, tick and number colour, number font, bezel paint
    "paper": (rad("#fffdf4", "#f1e8cf"), "#2c2620", "note", None),
    "white": (rad("#ffffff", "#dfe2e5"), "#222326", "ui", lin("#8d9096", "#3f4146")),
    "black": (rad("#33363b", "#121315"), "#f2f3f4", "ui", lin("#a4a7ad", "#4a4c51")),
    "lcd": (rad("#101a12", "#030504"), "#7dff8c", "ui", lin("#4d4f54", "#17181a")),
    "omega": (rad("#2a2a2d", "#050506"), "#ffce2e", "ui", lin("#6a6a6e", "#0f0f10")),
    "arcade": (rad("#1a2147", "#070a1d"), "#5ce1ff", "ui", lin("#ff5a8a", "#9c1c52")),
}


def nice_step(span):
    for s in (5, 10, 20, 25, 50, 100, 200, 250, 500, 1000):
        if span / s <= 8:
            return s
    return 2000


def dial(cx, cy, r, skin, lo, hi, title, unit, zero=None):
    """Round scale from `lo` to `hi`, numbers at round steps."""
    face, col, font, bezel = FACES[skin]
    p = circ(cx, cy, r + 4.4, bezel, INK, 2) if bezel else ""
    p += circ(cx, cy, r, face, INK, 1.6)
    if bezel:
        p += path(arc(cx, cy, r + 2.6, -80, 10), None, "#fff", 1.1, opacity=.5)
    step = nice_step(hi - lo)
    ang = lambda v: A0 + (A1 - A0) * (v - lo) / (hi - lo)
    minor = step / 5
    k = math.ceil(lo / minor)
    while k * minor <= hi + 1e-6:
        v = k * minor
        big = k % 5 == 0
        a = ang(v)
        p += line([polar(cx, cy, r - 3, a), polar(cx, cy, r - (8 if big else 5.5), a)], col, 1.7 if big else .8)
        if big and v >= 0:
            x, y = polar(cx, cy, r - 15, a)
            s = r * (.2 if v < 1000 else .17)
            p += text(x, y + s * .36, f"{v:g}", s, font, col, "middle")
        k += 1
    if lo < 0:  # under water
        p += path(arc(cx, cy, r - 4.5, A0, ang(0)), None, "#3c9bd4", 3.4, opacity=.85, stroke_linecap="butt")
    p += text(cx, cy - r * .2, title, r * (.19 if len(title) < 6 else .15), font, col, "middle") + text(cx, cy + r * .56, unit, r * .18, font, col, "middle", opacity=.8)
    return p


def tube(x, y, w, h, skin, label):
    """Upright level gauge. The game crops the fill from the top."""
    _, col, font, _ = FACES[skin]
    dark = skin != "paper"
    p = rect(x - 2.6, y - 2.6, w + 5.2, h + 5.2, "#17181a" if dark else "#fffdf4", INK, 1.6, 3)
    p += rect(x, y, w, h, "#3a3d42" if dark else "#d8cdb2", None, r=1.5)
    for i in range(1, 4):
        p += line([(x + w + 4.4, y + h * i / 4), (x + w + (8 if i == 2 else 6.6), y + h * i / 4)], col, 1)
    p += text(x + w + 5, y + 7, "F", 8.5, font, col) + text(x + w + 5, y + h, "E", 8.5, font, col)
    return p + text(x + w / 2, y + h + 12, label, 9, font, col, "middle")


def window(cx, cy, r, skin):
    """Round window for the attitude pointer."""
    _, col, font, bezel = FACES[skin]
    d = f"M{cx - r} {cy}A{r} {r} 0 0 1 {cx + r} {cy}A{r} {r} 0 0 1 {cx - r} {cy}Z"
    p = circ(cx, cy, r + 2.8, bezel or "#cbbd9a", INK, 1.6)
    p += clip(d, rect(cx - r, cy - r, r * 2, r, lin("#58b4ea", "#b9e2f7"), None), rect(cx - r, cy, r * 2, r, lin("#f7fafc", "#b8c6d0"), None))
    p += circ(cx, cy, r, None, INK, 1.2)
    for a in range(0, 360, 45):
        p += line([polar(cx, cy, r - 1, a), polar(cx, cy, r - 3.6, a)], INK, .9)
    return p


def strip(x, y, w, skin, top):
    _, col, font, _ = FACES[skin]
    p = rect(x, y, w, 17, "#17181a", INK, 1.6, 3) + rect(x + 3, y + 3, w - 6, 6.5, lin("#e9f1f6", "#a9bfce"), None, r=1)
    step = nice_step(top)
    for i in range(int(top // step) + 1):
        xx = x + 5 + (w - 10) * i * step / top
        p += line([(xx, y + 3), (xx, y + 9.5)], "#4f6573", .9) + text(xx, y + 15.4, f"{i * step:g}", 5.8, "ui", "#e8eaec", "middle" if i else "start")
    return p


def screen(x, y, w, h, skin):
    _, col, _, _ = FACES[skin]
    return rect(x, y, w, h, lin("#0a0f0b", "#000000"), "#55585c", 1.4, 2.5) + text(x + 4, y + 7.4, "SPEED", 6.4, "ui", col, opacity=.8) + text(x + w - 4, y + 7.4, "MPH", 6.4, "ui", col, "end", opacity=.8)


def screws(w, h, col="#c9ccd1"):
    return "".join(circ(x, y, 2.6, col, INK, .8) + line([(x - 1.5, y - 1), (x + 1.5, y + 1)], INK, .8) for x, y in ((8, -h + 8), (w - 8, -h + 8), (w - 8, -8)))


def plate(w, h, kind):
    """The board the instruments are screwed, taped or nailed to. Runs off the left and bottom."""
    box = f"M-20 20V{-h}H{w - 12}Q{w} {-h} {w} {-h + 12}V20Z"
    if kind == "cardboard":
        d = f"M-20 20V{-h + 3}L30 {-h}L{w * .55:.0f} {-h + 4}L{w - 6} {-h + 1}L{w} {-h + 9}L{w - 3} -40L{w + 1} 20Z"
        p = path(d, lin("#c8a06c", "#a47c4a"), INK, 2.4) + clip(d, *[line([(x, -h - 5), (x - 4, 25)], "#8d6838", .8, opacity=.35) for x in range(8, int(w), 11)])
        tape = lambda x, y, r: at(x, y, poly([(-17, -5), (15, -6), (17, 5), (-15, 6)], "#f3efdc", "#b8ae8c", .7, opacity=.85), r=r)
        return p + tape(w - 10, -h + 9, 42) + tape(16, -h + 5, -28)
    if kind == "wood":
        p = path(box, lin("#a5784a", "#6f4a28"), INK, 2.4)
        r = rng(5)
        return p + clip(box, *[curve([(-20, y), (w * .3, y + r.uniform(-4, 4)), (w * .7, y + r.uniform(-4, 4)), (w, y)], "#573619", 1, opacity=.55) for y in range(-h + 9, 10, 9)],
                        rect(-20, -h, w + 20, 5, "#fff", None, opacity=.22)) + screws(w, h, "#d6b04c")
    tones = {"blue": ("#8fb6cf", "#456a83"), "green": ("#97c06a", "#4f7a34"), "olive": ("#c7cf6a", "#7b8330"), "steel": ("#c9ccd1", "#767a81"), "carbon": ("#3d4046", "#17181b"),
             "arcade": ("#4a3f9e", "#1b1552"), "black": ("#46484c", "#151617"), "omega": ("#39393c", "#070708"), "yellow": ("#f3e05c", "#bd9c1c")}[kind]
    p = path(box, lin(*tones), INK, 2.4) + clip(box, path(f"M-20 {-h}H{w}V{-h + 5}H-20Z", "#fff", None, opacity=.32), path(f"M-20 {-h * .55:.0f}Q{w * .5:.0f} {-h * .82:.0f} {w} {-h * .5:.0f}V{-h}H-20Z", "#fff", None, opacity=.08))
    if kind == "carbon":
        p += clip(box, *[line([(x, -h), (x - 60, 20)], "#000", 1.4, opacity=.28) for x in range(0, int(w) + 80, 6)])
    if kind == "omega":
        p += path(f"M-20 {-h + 3.4}H{w - 12}Q{w - 3.4} {-h + 3.4} {w - 3.4} {-h + 12}V20", None, "#f2b51d", 1.6)
    if kind == "arcade":
        p += path(f"M-20 {-h + 4}H{w - 12}Q{w - 4} {-h + 4} {w - 4} {-h + 12}V20", None, "#ff5a8a", 2)
    return p + screws(w, h, "#f2b51d" if kind == "omega" else "#c9ccd1")


# level: plate, dial skin, altitude (frames per foot, frame at 0 ft, frames on the dial), top speed, needle, extras
PANELS = {
    1: ("cardboard", "paper", (2, 60, 660), 50, "pencil", ()),
    2: ("wood", "paper", (2, 120, 1120), 100, "pencil", ("fuel",)),
    3: ("blue", "white", (2, 200, 1400), 150, "red", ("fuel", "compass")),
    4: ("green", "white", (2, 200, 1800), 200, "red", ("fuel", "propeller", "compass", "map:2000")),
    5: ("olive", "white", (2, 0, 1000), 100, "red", ("fuel", "propeller", "fan")),
    6: ("steel", "black", (1, 500, 2000), 200, "white", ("fuel", "propeller")),
    7: ("carbon", "lcd", (1, 500, 3000), 345, "green", ("fuel", "digits")),
    8: ("cardboard", "paper", (2, 60, 660), 50, "pencil", ("fuel",)),
    9: ("arcade", "arcade", (1, 500, 3000), 300, "pink", ("fuel", "digits", "glideometer")),
    10: ("black", "black", (1, 0, 2000), 320, "white", ("fuel", "propeller", "compass", "map:6900")),
    11: ("omega", "omega", (1, 500, 3500), 595, "gold", ("fuel", "digits")),
    12: ("yellow", "black", (1, 500, 2000), 200, "white", ("fuel",)),
}


def panel(level):
    kind, skin, (per_ft, zero, frames), top, needle, extras = PANELS[level]
    r = 38
    tall = any(e.startswith(("map", "glide")) for e in extras)
    h = 100 + 24 * tall
    base = -52
    x = 50
    body, lay = "", {"stage": [0, 480]}
    body += dial(x, base, r, skin, 0, top, "SPEED", "mph")
    lay["speed"] = {"pivot": [x, base], "needle": f"hud/needle-{needle}.png", "frames": [1, 400], "angles": [A0, A1]}
    lay["red_zone"] = {"pivot": [x, base], "art": "hud/red-zone.png", "values": [0, top], "angles": [A0, A1]}
    x += 2 * r + 20
    body += dial(x, base, r, skin, -zero / per_ft, (frames - zero) / per_ft, "ALTITUDE", "ft")
    lay["altitude"] = {"pivot": [x, base], "needle": f"hud/needle-{needle}.png", "frames": [1, frames], "angles": [A0, A1]}
    x += r + 16
    for e, label in (("fuel", "FUEL"), ("propeller", "PROP")):
        if e in extras:
            body += tube(x, -92, 12, 72, skin, label)
            lay[e] = {"rect": [x, -92, 12, 72], "art": f"hud/fill-{e}.png", "crop": "keep the bottom; frame 1 is full, 401 empty"}
            x += 36
    if "compass" in extras:
        body += window(x + 21, base - 6, 20, skin)
        lay["compass"] = {"pivot": [x + 21, base - 6], "art": "hud/attitude.png"}
        x += 52
    if "digits" in extras:
        body += screen(x, -90, 74, 38, skin)
        lay["speed_text"] = slot(x + 4, -81, 66, 27, "lcd", 24, FACES[skin][1], "right", "middle")
        body += text(x + 37, -30, {7: "HIGH TECH 3000", 9: "ARCADE", 11: "OMEGA"}[level], 9.5 if level == 7 else 15, "ui" if level != 9 else "head", FACES[skin][1], "middle")
        x += 84
    if "fan" in extras:
        body += circ(x + 24, base - 4, 23, "#2d2f27", INK, 2) + circ(x + 24, base - 4, 19, "#14150f", None)
        lay["fan"] = {"pivot": [x + 24, base - 4], "art": "hud/fan.png"}
        x += 56
    w = x + 4
    for e in extras:
        if e.startswith("map:"):
            reach = int(e[4:])
            body += strip(12, -h + 7, w - 24, skin, reach)
            lay["map"] = {"from": [17, -h + 13], "to": [w - 17, -h + 13], "frames": [1, 800], "art": "hud/map-marker.png"}
        if e == "glideometer":
            body += rect(40, -h + 7, w - 54, 14, "#070a1d", INK, 1.6, 3) + text(12, -h + 18.4, "GLIDE", 11, "head", "#ffe14a")
            lay["glideometer"] = {"rect": [43, -h + 10, w - 60, 8], "art": "hud/fill-glide.png", "crop": "keep the left; frame 1 is empty, 400 full"}
    asset(f"hud/panel-{level}.png", w + 6, h + 9, plate(w, h, kind) + body, f"instrument panel for `test_hud_level` {level}",
          anchor=(0, h + 9), layout=lay, scale=3)


for lv in PANELS:
    panel(lv)

for name, fill, edge, hub in (("pencil", "#d8342a", "#5b130e", "#3b332a"), ("red", "#e8352b", "#6b120d", "#3f4146"), ("white", "#f6f7f8", "#55585e", "#c9ccd1"),
                              ("green", "#9dffa9", "#1f7a2c", "#2b2d30"), ("pink", "#ff6f9c", "#7d1740", "#ffe14a"), ("gold", "#ffd23c", "#7a5200", "#1b1b1d")):
    asset(f"hud/needle-{name}.png", 14, 46, poly([(-2.2, 7), (-1.2, -30), (0, -33), (1.2, -30), (2.2, 7)], fill, edge, .8) + circ(0, 0, 4.6, hub, INK, 1.1) + circ(-1, -1.2, 1.3, "#fff", None, opacity=.6),
          "dial needle, turns around the anchor", anchor=(7, 36), scale=4)
asset("hud/red-zone.png", 12, 40, poly([(-4, -37), (4, -37), (0, -28)], "#ff2a1f", "#5b0d08", .8), "`speed.redzone`: marks the glider's top speed, turns around the anchor", anchor=(6, 38.5), scale=4)
asset("hud/attitude.png", 36, 36, path("M15.5 0C12 -2.6 6 -3 -1 -2.6L-9 -2L-13 -6.6H-15.4L-14 0L-15 2.4C-6 3.6 8 3.6 15.5 0Z", "#ffb01f", INK, 1.2) + path("M4 -.6L-5 5H-8.4L-3.4 -.6Z", "#fff3d6", INK, 1),
      "attitude pointer for layout.compass, turns with the player", anchor=(18, 18), scale=4)
asset("hud/map-marker.png", 12, 16, path("M0 -.8L-4 -7.2A4.4 4.4 0 1 1 4 -7.2Z", "#e8352b", INK, 1.1) + circ(0, -9.4, 1.5, "#fff", None), "player on the map strip; the anchor is the tip", anchor=(6, 15), scale=4)
asset("hud/fan.png", 40, 40, [g(*[at(0, 0, path("M0 0C5 -6 9 -13 4 -17.4C-2 -19 -4 -9 0 0Z", lin("#d8e27d", "#8a9a22"), INK, 1), r=a + f * 22.5) for a in (0, 90, 180, 270)]) + circ(0, 0, 3.4, "#c9ccd1", INK, 1) for f in range(4)],
      "small fan on panel 5; loop while in flight", anchor=(20, 20), scale=4)
asset("hud/fill-fuel.png", 12, 72, rect(0, 0, 12, 72, lin("#6de04a", "#d8dc34", "#ef7a1c", "#dd2a18"), None) + rect(1.5, 0, 3, 72, "#fff", None, opacity=.4), "fuel level", scale=3)
asset("hud/fill-propeller.png", 12, 72, rect(0, 0, 12, 72, lin("#5cc4ff", "#3b8df0", "#7a4be0", "#dd2a5a"), None) + rect(1.5, 0, 3, 72, "#fff", None, opacity=.4), "propeller fuel level", scale=3)
asset("hud/fill-glide.png", 200, 8, rect(0, 0, 200, 8, lin("#ff5a8a", "#ffe14a", "#5cff9a", a=0), None) + rect(0, 1, 200, 2.4, "#fff", None, opacity=.4), "`glideometer` level, stretch to the slot", scale=2)

# --- bonus HUD (same look as the pack's shop icon) ---------------------------------------------
LCD = "#8dff9a"


def bonus_hud(level):
    w, h = (120, 50) if level == 1 else (120, 92)
    cut = 24 if level == 2 else 0
    shape = lambda i: f"M{i} {i}H{w - i - cut}L{w - i} {i + cut}V{h - i}H{i}Z"
    p = path(shape(3), lin("#3a3b3e", "#17181a"), INK, 5) + path(shape(7), lin("#77797e", "#3a3b3f"), "#222326", 1.4) + path(shape(11.5), lin("#101512", "#000"), "#0a0a0a", 1)
    head = lambda x, y, s, dash: text(x, y, "-" + s + "-" * dash, 7, "lcd14", LCD, opacity=.9)
    lay = {"stage": [636, 38]}
    y = h - 40
    p += head(14, y + 10, "DISTANCE", 6 if level > 1 else 6)
    lay["distance"] = slot(14, y + 12, w - 30, 16, "lcd", 15, LCD, "right", "middle")
    if level == 2:
        p += head(14, 22, "RESIST", 3)
        lay["resistance"] = slot(14, 24, 58, 16, "lcd", 15, LCD, "right", "middle")
    if level == 3:
        p += head(14, 22, "RESIST", 0) + head(62, 22, "REDZONE", 0)
        lay["resistance"] = slot(14, 24, 40, 16, "lcd", 15, LCD, "right", "middle")
        lay["red_zone"] = slot(60, 24, 44, 16, "lcd", 15, LCD, "right", "middle")
    asset(f"hud/bonus-{level}.png", w, h, p, f"Bonus HUD level {level}, top right below the system buttons", anchor=(0, 0), scale=3, layout=lay | {"stage": [640 - w - 4, 34]})


for lv in (1, 2, 3):
    bonus_hud(lv)

# --- destruction meter -------------------------------------------------------------------------
W = 380


def meter_frame():
    d = f"M-9 -13H{W + 9}L{W + 15} 0L{W + 9} 13H-9L-15 0Z"
    p = path(d, lin("#f4f6f8", "#9aa0a8"), INK, 2.4) + rect(-4, -8, W + 8, 16, "#1c1d20", INK, 1.4, 2) + rect(0, -5, W, 10, lin("#4a1512", "#2a0908"), None)
    return p + "".join(line([(W * i / 10, -5), (W * i / 10, -1.6 if i % 5 else 0)], "#7d3a34", 1) for i in range(1, 10)) + path(f"M-7 -11H{W + 7}", None, "#fff", 1.4, opacity=.7)


asset("hud/destruction-meter.png", W + 36, 32, meter_frame(), "`destructionMeter`: health of the obstacle just hit", anchor=(18, 16),
      layout={"stage": [100, 44], "fill": {"rect": [0, -5, W, 10], "art": "hud/destruction-fill.png", "crop": "keep the left; frame 1 is full, 400 empty"},
              "ice": {"from": [0, 0], "to": [W, 0], "art": "effects/ice-chip.png"}, "name": slot(0, -34, W, 18, "head", 15, "#ffffff", "center", "bottom", outline=INK)})
asset("hud/destruction-fill.png", W, 10, rect(0, 0, W, 10, lin("#ff5147", "#c4140c", "#8f0b06"), None) + rect(0, 1, W, 2.6, "#fff", None, opacity=.45), "health left, cropped from the right")


def stamp(s, size, fill, w, h, r=-6):
    t = text(0, size * .37, s, size, "head", fill, "middle", stroke=INK, sw=size * .16)
    top = text(0, size * .37, s, size, "head", fill, "middle")
    return at(0, 0, t + top, r=r)


asset("hud/destroyed.png", 260, 84, stamp("DESTROYED!", 48, lin("#ffe15a", "#ff8a1c", "#e5341a"), 260, 84), "`destroyed` label of the destruction meter", anchor=(130, 42), layout={"stage": [290, 92]})
asset("hud/combo.png", 200, 70, stamp("COMBO!", 42, lin("#9ff2ff", "#2ea2e8", "#1f55c4"), 200, 70), "for destroying more than one obstacle in a flight, if wanted", anchor=(100, 35))

# --- obstacle indicator ------------------------------------------------------------------------
asset("hud/indicator-arrow.png", 120, 120, path("M57 0L40 -13.4C39 -6 39 6 40 13.4Z", lin("#ff7a5a", "#d3221a", a=90), INK, 2.2) + path("M53 -1L42 -9.4C41.6 -6 41.4 -3 41.4 -1Z", "#fff", None, opacity=.4),
      "`obstacle_ind.pointer`: turns around the disc, points right at rotation 0", anchor=(60, 60), scale=3)
disc = circ(0, 0, 37, lin("#ffffff", "#b9c0c8"), INK, 2.4) + circ(0, 0, 31.5, lin("#bfe3f7", "#e9f6fc"), "#5d6a74", 1.2)
clip_disc = "M-31 0A31 31 0 0 1 31 0A31 31 0 0 1 -31 0Z"
SHOWN = [("snowman", 46, .5), ("snowpile", 58, .5), ("snow-hill", 64, .5), ("iceberg", 0, 0), ("the-wall", 0, 0)]


def mini(i):
    name, s, _ = SHOWN[i]
    if s:
        return image(f"obstacles/{name}.png", -s / 2, -s / 2 - (3 if i else 1), s, s)
    from draw_world import BERG, BERG_FILL, WALL, WALL_FILL
    pts_, fill, k = (BERG, BERG_FILL, .052) if name == "iceberg" else (WALL, WALL_FILL, .0165)
    ys = [p[1] for p in pts_]
    return at(0, 4 if name == "iceberg" else 5.5, path(poly_d(pts_), fill, "#6f8794", 1.2 / k), s=k) + (rect(-32, 12, 64, 24, "#2f86bf", None, opacity=.82) + curve([(-32, 12.5), (-16, 10.6), (0, 12.6), (16, 10.6), (32, 12.5)], "#fff", 1.4) if name == "iceberg" else "")


for i in range(5):
    snow_line = "" if i == 3 else path("M-32 16Q0 12 32 16V34H-32Z", lin("#ffffff", "#cddbe6"), None)
    face = clip(clip_disc, (mini(i) + snow_line) if i == 3 else snow_line + mini(i))
    asset(f"hud/indicator-{i + 1}.png", 84, 104, disc + face + circ(0, 0, 31.5, None, "#5d6a74", 1.2) + rect(-29, 31, 58, 20, lin("#3b3d42", "#1a1b1d"), INK, 1.8, 6),
          f"`obstacle_ind`: next obstacle {i + 1}, {SHOWN[i][0]}", anchor=(42, 44), scale=3, layout={"stage_x": 535, "feet": slot(-29, 32, 58, 18, "ui", 14, "#ffffff", "center", "middle")})

# --- slide meter -------------------------------------------------------------------------------


def slide_meter():
    sweep = lambda v: -90 + 180 * v / 100
    p = path(arc(0, 0, 52, -90, 90), None, INK, 19, stroke_linecap="butt") + path(arc(0, 0, 52, -91, 91), None, "#f2f4f6", 15, stroke_linecap="butt")
    for a, b, col in ((0, 64, "#c9ced4"), (64, 85, "#ffd23c"), (85, 94, "#ff8a1c"), (94, 100, "#3fd24a")):
        p += path(arc(0, 0, 52, sweep(a) + .4, sweep(b) - .4), None, col, 11, stroke_linecap="butt")
    for v in range(0, 101, 10):
        p += line([polar(0, 0, 47, sweep(v)), polar(0, 0, 50, sweep(v))], INK, .9, opacity=.55)
    return p + path(arc(0, 0, 57, -70, 40), None, "#fff", 1.6, opacity=.6)


asset("hud/slide-meter.png", 128, 70, slide_meter(), "`slideMeter`: take-off timing, centred on the player", anchor=(64, 66), scale=3,
      layout={"needle": {"pivot": [0, 0], "art": "hud/slide-needle.png", "frames": [1, 100], "angles": [-90, 90]}, "tiers": [64, 85, 94]})
asset("hud/slide-needle.png", 16, 66, poly([(-3, -38), (0, -61), (3, -38)], "#e8352b", INK, 1.2), "turns around the anchor (the player)", anchor=(8, 64), scale=4)
for i, (s, col) in enumerate((("GOOD", lin("#fff09a", "#ffc21f")), ("GREAT!", lin("#ffc27a", "#ff7a10")), ("PERFECT!", lin("#b4ff9a", "#2fbf3c")))):
    asset(f"hud/slide-level-{i + 1}.png", 130, 44, stamp(s, 24 + 3 * i, col, 130, 44, -4), f"`slideMeter` level{i + 1}: pops up over the player and fades", anchor=(65, 22), scale=3)

# --- pop-ups -----------------------------------------------------------------------------------


def popup(gold):
    a, b, trim = ("#fff6d4", "#f0cf6a", "#b88a1a") if gold else ("#fbf7ec", "#dccfae", "#8f7a4a")
    p = shadow(rect(0, 0, 286, 60, lin(a, b), INK, 2.2, 7), dx=0, dy=2, sd=2, op=.35) + rect(4, 4, 278, 52, None, trim, 1.2, 4.5)
    p += rect(7, 7, 46, 46, lin("#ffffff", "#d3dae0") if not gold else lin("#5d6066", "#2b2d30"), INK, 1.6, 5)
    p += text(62, 17, "MEDAL EARNED" if gold else "CHALLENGE COMPLETE", 9.5, "head", "#a8691a" if gold else "#c2281f", letter_spacing=.6)
    return p


for name, gold in (("challenge", False), ("medal", True)):
    asset(f"hud/popup-{name}.png", 294, 68, popup(gold), f"`challenge_get` for a {name}; slides in from the left, the newest on top and older ones 65 px further down", anchor=(3, 2), scale=2,
          layout={"stage": [4, 76], "icon": [10, 10, 40, 40], "name": slot(62, 18, 218, 18, "head", 15, INK), "description": slot(62, 36, 170, 20, "ui", 10.5, "#4b4032"),
                  "reward": slot(214, 34, 66, 20, "head", 15, "#2d7a22" if not gold else "#1f5fae", "right", "middle")})
asset("hud/medal-flash.png", 140, 140, "".join(at(0, 0, poly([(-3.4, 0), (0, -66), (3.4, 0)], lin(("0", "#fff6b8", 0), ("1", "#fff6b8", .85)), None), r=a, s=1 if a % 45 else .8) for a in range(0, 360, 15))
      + circ(0, 0, 40, rad(("0", "#ffffff", .9), ("1", "#fff3a8", 0), r=.5), None), "`medalFlash`: turn slowly behind a new medal", anchor=(70, 70), scale=2)
asset("hud/bonus-points.png", 210, 56, shadow(rect(0, 0, 200, 46, lin("#4b8fd6", "#1f4f9a"), INK, 2.2, 8), dx=0, dy=2, sd=2) + circ(25, 23, 16, lin("#ffe88a", "#d39a17"), INK, 1.8)
      + text(25, 29, "BP", 15, "head", "#6b4504", "middle") + text(48, 16, "BONUS POINTS", 9.5, "head", "#cfe6ff", letter_spacing=.6),
      "`BonusPointsNote`: old total counts up by the gain", anchor=(4, 4), layout={"stage": [220, 420], "total": slot(48, 17, 80, 25, "head", 20, "#ffffff", "left", "middle"), "gain": slot(120, 17, 72, 25, "head", 16, "#ffe14a", "right", "middle")})

# --- system buttons ----------------------------------------------------------------------------


def sys_button(kind, state):
    fill = {"idle": lin("#ffffff", "#c3cbd3"), "over": lin("#ffffff", "#ffd97a"), "down": lin("#b9c2cb", "#e3e8ec")}[state]
    p = rect(-13, -11, 26, 22, fill, INK, 1.9, 5)
    k = .6 if state == "down" else 0
    if kind == "menu":
        q = "".join(rect(-7, -6.4 + i * 5, 14, 2.6, "#2b2d31", None, r=1.2) for i in range(3))
    else:
        q = path("M-8 -2.6H-4.6L.4 -6.6V6.6L-4.6 2.6H-8Z", "#2b2d31", "#2b2d31", .8)
        q += path("M3 -3.4A4.8 4.8 0 0 1 3 3.4M5.6 -6A8.6 8.6 0 0 1 5.6 6", None, "#2b2d31", 1.7) if kind == "sound" else line([(3.2, -3), (8.6, 3)], "#c2281f", 2.1) + line([(8.6, -3), (3.2, 3)], "#c2281f", 2.1)
    return p + rect(-11, -9.4, 22, 5, "#fff", None, r=3, opacity=.6) + at(0, k, q)


for kind, stage, use in (("menu", [600, 14], "`sys` menu button, opens the options"), ("sound", [626, 14], "`sys` mute button while sound is on"), ("muted", [626, 14], "`sys` mute button while muted")):
    asset(f"ui/sys-{kind}.png", 30, 26, [sys_button(kind, s) for s in ("idle", "over", "down")], use + "; frames idle, over, down", anchor=(15, 13), scale=4, layout={"stage": [stage[0] - 2, stage[1]]})
