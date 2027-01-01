"""Original music for the Learn to Fly 2 port.

Each flight style is one tune arranged at three energies. The game starts all
three together and crossfades them by speed, so they share tempo, length,
harmony and melody: 1 is easygoing, 2 is the full band, 3 is flat out.
"""

from synthkit import *

FLIGHT_LUFS = -16.0
CALM_LUFS = -17.0


def basic(tier):
    """Bouncy ukulele-and-tuba launch tune in C."""
    s = Song(f"basic{tier}", 144, "C | C | F | G | Am | F | Dm G | C | F | G | Em | Am | Dm | G | C | G")
    tune = """e5 g5 - c6 - b5 g5*2 | a5 g5 e5*2 - c5 d5 e5 | f5 a5 - c6 - a5 f5*2 | g5*3 d5 g5 a5 b5*2
        | c6 - c6 b5 a5*2 e5*2 | a5 - a5 g5 f5*2 c5*2 | d5 f5 a5 d6 b5 g5 a5 b5 | c6*3 g5 c6*2 -*2
        | a5*3 c6 f6*2 c6*2 | b5*3 d6 g6*2 d6*2 | e6 d6 b5 g5 e5*2 g5*2 | a5 b5 c6 d6 e6*4
        | f6*2 e6 d6 a5*2 d6*2 | b5*2 d6 b5 g5 a5 b5 d6 | c6*2 e6*2 g5*2 c6*2 | b5 c6 d6 b5 g5*4"""
    s.bass(tuba, "R - 5 - R - 5 b" if tier < 3 else "R R 5 5 R R 5 b", level=-4)
    s.comp(ukulele, "..x...x...x...xo" if tier == 1 else "..x.x.x...x.x.xo", 60, -8, -0.35, strum=0.02)
    if tier == 1:
        s.tune(glockenspiel, tune, 0, 0.2, 0.3)
        s.drum(woodblock, "x.....x...x.....", -15, 0.4)
        s.drum(shaker, "o.x.o.x.o.x.o.x.", -17, -0.4)
        s.drum(kick, "x.......x.......", -6)
        return s.mixdown(FLIGHT_LUFS)
    s.tune(whistle, tune, 0 if tier == 2 else -3, 0.1, 0.3)
    s.drum(kick, "X.......X......." if tier == 2 else "X...X...X...X...", -6)
    s.drum(snare, "....X.......X..." if tier == 2 else "o.oxX.ooo.oxX.oo", -8, 0.05)
    s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.3)
    if tier == 2:
        s.comp(accordion, "....x.......x...", 57, -10, 0.35, hold=0.35)
        s.drum(tambourine, "....x.......x...", -16, -0.5)
    else:
        s.tune(brass, tune, -1, -0.1, 0.25, transpose=-12)
        s.tune(brass, tune, -7, 0.35, 0.25, transpose=-12, harmony=3)
        s.arp(xylophone, (0, 1, 2, 3, 2, 1, 3, 2), 72, -13, -0.5)
        s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 8))
        s.drum(cowbell, "x...x...x...x...", -19, 0.5)
    return s.mixdown(FLIGHT_LUFS, 1.3)


