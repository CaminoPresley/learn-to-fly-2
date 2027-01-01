"""Loading screen, main menu, options, dialogs, tutorials and the screen transition."""
import cast
from artkit import *
from uikit import *

STAGE = dict(w=640, h=480)

# --- main menu ---------------------------------------------------------------------------------


def snowfield(y, seed, tone="#dfe8f0", amp=16):
    r = rng(seed)
    top = [(-20 + 85 * i, y + r.uniform(-amp, amp)) for i in range(9)]
    d = smooth_d(top, False) + "L680 500L-20 500Z"
    return rough(path(d, lin((0, "#ffffff"), (.5, "#f4f7fa"), (1, tone), box=(0, y - amp, 0, 480)), None), freq=.03, amount=.16, seed=seed) + path(smooth_d(top, False), None, "#a9bccb", 1.2, opacity=.6)


def peak(x, y, w, h, seed):
    r = rng(seed)
    p = [(x - w, y), (x - w * .62, y - h * .4), (x - w * .4, y - h * .5), (x - w * .14, y - h * .92), (x, y - h), (x + w * .2, y - h * .72), (x + w * .45, y - h * .52), (x + w, y)]
    p = wobble(p, 3, seed)
    d = poly_d(p)
    shade = [(x, y - h - 3)] + [(x + r.uniform(-w * .1, w * .12), y - h * (1 - i / 6)) for i in range(1, 6)] + [(x + w * .1, y), (x + w, y), (x + w, y - h)]
    return path(d, lin("#ffffff", "#d3e0ea"), None) + clip(d, poly(shade, "#a8bfd1", None, opacity=.75))


def menu_background():
    p = rect(0, 0, 640, 480, lin((0, "#74b7e6"), (.45, "#b6dcf4"), (.72, "#f2f9fd"), (1, "#ffffff")), None)
    p += blur(6, oval(120, 70, 130, 20, "#fff", None, opacity=.55), oval(520, 120, 150, 18, "#fff", None, opacity=.5), oval(330, 40, 90, 10, "#fff", None, opacity=.4))
    p += g(peak(90, 330, 130, 96, 3) + peak(230, 332, 100, 62, 5) + peak(540, 330, 150, 118, 8) + peak(420, 332, 90, 54, 9), opacity=.85)
    return p + snowfield(326, 5, "#cddae5", 8)


asset("menu/background.png", 640, 480, menu_background(), "main menu and loading screen backdrop")
asset("menu/snow-front.png", 640, 130, at(0, -350, snowfield(388, 12, "#c3d2de", 13)), "drift in front; the penguin rises from behind it", anchor=(0, 0), layout={"stage": [0, 350]})


def big_penguin(mood="calm", look=(0, 0), wings="down", beak="shut"):
    return at(0, 0, cast.penguin(True, mood, look, wings, beak, feet=True, sw=2.2), s=2.1)


POSES = [("stare", dict()), ("look-up", dict(look=(2.4, -2.6))), ("look-side", dict(look=(3, 0))), ("look-down", dict(look=(2.4, 2.6))),
         ("surprised", dict(mood="wide", beak="open", wings="out")), ("jump", dict(wings="up", beak="open")), ("blink", dict(mood="closed"))]
asset("menu/penguin.png", 330, 250, [big_penguin(**k) for _, k in POSES], "rises behind snow-front as the mouse moves over the buttons; feet at the anchor", anchor=(165, 236), cols=4, scale=2,
      layout={"frames": [name for name, _ in POSES], "stage": [150, 470], "beak": [-26, -160, 52, 32]})

B = dict(w=200, h=40)
for i, (name, label, color) in enumerate((("new-game", "NEW GAME", "red"), ("load-game", "LOAD GAME", "blue"))):
    button(f"menu/{name}.png", 210, 46, color, "main menu", label, stage=[400, 318 + i * 62])
