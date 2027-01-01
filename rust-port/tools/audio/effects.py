"""Synthesized sound effects for the Learn to Fly 2 port.

`EFFECTS` maps each cue to (recipe, loudness of its strongest 100 ms in dB,
peak ceiling in dBFS). Ceilings leave headroom because the cutscene scripts
raise SFX_MULT to 1.7 and, for the dropped books, 2.5.
"""

from synthkit import *

TAU = 2 * np.pi


# ---- building blocks

def env(n, *points):
    """Piecewise-linear envelope through (seconds, value) points."""
    return np.interp(seconds(n), *zip(*points))


def noise(rng, dur, centre, width, t60=None, window=1024):
    """Band of noise; `centre` may be a function of time."""
    at = centre if callable(centre) else lambda t: centre
    x = shaped_noise(dur, lambda t, f: band(f, at(t), width), rng, window=window)
    return x * decay(x.size, t60) if t60 else x


def thump(f0, f1, dur, grit=0.0):
    x = sweep(f0, f1, dur, 9) * decay(samples(dur), dur)
    return np.tanh((1 + grit) * x)


def scatter(rng, dur, count, grain, late=2.0):
    """Debris: `grain(rng)` thrown at random times, thinning out towards the end."""
    parts = [(dur * rng.uniform() ** late, rng.uniform(0.25, 1), grain(rng)) for _ in range(count)]
    return mix(*parts, (dur, 0, np.zeros(1)))


def shard(low, high):
    """A ringing splinter of glass or ice."""
    def grain(rng):
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        n = samples(0.25)
        return fade(modes(f, n, [(1, 1, 0.2), (1.52, 0.6, 0.14), (2.31, 0.4, 0.08)]), 0.0005, 0.02)
    return grain


def chunk(low, high, t60=0.09):
    """A tumbling lump of wood, rock or packed snow."""
    def grain(rng):
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        n = samples(0.15)
        body = np.sin(TAU * f * seconds(n)) * decay(n, t60)
        return fade(body + 0.5 * butter(rng.normal(size=n), "bandpass", (f, f * 6), 1) * decay(n, t60 * 0.6), 0.0008, 0.02)
    return grain


def whoosh(rng, dur, low, high, peak=0.6, width=0.6):
    """Something rushing past, brightest and loudest at `peak` of its length."""
    n = samples(dur)
    rise = lambda t: np.exp(-((t / dur - peak) / 0.28) ** 2)
    x = noise(rng, dur, lambda t: low * (high / low) ** rise(t), width)
    return fade(x * np.exp(-((seconds(n) / dur - peak) / 0.22) ** 2), 0.02, 0.04)


def boom(rng, dur, low=45, crackle=1.0, room_size=1.2):
    """Explosion: crack, falling roar, sub thump and debris."""
    roar = shaped_noise(dur, lambda t, f: 1 / (1 + (f / (180 + 5200 * np.exp(-9 * t / dur))) ** 2), rng)
    crack = noise(rng, 0.12, 2600, 1.2, 0.08, 256)
    x = mix((0, 1.4, crack), (0, 2.6, roar * decay(roar.size, dur * 0.9)), (0.005, 1.1, thump(low * 4, low, dur * 0.7, 1)),
            (0.08, 0.25 * crackle, scatter(rng, dur * 0.6, int(30 * dur), chunk(200, 1200))))
    return room(np.tanh(1.5 * x), rng, room_size, 0.35)


def servo(f0, f1, dur, amount=0.3):
    n = samples(dur)
    f = np.linspace(f0, f1, n)
    return amount * harmonics(f, n, lambda k: 1 / k, 12) * adsr(n, 0.01, 0.02)


def key_press(rng, weight=1.0):
    down = mix((0, 0.8, noise(rng, 0.03, 3200 * rng.uniform(0.85, 1.15), 0.7, 0.02, 128)),
               (0.001, 0.5 * weight, thump(260 * rng.uniform(0.9, 1.1), 170, 0.05)),
               (0.045 + 0.02 * rng.uniform(), 0.35, noise(rng, 0.02, 4500, 0.6, 0.015, 128)))
    return fade(down, 0.0005, 0.005)


def typing(rng, dur, rate=11.0):
    """Two-flipper keyboard bashing in uneven bursts."""
    at, parts = 0.0, []
    while at < dur - 0.12:
        parts.append((at, rng.uniform(0.6, 1), key_press(rng, rng.uniform(0.6, 1.2))))
        at += rng.exponential(0.5 / rate) + 0.5 / rate + (0.14 if rng.uniform() < 0.12 else 0)
    return room(mix(*parts), rng, 0.25, 0.2)


def honk(dur, f0, f1, rng, rough=0.4, tract=1.3):
    """Penguin voice: a rough, nasal squawk sliding from f0 to f1 Hz."""
    n = samples(dur)
    t = seconds(n)
    f = np.interp(t, (0, dur * 0.25, dur), (f0 * 0.85, f0, f1)) * (1 + 0.015 * np.sin(TAU * 31 * t))
    amp = lambda k: k ** -0.4 * (band(k * f, 900 * tract, 0.35) + 0.8 * band(k * f, 1900 * tract, 0.3) + 0.08)
    voice = harmonics(f, n, amp, 40) * (1 - rough * (0.5 + 0.5 * np.sin(TAU * 38 * t)))
    return np.tanh(2 * voice / np.abs(voice).max()) * adsr(n, 0.02, dur * 0.35)