def rock(tier):
    """Riffing power chords in E minor under a soaring lead."""
    chords = "Em | Em | C | D | Em | Em | C | B | G | D | Em | C | G | D | C | D"
    s = Song(f"rock{tier}", 150, chords, room=1.0)
    tune = """e5*2 g5 a5 b5*3 a5 | g5 a5 g5 e5 d5*2 e5*2 | c5 e5 g5 c6 b5*3 g5 | a5*2 f#5 d5 a5*4
        | e5*2 g5 a5 b5*3 a5 | b5 d6 b5 a5 g5*2 a5*2 | c6*2 b5 a5 g5*2 e5*2 | f#5*3 d#5 b4*2 -*2
        | d6*3 b5 g5*2 b5*2 | a5*3 f#5 d5*2 f#5*2 | g5 a5 b5 g5 e5*4 | e6*3 d6 c6*2 b5 a5
        | b5 d6 g6*2 d6*2 b5*2 | a5 d6 f#6*2 d6*2 a5*2 | g5*2 e5 g5 c6*2 e6*2 | d6*3 c6 b5 a5 f#5 d5"""

    def riff(pattern, level):
        with s.part(level):
            for bar in range(16):
                root = 40 + (s.chord_at(bar * 4)[1] - 40) % 12
                for slot, char in enumerate(pattern):
                    if char == ".":
                        continue
                    muted = char == "m"
                    notes = (root, root + 7) if muted else (root, root + 7, root + 12)
                    rests = len(pattern[slot + 1:]) - len(pattern[slot + 1:].lstrip("."))
                    length = 0.45 if muted else 0.5 * (1 + rests)
                    key = (notes, muted, length)
                    if key not in s.cache:
                        # Two slightly detuned takes, hard left and right.
                        s.cache[key] = [driven_guitar([n + d for n in notes], length * s.beat / SR, muted)
                                        for d in (0, 0.04)]
                    for side, x in zip((-0.75, 0.75), s.cache[key]):
                        s.put(x, bar * 4 + slot / 2, 1.0, side, 0.06)

    if tier == 1:
        riff("mm.mm.mm", -2)
        s.tune(clav, tune, -4, 0.2, 0.3, transpose=-12)
        s.bass(electric_bass, "R R . R R . R b", 28, -4)
        s.drum(kick, "X.......X.x.....", -6)
        s.drum(rim, "....x.......x...", -12, 0.2)
        s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.35)
        return s.mixdown(FLIGHT_LUFS, 1.2)
    s.bass(electric_bass, "R R R R R R 8 b", 28, -4)
    s.tune(lead_guitar, tune, 0, 0.0, 0.3)
    if tier == 2:
        riff("Cmm.Cmmm", -4)
        s.drum(kick, "X..x..x.X.x.....", -6)
        s.drum(snare, "....X.......X..o", -8)
        s.drum(open_hat, "x...x...x...x...", -16, 0.35)
    else:
        riff("CmCmCmCC", -4)
        s.tune(lead_guitar, tune, -7, 0.4, 0.3, harmony=3)
        s.comp(organ, "X.......X.......", 60, -13, -0.3)
        s.drum(kick, "X.x.X.x.X.x.X.x.", -6)
        s.drum(snare, "....X.......X...|....X..o....X.XX", -8)
        s.drum(ride, "x.x.x.x.x.x.x.x.", -16, 0.4)
        s.drum(crash, "X" + "." * 15, -12, -0.4, bars=(0, 4, 8, 12))
    return s.mixdown(FLIGHT_LUFS, 1.4)


def surf(tier):
    """Tremolo-picked beach chase in A minor with plenty of spring."""
    chords = "Am | Am | Dm | Am | F | G | Am | E | Dm | Am | Dm | Am | F | G | E | E"
    s = Song(f"surf{tier}", 160, chords, room=2.0)
    tune = """a4 c5 e5*2 a5*3 g5 | e5*2 g5 e5 c5*2 a4*2 | d5 f5 a5*2 d6*3 c6 | a5*2 c6 a5 e5*4
        | f5 a5 c6*2 f6*2 e6 c6 | d6*2 b5 g5 d5*2 g5*2 | a5 b5 c6 b5 a5*2 e5*2 | g#5*2 b5*2 e6*4
        | f5*3 a5 d6*2 a5*2 | e5*3 a5 c6*2 a5*2 | d6 c6 a5 f5 d5*2 f5*2 | e5 - a5 - c6 - e6*2
        | f6 e6 c6 a5 f5*4 | g5 b5 d6 g6 f6 d6 b5 g5 | e6*2 f6 e6 d6*2 b5*2 | g#5 b5 d6 b5 e5*4"""
    s.bass(electric_bass, "R . 5 . R . 5 b" if tier == 1 else "R R 5 5 R R 5 b", 33, -4)
    s.comp(banjo if tier == 1 else ukulele, "x..x..x.x..x..x.", 57, -10, -0.5, 0.35, hold=0.5, strum=0.015)
    if tier == 1:
        s.tune(nylon, tune, 0, 0.15, 0.45)
        s.drum(bongo, "x..xx.x.x..xx.xo", -12, 0.4)
        s.drum(shaker, "x.o.x.o.x.o.x.o.", -17, -0.3)
        s.drum(kick, "x.....x.x.......", -6)
        return s.mixdown(FLIGHT_LUFS)
    s.tune(surf_guitar, tune, 0, 0.1, 0.5)
    s.drum(kick, "X.....x.X......." if tier == 2 else "X...X...X...X...", -6)
    s.drum(snare, "....X..x....X...|....X..x....X.xx" if tier == 2 else "o.xoX.xoo.xoX.xx", -8, 0.0, 0.25)
    s.drum(ride, "x.x.x.x.x.x.x.x.", -16, 0.4)
    if tier == 3:
        s.tune(organ, tune, -8, -0.35, 0.3)
        s.tune(surf_guitar, tune, -6, -0.5, 0.5, transpose=-12)
        s.drum(low_tom, "x..x..x.x..x..x.", -12, -0.4)
        s.drum(high_tom, "............xxXX", -9, 0.4, bars=(7, 15))
        s.drum(crash, "X" + "." * 15, -12, 0.4, bars=(0, 8))
    return s.mixdown(FLIGHT_LUFS, 1.25)


