"""Contact sheets for reviewing the rendered art."""
from collections import defaultdict

from PIL import Image, ImageDraw


def write(assets, art, out, cell=300, cols=6):
    out.mkdir(parents=True, exist_ok=True)
    groups = defaultdict(list)
    for a in assets:
        groups[a.path.rsplit("/", 1)[0].replace("/", "-")].append(a)
    for name, items in groups.items():
        page = Image.new("RGB", (cols * cell, -(-len(items) // cols) * (cell + 16)), "#7d9fb5")
        draw = ImageDraw.Draw(page)
        for i, a in enumerate(items):
            img = Image.open(art / a.path).convert("RGBA")
            img.thumbnail((cell - 8, cell - 8))
            x, y = (i % cols) * cell, (i // cols) * (cell + 16)
            page.paste(img, (x + (cell - img.width) // 2, y + (cell - img.height) // 2), img)
            draw.text((x + 4, y + cell), a.path.rsplit("/", 1)[1], fill="black")
        page.save(out / f"{name}.png")
