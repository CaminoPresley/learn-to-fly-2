# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.6.0", "scipy==1.18.1", "soundfile==0.14.0"]
# ///
"""Builds every sound in `rust-port/assets/audio/` plus its index, `cues.json`.

    uv run tools/audio/make_audio.py                 # everything, about ten seconds
    uv run tools/audio/make_audio.py basic1 cash     # just these, index untouched

Everything is synthesized from the code in this folder; there are no samples.
Follow up with `check_audio.py`.
"""

import json
import os
import re
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True

import numpy as np
import soundfile as sf

import effects
import music
import oggfile
from synthkit import SR, loudness, punch

PORT = Path(__file__).resolve().parents[2]
SCRIPTS = PORT.parent / "scripts"
OUT = PORT / "assets" / "audio"
MAIN = "scripts/Main timeline.as"
MENU = "scripts/Library/!MainMenu/mainmenu.as"

# Flash volumes are linear amplitude. BGM_MULT is 0.75; in flight another 0.7 applies.
BGM = 0.75
FLIGHT = 0.525
STYLES = {"basic": 1, "rock": 2, "surf": 3, "funk": 4, "techno": 5, "hiphop": 6, "smooth": 7, "old": 8}
SPEEDS = {1: "at speeds below about 75", 2: "at speeds of about 75 to 150", 3: "at speeds above about 150"}

# cue: (when it plays, volume, note about the volume or None)
MUSIC = {
    "basic_theme1": ("Main menu, from the title slam or the first click", BGM, None),
    "basic_theme2": ("Shop (`bgm_shop`; every flight style maps to this shop theme)", BGM, None),
    "bonus_shop": ("Bonus point shop, on channel 0", BGM, "fades out while a music style is previewed on channel 1"),
    "victory1": ("Results, day's cash below result_threshold1", BGM, None),
    "victory2": ("Results, day's cash below result_threshold2", BGM, None),
    "victory3": ("Results, day's cash at or above result_threshold2", BGM, None),
}
SOUNDS = {
    "beep1": ("Pointer enters a game mode button", 1, None),
    "beep2": ("Menu button released", 1, None),
    "cash": ("Shop purchase or upgrade", 1, None),
    "equip": ("Owned item equipped in the shop", 1, None),
    "pop1": ("Achievement or medal banner appears", 1, None),
    "title_crash": ("Title slams into place, menu frame 79", 1, None),
    "LBG_drums": ("Studio logo, frame 2", 0.7, None),
    "slide_light_LOOP": ("First tick of the ramp slide; stopped by stopSfx() on takeoff", 1,
                         "slideFactor = clamp((slide_vmag - 4 * acceleration) / (25 * acceleration), 0, 1), every tick"),
    "splash": ("Penguin or sleigh hits the sea, waterSplash()", 1, None),
    "ending1": ("Classic outro, frame 841", 1, None),
    "planetCrusherDeep": ("Planet crusher scene, frame 62", 1, None),
    "planetCrusherSlow": ("Planet crusher scene, frame 144", 1, None),
    "radioTransmissionStart": ("Supply drop secret, frame 11", 1, "script passes 1.35, capped at full volume"),
    "rob-LocationComfirmedSendingSupplies": ("Supply drop secret, frame 42; robot voice", 1, None),
    "radioTransmissionEnd": ("Supply drop secret, frame 142", 1, None),
    "rise": ("Rise-from-the-snow secret, frame 7; graveside voice", 1, "script passes 1.45, capped at full volume"),
    "step": ("Penguin footstep in the cutscenes", 1, None),
    "Click": ("Mouse click in the cutscenes", 1, None),
    "Keyboard Enter": ("Enter key in the story outro, frame 697", 1, None),
}
LOUDER = {"STORYINTRO_droppingBooks": "SFX_MULT is 2.5 for the second drop in the story outro, 1 elsewhere"}
# Sounds the scripts never name, for moments that would otherwise be silent.
EXTRAS = {
    "boost_rocket_LOOP": ("Suggested: while a rocket boost burns", 0.8),
    "boost_propeller_LOOP": ("Suggested: while the Propulsor or canned air runs", 0.6),
    "boom1": ("Suggested: Dyna-MIGHT payload (5) detonates", 1),
    "boom2": ("Suggested: C4 payload (6) detonates", 1),
    "boom3": ("Suggested: Nuclear Warhead payload (7) detonates", 1),
    "crash_snow": ("Suggested: hitting a snowman, snowpile, snow hill or the ground", 0.9),
    "crash_ice": ("Suggested: hitting the iceberg", 0.9),
    "crash_wall": ("Suggested: The Wall is destroyed", 1),
}