def funk(tier):
    """Slap bass, clav and cheeky horns in E dorian."""
    chords = "Em7 | Em7 | Em7 | Em7 | A7 | A7 | Em7 | Em7 | Cmaj7 | B7 | Em7 | Em7"
    s = Song(f"funk{tier}", 108, chords, swing=0.05, swing_unit=0.5, room=0.9)
    tune = """e5*2 - g5 -*2 a5*2 b5*2 - a5 g5*2 e5*2 | -*4 d5 e5 - g5 e5*4 -*4
        | e5*2 - g5 -*2 a5*2 b5*2 - a5 g5*2 e5*2 | -*2 b5*2 d6*2 b5 a5 g5*2 a5 g5 e5*4
        | e5*2 - a5 -*2 c#6*2 e6*2 - c#6 a5*2 g5*2 | -*4 g5 a5 - c#6 a5*4 -*4
        | e5*2 - g5 -*2 a5*2 b5*2 - a5 g5*2 e5*2 | -*2 b5*2 d6*2 b5 a5 g5*2 a5 g5 e5*4
        | g5*2 b5*2 e6*3 d6 b5*2 g5*2 e5*4 | f#5*2 a5*2 d#6*3 c#6 b5*4 a5*2 f#5*2
        | e5*4 g5*2 a5*2 b5*4 d6*2 b5*2 | e5*2 -*2 e5*2 -*2 g5 a5 a#5 b5 d6*4"""
    s.drum(kick, "X..x..x...x..x..", -6)
    s.bass(slap_bass, "R . . 8 . R . 7 8 . R . 5 . 7 b", 28, -4)
    if tier == 1:
        s.comp(epiano, "x.....x....x....", 60, -9, -0.3, 0.3, hold=0.8)
        s.tune(vibraphone, tune, 0, 0.25, 0.3, step=0.25, bar=16)
        s.drum(rim, "....x.......x...", -12, 0.1)
        s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.35)
        return s.mixdown(FLIGHT_LUFS)
    s.comp(clav, "x.xx..x.x.xx..xo", 60, -9, -0.45, 0.12, hold=0.5)
    s.drum(snare, "....X..o.o..X..o", -8)
    s.drum(hat, "xoxoxoxoxoxoxoxo", -17, 0.35)
    s.tune(brass, tune, 0, 0.15, 0.2, step=0.25, bar=16)
    if tier == 2:
        s.comp(epiano, "x.....x....x....", 60, -9, 0.35, 0.3)
        s.drum(open_hat, "......x.......x.", -16, 0.35)
    else:
        s.tune(brass, tune, -7, -0.2, 0.2, step=0.25, bar=16, harmony=3)
        s.tune(brass, tune, -6, 0.4, 0.2, step=0.25, bar=16, transpose=-12)
        s.arp(square_lead, (0, 2, 3, 2, 4, 3, 2, 3), 64, -13, -0.6)
        s.comp(organ, "X...............", 60, -13, 0.5)
        s.drum(clap, "....X.......X...", -10, -0.2)
        s.drum(cowbell, "x...x...x.x.x...", -19, 0.5)
        s.drum(bongo, "..x..xx...x.xx.x", -12, -0.55)
        s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 4, 8))
    return s.mixdown(FLIGHT_LUFS, 1.35)


def techno(tier):
    """Four-on-the-floor arpeggios in A minor."""
    chords = "Am | Am | F | F | C | C | G | G | Am | Am | F | F | Dm | Dm | E | E"
    s = Song(f"techno{tier}", 132, chords, room=1.6)
    tune = """a5 - a5 e5 - a5 c6 b5 | a5 - e5 g5 - e5 a5*2 | f5 - f5 c5 - f5 a5 g5 | f5 - a5 c6 - a5 f5*2
        | e5 - e5 g5 - c6 e6 d6 | c6 - g5 e5 - g5 c6*2 | d6 - d6 b5 - g5 b5 d6 | g6 - d6 b5 - d6 g5*2
        | a5*2 c6*2 e6*3 d6 | c6*2 b5 a5 e5*4 | f5*2 a5*2 c6*3 a5 | g5*2 f5 e5 c5*4
        | d5*2 f5*2 a5*2 d6*2 | f6 e6 d6 a5 f5*4 | e5 g#5 b5 e6 g#5 b5 e6 g#6 | e6*2 - e6 - e6 g#5 b5"""
    s.arp(square_lead, (0, 1, 2, 3, 1, 2, 3, 4), 57, -13, -0.4, 0.3, hold=0.6)
    s.drum(hat, "..x...x...x...x." if tier == 1 else "oox.oox.oox.oox.", -17, 0.3)
    if tier == 1:
        s.bass(sub_bass, "R - . R - . R -", 33, -4)
        s.comp(strings, "X...............", 57, -11, 0.2, 0.4, spread=0.4)
        s.tune(glockenspiel, tune, 0, 0.25, 0.45)
        s.drum(kick, "x...x...x...x...", -6)
        return s.mixdown(FLIGHT_LUFS)
    s.drum(kick, "X...X...X...X...", -6)
    s.drum(clap, "....X.......X...", -10, 0.0, 0.2)
    s.drum(open_hat, "..x...x...x...x.", -16, 0.3)
    s.tune(square_lead, tune, 0 if tier == 2 else -4, 0.1, 0.35)
    if tier == 2:
        s.bass(sub_bass, ". R . R . R . R", 33, -4)
        s.comp(supersaw, "x..x..x...x.x...", 57, -10, 0.0, 0.3, hold=0.6, spread=0.6)
    else:
        s.bass(acid, ". R 8 R . R 8 7 . R 8 R . 5 8 b", 33, -4)
        s.bass(sub_bass, ". . R - . . R - . . R - . . R -", 33, -4)
        s.tune(supersaw, tune, -1, -0.1, 0.35)
        s.tune(supersaw, tune, -7, 0.35, 0.35, harmony=3)
        s.comp(supersaw, "..X...X...X...X.", 57, -10, 0.0, 0.3, hold=0.6, spread=0.7)
        s.drum(snare, "x.x.x.x.xxxxXXXX", -8, bars=(7, 15))
        s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 4, 8, 12))
    return s.mixdown(FLIGHT_LUFS, 1.35)


