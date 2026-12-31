"""The logo: snowed-in block letters, as on the game's capsule picture."""
from artkit import *
from lettering import width, word

RED, GREEN, CYAN = ("#ee1410", "#8e0606", "#c40d0b"), ("#14cc0a", "#2a7d22", "#35a82a"), ("#08cfe8", "#077f96", "#1aa9c0")


def fan(x0, y0, w, h0, h1, rise, total):
    """Baseline climbs by `rise`, letters grow from h0 to h1 over the word."""
    def f(x, y):
        t = x / total
        k = (h0 + (h1 - h0) * t) / 700
        return x0 + w * (t * (.86 + .14 * t)), y0 - rise * t + y * k
    return f


def logo():
    learn, a = word("LEARN", fan(20, 160, 398, 92, 132, 14, width("LEARN", 10)), (17, -9), RED, track=10, seed=3)
    two, _ = word("2", fan(14, 282, 104, 112, 112, 0, width("2")), (15, -9), GREEN, seed=11)
    fly, _ = word("FLY", fan(140, 282, 272, 104, 116, 4, width("FLY", 14)), (15, -9), CYAN, track=14, seed=21)
    return learn + two + fly


asset("ui/title.png", 452, 298, logo(), "logo for the main menu, loading screen and pacifist ending", scale=3)