for i, (name, label, color) in enumerate((("story", "STORY", "red"), ("classic", "CLASSIC", "green"), ("arcade", "ARCADE", "blue"))):
    button(f"menu/{name}.png", 210, 40, color, "new game menu", label, stage=[400, 296 + i * 50])
    if i:
        button(f"menu/{name}-locked.png", 210, 40, color, "new game menu, mode not unlocked yet", label, icon=lambda s: lock(1.15), states=("disabled",), stage=[400, 296 + i * 50])


def sign(w, h, head):
    p = board(0, 0, w, h, seed=9, plank=38) + snowcap(4, w - 6, 1, 9, 4)
    return p + text(w / 2, 36, head, 24, "head", "#fff", "middle", stroke=INK, sw=4) if head else p


asset("menu/load-panel.png", 330, 322, at(0, 0, sign(318, 300, "LOAD GAME")), "four save files; put menu/save-slot.png at the slots", anchor=(6, 14),
      layout={"stage": [300, 160], "slots": [[14, 50 + i * 50] for i in range(4)], "back": [109, 256]})
asset("shop/save-panel.png", 330, 322, at(0, 0, sign(318, 300, "SAVE GAME")), "four save files; the first is the auto-save", anchor=(6, 14),
      layout={"stage": [160, 90], "slots": [[14, 50 + i * 50] for i in range(4)], "back": [109, 256]})


def save_slot(state):
    fill = {"idle": lin("#fffdf4", "#e6dabd"), "over": lin("#ffffff", "#ffe59a"), "down": lin("#e3d5b0", "#f4ead0"), "reserved": lin("#cfc8b8", "#b3ab98")}[state]
    p = path(rr(0, 0, 290, 44, 5), fill, INK, 2) + line([(44, 6), (44, 38)], "#b5a57f", 1.2)
    return p + (at(22, 24, lock(.9)) if state == "reserved" else "")


asset("menu/save-slot.png", 294, 48, [save_slot(s) for s in ("idle", "over", "down", "reserved")], "one save file; `reserved` is the auto-save in the save window, where the lock replaces the number", anchor=(2, 2), cols=1,
      layout={"states": ["idle", "over", "down", "reserved"], "number": slot(0, 0, 44, 44, "head", 20, "#8b6b3a", "center", "middle"), "mode": slot(52, 3, 120, 20, "head", 14, INK, "left", "middle"),
              "date": slot(52, 23, 150, 16, "ui", 11.5, "#6b5f49", "left", "middle"), "day": slot(180, 3, 102, 20, "ui", 15, INK, "right", "middle"), "cash": slot(180, 22, 102, 18, "ui", 14, "#2d7a22", "right", "middle")})
asset("menu/completed.png", 84, 30, at(0, 0, rect(-37, -9, 74, 18, None, "#2f9e2f", 2.4, 3) + text(0, 5, "COMPLETED", 13, "head", "#2f9e2f", "middle", letter_spacing=.5), r=-7), "stamp on a finished save file", anchor=(42, 15), scale=3)

# --- small buttons -----------------------------------------------------------------------------
for name, label, w, color in (("back", "BACK", 100, "yellow"), ("cancel", "CANCEL", 100, "grey"), ("done", "DONE", 100, "green"), ("yes", "YES", 86, "green"), ("no", "NO", 86, "red"), ("never", "NEVER", 86, "grey"),
                              ("quit", "QUIT GAME", 130, "red"), ("resume", "RESUME", 130, "green"), ("default", "DEFAULT", 100, "grey"), ("custom", "CUSTOMIZE", 110, "blue"), ("next", "NEXT", 100, "green"),
                              ("skip", "SKIP", 80, "grey"), ("fly", "FLY!", 120, "red"), ("again", "PLAY AGAIN", 130, "green"), ("main-menu", "MAIN MENU", 130, "blue"), ("reset", "RESET", 90, "grey"),
                              ("start", "START", 150, "green"), ("start-muted", "START MUTED", 150, "grey"), ("overwrite", "OVERWRITE", 110, "red"), ("save", "SAVE", 100, "green")):
    button(f"ui/button-{name}.png", w, 32, color, "button", label)