# ---- interface

def beep1(rng):
    n = samples(0.07)
    return modes(1180, n, [(1, 1, 0.07), (2, 0.2, 0.04)]) * adsr(n, 0.002, 0.02)


def beep2(rng):
    return mix((0, 0.8, marimba(84, 0.1)[:samples(0.09)] * adsr(samples(0.09), 0.001, 0.04)), (0.06, 1, marimba(91, 0.2)))


def pop1(rng):
    n = samples(0.11)
    t = seconds(n)
    bubble = np.sin(TAU * np.cumsum(380 + 1500 * (t / 0.11) ** 1.5) / SR) * np.sin(np.pi * np.sqrt(t / 0.11))
    return mix((0, 1, bubble), (0.10, 0.35, glockenspiel(91, 0.4)), (0.17, 0.3, glockenspiel(96, 0.4)))


def cash(rng):
    """Drawer clack, then the bell and a few coins."""
    bell = modes(2093, samples(0.8), [(1, 1, 0.8), (1.5, 0.6, 0.6), (2.76, 0.4, 0.3), (0.5, 0.2, 0.3)])
    coins = scatter(rng, 0.35, 9, shard(3200, 6500), 1.2)
    return mix((0, 0.7, key_press(rng, 1.5)), (0.045, 0.6, key_press(rng, 1.2)), (0.10, 0.55, bell),
               (0.16, 0.35, bell), (0.16, 0.3, coins))


def equip(rng):
    """Two ratchet ticks and a buckle snapping shut."""
    clunk = mix((0, 1, thump(330, 140, 0.12)), (0, 0.6, noise(rng, 0.05, 2400, 0.7, 0.04, 128)),
                (0.002, 0.3, modes(1450, samples(0.2), [(1, 1, 0.15), (1.63, 0.6, 0.1)])))
    return mix((0, 0.4, key_press(rng)), (0.055, 0.5, key_press(rng)), (0.12, 1, clunk))


def Click(rng):
    return mix((0, 1, fade(noise(rng, 0.02, 2800, 0.5, 0.012, 128), 0.0005, 0.004)),
               (0.075, 0.7, fade(noise(rng, 0.02, 3600, 0.5, 0.01, 128), 0.0005, 0.004)), (0, 0.4, thump(420, 260, 0.03)))


def Keyboard_Enter(rng):
    return room(mix((0, 1, key_press(rng, 2.2)), (0.004, 0.9, thump(210, 110, 0.09)), (0.1, 0.4, key_press(rng, 1.0))), rng, 0.25, 0.2)


# ---- flight

def slide_light_LOOP(rng):
    """Sled runners on firm snow. Seamless loop."""
    dur = 3.0
    hiss = shaped_noise(dur, lambda t, f: band(f, 2600 * (1 + 0.12 * np.sin(TAU * t / 1.5)), 0.9)
                        + 0.5 * band(f, 420, 0.7), rng, loop=True)
    n = hiss.size
    t = seconds(n)
    grain = 1 + 0.18 * np.sin(TAU * 7 * t / dur) + 0.12 * np.sin(TAU * 19 * t / dur + 1)
    crunch = np.zeros(n)
    for at in rng.uniform(0, n, 150).astype(int):
        bit = chunk(500, 1800, 0.03)(rng)
        np.add.at(crunch, (at + np.arange(bit.size)) % n, 0.12 * rng.uniform(0.2, 1) * bit)
    return hiss * grain + crunch


def splash(rng):
    slap = mix((0, 1, thump(190, 60, 0.25)), (0, 1.6, noise(rng, 0.9, lambda t: 900 + 3200 * np.exp(-6 * t), 1.0, 0.55, 512)))
    spray = noise(rng, 1.3, 4200, 0.7) * env(samples(1.3), (0, 0), (0.12, 1), (0.4, 0.45), (1.3, 0))

    def droplet(r):
        n = samples(0.07)
        f = r.uniform(500, 1500)
        return np.sin(TAU * np.cumsum(f * (1 + 6 * seconds(n))) / SR) * decay(n, 0.05) * adsr(n, 0.003, 0.02)

    return mix((0, 1, slap), (0.03, 0.55, spray), (0.3, 0.22, scatter(rng, 0.9, 26, droplet, 1.3)))


def boost_rocket_LOOP(rng):
    """Rocket motor. Seamless loop."""
    dur = 2.0
    roar = shaped_noise(dur, lambda t, f: 1 / (1 + (f / 420) ** 1.6) + 0.12 * band(f, 2600, 0.9), rng, loop=True)
    t = seconds(roar.size)
    flutter = 1 + 0.2 * np.sin(TAU * 23 * t) + 0.12 * np.sin(TAU * 41.5 * t)
    return np.tanh(2.5 * (roar * flutter + 0.05 * np.sin(TAU * 55 * t)))