def hiphop(tier):
    """Head-nodding boom-bap in D minor with a pizzicato hook."""
    chords = "Dm9 | Gm7 | Bbmaj7 | A7 | Dm9 | Gm7 | Bbmaj7 | A7 | Bbmaj7 | C | Dm9 | A7"
    s = Song(f"hiphop{tier}", 92, chords, swing=0.08, swing_unit=0.5, room=0.8)
    tune = """d5 f5 a5*2 - g5 f5 e5 | g5*2 bb5 a5 g5 f5 d5*2 | f5 a5 bb5*2 d6*2 c6 a5 | c#6*2 a5 g5 e5*2 -*2
        | a5 d6 - d6 c6 a5 f5*2 | bb5 d6 - bb5 g5*4 | d5 f5 bb5 a5 f5*2 d5*2 | e5 g5 a5 c#6 a5*4
        | bb5*3 a5 f5*2 d5*2 | g5*3 e5 c5*2 e5*2 | f5 g5 a5 c6 d6*4 | c#6 - a5 - g5 e5 c#5 e5"""
    s.tune(pizzicato, tune, 0, 0.2, 0.25)
    s.bass(sub_bass, "R - - . . R . . R - . 5 . . b .", 33, -4)
    s.comp(epiano, "x.........x.....", 57, -9, -0.3, 0.25)
    s.drum(kick_808 if tier == 3 else kick, "X......x..x.....|X..x...x..x....." if tier < 3 else "X..x...x.xx..x..", -5)
    if tier == 1:
        s.drum(rim, "....x.......x...", -12, 0.1)
        s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.3)
        return s.mixdown(FLIGHT_LUFS)
    s.drum(snare, "....X.......X..o", -8)
    s.drum(clap, "....x.......x...", -10, 0.1)
    s.drum(hat, "x.xox.x.x.xox.xo" if tier == 2 else "x.xxx.x.xxxxx.xo", -17, 0.3)
    if tier == 2:
        s.tune(clarinet, tune, -3, -0.2, 0.3, transpose=-12)
    else:
        s.tune(brass, tune, -1, -0.1, 0.25, transpose=-12)
        s.tune(square_lead, tune, -9, 0.4, 0.3)
        s.comp(strings, "X.......X.......", 60, -11, 0.0, 0.35, spread=0.6)
        s.arp(glockenspiel, (3, None, 2, None, 1, None, 2, 0), 72, -13, -0.5)
        s.drum(open_hat, "......x.......x.", -16, 0.3)
        s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 4, 8))
    return s.mixdown(FLIGHT_LUFS, 1.3)