for name, w, h in (("small", 80, 28), ("medium", 140, 34), ("large", 220, 42)):
    for color in ("blue", "yellow", "grey"):
        button(f"ui/blank-{name}-{color}.png", w, h, color, "button without a label", states=STATES)

# --- options -----------------------------------------------------------------------------------


def options_panel():
    p = board(0, 0, 420, 352, seed=4, plank=44) + snowcap(6, 412, 1, 10, 7)
    p += paper(18, 44, 384, 250, curl=False) + text(210, 36, "OPTIONS", 26, "head", "#fff", "middle", stroke=INK, sw=4.4)
    for y, s in ((70, "Effects"), (104, "Music")):
        p += text(34, y + 6, s, 18, "head", INK) + path(rr(150, y - 7, 184, 14, 7), "#54483a", INK, 1.8) + path(rr(153, y - 4, 178, 4, 2), "#000", None, opacity=.25)
    p += line([(32, 126), (388, 126)], "#c9b98f", 1.4)
    p += text(34, 153, "Quality", 18, "head", INK) + line([(32, 172), (388, 172)], "#c9b98f", 1.4)
    p += text(34, 197, "Transitions", 18, "head", INK) + text(220, 197, "Animations", 18, "head", INK) + line([(32, 212), (388, 212)], "#c9b98f", 1.4)
    p += text(34, 238, "Controls", 18, "head", INK)
    return p


asset("ui/options.png", 436, 376, options_panel(), "options, over the darkened game", anchor=(8, 14),
      layout={"stage": [110, 64], "sfx_slider": {"track": [150, 70], "width": 184, "handle": "ui/slider-handle.png", "from": [154, 70], "to": [330, 70]},
              "music_slider": {"track": [150, 104], "width": 184, "handle": "ui/slider-handle.png", "from": [154, 104], "to": [330, 104]},
              "quality": [[150, 147], [230, 147], [320, 147]], "quality_labels": ["Low", "Medium", "High"], "transitions": [160, 191], "animations": [340, 191], "controls": [[150, 232], [270, 232]], "control_labels": ["Keyboard", "Mouse"],
              "customize": [150, 254], "quit": [18, 306], "done": [302, 306], "label": slot(16, -11, 80, 22, "ui", 16, INK, "left", "middle")})
asset("ui/slider-handle.png", 22, 28, path(rr(-8, -11, 16, 22, 5), lin("#ffffff", "#b9c1c9"), INK, 2) + "".join(line([(x, -4), (x, 4)], "#7c858e", 1.2) for x in (-3, 0, 3)), "volume slider", anchor=(11, 14), scale=3)
asset("ui/slider-fill.png", 176, 8, rect(0, 0, 176, 8, lin("#8fe06a", "#4bb02c"), None, r=4), "lies in the slider's track up to the handle, cropped from the right", anchor=(0, 4))
asset("ui/checkbox.png", 26, 28, [rect(-9, -9, 18, 18, lin("#ffffff", "#e3dcc6"), INK, 2, 3) + (path("M-5.5 -.5L-1.5 4.5L8.5 -9.5", None, INK, 6) + path("M-5.5 -.5L-1.5 4.5L8.5 -9.5", None, "#3fbf2e", 3.2) if on else "") for on in (0, 1)],
      "frames off, on", anchor=(12, 15), scale=4)
asset("ui/radio.png", 24, 24, [circ(0, 0, 9, lin("#ffffff", "#e3dcc6"), INK, 2) + (circ(0, 0, 4.8, "#3fbf2e", "#1f6a16", 1) if on else "") for on in (0, 1)], "frames off, on", anchor=(12, 12), scale=4)


def key(w, label="", x=0, y=0, h=30):
    p = path(rr(x, y, w, h, 5), "#8f979f", INK, 2) + path(rr(x + 3, y + 1.5, w - 6, h - 8, 4), lin("#ffffff", "#dfe4e8"), "#6d757d", .8)
    return p + (text(x + w / 2, y + h / 2 + 3, label, 14, "ui", INK, "middle") if label else "")