def boost_propeller_LOOP(rng):
    """Rubber-band propeller chattering along. Seamless loop."""
    dur, chops = 2.0, 34
    n = samples(dur)
    t = seconds(n)
    motor = harmonics(np.full(n, 102.0), n, lambda k: 1 / k * lowpass_gain(102 * k, 900), 30)
    air = shaped_noise(dur, lambda t, f: band(f, 700, 0.8), rng, loop=True)
    return (0.35 * motor + air) * (0.35 + 0.65 * (0.5 + 0.5 * np.sin(TAU * chops * t)) ** 2)


def boom1(rng):
    return boom(rng, 1.3, 62)


def boom2(rng):
    return boom(rng, 1.9, 50, 1.3, 1.6)


def boom3(rng):
    """Nuke: flash crack, then a long rolling rumble."""
    rumble = shaped_noise(4.5, lambda t, f: 1 / (1 + (f / 130) ** 2), rng) * env(samples(4.5), (0, 0), (0.35, 1), (1.6, 0.7), (4.5, 0))
    return mix((0, 1, boom(rng, 3.0, 36, 1.0, 2.5)), (0.25, 2.2, rumble))


def crash_snow(rng):
    puff = noise(rng, 0.5, lambda t: 500 + 2200 * np.exp(-10 * t), 1.0, 0.35, 512)
    return mix((0, 1, thump(170, 60, 0.28)), (0, 1.6, puff), (0.04, 0.3, scatter(rng, 0.5, 34, chunk(180, 700))))


def crash_ice(rng):
    crack = mix((0, 1.4, noise(rng, 0.25, 3000, 1.0, 0.12, 256)), (0, 1, thump(240, 55, 0.4, 1)))
    return room(mix((0, 1, crack), (0.05, 0.3, scatter(rng, 0.9, 40, shard(1400, 5200))),
                    (0.08, 0.6, scatter(rng, 1.0, 22, chunk(120, 700)))), rng, 0.7, 0.25)


def crash_wall(rng):
    """The Wall coming down: impact, groaning masonry, long rubble slide."""
    slide = shaped_noise(2.6, lambda t, f: 1 / (1 + (f / 500) ** 2), rng) * env(samples(2.6), (0, 0), (0.25, 1), (1.2, 0.6), (2.6, 0))
    return room(mix((0, 1, boom(rng, 1.4, 48)), (0.15, 1.4, slide), (0.2, 0.7, scatter(rng, 2.2, 70, chunk(90, 900, 0.14), 1.4))), rng, 1.2, 0.2)


# ---- menu, logo and secrets