def smooth(tier):
    """Lounge jazz in E flat: gliding in a bow tie."""
    chords = "Ebmaj7 | Cm7 | Fm7 | Bb7 | Gm7 | C7 | Fm7 | Bb7 | Abmaj7 | G7 | Cm7 | Fm7 Bb7"
    s = Song(f"smooth{tier}", 96, chords, swing=0.1, room=1.6)
    tune = """g5*3 bb5 g5*2 eb5*2 | d5 eb5 g5*4 -*2 | ab5*3 g5 f5*2 c5*2 | d5*2 f5*2 ab5*3 g5
        | bb5*3 a5 bb5*2 d6*2 | c6 bb5 g5*2 e5*4 | f5 g5 ab5 c6 eb6*3 c6 | d6*2 bb5 ab5 f5*4
        | c6*3 bb5 ab5*2 g5*2 | b5*3 g5 f5*2 d5*2 | eb5 g5 c6*2 bb5*4 | ab5*2 g5 f5 d5 f5 ab5*2"""
    s.comp(epiano, "x.....x........." if tier < 3 else "x.....x...x...x.", 58, -9, -0.3, 0.3)
    s.drum(ride, "x...x.x.x...x.x.", -16, 0.4)
    s.bass(upright, "R - 5 - 6 - 5 b" if tier == 1 else "R - 3 - 5 - 6 b", 31, -4)
    if tier == 1:
        s.tune(vibraphone, tune, 0, 0.2, 0.35, transpose=-12)
        s.drum(brush, "....x.......x...", -13, -0.2)
        return s.mixdown(FLIGHT_LUFS)
    s.tune(sax, tune, 0, 0.1, 0.35, transpose=-12)
    s.drum(kick, "x.....x...x.....", -6)
    s.drum(rim if tier == 2 else snare, "....x.......x..o", -12, 0.1)
    s.drum(hat, "....x.......x...", -17, 0.3)
    if tier == 2:
        s.drum(brush, "x.x.x.x.x.x.x.x.", -13, -0.3)
    else:
        s.tune(brass, tune, -7, -0.35, 0.3, transpose=-12, harmony=3)
        s.tune(vibraphone, tune, -11, 0.45, 0.35)
        s.arp(vibraphone, (0, 2, 3, 5, 4, 3, 2, 1), 63, -13, -0.5, steps=8)
        s.comp(strings, "X...............", 58, -11, 0.0, 0.4, spread=0.6)
        s.drum(shaker, "xoxoxoxoxoxoxoxo", -17, -0.4)
        s.drum(bongo, "..x..x....x.xx..", -12, -0.5)
    return s.mixdown(FLIGHT_LUFS, 1.2)


def old(tier):
    """Silent-film rag in F, played through a gramophone horn."""
    chords = """F | F | C7 | C7 | C7 | C7 | F | F | F | F7 | Bb | Bdim7 | F | G7 | C7 | F
        | Bb | Bb | F | D7 | G7 | G7 | C7 | C7"""
    s = Song(f"old{tier}", 192, chords, swing=0.04, room=0.7)
    tune = """a5 c6 - a5 c6*2 a5*2 | g#5 a5 - f5 c5*2 -*2 | bb5 d6 - bb5 d6*2 bb5*2 | a5 bb5 - g5 e5*2 -*2
        | c6 bb5 g5 e5 c5*2 e5*2 | g5 bb5 d6 c6 bb5*2 g5*2 | a5*2 g#5 a5 c6*2 a5 f5 | f5*2 - c5 f5*2 -*2
        | a5 c6 - a5 c6*2 f6*2 | eb6*2 c6 a5 f5*2 a5*2 | d6*2 bb5*2 f5*2 bb5*2 | d6*2 b5*2 ab5*2 b5*2
        | c6 a5 - f5 a5*2 c6*2 | b5 d6 - b5 g5*2 b5*2 | bb5 a5 g5 f5 e5 g5 bb5 d6 | c6*2 a5*2 f5*2 -*2
        | d6*3 c6 bb5*2 f5*2 | g5 f5 d5 f5 bb5*4 | c6*3 a5 f5*2 a5*2 | f#5 a5 c6 d6 c6*2 a5*2
        | b5*3 g5 d5*2 g5*2 | b5 a5 g5 f5 d5*4 | e5 g5 bb5 g5 c6*2 bb5*2 | a5 g5 e5 d5 c5*2 e5 g5"""
    s.tune(piano, tune, 0, 0.1, 0.15)
    s.tune(piano, tune, -5, 0.1, 0.15, transpose=-12)
    s.comp(piano, "....x.......x...", 57, -7, -0.2, 0.15, hold=0.35)
    s.bass(piano if tier == 1 else tuba, "R - . . 5 - . .", 29, -4)
    if tier > 1:
        s.comp(banjo, "x...x.x.x...x.x." if tier == 2 else "x.x.x.x.x.x.x.x.", 60, -10, -0.4, 0.1, hold=0.4)
        s.tune(clarinet, tune, -3, 0.4, 0.2)
        s.drum(woodblock, "x...x.x.x...x.x.", -15, 0.4)
        s.drum(snare, "....x.......x...", -8)
        s.drum(kick, "x.......x.......", -6)
    if tier == 3:
        s.tune(brass, tune, -4, -0.25, 0.2, transpose=-12)
        s.tune(kazoo, tune, -7, -0.5, 0.2, harmony=3)
        s.arp(xylophone, (0, 2, 1, 3, 2, 4, 3, 1), 72, -13, 0.5, steps=8)
        s.drum(snare, "o.xoo.xoo.xoo.xx", -8, 0.1)
        s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 8, 16))
    # Shellac surface noise, periodic like everything else in the loop.
    hiss = shaped_noise(s.n / SR, lambda t, f: band(f, 3500, 1.0), s.rng, loop=True)
    with s.part(-30):
        s.put(hiss, 0, send=0, human=0)
    with s.part(-24):
        for _ in range(90):
            tick = fade(s.rng.normal(size=60) * np.exp(-np.arange(60) / 9), 0.0002, 0.0005)
            s.put(tick, s.rng.uniform(0, 96), s.rng.uniform(0.3, 1), s.rng.uniform(-0.3, 0.3), 0, 0)
    return s.mixdown(FLIGHT_LUFS, 1.3, low_cut=110, high_cut=5500)


