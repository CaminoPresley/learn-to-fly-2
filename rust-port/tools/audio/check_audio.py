# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.6.0", "scipy==1.18.1", "soundfile==0.14.0"]
# ///
"""Checks the encoded files in `rust-port/assets/audio/` the way a player hears them.

    uv run tools/audio/check_audio.py

Decodes every OGG and fails on: a cue the scripts name without a file, stray
files, clipping, music off its loudness target, silence, a loop that jumps or
goes quiet at its seam, layers of different length, or an oversized set.
"""

import json
import sys

sys.dont_write_bytecode = True

import numpy as np
import soundfile as sf

from make_audio import OUT, script_lines
from synthkit import SR, loudness, samples

MAX_BYTES = 12e6


def level(x):
    return 20 * np.log10(np.sqrt(np.mean(x ** 2)) + 1e-9)


def seam(x):
    """(jump across the seam, dip at the seam).

    Jump: the step from last to first sample against the file's own 99.9th
    percentile step; above 1 would click. Dip: loudness of the 20 ms around the
    seam against the quietest tenth of the file; strongly negative is a gap.
    """
    x = x.reshape(len(x), -1)
    steps = np.abs(np.diff(x, axis=0)).max(axis=1)
    jump = np.abs(x[0] - x[-1]).max() / np.percentile(steps, 99.9)
    size = samples(0.01)
    around = level(np.concatenate([x[-size:], x[:size]]))
    windows = [level(x[i:i + 2 * size]) for i in range(0, len(x) - 2 * size, 2 * size)]
    return jump, around - np.percentile(windows, 10)


def main():
    cues = json.loads((OUT / "cues.json").read_text())["cues"]
    problems = []
    names = {c["cue"] for c in cues}
    problems += [f"{name}: named in the scripts, no cue" for name in script_lines() if name not in names]
    problems += [f"{f.name}: not in cues.json" for f in OUT.glob("*.ogg") if f.stem not in names]
    lengths = {}
    for cue in cues:
        name = cue["cue"]
        x, rate = sf.read(OUT / cue["file"])
        peak = 20 * np.log10(np.abs(x).max())
        row = f"{name:38}{len(x) / rate:7.2f}s  peak {peak:6.1f}  "
        if rate != SR or len(x) != cue["samples"]:
            problems.append(f"{name}: {len(x)} samples at {rate} Hz, expected {cue['samples']} at {SR}")
        if peak > -1:
            problems.append(f"{name}: peaks at {peak:.1f} dBFS")
        if level(x) < -50:
            problems.append(f"{name}: nearly silent")
        if x.ndim == 2:
            loud = loudness(x)
            row += f"{loud:6.1f} LUFS  "
            if not -20.5 < loud < -15:
                problems.append(f"{name}: {loud:.1f} LUFS")
        if cue["loop"]:
            jump, dip = seam(x)
            row += f"seam jump {jump:.2f}, dip {dip:+.1f} dB"
            if jump > 1 or dip < -6:
                problems.append(f"{name}: audible seam (jump {jump:.2f}, dip {dip:.1f} dB)")
        elif level(x[-samples(0.002):]) > -45:
            problems.append(f"{name}: ends abruptly")
        if "group" in cue:
            lengths.setdefault(cue["group"], set()).add(len(x))
        print(row)
    problems += [f"{group}: layers differ in length" for group, sizes in lengths.items() if len(sizes) > 1]
    size = sum(f.stat().st_size for f in OUT.glob("*.ogg"))
    if size > MAX_BYTES:
        problems.append(f"{size / 1e6:.1f} MB in total")
    print(f"\n{len(cues)} cues, {size / 1e6:.2f} MB, {len(problems)} problems")
    print("\n".join(problems))
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