def controls_panel(kind):
    p = board(0, 0, 420, 300, seed=6, plank=44) + snowcap(6, 412, 1, 10, 9) + paper(18, 44, 384, 200, curl=False)
    p += text(210, 36, "CONTROLS", 26, "head", "#fff", "middle", stroke=INK, sw=4.4)
    if kind == "mouse":
        p += at(110, 140, path("M-24 -34Q0 -46 24 -34L27 14Q26 46 0 47Q-26 46 -27 14Z", lin("#ffffff", "#c6cdd4"), INK, 2.4) + path("M0 -42V-4M-27 -4Q0 2 27 -4", None, INK, 1.8) + rect(-3.4, -28, 6.8, 15, "#7c858e", INK, 1.4, 3)
                + path("M-24 -34Q-12 -41 0 -41.6V-2Q-14 -1 -26 -4Z", "#ff6a5a", INK, 1.6))
        p += text(180, 110, "The nose follows the cursor.", 17, "ui") + text(180, 136, "Hold the button to boost.", 17, "ui") + text(180, 162, "Click at the end of the ramp", 17, "ui") + text(180, 180, "to fire an active sleigh.", 17, "ui")
        return p
    for i, s in enumerate(("Tilt up / left", "Tilt down / right", "Boost, sleigh")):
        p += text(40, 88 + i * 50, s, 18, "ui")
        p += key(104, x=230, y=68 + i * 50)
    return p


KEYS = {"left": slot(230, 68, 104, 22, "ui", 15, INK, "center", "middle"), "right": slot(230, 118, 104, 22, "ui", 15, INK, "center", "middle"), "boost": slot(230, 168, 104, 22, "ui", 15, INK, "center", "middle"),
        "note": slot(32, 212, 356, 26, "ui", 13, "#6b5f49", "center", "middle"), "default": [18, 254], "back": [302, 254]}
asset("ui/controls-keyboard.png", 436, 324, controls_panel("keys"), "keyboard controls; click a key to change it", anchor=(8, 14), layout={"stage": [110, 90]} | KEYS)
asset("ui/controls-mouse.png", 436, 324, controls_panel("mouse"), "mouse controls", anchor=(8, 14), layout={"stage": [110, 90], "back": [302, 254]})
asset("ui/key-active.png", 112, 36, path(rr(0, 0, 104, 30, 5), "#ffd24a", INK, 2, opacity=.95) + text(52, 20, "press a key", 14, "ui", INK, "middle"), "over the key that is waiting for input", anchor=(3, 3))

# --- dialogs, tutorial -------------------------------------------------------------------------


def dialog(w, h):
    return board(0, 0, w, h, seed=w, plank=40) + snowcap(6, w - 8, 1, 9, w) + paper(14, 16, w - 28, h - 66, curl=False)


asset("ui/dialog.png", 336, 184, dialog(320, 160), "yes/no question: quit, overwrite, tutorials", anchor=(8, 14),
      layout={"stage": [160, 150], "text": slot(26, 24, 268, 74, "ui", 17, INK, "center", "middle"), "buttons_2": [[62, 118], [172, 118]], "buttons_3": [[20, 118], [117, 118], [214, 118]]})


def tut_box():
    d = "M8 0H452Q460 0 460 8V92Q460 100 452 100H8Q0 100 0 92V62L-22 50L0 42V8Q0 0 8 0Z"
    return shadow(path(d, lin("#ffffff", "#e4f1f9"), INK, 2.6), dx=0, dy=3, sd=3) + path(rr(6, 6, 448, 88, 5), None, "#9cc3d8", 1.4) + at(430, 82, poly([(-7, -5), (7, -5), (0, 5)], "#2f86d8", INK, 1.4))


asset("ui/tutorial.png", 500, 116, tut_box(), "speech bubble of the tutorials (`tut_box`); a click turns the page", anchor=(28, 6),
      layout={"stage": [150, 360], "text": slot(18, 12, 398, 76, "ui", 17, INK, "left", "middle"), "teacher": [70, 470]})