FLIGHT = {f.__name__: f for f in (basic, rock, surf, funk, techno, hiphop, smooth, old)}


def basic_theme1():
    """Main menu: a proud but slightly wobbly march for a flightless bird, in D."""
    s = Song("basic_theme1", 126, "D | A/C# | Bm | G | D | G | Em | A | D | A/C# | Bm | F#m | G | D/F# | Em A | D")
    tune = """d5*2 f#5 a5 d6*3 c#6 | a5*3 e5 a5*2 c#6*2 | b5*2 c#6 d6 f#6*3 d6 | b5*3 a5 g5*2 b5*2
        | a5*2 f#5 a5 d6*2 a5*2 | g5 a5 b5*2 d6*2 b5*2 | e5 g5 b5*2 e6*2 d6 b5 | c#6*3 b5 a5*4
        | d6*2 a5 d6 f#6*3 e6 | c#6*3 a5 e6*2 c#6*2 | d6*2 b5 d6 f#6*2 b6*2 | a6*3 f#6 c#6*4
        | b5*2 d6 g6 f#6*2 d6*2 | a5*2 d6 f#6 e6*2 d6*2 | e6*2 g6 e6 c#6*2 e6 c#6 | d6*4 a5*2 -*2"""
    s.tune(whistle, tune, 0, 0.15, 0.35)
    s.tune(brass, tune, -1, -0.1, 0.3, transpose=-12)
    s.tune(brass, tune, -7, 0.35, 0.3, transpose=-12, harmony=3)
    s.comp(strings, "X...............", 57, -11, 0.0, 0.4, spread=0.6)
    s.comp(ukulele, "..x...x...x.x.x.", 62, -8, -0.45, strum=0.02)
    s.arp(glockenspiel, (0, None, 1, None, 2, None, 3, None), 74, -13, 0.5, bars=range(8, 16))
    s.bass(tuba, "R - 5 - R - 5 b", 28, -4)
    s.drum(kick, "X.......X.x.....", -6)
    s.drum(snare, "....x..ox...x.xx", -8, 0.1, 0.15)
    s.drum(tambourine, "..x...x...x...x.", -16, 0.4)
    s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 8))
    return s.mixdown(CALM_LUFS, 1.25)


def basic_theme2():
    """Shop: unhurried bossa in C for browsing sleds."""
    chords = "Cmaj7 | Cmaj7 | Dm7 | G7 | Em7 | A7 | Dm7 | G7 | Fmaj7 | Fm6 | Em7 | A7 | Dm7 | G7 | Cmaj7 | G7"
    s = Song("basic_theme2", 104, chords, room=1.7)
    tune = """-*2 e5 g5 b5*3 a5 | g5*2 e5*2 d5 e5*3 | -*2 f5 a5 c6*3 b5 | a5*2 f5*2 d5*4
        | -*2 g5 b5 d6*3 b5 | c#6*2 a5*2 g5*2 e5*2 | f5*3 e5 f5*2 a5*2 | g5*6 -*2
        | a5*3 g5 a5*2 c6*2 | ab5*3 g5 f5*2 d5*2 | g5*3 f#5 g5*2 b5*2 | a5*2 g5 e5 c#5*4
        | d5 e5 f5 a5 c6*2 a5*2 | b5*3 a5 f5*2 d5*2 | e5*2 g5*2 c6*4 | -*8"""
    s.tune(vibraphone, tune, 0, 0.2, 0.35)
    s.tune(whistle, tune, -5, 0.0, 0.4)
    s.comp(nylon, "x..x..x...x..x..", 55, -7, -0.35, 0.25, hold=0.8, strum=0.012)
    s.comp(epiano, "x...............", 60, -9, 0.4, 0.35)
    s.bass(upright, "R - - 5 5 - - R", 31, -4)
    s.drum(shaker, "xoxoxoxoxoxoxoxo", -17, 0.4)
    s.drum(rim, "x..x..x...x..x..", -12, 0.2)
    s.drum(kick, "x.....x.x.....x.", -6)
    s.drum(triangle, "..o.x.....o.x...", -18, -0.5)
    return s.mixdown(CALM_LUFS)


