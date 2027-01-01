# /// script
# requires-python = ">=3.10"
# dependencies = ["resvg-py==0.6.0", "pillow", "numpy", "pyoxipng", "fonttools"]
# ///
"""Draws, renders and indexes the game's art.

    uv run tools/art/build.py                   # everything
    uv run tools/art/build.py hud ramps         # only assets whose path starts with these
    uv run tools/art/build.py --sheets DIR ...  # also write contact sheets to DIR

`draw_*.py` hold the drawings. Their SVGs go to `tools/art/svg/`, the PNGs to `assets/art/` at
twice the stage size, and `assets/art/index.json` lists every image with its size and anchor.
"""
import importlib
import io
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import artkit  # noqa: E402
import pack  # noqa: E402

ART = HERE.parents[1] / "assets" / "art"
FONTS = ART.parent / "fonts"
SVG = HERE / "svg"
MODULES = sorted(p.stem for p in HERE.glob("draw_*.py"))


def render(job):
    import oxipng
    import resvg_py
    from PIL import Image

    name, scale, width, height = job
    svg = (SVG / name).with_suffix(".svg").read_text()
    png = resvg_py.svg_to_bytes(svg_string=svg, zoom=scale, skip_system_fonts=True, resources_dir=str(ART),
                                font_files=[str(f) for f in sorted(FONTS.glob("*.ttf"))])
    img = Image.open(io.BytesIO(bytes(png)))
    if img.mode == "RGBA" and img.getextrema()[3][0] == 255:
        img = img.convert("RGB")
    out = ART / name
    out.parent.mkdir(parents=True, exist_ok=True)
    buf = io.BytesIO()
    img.save(buf, "PNG")
    out.write_bytes(oxipng.optimize_from_memory(buf.getvalue(), level=2))
    return name, img.size


def main(argv):
    sheets = None
    if "--sheets" in argv:
        k = argv.index("--sheets")
        sheets = Path(argv[k + 1])
        del argv[k:k + 2]
    pack_entries = pack.build(ART)
    for m in MODULES:
        importlib.import_module(m)
    chosen = [a for p, a in artkit.ASSETS.items() if not argv or p.startswith(tuple(argv))]
    jobs = []
    for a in chosen:
        f = (SVG / a.path).with_suffix(".svg")
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(a.svg())
        jobs.append((a.path, a.scale, a.w * a.cols, a.h * -(-len(a.body) // a.cols)))
    with ProcessPoolExecutor() as pool:
        for name, size in pool.map(render, jobs):
            if argv:
                print(name, *size)
    write_index(pack_entries)
    if sheets:
        import sheets as contact
        contact.write(chosen, ART, sheets)


def write_index(pack_entries):
    entries = dict(pack_entries)
    for a in artkit.ASSETS.values():
        frames = len(a.body)
        e = {"size": [a.w, a.h], "anchor": [round(v, 2) for v in a.anchor],
             "frames": {"count": frames, "columns": a.cols}, "use": a.use}
        entries[a.path] = e | a.extra
    lines = [f"    {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}" for k, v in sorted(entries.items())]
    scenes = ",\n".join(f"    {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}" for k, v in artkit.SCENES.items())
    about = {
        "size": "size of one frame on the 640x480 stage, in Flash pixels (Y down)",
        "anchor": "the asset's (0, 0) point, in Flash pixels from the frame's top left corner",
        "frames": "sprite strip: frames run left to right, then down, `columns` per row",
        "layout": "live parts drawn by the game (needles, fills, text), in Flash pixels from the anchor",
        "scenes": "storyboards: what each cutscene shows between the sound cues in scripts/Library/!Cutscenes; "
                  "`shots` run from `frame` to the next shot, actors move from `at` to `to`, "
                  "`scale` and `rotation` are [first, last], `play` is [first, last] frame, `start`/`until` are cutscene frames",
    }
    body = (f'{{\n  "stage": [640, 480],\n  "about": {json.dumps(about)},\n'
            f'  "fonts": {json.dumps(artkit.FONTS)},\n  "images": {{\n' + ",\n".join(lines) + "\n  },\n"
            f'  "scenes": {{\n{scenes}\n  }}\n}}\n')
    json.loads(body)
    (ART / "index.json").write_text(body)


if __name__ == "__main__":
    main(sys.argv[1:])