asset("ui/tutorial-penguin.png", 144, 120, [at(0, 0, cast.penguin(True, "calm", (2, 0), w, b, feet=True)) + at(38, -38, line([(-6, 8), (30, -46)], INK, 4) + line([(-6, 8), (30, -46)], "#b98f5e", 2), r=4 if b == "open" else 0)
      for w, b in (("out", "shut"), ("out", "open"))], "explains the tutorials; frames mouth shut, open", anchor=(68, 112), scale=3)
asset("ui/tutorial-arrow.png", 60, 44, path("M0 0L-20 -17V-8H-50V8H-20V17Z", lin("#fff09a", "#ffb21f"), INK, 2.6), "points at the thing a tutorial talks about; tip at the anchor, turn as needed", anchor=(54, 22), scale=3)
asset("ui/dim.png", 8, 8, rect(0, 0, 8, 8, "#0b1622", None, opacity=.62), "stretch over the game behind options, dialogs and tutorials", scale=1)
asset("ui/hint.png", 226, 86, shadow(path(rr(0, 0, 214, 74, 6), lin("#fffdf4", "#efe4c6"), INK, 2), dx=1, dy=3, sd=2.5) + line([(10, 24), (204, 24)], "#c9b98f", 1.2), "tooltip with heading and text", anchor=(5, 4),
      layout={"title": slot(10, 4, 194, 20, "head", 14, INK, "left", "middle"), "text": slot(10, 28, 194, 42, "ui", 12.5, "#4b4032")})
asset("ui/cursor.png", 26, 30, path("M0 0L17 15.5L9.6 16.2L13.8 24.6L9.8 26.4L5.8 18L0 23Z", lin("#ffffff", "#d3dae0"), INK, 1.8), "optional mouse pointer", anchor=(3, 2), scale=3)

# --- transition --------------------------------------------------------------------------------


def wipe():
    """A bank of snow that sweeps across: solid middle, ragged edges on both sides."""
    r = rng(3)
    left = [(120 - 70 * (i % 2) + r.uniform(-30, 30), i * 32 - 20) for i in range(17)]
    right = [(840 + 70 * (i % 2) + r.uniform(-30, 30), i * 32 - 20) for i in range(17)]
    d = smooth_d(left, False) + "L" + smooth_d(right[::-1], False)[1:] + "Z"
    return rough(path(d, lin("#eef4f9", "#ffffff", "#eef4f9", a=0), "#a9bccb", 2), freq=.03, amount=.14, seed=4) + "".join(
        circ(r.choice((r.uniform(0, 70), r.uniform(890, 958))), r.uniform(0, 480), r.uniform(2, 9), "#ffffff", "#a9bccb", 1) for _ in range(34))


asset("ui/transition.png", 960, 480, wipe(), "`trans`: move x from 640 to -960 over 36 ticks and switch screens at x = -160, when it covers the stage", scale=1.5)

# --- loading screen ----------------------------------------------------------------------------