def bonus_shop():
    """Bonus shop: tiptoeing pizzicato and music box in G minor."""
    chords = "Gm | Cm | Gm | D7 | Gm | Cm | F | Bb | Eb | Bb | Cm | Gm | Ab | D7 | Gm | D7"
    s = Song("bonus_shop", 112, chords, swing=0.12, room=1.8)
    tune = """g4 - bb4 - d5 - bb4 - | c5 - eb5 - g5*2 eb5 c5 | d5 - g5 - f#5 g5 d5*2 | c5 - a4 - f#4*2 -*2
        | g4 bb4 d5 g5 - f5 d5*2 | eb5 g5 c6*2 - bb5 g5*2 | a5 - f5 - c5 d5 eb5 c5 | d5*2 f5*2 bb5*2 -*2
        | g5*2 bb5 g5 eb5*2 bb4*2 | f5*2 d5 f5 bb5*4 | eb5 d5 c5 eb5 g5*2 c5*2 | d5 c#5 d5 g5 bb5*4
        | ab5*2 c6 ab5 eb5*2 ab5*2 | f#5 a5 c6 a5 f#5*2 d5*2 | g5 - d5 - bb4 - g4 - | a4 c5 d5 f#5 a5*2 -*2"""
    s.tune(pizzicato, tune, 0, -0.15, 0.3)
    s.tune(clarinet, tune, -5, 0.2, 0.3)
    s.tune(glockenspiel, tune, -11, 0.45, 0.45, transpose=12)
    s.comp(marimba, "....x..x....x...", 58, -9, -0.45, 0.25)
    s.bass(upright, "R . . 5 R . 5 b", 31, -4)
    s.drum(woodblock, "x.....x...x...x.", -15, 0.45)
    s.drum(brush, "....x.......x...", -13, -0.2)
    s.drum(triangle, "............o...", -18, 0.5)
    s.drum(kick, "x.......x.......", -6)
    return s.mixdown(CALM_LUFS)


def victory1():
    """Meagre day: a sympathetic little shrug that still ends on a smile."""
    s = Song("victory1", 100, "F | Dm | Bbmaj7 | C7 | F Bb | F", swing=0.1, loop=False, tail=2.0)
    s.tune(clarinet, """a4*2 c5 a4 f4*4 | a4*2 g4 f4 d4*4 | d5*2 c5 bb4 a4*2 g4*2 | bb4*2 a4 g4 e4*4
        | f4 a4 c5*2 d5*2 bb4*2 | a4*2 c5*2 f5*4""", 0, 0.1, 0.3)
    s.comp(ukulele, "x..x..x.x..x..x.", 60, -8, -0.35, strum=0.02, bars=range(5))
    s.comp(ukulele, "x...x...x.......", 60, -8, -0.35, strum=0.03, bars=(5,))
    s.bass(tuba, "R - - . 5 - - .", 29, -4)
    s.drum(brush, "....x.......x...", -13, -0.2, bars=range(5))
    s.drum(triangle, "........x.......", -18, 0.4, bars=(5,))
    return s.mixdown(CALM_LUFS)


def victory2():
    """Decent day: strolling home pleased."""
    s = Song("victory2", 132, "G | C | G/B | D7 | Em | C | Am D7 | G", loop=False, tail=2.2)
    tune = """d5 g5 b5*2 a5 g5 b5*2 | c6*2 b5 a5 g5*2 e5*2 | d5 g5 b5 d6*2 b5 g5*2 | a5*3 f#5 d5*2 f#5*2
        | g5*2 b5*2 e6*2 d6 b5 | c6 b5 a5 g5 e5*2 g5*2 | a5 c6 e6 c6 d6*2 f#6*2 | g6*2 d6*2 g5*4"""
    s.tune(whistle, tune, 0, 0.1, 0.3)
    s.tune(accordion, tune, -5, -0.3, 0.25, transpose=-12)
    s.comp(ukulele, "..x...x...x.x.x.", 60, -8, -0.4, strum=0.02, bars=range(7))
    s.comp(ukulele, "x...x...X.......", 60, -8, -0.4, strum=0.02, bars=(7,))
    s.bass(tuba, "R - 5 - R - 5 b", 29, -4, bars=range(7))
    s.bass(tuba, "R - 5 - R - - -", 29, -4, bars=(7,))
    s.drum(kick, "X.......X.......", -6)
    s.drum(snare, "....x..o....x.oo", -8, bars=range(7))
    s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.3, bars=range(7))
    s.drum(crash, "........X.......", -12, 0.3, bars=(7,))
    return s.mixdown(CALM_LUFS, 1.2)


