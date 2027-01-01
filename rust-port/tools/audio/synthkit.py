"""Small synthesis kit behind the game's sound set: instruments, drums, noise,
a formant voice, a bar/beat sequencer and a mastering chain.

Every loop is rendered into a circular buffer: notes, reverb and limiting all
wrap from the last sample to the first, so the seam is continuous by
construction rather than by crossfading.
"""

import re
import zlib
from contextlib import contextmanager
from functools import wraps
from inspect import signature

import numpy as np
from scipy import ndimage, signal

SR = 44100
TOP = 15000.0  # no partials above this; keeps the Vorbis files small


def rng_for(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def seconds(n):
    return np.arange(n) / SR


def samples(dur):
    return max(1, int(round(dur * SR)))


def db(x):
    return 10 ** (x / 20)


# ---- pitch, chords and notation

STEP = {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "b": 11}
QUALITY = {
    "": (0, 4, 7), "m": (0, 3, 7), "5": (0, 7), "6": (0, 4, 7, 9), "m6": (0, 3, 7, 9),
    "7": (0, 4, 7, 10), "maj7": (0, 4, 7, 11), "m7": (0, 3, 7, 10), "m9": (0, 3, 10, 14),
    "9": (0, 4, 10, 14), "add9": (0, 4, 7, 14), "dim7": (0, 3, 6, 9), "sus4": (0, 5, 7),
}


def midi(name):
    letter, accidental, octave = re.fullmatch(r"([a-g])([#b]?)(\d)", name).groups()
    return STEP[letter] + {"": 0, "#": 1, "b": -1}[accidental] + 12 * (int(octave) + 1)


def hz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def chord(name):
    """Returns (bass pitch class, pitch classes of the chord)."""
    root, quality, bass = re.fullmatch(r"([A-G][#b]?)([^/]*)(?:/([A-G][#b]?))?", name).groups()
    pc = midi(root.lower() + "4") % 12
    low = midi(bass.lower() + "4") % 12 if bass else pc
    return low, pc, [(pc + i) % 12 for i in QUALITY[quality]]


def voicing(pcs, low):
    """One note per pitch class inside the octave above `low`: smooth voice leading."""
    return sorted(low + (pc - low) % 12 for pc in pcs)


def melody(text, bar=8):
    """`g5*2 a5 - | ...` to [(start, length, note)] in steps; `-` is a rest.

    Every bar must add up to `bar` steps, so typos fail loudly.
    """
    out, pos = [], 0
    for index, measure in enumerate(text.split("|")):
        begin = pos
        for token in measure.split():
            name, _, length = token.partition("*")
            length = float(length or 1)
            if name != "-":
                out.append((pos, length, midi(name)))
            pos += length
        assert pos - begin == bar, f"bar {index + 1} has {pos - begin} steps: {measure}"
    return out


# ---- oscillators and filters

def harmonics(freq, n, amp, kmax=60):
    """Sum of k * freq partials; `amp(k)` gives a scalar or an envelope."""
    f = np.broadcast_to(np.asarray(freq, float), (n,))
    z = np.exp(2j * np.pi * np.cumsum(f) / SR)
    acc, out = z.copy(), np.zeros(n)
    for k in range(1, min(kmax, max(1, int(TOP / f.max()))) + 1):
        out += amp(k) * acc.imag
        acc *= z
    return out


def modes(freq, n, table):
    """Struck body: (ratio, amplitude, T60 seconds) per mode."""
    t = seconds(n)
    out = np.zeros(n)
    for ratio, amp, t60 in table:
        if freq * ratio < TOP:
            out += amp * np.sin(2 * np.pi * freq * ratio * t) * np.exp(-6.9 * t / t60)
    return out


def adsr(n, attack=0.005, release=0.03, decay=0.0, sustain=1.0):
    t = seconds(n)
    env = np.minimum(1, t / max(attack, 1e-4))
    if decay:
        env *= sustain + (1 - sustain) * np.exp(-np.maximum(0, t - attack) * 4 / decay)
    return env * np.minimum(1, (n / SR - t) / max(release, 1e-4))


def lowpass_gain(f, cutoff, q=0.7):
    r = f / cutoff
    return 1 / np.sqrt((1 - r * r) ** 2 + (r / q) ** 2)


def butter(x, kind, freq, order=2):
    return signal.sosfilt(signal.butter(order, freq, kind, fs=SR, output="sos"), x)


def vibrato(n, rate=5.5, depth=0.006, delay=0.15):
    t = seconds(n)
    return 1 + depth * np.clip((t - delay) / 0.2, 0, 1) * np.sin(2 * np.pi * rate * t)


def sweep(f0, f1, dur, curve=5.0):
    """Exponentially settling sine sweep."""
    t = seconds(samples(dur))
    f = f1 + (f0 - f1) * np.exp(-curve * t / dur)
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def decay(n, t60):
    return np.exp(-6.9 * seconds(n) / t60)


def shaped_noise(dur, magnitude, rng, loop=False, window=1024):
    """Noise whose spectrum follows `magnitude(t, f)`; periodic when `loop`."""
    n = samples(dur)
    frames = int(np.ceil(n / (window / 4))) + (0 if loop else 4)
    hop = n / frames if loop else window / 4
    f = np.fft.rfftfreq(window, 1 / SR)
    hann = np.hanning(window + 1)[:-1]
    out = np.zeros(n if loop else n + 2 * window)
    offset = 0 if loop else window // 2
    for i in range(frames):
        start = int(round(i * hop))
        t = min(start / SR, dur)
        spectrum = (rng.normal(size=f.size) + 1j * rng.normal(size=f.size)) * magnitude(t, f)
        spectrum[0] = 0
        grain = np.fft.irfft(spectrum, window) * hann
        if loop:
            index = (start - window // 2 + np.arange(window)) % n
            np.add.at(out, index, grain)
        elif start + window <= out.size:
            out[start:start + window] += grain
    out = out if loop else out[offset:offset + n]
    return out / (np.sqrt(np.mean(out ** 2)) + 1e-12) * 0.25


def band(f, centre, width):
    """Bell in octaves around `centre`."""
    return np.exp(-0.5 * (np.log2(np.maximum(f, 1) / centre) / width) ** 2)


def mix(*parts):
    """Sum of (start seconds, gain, signal), long enough for all of them."""
    end = max(samples(at) + x.size for at, _, x in parts)
    out = np.zeros(end)
    for at, gain, x in parts:
        start = int(round(at * SR))
        out[start:start + x.size] += gain * x
    return out


def fade(x, start=0.002, end=0.01):
    a, b = min(samples(start), x.size), min(samples(end), x.size)
    x = x.copy()
    x[:a] *= np.linspace(0, 1, a)
    x[-b:] *= np.linspace(1, 0, b)
    return x


# ---- melodic instruments: f(note, seconds, velocity) -> mono

def pluck(freq, n, t60=1.5, bright=0.5, soft=0.35, position=0.2, seed=1):
    """Karplus-Strong string. `soft` 0..0.5 damps treble, `bright` colours the pick."""
    period = SR / freq
    whole = int(period - soft)
    frac = period - soft - whole
    gain = 10 ** (-3 * period / (t60 * SR))
    taps = gain * np.convolve([1 - frac, frac], [1 - soft, soft])
    a = np.zeros(whole + 3)
    a[0] = 1
    a[whole:whole + 3] -= taps
    burst = np.random.default_rng(int(seed * 16)).uniform(-1, 1, whole)
    burst = signal.lfilter([bright], [1, bright - 1], burst)
    burst -= np.roll(burst, max(1, int(whole * position)))
    burst -= burst.mean()
    x = np.zeros(n)
    x[:min(n, whole)] = burst[:n]
    y = signal.lfilter([1.0], a, x)
    return y / (np.abs(y).max() + 1e-9)


def ukulele(note, dur, vel=1):
    n = samples(min(dur, 0.9) + 0.05)
    return pluck(hz(note), n, 0.9, 0.35 + 0.3 * vel, 0.4, 0.3, note) * adsr(n, 0.001, 0.05)


def nylon(note, dur, vel=1):
    n = samples(dur + 0.12)
    return pluck(hz(note), n, 2.0, 0.25 + 0.3 * vel, 0.45, 0.25, note) * adsr(n, 0.001, 0.1)


def banjo(note, dur, vel=1):
    n = samples(min(dur, 0.6) + 0.03)
    x = pluck(hz(note), n, 0.6, 0.9, 0.2, 0.1, note) * adsr(n, 0.001, 0.03)
    return x + 0.5 * butter(x, "bandpass", (600, 1800))


def clav(note, dur, vel=1):
    n = samples(min(dur, 0.5) + 0.02)
    x = pluck(hz(note), n, 0.8, 0.95, 0.15, 0.08, note)
    return butter(np.tanh(2 * x), "bandpass", (300, 4500), 1) * adsr(n, 0.001, 0.015)


def pizzicato(note, dur, vel=1):
    n = samples(0.4)
    body = pluck(hz(note), n, 0.35, 0.4, 0.5, 0.3, note)
    return (body + 0.4 * np.sin(2 * np.pi * hz(note) * seconds(n)) * decay(n, 0.25)) * adsr(n, 0.002, 0.05)


def upright(note, dur, vel=1):
    n = samples(min(dur, 1.0) + 0.06)
    x = pluck(hz(note), n, 1.0, 0.2, 0.5, 0.35, note)
    return (x + 0.7 * harmonics(hz(note), n, lambda k: 1 / k ** 2, 4) * decay(n, 1.0)) * adsr(n, 0.004, 0.06)


def electric_bass(note, dur, vel=1):
    n = samples(dur + 0.03)
    x = pluck(hz(note), n, 1.8, 0.35 + 0.3 * vel, 0.45, 0.15, note)
    return np.tanh(1.5 * (x + 0.5 * np.sin(2 * np.pi * hz(note) * seconds(n)) * decay(n, 1.5))) * adsr(n, 0.002, 0.03)


def slap_bass(note, dur, vel=1):
    n = samples(min(dur, 0.45) + 0.02)
    x = pluck(hz(note), n, 1.0, 0.95, 0.3, 0.05, note)
    return np.tanh(2 * (x + 0.5 * np.sin(2 * np.pi * hz(note) * seconds(n)))) * adsr(n, 0.001, 0.02)


def sub_bass(note, dur, vel=1):
    n = samples(dur + 0.05)
    t = seconds(n)
    f = hz(note) * (1 + 0.5 * np.exp(-t * 60))
    return harmonics(f, n, lambda k: (1, 0.35, 0.18, 0.08)[k - 1], 4) * adsr(n, 0.004, 0.05, 0.8, 0.6)


def driven_guitar(notes, dur, mute=False):
    """Power chord through a clipped amp and a cabinet-shaped filter."""
    n = samples(dur + 0.04)
    x = sum(pluck(hz(m) * d, n, 0.18 if mute else 4.0, 0.6, 0.45 if mute else 0.3, 0.12, m + i)
            for m in notes for i, d in enumerate((1.0, 1.003)))
    x = np.tanh(6 * butter(x, "highpass", 110) / len(notes))
    return butter(butter(x, "lowpass", 3800, 4), "highpass", 90) * adsr(n, 0.001, 0.04)


def lead_guitar(note, dur, vel=1):
    n = samples(dur + 0.05)
    f = hz(note) * vibrato(n, 5.8, 0.008, 0.18)
    body = harmonics(f, n, lambda k: (1 / k) * lowpass_gain(k * hz(note), 2600), 24)
    return np.tanh(2.2 * body) * adsr(n, 0.006, 0.05, 1.0, 0.75)


def surf_guitar(note, dur, vel=1):
    """Tremolo-picked on long notes."""
    n = samples(dur + 0.1)
    out = np.zeros(n)
    stroke = 60 / 160 / 4
    count = max(1, int(round(dur / stroke))) if dur > 0.3 else 1
    for i in range(count):
        at = samples(i * stroke) if i else 0
        length = n - at if i == count - 1 else samples(stroke * 1.3)
        hit = pluck(hz(note), min(length, n - at), 1.1, 0.8, 0.25, 0.12, note + i)
        out[at:at + hit.size] += fade(hit, 0.001, 0.02) * (1 if i % 2 == 0 else 0.8)
    return out * adsr(n, 0.001, 0.1)


def whistle(note, dur, vel=1):
    n = samples(dur + 0.03)
    t = seconds(n)
    f = hz(note) * vibrato(n, 5.6, 0.009, 0.12) * (1 - 0.05 * np.exp(-t * 45))
    tone = harmonics(f, n, lambda k: (1, 0.08, 0.03)[k - 1], 3)
    breath = np.random.default_rng(note).normal(size=n)
    centre = min(hz(note), 7000)
    breath = butter(breath, "bandpass", (centre * 0.8, centre * 1.25), 1)
    return (tone + 0.10 * breath) * adsr(n, 0.025, 0.045)


def kazoo(note, dur, vel=1):
    n = samples(dur + 0.03)
    f = hz(note) * vibrato(n, 6, 0.012, 0.1)
    base = hz(note)
    amp = lambda k: (0.25 / k ** 0.4 + 1.1 * band(k * base, 1500, 0.55) + 0.3 * band(k * base, 3000, 0.3)) / 2.2
    return harmonics(f, n, amp, 20) * adsr(n, 0.02, 0.03)


def clarinet(note, dur, vel=1):
    n = samples(dur + 0.03)
    f = hz(note) * vibrato(n, 4.8, 0.004, 0.2)
    amp = lambda k: (1 / k if k % 2 else 0.12 / k) * lowpass_gain(k * hz(note), 2600)
    return harmonics(f, n, amp, 16) * adsr(n, 0.02, 0.04)


def accordion(note, dur, vel=1):
    n = samples(dur + 0.04)
    base = hz(note)
    amp = lambda k: (1 / k ** 0.8) * lowpass_gain(k * base, 3000, 0.9)
    return 0.4 * (harmonics(base, n, amp, 18) + harmonics(base * 1.006, n, amp, 18)) * adsr(n, 0.02, 0.05)


def organ(note, dur, vel=1):
    n = samples(dur + 0.03)
    bars = {1: 1, 2: 0.8, 3: 0.6, 4: 0.3, 6: 0.2, 8: 0.25}
    f = hz(note) * (1 + 0.003 * np.sin(2 * np.pi * 6.4 * seconds(n)))
    return 0.4 * harmonics(f, n, lambda k: bars.get(k, 0), 8) * adsr(n, 0.006, 0.03)


def tuba(note, dur, vel=1):
    n = samples(min(dur, 0.8) + 0.05)
    t = seconds(n)
    env = np.exp(-t * 14)
    amp = lambda k: k ** -1.5 * (1 + 1.2 * env * (k > 1))
    return harmonics(hz(note) * (1 - 0.06 * np.exp(-t * 50)), n, amp, 10) * adsr(n, 0.015, 0.06, 0.5, 0.6)


def brass(note, dur, vel=1, bright=1.0):
    n = samples(dur + 0.05)
    t = seconds(n)
    base = hz(note)
    cutoff = 500 + bright * vel * 2800 * (np.minimum(1, t / 0.05) * (0.55 + 0.45 * np.exp(-t * 5)))
    amp = lambda k: k ** -0.7 * lowpass_gain(k * base, cutoff, 0.8)
    f = base * vibrato(n, 5.2, 0.005, 0.25) * (1 - 0.03 * np.exp(-t * 40))
    return 0.35 * (harmonics(f, n, amp, 24) + harmonics(f * 1.004, n, amp, 24)) * adsr(n, 0.018, 0.05)


def sax(note, dur, vel=1):
    n = samples(dur + 0.06)
    t = seconds(n)
    base = hz(note)
    amp = lambda k: (k ** -0.9 + 0.5 * band(k * base, 1300, 0.5)) * lowpass_gain(k * base, 2400)
    f = base * vibrato(n, 5.0, 0.010, 0.2) * (1 - 0.06 * np.exp(-t * 28))
    breath = butter(np.random.default_rng(note).normal(size=n), "bandpass", (1500, 5000), 1)
    return (0.5 * harmonics(f, n, amp, 18) + 0.03 * breath) * adsr(n, 0.035, 0.07)


def strings(note, dur, vel=1, attack=0.12):
    n = samples(dur + 0.25)
    amp = lambda k: (1 / k) * lowpass_gain(k * hz(note), 2200)
    x = sum(harmonics(hz(note) * d * vibrato(n, r, 0.004, 0), n, amp, 14)
            for d, r in ((0.996, 4.9), (1.0, 5.4), (1.005, 5.9)))
    return 0.3 * x * adsr(n, attack, 0.25)


def supersaw(note, dur, vel=1):
    n = samples(dur + 0.08)
    amp = lambda k: (1 / k) * lowpass_gain(k * hz(note), 5200)
    return 0.25 * sum(harmonics(hz(note) * d, n, amp, 22) for d in (0.991, 0.996, 1, 1.005, 1.01)) * adsr(n, 0.005, 0.08)


def square_lead(note, dur, vel=1):
    n = samples(dur + 0.03)
    amp = lambda k: (1 / k if k % 2 else 0.25 / k) * lowpass_gain(k * hz(note), 4000)
    return harmonics(hz(note) * vibrato(n, 6, 0.005, 0.12), n, amp, 24) * adsr(n, 0.003, 0.03, 0.4, 0.7)


def acid(note, dur, vel=1):
    n = samples(dur + 0.02)
    base = hz(note)
    cutoff = 220 + 2600 * vel * np.exp(-seconds(n) * 13)
    return 0.5 * harmonics(base, n, lambda k: (1 / k) * lowpass_gain(k * base, cutoff, 4.5), 50) * adsr(n, 0.003, 0.02)


def epiano(note, dur, vel=1):
    n = samples(dur + 0.15)
    t = seconds(n)
    w = 2 * np.pi * hz(note) * t
    tine = 0.5 * vel * np.exp(-t * 9) * np.sin(14 * w) if hz(note) * 15 < TOP else 0
    body = 1.3 * vel * np.exp(-t * 3.5) * np.sin(w)
    return (np.sin(w + body) + 0.15 * np.sin(w + tine)) * decay(n, 3.5) * adsr(n, 0.002, 0.15)


def piano(note, dur, vel=1):
    n = samples(dur + 0.1)
    base = hz(note)
    table = [(k * np.sqrt(1 + 4e-4 * k * k) * d, k ** -1.1 * np.exp(-k * base / 5200), 3.2 / (1 + 0.35 * k))
             for k in range(1, 14) for d in (0.9992, 1.0011)]
    knock = butter(np.random.default_rng(note).normal(size=n), "lowpass", 900) * decay(n, 0.05)
    return (0.5 * modes(base, n, table) + 0.25 * knock) * adsr(n, 0.001, 0.09)


def marimba(note, dur, vel=1):
    n = samples(0.55)
    return modes(hz(note), n, [(1, 1, 0.55), (3.93, 0.22 * vel, 0.18), (9.2, 0.08 * vel, 0.07)]) * adsr(n, 0.002, 0.05)


def xylophone(note, dur, vel=1):
    n = samples(0.4)
    return modes(hz(note), n, [(1, 1, 0.35), (3, 0.35, 0.2), (6.1, 0.2, 0.08)]) * adsr(n, 0.001, 0.05)


def vibraphone(note, dur, vel=1):
    n = samples(max(dur, 0.5) + 0.6)
    tremolo = 1 - 0.18 * (1 + np.sin(2 * np.pi * 5.2 * seconds(n)))
    return modes(hz(note), n, [(1, 1, 2.6), (4, 0.18 * vel, 0.8), (10, 0.05, 0.2)]) * tremolo * adsr(n, 0.002, 0.3)


def glockenspiel(note, dur, vel=1):
    n = samples(1.0)
    return modes(hz(note), n, [(1, 1, 1.1), (2.76, 0.35 * vel, 0.5), (5.4, 0.15 * vel, 0.2)]) * adsr(n, 0.001, 0.1)


def steel_drum(note, dur, vel=1):
    n = samples(0.8)
    x = modes(hz(note), n, [(1, 1, 0.8), (2.003, 0.55, 0.5), (3.01, 0.25, 0.3), (4.1, 0.15, 0.15)])
    return x * adsr(n, 0.004, 0.08)


# ---- drums: f(rng) -> mono hit

def _noise(rng, n, kind, freq, order=2):
    return butter(rng.normal(size=n), kind, freq, order)


def kick(rng, f0=150, f1=48, t60=0.35):
    x = sweep(f0, f1, 0.4, 14) * decay(samples(0.4), t60)
    click = _noise(rng, samples(0.4), "lowpass", 3000) * decay(samples(0.4), 0.02)
    return fade(np.tanh(1.6 * x) + 0.25 * click, 0.0005, 0.05)


def kick_808(rng):
    return kick(rng, 130, 42, 0.75)


def snare(rng, tone=190, t60=0.22, ring=0.5):
    n = samples(0.35)
    body = (np.sin(2 * np.pi * tone * seconds(n)) + 0.6 * np.sin(2 * np.pi * tone * 1.72 * seconds(n))) * decay(n, 0.13)
    return fade(ring * body + 0.5 * _noise(rng, n, "bandpass", (900, 9000), 1) * decay(n, t60), 0.0005, 0.03)


def rim(rng):
    n = samples(0.08)
    return fade(modes(1700, n, [(1, 1, 0.04), (1.6, 0.6, 0.03), (0.3, 0.5, 0.05)]), 0.0005, 0.01)


def clap(rng):
    n = samples(0.28)
    env = sum(np.where(seconds(n) >= at, np.exp(-(seconds(n) - at) * rate), 0)
              for at, rate in ((0, 250), (0.011, 250), (0.022, 250), (0.032, 28)))
    return fade(0.7 * _noise(rng, n, "bandpass", (800, 3800), 1) * env, 0.0005, 0.03)


def hat(rng, t60=0.06):
    n = samples(max(0.05, t60 * 1.2))
    t = seconds(n)
    metal = sum(np.sign(np.sin(2 * np.pi * f * t)) for f in (3170, 4127, 5231, 6011)) / 4
    return fade(0.45 * butter(_noise(rng, n, "highpass", 6500) + 0.5 * metal, "highpass", 6500) * decay(n, t60), 0.0005, 0.01)


def open_hat(rng):
    return hat(rng, 0.32)


def ride(rng):
    n = samples(0.7)
    bell = modes(3300, n, [(1, 0.5, 0.5), (1.47, 0.4, 0.6), (2.09, 0.35, 0.5), (2.56, 0.3, 0.4)])
    return fade(0.4 * bell + 0.12 * _noise(rng, n, "highpass", 6000) * decay(n, 0.5), 0.0005, 0.1)


def crash(rng, dur=1.6):
    n = samples(dur)
    return fade(0.5 * _noise(rng, n, "highpass", 3500, 1) * (0.4 * decay(n, 0.2) + 0.6 * decay(n, dur)), 0.001, 0.2)


def tom(rng, freq=110):
    n = samples(0.45)
    return fade(sweep(freq * 1.6, freq, 0.45, 12) * decay(n, 0.4) + 0.1 * _noise(rng, n, "lowpass", 2500) * decay(n, 0.05), 0.0005, 0.05)


def low_tom(rng):
    return tom(rng, 75)


def high_tom(rng):
    return tom(rng, 165)


def shaker(rng):
    n = samples(0.09)
    return 0.4 * _noise(rng, n, "bandpass", (4500, 11000), 1) * np.sin(np.pi * seconds(n) / 0.09) ** 2


def tambourine(rng):
    n = samples(0.18)
    jingle = modes(6200, n, [(1, 1, 0.12), (1.21, 0.8, 0.15), (1.47, 0.7, 0.1), (1.83, 0.5, 0.08)])
    return fade(0.2 * jingle + 0.25 * _noise(rng, n, "highpass", 6000) * decay(n, 0.1), 0.001, 0.02)


def woodblock(rng, freq=820):
    n = samples(0.12)
    return fade(modes(freq, n, [(1, 1, 0.08), (2.4, 0.4, 0.04)]), 0.0005, 0.02)


def cowbell(rng):
    n = samples(0.3)
    x = sum(harmonics(f, n, lambda k: 1 / k, 8) for f in (562, 845))
    return fade(0.4 * butter(x, "bandpass", (500, 3500), 1) * (0.6 * decay(n, 0.05) + 0.4 * decay(n, 0.25)), 0.0005, 0.02)


def triangle(rng):
    n = samples(0.8)
    return fade(0.4 * modes(4200, n, [(1, 1, 0.9), (1.61, 0.7, 0.8), (2.4, 0.5, 0.5)]), 0.0005, 0.1)


def brush(rng):
    n = samples(0.2)
    return 0.4 * _noise(rng, n, "bandpass", (1500, 8000), 1) * np.sin(np.pi * np.sqrt(seconds(n) / 0.2)) ** 2


def bongo(rng):
    return 0.8 * fade(sweep(420, 330, 0.18, 15) * decay(samples(0.18), 0.14), 0.0005, 0.02)


# ---- voice

VOWELS = {
    "IY": (270, 2290, 3010), "IH": (390, 1990, 2550), "EH": (530, 1840, 2480), "AE": (660, 1720, 2410),
    "AA": (730, 1090, 2440), "AO": (570, 840, 2410), "UH": (440, 1020, 2240), "UW": (300, 870, 2240),
    "AH": (640, 1190, 2390), "ER": (490, 1350, 1690), "M": (280, 900, 2200), "N": (280, 1700, 2600),
    "NG": (280, 2200, 2700), "L": (360, 1100, 2600), "R": (420, 1200, 1600), "W": (300, 610, 2200),
    "V": (250, 1100, 2200), "DH": (270, 1300, 2500), "Z": (260, 1700, 2600), "D": (250, 1700, 2600),
}
GLIDES = {"EY": ("EH", "IY"), "AY": ("AA", "IY"), "OW": ("AO", "UW")}
VOICED_LEVEL = {"M": 0.4, "N": 0.4, "NG": 0.4, "L": 0.55, "R": 0.65, "W": 0.55, "V": 0.3, "DH": 0.3, "Z": 0.25, "D": 0.15}
# hiss: (centre Hz, width octaves, level); stops are silence followed by a short burst
HISS = {"S": (6500, 0.45, 0.5), "Z": (6000, 0.45, 0.25), "SH": (3200, 0.45, 0.5), "F": (5000, 1.2, 0.18),
        "V": (4500, 1.2, 0.07), "DH": (4500, 1.2, 0.07)}
BURST = {"K": (1900, 0.5), "P": (900, 0.9), "T": (4200, 0.6), "D": (3500, 0.6)}


def speak(phonemes, pitch, rng, tract=1.0, buzz=0.6):
    """Formant speech. `phonemes` is [(name, seconds)], `pitch(t, total)` in Hz."""
    total = sum(d for _, d in phonemes)
    n = samples(total)
    knots, formants, levels = [], [], []
    noise = np.zeros(n + SR)
    at = 0.0
    for name, dur in phonemes:
        steps = GLIDES.get(name, (name,) if name in VOWELS else ())
        level = VOICED_LEVEL.get(name, 1.0) if steps else 0.0
        margin = min(0.025, dur * 0.3)
        for i, position in enumerate((at + margin, at + dur - margin)):
            shape = VOWELS[steps[min(i, len(steps) - 1)]] if steps else None
            knots.append(position)
            formants.append(shape)
            levels.append(level)
        if name in HISS:
            centre, width, gain = HISS[name]
            grain = shaped_noise(dur, lambda t, f: band(f, centre, width), rng, window=512) * 4
            start = samples(at)
            noise[start:start + grain.size] += gain * grain * np.sin(np.pi * np.linspace(0, 1, grain.size)) ** 0.5
        if name in BURST:
            centre, width = BURST[name]
            grain = shaped_noise(0.05, lambda t, f: band(f, centre, width), rng, window=256) * 4 * decay(samples(0.05), 0.05)
            start = samples(max(0, at + dur - 0.05))
            noise[start:start + grain.size] += 0.55 * grain
        at += dur
    known = [i for i, shape in enumerate(formants) if shape]
    t = seconds(n)
    tracks = [np.interp(t, [knots[i] for i in known], [formants[i][j] * tract for i in known]) for j in range(3)]
    level = np.interp(t, knots, levels)
    f0 = pitch(t, total) * (1 + 0.004 * np.sin(2 * np.pi * 4.7 * t))

    def amp(k):
        f = k * f0
        peaks = sum(g / (1 + ((f - track) / w) ** 2) for track, g, w in zip(tracks, (1, 0.7, 0.4), (70, 100, 150)))
        return (peaks + 0.02) * k ** -buzz

    voice = harmonics(f0, n, amp, 90) * level
    voice /= np.abs(voice).max()
    return fade(voice + noise[:n], 0.01, 0.03)


# ---- sequencer

DRUM_VELOCITY = {"X": 1.0, "x": 0.72, "o": 0.35}


def balanced(method):
    """Runs a Song method inside `part`, using its `level` argument."""
    arguments = signature(method)

    @wraps(method)
    def run(self, *args, **kwargs):
        bound = arguments.bind(self, *args, **kwargs)
        bound.apply_defaults()
        with self.part(bound.arguments["level"]):
            method(self, *args, **kwargs)

    return run


class Song:
    """Places notes on bars and beats, then reverberates and masters the mix."""

    def __init__(self, name, bpm, chords, swing=0.0, swing_unit=1.0, loop=True, tail=0.0, room=1.4):
        self.rng = rng_for(name)
        self.bars = [bar.split() for bar in chords.split("|")]
        self.beat = SR * 60 / bpm
        self.swing, self.unit = swing, swing_unit
        self.loop, self.room = loop, room
        self.n = int(round(len(self.bars) * 4 * self.beat)) + (0 if loop else samples(tail))
        self.dry = np.zeros((self.n, 2))
        self.wet = np.zeros((self.n, 2))
        self.cache = {}

    def _position(self, beat):
        if self.swing:
            whole = np.floor(beat / self.unit) * self.unit
            f = (beat - whole) / self.unit
            r = 0.5 + self.swing
            f = f * 2 * r if f < 0.5 else r + (f - 0.5) * 2 * (1 - r)
            beat = whole + f * self.unit
        return beat * self.beat

    def put(self, x, beat, gain=1.0, pan=0.0, send=0.15, human=0.003):
        start = int(round(self._position(beat) + self.rng.normal() * human * SR))
        start = start % self.n if self.loop else max(0, start)
        angle = (pan + 1) * np.pi / 4
        sides = gain * np.sqrt(2) * np.array([np.cos(angle), np.sin(angle)])
        while x.size and start < self.n:
            part = x[:self.n - start]
            self.dry[start:start + part.size] += part[:, None] * sides
            if send:
                self.wet[start:start + part.size] += send * part[:, None] * sides
            x = x[part.size:] if self.loop else x[:0]
            start = 0

    @contextmanager
    def part(self, level):
        """Collects everything placed inside it and sets its loudness to `level` dB.

        Balancing by measured loudness keeps a mix sane without trial listening:
        0 is the lead voice and everything else sits below it.
        """
        dry, wet = self.dry, self.wet
        self.dry, self.wet = np.zeros_like(dry), np.zeros_like(wet)
        yield
        gain = db(level - 20 - loudness(self.dry))
        self.dry, self.wet = dry + gain * self.dry, wet + gain * self.wet

    def tone(self, instrument, note, beats, velocity=1.0):
        dur = round(beats * self.beat / SR, 4)
        key = (instrument, note, dur, round(velocity, 1))
        if key not in self.cache:
            self.cache[key] = instrument(note, dur, round(velocity, 1))
        return self.cache[key]

    @balanced
    def tune(self, instrument, text, level=0.0, pan=0.0, send=0.2, step=0.5, bar=8, start=0,
             transpose=0, legato=0.92, harmony=None):
        """Plays notation; `harmony` adds the nearest chord tone that many semitones below."""
        for at, length, note in melody(text, bar):
            beat = start * 4 + at * step
            note += transpose
            if harmony is not None:
                pcs = self.chord_at(beat)[2]
                note = max(m for m in range(note - harmony - 11, note - harmony + 1) if m % 12 in pcs)
            accent = 1.0 if at * step % 2 == 0 else 0.85
            x = self.tone(instrument, note, length * step * legato, accent)
            self.put(x, beat, accent, pan, send)

    def chord_at(self, beat):
        index, inside = divmod(beat, 4)
        bar = self.bars[int(index) % len(self.bars)]
        return chord(bar[int(inside * len(bar) / 4)])

    @balanced
    def comp(self, instrument, pattern, low, level=0.0, pan=0.0, send=0.2, hold=0.9, strum=0.0,
             bars=None, spread=0.0):
        """Chord hits on a rhythm string; a hit rings `hold` of the way to the next."""
        for index in bars if bars is not None else range(len(self.bars)):
            hits = [i for i, c in enumerate(pattern) if c in DRUM_VELOCITY]
            for i, slot in enumerate(hits):
                until = hits[i + 1] if i + 1 < len(hits) else len(pattern)
                beat = index * 4 + slot * 4 / len(pattern)
                length = (until - slot) * 4 / len(pattern) * hold
                velocity = DRUM_VELOCITY[pattern[slot]]
                notes = voicing(self.chord_at(beat)[2], low)
                for j, note in enumerate(notes):
                    x = self.tone(instrument, note, length, velocity)
                    side = pan + spread * (2 * j / max(1, len(notes) - 1) - 1)
                    self.put(x, beat + j * strum, velocity, side, send)

    @balanced
    def bass(self, instrument, pattern, low=28, level=0.0, pan=0.0, send=0.03, hold=0.9, bars=None):
        """Pattern of chord degrees: R root, 3, 5, 6, 7, 8 octave, b approach from below, `-` hold."""
        tokens = pattern.split()
        for index in bars if bars is not None else range(len(self.bars)):
            for i, token in enumerate(tokens):
                if token in "-.":
                    continue
                length = 1
                while i + length < len(tokens) and tokens[i + length] == "-":
                    length += 1
                beat = index * 4 + i * 4 / len(tokens)
                bass, root, pcs = self.chord_at(beat)
                base = low + (bass - low) % 12
                third = pcs[1] if len(pcs) > 1 else root
                if token == "b":
                    following = self.chord_at((index + 1) * 4 % (len(self.bars) * 4))[0]
                    note = low + (following - low) % 12 - 1
                else:
                    pc = {"R": bass, "8": bass, "3": third, "5": (root + 7) % 12, "6": (root + 9) % 12, "7": (root + 10) % 12}[token]
                    note = base + (pc - base) % 12 + (12 if token == "8" else 0)
                x = self.tone(instrument, note, length * 4 / len(tokens) * hold, 1.0)
                self.put(x, beat, 1.0, pan, send)

    @balanced
    def arp(self, instrument, order, low, level=0.0, pan=0.0, send=0.25, steps=16, bars=None, hold=0.9):
        """Cycles chord tones; `order` indexes the voicing, continuing up by octaves."""
        for index in bars if bars is not None else range(len(self.bars)):
            for slot in range(steps):
                pick = order[slot % len(order)]
                if pick is None:
                    continue
                beat = index * 4 + slot * 4 / steps
                notes = voicing(self.chord_at(beat)[2], low)
                note = notes[pick % len(notes)] + 12 * (pick // len(notes))
                velocity = 1.0 if slot % 4 == 0 else 0.7
                self.put(self.tone(instrument, note, 4 / steps * hold, velocity), beat, velocity, pan, send)

    @balanced
    def drum(self, sound, pattern, level=0.0, pan=0.0, send=0.08, bars=None):
        """One bar of hits; several bars separated by `|` are cycled."""
        takes = [sound(self.rng) for _ in range(4)]
        patterns = pattern.replace(" ", "").split("|")
        for position, index in enumerate(bars if bars is not None else range(len(self.bars))):
            grid = patterns[position % len(patterns)]
            for slot, char in enumerate(grid):
                if char in DRUM_VELOCITY:
                    velocity = DRUM_VELOCITY[char] * self.rng.uniform(0.92, 1.0)
                    self.put(takes[slot % 4], index * 4 + slot * 4 / len(grid), velocity, pan, send)

    def mixdown(self, lufs, drive=1.0, wet=1.0, low_cut=32, high_cut=None):
        n = samples(self.room)
        impulse = self.rng.normal(size=(n, 2)) * decay(n, self.room)[:, None]
        impulse[:samples(0.012)] = 0
        impulse = signal.sosfilt(signal.butter(1, (250, 5000), "bandpass", fs=SR, output="sos"), impulse, axis=0)
        impulse /= np.sqrt((impulse ** 2).sum(axis=0))
        size = self.n if self.loop else self.n + n
        kernel = np.zeros((size, 2))
        for start in range(0, n, size):
            part = impulse[start:start + size]
            kernel[:len(part)] += part
        f = np.fft.rfftfreq(size, 1 / SR)[:, None]
        shape = 1 / np.sqrt(1 + (low_cut / np.maximum(f, 1e-3)) ** 6)
        if high_cut:
            shape = shape / np.sqrt(1 + (f / high_cut) ** 6)
        spectrum = np.fft.rfft(self.dry, size, axis=0)
        spectrum += wet * np.fft.rfft(self.wet, size, axis=0) * np.fft.rfft(kernel, axis=0)
        x = np.fft.irfft(spectrum * shape, size, axis=0)[:self.n]
        if not self.loop:
            tail = samples(0.6)
            x[-tail:] *= np.linspace(1, 0, tail)[:, None] ** 2
        x = x / (np.abs(x).max() + 1e-9) * drive
        return master(np.tanh(x), lufs, self.loop)


# ---- loudness and limiting

def k_weight(x):
    """ITU-R BS.1770 weighting at 44.1 kHz (bilinear transform of the reference filters)."""
    def biquad(f0, q, gain=None):
        k = np.tan(np.pi * f0 / SR)
        a0 = 1 + k / q + k * k
        if gain is None:
            b = [1.0, -2.0, 1.0]
        else:
            vh = 10 ** (gain / 20)
            vb = vh ** 0.4996667741545416
            b = [(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0]
        return b, [1, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0]

    for b, a in (biquad(1681.974450955533, 0.7071752369554196, 3.999843853973347),
                 biquad(38.13547087602444, 0.5003270373238773)):
        x = signal.lfilter(b, a, x, axis=0)
    return x


def loudness(x):
    """Gated integrated loudness, LUFS. Mono counts as played on both speakers."""
    x = x if x.ndim == 2 else np.stack([x, x], axis=1)
    power = (k_weight(x) ** 2).sum(axis=1)
    size, hop = samples(0.4), samples(0.1)
    if power.size < size:
        power = np.pad(power, (0, size - power.size))
    total = np.concatenate([[0], np.cumsum(power)])
    starts = np.arange(0, power.size - size + 1, hop)
    blocks = (total[starts + size] - total[starts]) / size
    blocks = blocks[blocks > 10 ** ((-70 + 0.691) / 10)]
    if not blocks.size:
        return -np.inf
    gated = blocks[blocks > blocks.mean() * 0.1]
    return -0.691 + 10 * np.log10(gated.mean())


def punch(x, window=0.1):
    """Loudest 100 ms, K-weighted dB: how strong a one-shot effect feels."""
    x = x if x.ndim == 2 else np.stack([x, x], axis=1)
    power = (k_weight(np.pad(x, ((0, samples(window)), (0, 0)))) ** 2).sum(axis=1)
    total = np.concatenate([[0], np.cumsum(power)])
    size = samples(window)
    return -0.691 + 10 * np.log10((total[size:] - total[:-size]).max() / size)


def limit(x, ceiling, loop=False):
    """Look-ahead peak limiter; wraps around for loops."""
    level = np.abs(x) if x.ndim == 1 else np.abs(x).max(axis=1)
    gain = np.minimum(1, ceiling / np.maximum(level, 1e-9))
    if gain.min() >= 1:
        return x
    mode = "wrap" if loop else "nearest"
    width = 2 * samples(0.004) + 1
    gain = ndimage.minimum_filter1d(gain, width, mode=mode)
    gain = ndimage.uniform_filter1d(gain, width, mode=mode)
    return x * (gain if x.ndim == 1 else gain[:, None])


def master(x, lufs, loop, ceiling=-3.0):
    """Sets integrated loudness with peaks held below `ceiling` dBFS."""
    for _ in range(4):
        x = limit(x * db(lufs - loudness(np.concatenate([x, x]) if loop else x)), db(ceiling), loop)
    return x


def level_effect(x, target, ceiling, loop=False):
    """Sets an effect's `punch` in dB, never exceeding `ceiling` dBFS."""
    if not loop:
        x = fade(x, 0.0005, 0.01)
    for _ in range(3):
        x = limit(x * db(target - punch(x)), db(ceiling), loop)
    return x


def room(x, rng, size=0.6, amount=0.25):
    """Adds a mono reverb tail to an effect."""
    n = samples(size)
    impulse = butter(rng.normal(size=n) * decay(n, size), "bandpass", (200, 6000), 1)
    impulse /= np.sqrt((impulse ** 2).sum())
    wet = signal.fftconvolve(x, impulse)
    wet[:x.size] = wet[:x.size] * amount + x
    wet[x.size:] *= amount
    return wet