def bed(patient=""):
    """Hospital room; `patient` lies between the pillow and the blanket."""
    p = rect(0, 0, 640, 480, lin((0, "#cfe3ea"), (.68, "#e9f3f6"), (.681, "#9fb3b8"), (1, "#7d9298")), None)
    p += "".join(line([(x, 0), (x, 326)], "#bcd2da", 1) for x in range(0, 641, 40)) + "".join(line([(0, y), (640, y)], "#bcd2da", 1) for y in range(6, 326, 40))
    p += rect(0, 318, 640, 9, "#8aa3ab", None)
    p += rect(404, 40, 160, 122, lin("#6db7e8", "#d8effa"), "#7c8d94", 7) + clip("M408 44H560V158H408Z", peak(480, 160, 70, 60, 2), peak(540, 162, 60, 44, 4)) + line([(484, 40), (484, 162)], "#7c8d94", 5) + line([(404, 102), (564, 102)], "#7c8d94", 5)
    p += blur(4, oval(320, 418, 210, 18, "#000", None, opacity=.35))
    for x in (134, 494):
        p += line([(x, 214 if x == 134 else 270), (x, 408)], INK, 10) + line([(x, 214 if x == 134 else 270), (x, 408)], "#c5ccd1", 5.4) + circ(x, 412, 8, "#4b5055", INK, 2)
    p += "".join(line([(x, 226), (x, 340)], INK, 6) + line([(x, 226), (x, 340)], "#d9dfe3", 3) for x in ()) + path("M134 226H122V360H134", None, INK, 5)
    p += rect(128, 318, 372, 26, lin("#aeb7bd", "#7f8a91"), INK, 2.6, 3) + path("M134 320V296Q134 286 146 286H486Q498 286 498 298V320Z", lin("#ffffff", "#dbe6ec"), INK, 2.6)
    p += path("M140 292C138 262 156 252 196 256C214 258 218 276 210 292Z", lin("#ffffff", "#cfdde5"), INK, 2.4)
    p += patient
    p += path("M222 292C230 236 268 226 318 232C380 238 440 252 486 262Q500 266 500 282V336Q440 346 380 338T232 336Q218 318 222 292Z", lin("#8ccbe8", "#3f8fbf"), INK, 2.8)
    p += path("M222 292C230 236 262 228 284 230C268 252 262 300 270 338L232 336Q218 318 222 292Z", lin("#ffffff", "#cfe3ee"), INK, 2.2) + curve([(330, 240), (322, 280), (336, 330)], "#2f7ba8", 1.8) + curve([(410, 252), (402, 290), (418, 336)], "#2f7ba8", 1.8)
    # drip
    p += line([(92, 120), (92, 404)], INK, 6) + line([(92, 120), (92, 404)], "#c5ccd1", 3) + path("M78 122Q92 112 106 122", None, INK, 4) + path("M66 408H118", None, INK, 5)
    p += path("M70 130H98V168Q98 178 84 178Q70 178 70 168Z", lin("#f4fbfe", "#a9d6e9"), INK, 2.2) + rect(73, 148, 22, 22, "#7cc4e4", None, opacity=.6) + curve([(84, 178), (84, 250), (120, 268), (160, 262)], "#7c98a5", 2)
    # heart monitor
    p += rect(536, 236, 74, 60, lin("#eef2f4", "#a9b3b9"), INK, 2.6, 5) + rect(543, 243, 60, 36, "#0c1a10", INK, 1.6, 2) + line([(545, 263), (560, 263), (564, 256), (569, 272), (575, 248), (580, 266), (584, 263), (601, 263)], "#5dff74", 1.8) \
        + circ(552, 288, 2.6, "#e33a2c", INK, .8) + circ(562, 288, 2.6, "#ffd24a", INK, .8) + rect(562, 296, 22, 100, "#9aa5ac", INK, 2.4) + rect(544, 394, 58, 10, "#7f8a91", INK, 2.4, 3)
    return p


def patient(mood="closed", look=(0, 0), beak="shut"):
    return at(282, 280, cast.penguin(True, mood, look, beak=beak), r=-80, s=1.2)


asset("menu/loading.png", 640, 480, bed(patient()), "loading screen: the penguin in hospital, right after the crash of the first game",
      layout={"bar": {"rect": [170, 428, 300, 14], "frame": "menu/loading-bar.png", "fill": "menu/loading-fill.png"}, "comment": slot(120, 348 + 96, 400, 34, "ui", 14, "#ffffff", "center", "top"),
              "start": [165, 430], "start_muted": [325, 430]})
asset("menu/loading-bar.png", 312, 26, path(rr(0, 0, 300, 14, 7), "#23303a", INK, 3), "progress bar", anchor=(6, 6))
asset("menu/loading-fill.png", 296, 10, path(rr(0, 0, 296, 10, 5), lin("#a9ec6f", "#4bb02c"), None) + path(rr(2, 1.4, 292, 3, 1.5), "#fff", None, opacity=.45), "cropped from the right", anchor=(0, 0), layout={"at": [2, 2]})
asset("menu/zzz.png", 40, 40, [text(0, 8, "Z", 22 - 4 * i, "head", "#ffffff", "middle", stroke=INK, sw=3.4) for i in range(3)], "floats up from the sleeping penguin at stage (250, 200)", anchor=(20, 20), scale=3)