def victory3():
    """Huge day: full ticker-tape fanfare."""
    s = Song("victory3", 138, "Bb | Bb | Eb | F | Gm | Eb | Bb/D Eb | F | Bb Eb | Bb", loop=False, tail=2.5, room=1.8)
    tune = """bb4 bb4 bb4 d5 f5*2 bb5*2 | d6*3 c6 bb5*2 f5*2 | g5*2 bb5 eb6*3 d6 bb5 | c6*3 a5 f5*2 a5*2
        | bb5*2 d6 g6*3 f6 d6 | eb6*2 d6 c6 bb5*2 g5*2 | f5 bb5 d6 f6 g6 f6 eb6 d6 | c6*2 f6*2 c6*2 a5*2
        | bb5*2 d6 f6 eb6*2 g6*2 | f6*2 d6*2 bb6*4"""
    s.tune(brass, tune, 0, -0.1, 0.35, transpose=-12)
    s.tune(brass, tune, -7, 0.3, 0.35, transpose=-12, harmony=3)
    s.tune(whistle, tune, -5, 0.1, 0.35)
    s.tune(glockenspiel, tune, -11, 0.5, 0.4)
    s.comp(strings, "X.......X.......", 58, -11, 0.0, 0.4, spread=0.6)
    s.bass(tuba, "R R 5 R R R 5 b", 29, -4, bars=range(9))
    s.bass(tuba, "R - 5 - R - - -", 29, -4, bars=(9,))
    s.drum(kick, "X...X...X...X...", -6, bars=range(9))
    s.drum(snare, "x.xxX.xxx.xxX.xx", -8, 0.1, bars=range(9))
    s.drum(snare, "X...X...XXXXXXXX", -8, 0.1, bars=(9,))
    s.drum(tambourine, "x.x.x.x.x.x.x.x.", -16, 0.4, bars=range(9))
    s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 4, 8))
    s.drum(crash, "X.......X.......", -12, -0.3, bars=(9,))
    return s.mixdown(CALM_LUFS, 1.4)


def ending1():
    """Classic outro: slow-motion finale, building from strings to the whole band."""
    chords = "D | A/C# | Bm | G | D | A/C# | Bm | G A | D | F#m | G A | D"
    s = Song("ending1", 112, chords, loop=False, tail=1.8, room=2.4)
    tune = """d5*4 f#5*2 a5*2 | e6*4 c#6*4 | d6*4 b5*2 f#5*2 | g5*4 b5*4 | d6*3 e6 f#6*2 d6*2 | e6*3 c#6 a5*4
        | b5*2 d6*2 f#6*2 b6*2 | g6*2 d6*2 e6*2 c#6*2 | f#6*3 e6 d6*2 a5*2 | c#6*3 d6 f#6*4
        | g6*2 f#6 d6 e6*2 c#6*2 | d6*8"""
    s.tune(strings, tune, 0, 0.0, 0.45, legato=1.0)
    s.tune(brass, "|".join(tune.split("|")[4:]), -2, -0.15, 0.4, start=4, transpose=-12)
    s.tune(brass, "|".join(tune.split("|")[4:]), -7, 0.3, 0.4, start=4, transpose=-12, harmony=3)
    s.tune(whistle, "|".join(tune.split("|")[8:]), -5, 0.2, 0.4, start=8)
    s.comp(strings, "X...............", 57, -11, 0.0, 0.45, hold=1.0, spread=0.7)
    s.arp(piano, (0, 1, 2, 3, 4, 3, 2, 1), 62, -9, -0.3, 0.4, steps=8, bars=range(11))
    s.bass(sub_bass, "R - - - - - - -", 33, -4, bars=range(4))
    s.bass(electric_bass, "R - R R - R 5 R", 28, -4, bars=range(4, 11))
    s.bass(electric_bass, "R - - - - - - -", 28, -4, bars=(11,))
    s.drum(kick, "X.......X.x.....", -6, bars=range(4, 11))
    s.drum(snare, "....X.......X..o", -8, 0.0, 0.3, bars=range(4, 11))
    s.drum(snare, "x.x.x.x.xxxxXXXX", -8, 0.0, 0.3, bars=(3,))
    s.drum(ride, "x.x.x.x.x.x.x.x.", -16, 0.4, bars=range(4, 11))
    s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(4, 8, 11))
    return s.mixdown(CALM_LUFS, 1.3)


TRACKS = {f.__name__: f for f in (basic_theme1, basic_theme2, bonus_shop, victory1, victory2, victory3, ending1)}


def track(name):
    if name in TRACKS:
        return TRACKS[name]()
    return FLIGHT[name[:-1]](int(name[-1]))
