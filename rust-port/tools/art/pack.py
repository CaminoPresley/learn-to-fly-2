"""Resizes the author's 1024px pack to the sizes the game can show, and describes it for the index.

The originals are not in this repository. Unzip `learn-to-fly-2-art-renders.zip` (see
`docs/art-renders/`) and set `LTF2_ART_PACK` to its `1024` folder to run this step again; without
it the resized files already in `assets/art` are kept.
"""
import os
from pathlib import Path

GEAR = "icon for the shop, catalog pages and cards; art fills the middle 81%"
RULES = {
    # folder: (longest side in px, stage size of the full square canvas, use)
    "sleighs": (384, 128, GEAR),
    "gliders": (384, 128, GEAR),
    "boosts": (384, 128, GEAR),
    "payloads": (384, 128, GEAR),
    "bonus-upgrades": (320, 80, "Bonus Shop item, one image per owned level"),
    "medals": (320, 60, "medal in the medal box (60px), its hint panel (120px) and the medal pop-up"),
    "players": (512, 128, "front view of the character for menus; see player/ for the flight sprites"),
    "obstacles": (1024, 0, ""),
}
# Stage width of the square canvas and where the obstacle's own (0, 0) sits in it, so that the art
# fills `OBSTACLES[..].bounds` in `crates/core/src/flight/placement.rs`. Wreckage stands on the
# same line at the scale of the intact picture; the pack blew the snowman's up to fill its canvas.
OBSTACLES = {
    "snowman": (58.7, .4995, .702), "snowman-special": (53.9, .4995, .6836), "snowman-kill": (36.9, .5, .33),
    "snowpile": (333.9, .498, .6887), "snowpile-kill": (333.9, .4995, .5168), "snowpile-overkill": (333.9, .4995, .4973),
    "snow-hill": (745.8, .5, .7974), "snow-hill-kill": (745.8, .5, .562), "snow-hill-overkillsmall": (745.8, .5, .5308),
}
REDRAWN = {"iceberg", "the-wall"}  # by draw_world.py, sharp at their stage size
SMALL = {"snowman": 256, "snowman-special": 256, "snowman-kill": 256}
SOURCE = Path(os.environ.get("LTF2_ART_PACK", Path(__file__).parents[4] / "refs/learn-to-fly-2-art/1024"))


def build(art):
    from PIL import Image

    entries = {}
    for folder, (px, stage, use) in RULES.items():
        src = SOURCE / folder
        if src.is_dir():
            for f in sorted(src.glob("*.png")):
                if f.stem in REDRAWN:
                    continue
                size = SMALL.get(f.stem, px)
                img = Image.open(f).convert("RGBA")
                if size < img.width:
                    # premultiplied resize, or transparent edges turn dark
                    img = img.convert("RGBa").resize((size, size), Image.LANCZOS).convert("RGBA")
                out = art / folder / f.name
                out.parent.mkdir(parents=True, exist_ok=True)
                if not out.exists() or Image.open(out).size != img.size:
                    img.save(out, optimize=True)
        for f in sorted((art / folder).glob("*.png")):
            name = f"{folder}/{f.name}"
            if folder == "obstacles":
                if f.stem not in OBSTACLES:
                    continue
                w, ax, ay = OBSTACLES[f.stem]
                entries[name] = {"size": [w, w], "anchor": [round(w * ax, 1), round(w * ay, 1)],
                                 "frames": {"count": 1, "columns": 1}, "use": f"obstacle, {f.stem} state", "pack": True}
            else:
                entries[name] = {"size": [stage, stage], "anchor": [stage / 2, stage / 2],
                                 "frames": {"count": 1, "columns": 1}, "use": use, "pack": True}
    return entries
