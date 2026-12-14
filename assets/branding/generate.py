#!/usr/bin/env python3
"""Generate the Kupu OS pixel butterfly from a 16x16 grid.

Original artwork, CC0-1.0. Requires Pillow.
"""
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 16
OUT = (10, 10, 35, 255)
BODY = (10, 10, 35, 255)
BLUE = (0, 0, 128, 255)
MID = (16, 132, 208, 255)
LIGHT = (126, 200, 227, 255)
GOLD = (242, 193, 78, 255)

HERE = Path(__file__).parent


def draw() -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    upper_left = [(7, 4), (5, 2), (2, 2), (1, 5), (2, 7), (6, 7)]
    upper_right = [(SIZE - 1 - x, y) for x, y in upper_left]
    lower_left = [(7, 8), (5, 8), (2, 10), (3, 13), (6, 12), (7, 10)]
    lower_right = [(SIZE - 1 - x, y) for x, y in lower_left]

    for poly in (upper_left, upper_right, lower_left, lower_right):
        d.polygon(poly, fill=BLUE, outline=OUT)

    d.rectangle([3, 3, 5, 4], fill=MID)
    d.rectangle([10, 3, 12, 4], fill=MID)
    d.rectangle([3, 9, 4, 10], fill=MID)
    d.rectangle([11, 9, 12, 10], fill=MID)

    d.point((3, 6), fill=LIGHT)
    d.point((12, 6), fill=LIGHT)
    d.point((5, 10), fill=LIGHT)
    d.point((10, 10), fill=LIGHT)

    d.rectangle([7, 3, 8, 12], fill=BODY)
    d.rectangle([7, 4, 7, 11], fill=GOLD)
    d.rectangle([7, 2, 8, 3], fill=BODY)
    d.line([(7, 2), (5, 0)], fill=OUT)
    d.line([(8, 2), (10, 0)], fill=OUT)
    return img


def write_xpm(img: Image.Image) -> None:
    px = img.load()
    palette: dict[tuple[int, int, int, int], str] = {}
    symbols = "abcdefghijklmnopqrstuvwxyz"
    rows = []
    for y in range(SIZE):
        row = []
        for x in range(SIZE):
            color = px[x, y]
            if color not in palette:
                palette[color] = symbols[len(palette)]
            row.append(palette[color])
        rows.append("".join(row))

    header = ['/* XPM */', 'static char *kupu_logo[] = {', f'"{SIZE} {SIZE} {len(palette)} 1",']
    for color, sym in palette.items():
        name = "None" if color[3] == 0 else "#{:02X}{:02X}{:02X}".format(*color[:3])
        header.append(f'"{sym} c {name}",')
    header.extend(f'"{r}",' for r in rows)
    header.append("};")
    (HERE / "kupu-logo.xpm").write_text("\n".join(header) + "\n")


def write_svg(img: Image.Image) -> None:
    px = img.load()
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 16 16"',
        ' shape-rendering="crispEdges" role="img" aria-label="Kupu OS butterfly">',
    ]
    for y in range(SIZE):
        for x in range(SIZE):
            r, g, b, a = px[x, y]
            if a == 0:
                continue
            parts.append(
                f'<rect x="{x}" y="{y}" width="1" height="1" fill="#{r:02x}{g:02x}{b:02x}"/>'
            )
    parts.append("</svg>")
    (HERE / "kupu-logo.svg").write_text("\n".join(parts) + "\n")


def main() -> None:
    img = draw()
    write_xpm(img)
    write_svg(img)
    for size in (16, 32, 128):
        img.resize((size, size), Image.Resampling.NEAREST).save(HERE / f"kupu-{size}.png")
    img.resize((256, 256), Image.Resampling.NEAREST).save(HERE / "kupu-preview.png")


if __name__ == "__main__":
    main()