def script_lines():
    """Every live line that names a sound: {cue: {script: [line numbers]}}."""
    found = {}
    call = re.compile(r'(?:playSfx|playBgm|loadBgm|attachSound)\("([^"]+)"')
    for path in sorted(SCRIPTS.rglob("*.as")):
        text = path.read_text(encoding="utf-8", errors="replace")
        for number, line in enumerate(text.splitlines(), 1):
            for name in call.findall(line.split("//")[0]):
                where = found.setdefault(name.removesuffix(".wav"), {})
                where.setdefault(path.relative_to(PORT.parent).as_posix(), []).append(number)
    return found


def line_of(pattern):
    lines = (PORT.parent / MAIN).read_text(encoding="utf-8", errors="replace").splitlines()
    return [i for i, line in enumerate(lines, 1) if re.search(pattern, line)]


def index():
    """cues.json entries in play order, without the measurements."""
    lines = script_lines()
    entries = []

    def add(cue, when, volume, note=None, loop=False, kind="sfx", where=None, **more):
        entry = {"cue": cue, "file": f"{cue}.ogg", "kind": kind, "loop": loop, "volume": volume,
                 "when": when, "scripts": where or lines.get(cue, {})}
        if note:
            entry["volume_rule"] = note
        entries.append(entry | more)

    tables = {MAIN: line_of(r"^loadBgm\(bgm_flight") + line_of(r"^musicFlight = ") + line_of(r"^\tmusicPreview\(|musicPreview\(_root")}
    for style, slot in STYLES.items():
        for layer in (1, 2, 3):
            when = f"Flight music style {slot} ({style}), layer {layer}: heard {SPEEDS[layer]}"
            if layer == 1:
                when += "; also previewed in the bonus shop"
            where = {MAIN: list(tables[MAIN])}
            for script, numbers in lines.get(f"{style}{layer}", {}).items():
                where[script] = numbers
            more = {"group": style, "layer": layer}
            if style + str(layer) == "old2":
                more["also"] = {"when": "Intro scene, frame 524", "volume": 0.225, "loop": True}
            if style + str(layer) == "rock2":
                more["also"] = {"when": "Intro scene, frames 1075 to 1488", "volume": 0.7125, "loop": False}
            add(f"{style}{layer}", when, FLIGHT, "changeVolume(speed) crossfades the three layers; start all three on the same sample",
                True, "music", where, **more)
    for cue, (when, volume, note) in MUSIC.items():
        where = {MAIN: line_of(r"^playBgm\(bgm_shop\)")} if cue == "basic_theme2" else None
        add(cue, when, volume, note, not cue.startswith("victory"), "music", where)
    for cue, (when, volume, note) in SOUNDS.items():
        add(cue, when, volume, note, cue.endswith("_LOOP"))
    for cue in effects.EFFECTS:
        if cue in SOUNDS or cue in EXTRAS:
            continue
        scenes = {"INTRO": "Intro", "STORYINTRO": "Story intro", "STORYOUTRO": "Story outro", "CLASSICOUTRO": "Classic outro",
                  "PACIFIST": "Pacifist outro"}
        add(cue, scenes.get(cue.split("_")[0], "Cutscenes") + " scene", 1, LOUDER.get(cue))
    for cue, (when, volume) in EXTRAS.items():
        add(cue, when, volume, None, cue.endswith("_LOOP"), extra=True)
    return entries


def build(cue):
    audio = effects.effect(cue) if cue in effects.EFFECTS else music.track(cue)
    path = OUT / f"{cue}.ogg"
    oggfile.write(path, audio, SR, 0.2 if audio.ndim == 2 else 0.35)
    decoded, _ = sf.read(path)
    measured = {
        "seconds": round(len(decoded) / SR, 3), "samples": len(decoded), "channels": audio.ndim,
        "peak_dbfs": round(float(20 * np.log10(np.abs(decoded).max())), 1),
    }
    if audio.ndim == 2:
        measured["lufs"] = round(float(loudness(decoded)), 1)
    else:
        measured["punch_db"] = round(float(punch(decoded)), 1)
    return measured


def main():
    wanted = sys.argv[1:]
    entries = index()
    cues = [e["cue"] for e in entries]
    unknown = set(wanted) - set(cues)
    if unknown:
        sys.exit(f"unknown cues: {', '.join(sorted(unknown))}")
    OUT.mkdir(parents=True, exist_ok=True)
    chosen = wanted or cues
    with ProcessPoolExecutor(max(1, (os.cpu_count() or 2) - 2)) as pool:
        measured = dict(zip(chosen, pool.map(build, chosen)))
    if wanted:
        for cue in chosen:
            print(cue, measured[cue])
        return
    document = {
        "about": "Original synthesized audio, no samples or third-party material. Built by tools/audio/make_audio.py; edit that, not this.",
        "volume": "Linear gain at full volume settings, from the original scripts. Files leave headroom for SFX_MULT up to 1.7.",
        "cues": [e | measured[e["cue"]] for e in entries],
    }
    (OUT / "cues.json").write_text(json.dumps(document, indent=1, ensure_ascii=False) + "\n")
    size = sum(f.stat().st_size for f in OUT.glob("*.ogg"))
    print(f"{len(cues)} cues, {size / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