def LBG_drums(rng):
    """Logo sting: tom roll that gathers itself and lands on beat."""
    beat = 60 / 132
    parts = []
    for i in range(24):
        at = i * beat / 4
        voice = (low_tom, tom, high_tom)[(i // 4) % 3] if i < 16 else (high_tom, tom, low_tom)[(i // 2) % 3]
        parts.append((at, 0.35 + 0.65 * i / 24 if i % 4 else 0.9, voice(rng)))
    end = 6 * beat
    parts += [(end, 1.3, kick(rng)), (end, 0.9, low_tom(rng)), (end, 0.8, snare(rng)), (end, 0.6, crash(rng, 2.2)),
              (end + beat * 0.75, 0.8, kick(rng)), (end + beat, 1.1, kick(rng)), (end + beat, 0.7, snare(rng)), (end + beat, 0.5, crash(rng, 2.2))]
    return room(mix(*parts), rng, 1.0, 0.3)


def title_crash(rng):
    """The title slams down and wobbles."""
    n = samples(0.9)
    t = seconds(n)
    wobble = np.sin(TAU * np.cumsum(150 + 45 * np.sin(TAU * 9 * t) * np.exp(-3 * t)) / SR) * decay(n, 0.8)
    return room(mix((0, 1.2, thump(200, 50, 0.4, 1)), (0, 1.2, noise(rng, 0.2, 1800, 1.1, 0.12, 256)), (0.01, 0.45, wobble),
                    (0.06, 0.4, scatter(rng, 0.5, 14, chunk(200, 900)))), rng, 0.7, 0.25)


def planetCrusherDeep(rng):
    """The core gives way: a sub drone that swells and buckles."""
    dur = 5.0
    n = samples(dur)
    drone = harmonics(np.interp(seconds(n), (0, dur), (52, 30)), n, lambda k: 1 / k ** 1.2, 14)
    rumble = shaped_noise(dur, lambda t, f: 1 / (1 + (f / 160) ** 2), rng)
    x = (0.6 * drone + 1.8 * rumble) * env(n, (0, 0), (0.5, 0.9), (2.6, 1), (dur, 0))
    return room(mix((0, 1, np.tanh(1.6 * x)), (0.2, 0.5, scatter(rng, 3.5, 40, chunk(70, 300, 0.2), 1.0))), rng, 2.0, 0.3)


def planetCrusherSlow(rng):
    """Slow-motion break-up: a reversed swell into a vast, dragging blast."""
    swell = shaped_noise(0.6, lambda t, f: band(f, 300 + 900 * t, 1.1), rng) * env(samples(0.6), (0, 0), (0.55, 1), (0.6, 0.2))
    blast = shaped_noise(3.8, lambda t, f: 1 / (1 + (f / (110 + 900 * np.exp(-1.8 * t))) ** 2), rng) * decay(samples(3.8), 4.2)
    return room(mix((0, 1, swell), (0.55, 1, thump(120, 26, 2.8, 1)), (0.55, 2.6, blast),
                    (0.8, 0.45, scatter(rng, 2.6, 40, chunk(60, 260, 0.25), 1.2))), rng, 2.4, 0.35)


def squelch(rng, dur):
    return noise(rng, dur, 1900, 0.7) * env(samples(dur), (0, 1), (dur * 0.7, 0.8), (dur, 0))


def radioTransmissionStart(rng):
    chirp = mix((0, 1, square_lead(81, 0.07)), (0.09, 1, square_lead(88, 0.07)), (0.18, 1, square_lead(93, 0.12)))
    return butter(mix((0, 0.8, squelch(rng, 0.22)), (0.24, 0.6, chirp), (0.56, 0.25, squelch(rng, 0.3))), "bandpass", (350, 3600))


def radioTransmissionEnd(rng):
    chirp = mix((0, 1, square_lead(93, 0.07)), (0.09, 1, square_lead(84, 0.1)))
    return butter(mix((0, 0.6, chirp), (0.2, 0.9, squelch(rng, 0.2))), "bandpass", (350, 3600))


def rob_LocationComfirmedSendingSupplies(rng):
    """Robot radio voice, phrased to the icon's talk frames (43-77 and 91-122)."""
    flat = lambda t, total: 118 + 8 * np.sign(np.sin(TAU * 1.7 * t))
    first = speak([("L", 0.06), ("OW", 0.15), ("K", 0.07), ("EY", 0.14), ("SH", 0.09), ("AH", 0.06), ("N", 0.07),
                   ("K", 0.08), ("AH", 0.07), ("N", 0.06), ("F", 0.10), ("ER", 0.16), ("M", 0.08), ("D", 0.05)], flat, rng)
    second = speak([("S", 0.10), ("EH", 0.09), ("N", 0.06), ("D", 0.05), ("IH", 0.07), ("NG", 0.08),
                    ("S", 0.11), ("AH", 0.09), ("P", 0.09), ("L", 0.08), ("AY", 0.22), ("Z", 0.10)], flat, rng)
    x = mix((0.03, 1, first), (1.6, 1, second), (2.9, 0, np.zeros(1)))
    t = seconds(x.size)
    metal = x * (0.82 + 0.18 * np.sin(TAU * 62 * t))
    hiss = 0.03 * noise(rng, x.size / SR, 2200, 0.9)[:x.size]
    return butter(np.tanh(2 * metal), "bandpass", (300, 3600)) + hiss


def rise(rng):
    """Graveside voice: "I command you to rise from the snow and fly some more"."""
    words = """AY.26 K.09 AH.09 M.10 AE.26 N.09 D.07 Y.05 UW.16 T.09 UH.09 R.11 AY.42 Z.16
        F.11 R.07 AH.10 M.10 DH.06 AH.08 S.13 N.10 OW.36 AE.11 N.07 D.06 F.11 L.09 AY.32
        S.13 AH.13 M.11 M.09 AO.30 R.26"""
    phonemes = [(p.replace("Y", "IY") if p == "Y" else p, float("0." + d)) for p, d in (w.split(".") for w in words.split())]
    pitch = lambda t, total: 82 - 20 * t / total + 6 * np.sin(TAU * 0.55 * t)
    voice = speak(phonemes, pitch, rng, tract=0.86, buzz=0.45)
    n = samples(voice.size / SR + 0.9)
    rumble = shaped_noise(n / SR, lambda t, f: 1 / (1 + (f / 90) ** 2), rng)[:n] * env(n, (0, 0), (0.4, 1), (n / SR - 0.8, 0.8), (n / SR, 0))
    return room(mix((0.25, 1, np.tanh(1.8 * voice)), (0, 0.9, rumble)), rng, 1.8, 0.35)


# ---- cutscenes: shared

def step(rng):
    """One flat, floppy penguin footfall."""
    slap = noise(rng, 0.07, 1300, 0.9, 0.045, 256)
    return mix((0, 1, thump(150, 75, 0.09)), (0.003, 0.9, slap), (0.045, 0.35, noise(rng, 0.05, 2300, 0.7, 0.035, 256)))


def INTRO_typing2(rng):
    return typing(rng, 2.0)


def INTRO_typingShort(rng):
    return typing(rng, 1.2, 13)


def typingLong(rng):
    return typing(rng, 5.4, 12)


def books(rng, count, heavy):
    parts = []
    for i in range(count):
        at = 0.11 * i * rng.uniform(0.8, 1.2)
        parts += [(at, rng.uniform(0.7, 1), thump(190 * heavy, 70 * heavy, 0.16)),
                  (at, 0.7, noise(rng, 0.09, 1200, 1.0, 0.06, 256)), (at + 0.03, 0.25, noise(rng, 0.2, 3500, 0.7, 0.15, 512))]
    return room(mix(*parts), rng, 0.4, 0.25)


def STORYINTRO_droppingBooks(rng):
    return books(rng, 3, 1.0)


def STORYINTRO_droppingNotebooks(rng):
    return books(rng, 2, 1.7)


def wind(rng, dur, low, high, gusts):
    n = samples(dur)
    centre = lambda t: low + (high - low) * (0.5 + 0.5 * np.sin(TAU * gusts * t + 1.1 * np.sin(TAU * gusts * 0.37 * t)))
    howl = shaped_noise(dur, lambda t, f: band(f, centre(t), 0.22) + 0.5 * band(f, centre(t) * 2.1, 0.15) + 0.25 * band(f, 250, 1.0), rng, window=2048)
    swell = 0.7 + 0.3 * np.sin(TAU * gusts * seconds(n) - 0.6)
    return howl * swell * env(n, (0, 0), (1.2, 1), (dur - 2.0, 1), (dur, 0))


# ---- cutscenes: opening

def INTRO_wind(rng):
    return wind(rng, 9.5, 420, 1050, 0.23)


def INTRO_wakeup(rng):
    """Bedsprings and a startled squawk."""
    n = samples(0.5)
    t = seconds(n)
    spring = np.sin(TAU * np.cumsum(230 + 90 * np.sin(TAU * 13 * t) * np.exp(-5 * t)) / SR) * decay(n, 0.45)
    rustle = noise(rng, 0.45, 2800, 0.8) * env(samples(0.45), (0, 0), (0.08, 1), (0.45, 0))
    return room(mix((0, 0.45, rustle), (0.04, 0.6, spring), (0.16, 0.8, honk(0.28, 430, 640, rng, 0.25)), (0.5, 0.3, honk(0.14, 380, 330, rng, 0.3))), rng, 0.4, 0.2)


def INTRO_crashStuff(rng):
    parts = [(0.0, 1, crash_snow(rng)), (0.0, 0.7, scatter(rng, 1.2, 34, chunk(180, 1300), 1.4)), (0.15, 0.35, scatter(rng, 0.9, 14, shard(1500, 4500), 1.2)),
             (0.35, 0.8, thump(210, 80, 0.2)), (0.72, 0.6, thump(260, 110, 0.18))]
    n = samples(0.9)
    t = seconds(n)
    lid = modes(620, n, [(1, 1, 0.6), (1.71, 0.7, 0.5), (2.63, 0.5, 0.3)]) * (0.5 + 0.5 * np.sin(TAU * np.cumsum(6 + 16 * t / 0.9) / SR))
    return room(mix(*parts, (0.8, 0.3, lid)), rng, 0.5, 0.25)


def INTRO_shortWhooshHit(rng):
    return room(mix((0, 1, whoosh(rng, 0.42, 400, 2600, 0.75)), (0.36, 1.3, thump(230, 65, 0.25, 1)), (0.36, 1.1, noise(rng, 0.1, 1700, 1.0, 0.07, 256))), rng, 0.5, 0.25)


def INTRO_glassBreak(rng):
    return room(mix((0, 1.2, noise(rng, 0.09, 4200, 0.9, 0.05, 128)), (0, 0.6, thump(300, 120, 0.12)), (0, 0.55, scatter(rng, 0.25, 26, shard(2200, 7500), 1.5)),
                    (0.2, 0.35, scatter(rng, 1.0, 34, shard(2600, 8000), 1.6))), rng, 0.6, 0.25)


# ---- cutscenes: story

def STORYINTRO_lamp(rng):
    n = samples(0.6)
    hum = harmonics(np.full(n, 120.0), n, lambda k: 1 / k, 8) * env(n, (0, 0), (0.05, 1), (0.6, 0))
    return mix((0, 1, Click(rng)), (0.08, 0.06, hum), (0.075, 0.12, modes(3400, samples(0.2), [(1, 1, 0.2)])))


def wooden(rng):
    return chunk(1100, 2600, 0.04)(rng)


def STORYINTRO_grabbingPencils(rng):
    return mix((0, 0.5, noise(rng, 0.3, 2600, 0.7) * env(samples(0.3), (0, 0), (0.1, 1), (0.3, 0))), (0.03, 0.8, scatter(rng, 0.55, 22, wooden, 1.0)))


def STORYINTRO_slammingPencils(rng):
    return room(mix((0, 1.2, thump(240, 95, 0.16, 0.5)), (0, 0.8, noise(rng, 0.06, 2000, 0.9, 0.04, 256)), (0.01, 0.6, scatter(rng, 0.5, 18, wooden, 2.0))), rng, 0.35, 0.2)


def STORYOUTRO_icebergDeath(rng):
    """The iceberg cracks, topples and settles into the sea."""
    dur = 9.0
    n = samples(dur)
    rumble = shaped_noise(dur, lambda t, f: 1 / (1 + (f / 210) ** 2), rng) * env(n, (0, 0.5), (0.4, 1), (3.5, 0.9), (dur, 0))
    cracks = [(at, rng.uniform(0.5, 1), crash_ice(rng)) for at in (0, 0.9, 1.5, 2.6, 3.1)]
    sea = noise(rng, 4.5, 700, 1.0) * env(samples(4.5), (0, 0), (0.7, 1), (2.0, 0.5), (4.5, 0))
    return mix(*cracks, (0, 1.7, rumble), (3.6, 1.1, boom(rng, 2.0, 40, 0.6)), (3.9, 1.2, sea), (0.5, 0.4, scatter(rng, 5.0, 90, chunk(100, 800, 0.14), 1.3)))


def STORYOUTRO_dramaticHit(rng):
    """Dun-dun-DUNNN."""
    def stab(root, dur):
        notes = [root - 12, root, root + 3, root + 6, root + 12]
        x = mix(*[(0, 0.3, brass(note, dur, 1)) for note in notes], *[(0, 0.22, strings(note, dur, 1, 0.01)) for note in notes])
        return mix((0, 1, x), (0, 1.0, kick(rng)), (0, 0.8, low_tom(rng)))
    return room(mix((0, 0.75, stab(48, 0.16)), (0.26, 0.8, stab(48, 0.16)), (0.55, 1.1, stab(45, 1.9)), (0.55, 0.4, crash(rng, 2.0))), rng, 1.8, 0.35)


def STORYOUTRO_angry(rng):
    """Grumble, grumble, SQUAWK."""
    return room(mix((0, 0.45, honk(0.34, 210, 180, rng, 0.8, 1.0)), (0.42, 0.55, honk(0.34, 240, 205, rng, 0.8, 1.0)),
                    (0.86, 0.7, honk(0.3, 290, 330, rng, 0.7, 1.15)), (1.24, 1.0, honk(0.75, 420, 620, rng, 0.45, 1.35)),
                    (1.95, 0.5, thump(170, 70, 0.2)), (2.12, 0.5, thump(170, 70, 0.2))), rng, 0.5, 0.2)


def STORYOUTRO_doorCreak(rng):
    """Stick-slip hinge: pulses whose rate wanders, ringing a wooden box."""
    dur = 2.6
    n = samples(dur)
    t = seconds(n)
    rate = np.interp(t, (0, 0.5, 1.1, 1.7, 2.2, dur), (26, 60, 42, 95, 130, 70)) * (1 + 0.06 * np.sin(TAU * 7 * t))
    phase = np.cumsum(rate) / SR
    pulses = (np.diff(np.floor(phase), prepend=0) > 0) * rng.uniform(0.6, 1, n)
    x = sum(g * butter(pulses, "bandpass", (f * 0.94, f * 1.06), 1) for f, g in ((520, 1), (1130, 1.2), (1870, 0.9), (2900, 0.5)))
    x /= np.abs(x).max()
    return room(mix((0, 1, x * env(n, (0, 0), (0.1, 0.8), (2.2, 1), (dur, 0))), (dur - 0.05, 0.35, thump(160, 80, 0.15))), rng, 0.7, 0.3)


def STORYOUTRO_dragCloth(rng):
    n = samples(1.8)
    tug = env(n, (0, 0), (0.15, 1), (0.5, 0.35), (0.7, 1), (1.05, 0.3), (1.25, 0.9), (1.8, 0))
    return noise(rng, 1.8, lambda t: 1500 + 700 * np.sin(TAU * 1.8 * t), 0.9)[:n] * tug


def STORYOUTRO_grabRod(rng):
    ring = modes(740, samples(0.8), [(1, 1, 0.6), (2.76, 0.8, 0.5), (5.4, 0.5, 0.3), (8.9, 0.3, 0.15)])
    return mix((0, 0.8, noise(rng, 0.04, 2500, 0.8, 0.03, 128)), (0, 0.5, thump(220, 130, 0.08)), (0.005, 0.5, ring))


def STORYOUTRO_lightBeam(rng):
    """A golden shaft of light: rising shimmer over an open chord."""
    parts = [(0, 0.35, strings(note, 2.2, 1, 0.7)) for note in (62, 69, 74, 78)]
    parts += [(0.1 + 0.075 * i, 0.10 + 0.006 * i, glockenspiel(note, 0.5)) for i, note in
              enumerate(74 + 12 * (j // 5) + (0, 2, 4, 7, 9)[j % 5] for j in range(20))]
    air = noise(rng, 2.4, lambda t: 2500 + 2000 * t, 0.5) * env(samples(2.4), (0, 0), (1.6, 1), (2.4, 0))
    return room(mix(*parts, (0, 0.10, air)), rng, 1.6, 0.4)


def chestUnlock(rng):
    lid = mix((0, 1, thump(200, 80, 0.2)), (0, 0.5, noise(rng, 0.08, 1500, 0.9, 0.05, 256)))
    return room(mix((0, 0.6, key_press(rng, 1.4)), (0.14, 0.7, key_press(rng, 1.4)), (0.26, 0.9, equip(rng)), (0.62, 0.8, lid)), rng, 0.5, 0.25)


def STORYOUTRO_doorBust(rng):
    return room(mix((0, 1.4, thump(210, 55, 0.35, 1)), (0, 1.3, noise(rng, 0.15, 1900, 1.1, 0.1, 256)), (0.02, 0.7, scatter(rng, 0.8, 34, chunk(300, 1700, 0.06), 1.7)),
                    (0.55, 0.7, thump(170, 70, 0.22))), rng, 0.7, 0.3)


# ---- cutscenes: classic outro

def CLASSICOUTRO_wind(rng):
    return wind(rng, 10.4, 330, 760, 0.17)


def CLASSICOUTRO_birds(rng):
    """Two unhurried songbirds answering each other."""
    def tweet(f0, f1, dur):
        n = samples(dur)
        t = seconds(n)
        return np.sin(TAU * np.cumsum(np.linspace(f0, f1, n) + 180 * np.sin(TAU * 28 * t)) / SR) * np.sin(np.pi * t / dur) ** 2

    parts = []
    for start, base, level in ((0.1, 3300, 1.0), (1.5, 2700, 0.6), (2.5, 3500, 0.9), (3.6, 2600, 0.55)):
        at = start
        for _ in range(int(rng.integers(3, 6))):
            f = base * rng.uniform(0.9, 1.2)
            parts.append((at, level * rng.uniform(0.6, 1), tweet(f, f * rng.uniform(0.75, 1.35), rng.uniform(0.06, 0.13))))
            at += rng.uniform(0.11, 0.2)
    return room(mix(*parts, (4.4, 0, np.zeros(1))), rng, 1.0, 0.25)


def CLASSICOUTRO_doorbell(rng):
    chime = lambda note: modes(hz(note), samples(1.5), [(1, 1, 1.5), (2.0, 0.35, 0.9), (2.76, 0.3, 0.7), (5.4, 0.12, 0.3)])
    return room(mix((0, 0.4, Click(rng)), (0.02, 1, chime(76)), (0.55, 1, chime(72))), rng, 0.8, 0.25)


def CLASSICOUTRO_bulletTime(rng):
    """Time grinding to a crawl: falling whoosh and heartbeat."""
    dur = 2.6
    n = samples(dur)
    drop = harmonics(200 * np.exp(-1.0 * seconds(n)) + 28, n, lambda k: 1 / k ** 1.4, 10) * env(n, (0, 0), (0.08, 1), (dur, 0))
    air = noise(rng, dur, lambda t: 180 + 3200 * np.exp(-2.4 * t), 0.7) * env(n, (0, 0), (0.12, 1), (1.0, 0.5), (dur, 0))
    beat = mix((0, 1, thump(80, 44, 0.22)), (0.24, 0.7, thump(75, 42, 0.2)))
    return room(mix((0, 0.6, drop), (0, 0.9, air), (0.7, 0.9, beat), (1.65, 0.7, beat)), rng, 1.4, 0.3)


# ---- cutscenes: pacifist

def PACIFIST_whoosh(rng):
    return whoosh(rng, 2.2, 160, 1500, 0.55, 0.8)


def PACIFIST_whoosh2(rng):
    return whoosh(rng, 1.1, 260, 2400, 0.5, 0.7)


def PACIFIST_flyBy(rng):
    """Rocket-powered pass with Doppler drop."""
    dur = 2.4
    n = samples(dur)
    t = seconds(n)
    shift = 1.28 - 0.5 / (1 + np.exp(-(t - 1.1) * 9))
    engine = harmonics(150 * shift, n, lambda k: 1 / k ** 0.8, 24)
    roar = noise(rng, dur, lambda t: 900 * (1.5 - 0.95 / (1 + np.exp(-(t - 1.1) * 8))), 0.9)
    return (0.4 * engine + 1.6 * roar) * (1 / (1 + ((t - 1.1) / 0.28) ** 2)) * env(n, (0, 0), (0.2, 1), (2.0, 1), (dur, 0))


def PACIFIST_borderlandsIntroSound(rng):
    """Freeze-frame character card: whoosh, slam and a swaggering guitar chord."""
    n = samples(2.6)
    chord_ = driven_guitar([40, 47, 52], 2.5)
    bend = driven_guitar([43, 50, 55], 0.18)
    return room(mix((0, 0.8, whoosh(rng, 0.35, 500, 3000, 0.8)), (0.3, 1.3, kick(rng)), (0.3, 0.9, snare(rng)), (0.3, 0.7, bend),
                    (0.52, 1.1, chord_), (0.52, 1.0, kick(rng)), (0.52, 0.5, crash(rng, 1.8)), (0, 0, np.zeros(n))), rng, 0.8, 0.2)


def PACIFIST_whooshNCrash(rng):
    return mix((0, 0.9, whoosh(rng, 1.5, 200, 2200, 0.85, 0.7)), (1.35, 1.0, INTRO_crashStuff(rng)), (1.35, 1.0, thump(180, 45, 0.5, 1)))


def PACIFIST_houseCrash(rng):
    """Straight through the living room."""
    return room(mix((0, 1, crash_wall(rng)), (0.05, 0.5, INTRO_glassBreak(rng)), (0.1, 0.6, scatter(rng, 1.8, 50, chunk(250, 1600, 0.07), 1.3)),
                    (1.5, 0.6, thump(150, 60, 0.3)), (2.1, 0.3, INTRO_crashStuff(rng))), rng, 0.9, 0.2)


def PACIFIST_nuclear(rng):
    """Flash, silence for a blink, then the shockwave rolls through."""
    dur = 8.5
    n = samples(dur)
    roll = shaped_noise(dur, lambda t, f: 1 / (1 + (f / (120 + 700 * np.exp(-1.2 * t))) ** 2), rng) * env(n, (0, 0), (0.5, 1), (3.0, 0.75), (dur, 0))
    return mix((0, 0.7, noise(rng, 0.25, 3500, 1.0, 0.18, 256)), (0.45, 1.0, boom3(rng)), (0.5, 2.2, roll))


CRISP, NORMAL, BIG = -16, -14, -11
CEILING = -6.0
EFFECTS = {
    "beep1": (beep1, -21, CEILING), "beep2": (beep2, -17, CEILING), "pop1": (pop1, -15, CEILING),
    "cash": (cash, NORMAL, CEILING), "equip": (equip, NORMAL, CEILING),
    "Click": (Click, -18, CEILING), "Keyboard Enter": (Keyboard_Enter, CRISP, CEILING),
    "slide_light_LOOP": (slide_light_LOOP, -18, CEILING), "splash": (splash, BIG, CEILING),
    "LBG_drums": (LBG_drums, BIG, CEILING), "title_crash": (title_crash, BIG, CEILING),
    "planetCrusherDeep": (planetCrusherDeep, -13, CEILING), "planetCrusherSlow": (planetCrusherSlow, BIG, CEILING),
    "radioTransmissionStart": (radioTransmissionStart, CRISP, CEILING), "radioTransmissionEnd": (radioTransmissionEnd, CRISP, CEILING),
    "rob-LocationComfirmedSendingSupplies": (rob_LocationComfirmedSendingSupplies, -13, CEILING), "rise": (rise, -12, CEILING),
    "step": (step, -18, CEILING), "INTRO_typing2": (INTRO_typing2, -18, CEILING),
    "INTRO_typingShort": (INTRO_typingShort, -18, CEILING), "typingLong": (typingLong, -18, CEILING),
    "INTRO_wind": (INTRO_wind, -20, CEILING), "INTRO_wakeup": (INTRO_wakeup, NORMAL, CEILING),
    "INTRO_crashStuff": (INTRO_crashStuff, BIG, CEILING), "INTRO_shortWhooshHit": (INTRO_shortWhooshHit, -12, CEILING),
    "INTRO_glassBreak": (INTRO_glassBreak, -12, CEILING),
    "STORYINTRO_lamp": (STORYINTRO_lamp, -18, CEILING), "STORYINTRO_droppingNotebooks": (STORYINTRO_droppingNotebooks, CRISP, CEILING),
    "STORYINTRO_grabbingPencils": (STORYINTRO_grabbingPencils, -18, CEILING),
    "STORYINTRO_slammingPencils": (STORYINTRO_slammingPencils, NORMAL, CEILING),
    "STORYINTRO_droppingBooks": (STORYINTRO_droppingBooks, -16, -8.5),
    "STORYOUTRO_icebergDeath": (STORYOUTRO_icebergDeath, BIG, CEILING), "STORYOUTRO_dramaticHit": (STORYOUTRO_dramaticHit, BIG, CEILING),
    "STORYOUTRO_angry": (STORYOUTRO_angry, NORMAL, CEILING), "STORYOUTRO_doorCreak": (STORYOUTRO_doorCreak, -17, CEILING),
    "STORYOUTRO_dragCloth": (STORYOUTRO_dragCloth, -19, CEILING), "STORYOUTRO_grabRod": (STORYOUTRO_grabRod, CRISP, CEILING),
    "STORYOUTRO_lightBeam": (STORYOUTRO_lightBeam, CRISP, CEILING), "chestUnlock": (chestUnlock, CRISP, CEILING),
    "STORYOUTRO_doorBust": (STORYOUTRO_doorBust, BIG, CEILING),
    "CLASSICOUTRO_wind": (CLASSICOUTRO_wind, -20, CEILING), "CLASSICOUTRO_birds": (CLASSICOUTRO_birds, -20, CEILING),
    "CLASSICOUTRO_doorbell": (CLASSICOUTRO_doorbell, CRISP, CEILING), "CLASSICOUTRO_bulletTime": (CLASSICOUTRO_bulletTime, -13, CEILING),
    "PACIFIST_whoosh": (PACIFIST_whoosh, -15, CEILING), "PACIFIST_whoosh2": (PACIFIST_whoosh2, -15, CEILING),
    "PACIFIST_flyBy": (PACIFIST_flyBy, -12, CEILING), "PACIFIST_borderlandsIntroSound": (PACIFIST_borderlandsIntroSound, BIG, CEILING),
    "PACIFIST_whooshNCrash": (PACIFIST_whooshNCrash, BIG, CEILING), "PACIFIST_houseCrash": (PACIFIST_houseCrash, BIG, CEILING),
    "PACIFIST_nuclear": (PACIFIST_nuclear, -10, CEILING),
    # Not named in the scripts: the original leaves these moments silent or to timeline sounds.
    "boost_rocket_LOOP": (boost_rocket_LOOP, -17, CEILING), "boost_propeller_LOOP": (boost_propeller_LOOP, -20, CEILING),
    "boom1": (boom1, -12, CEILING), "boom2": (boom2, BIG, CEILING), "boom3": (boom3, -10, CEILING),
    "crash_snow": (crash_snow, -13, CEILING), "crash_ice": (crash_ice, -12, CEILING), "crash_wall": (crash_wall, BIG, CEILING),
}


def effect(name):
    recipe, loud, ceiling = EFFECTS[name]
    return level_effect(recipe(rng_for(name)), loud, ceiling, loop=name.endswith("_LOOP"))
