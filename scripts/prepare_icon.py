#!/usr/bin/env python3
"""Remove green-key artifacts from the generated source icon and export 512px PNG."""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets" / "io.github.macoscontrolcenter.popos.png"
TARGET = ROOT / "assets" / "io.github.macoscontrolcenter.popos-512.png"

image = Image.open(SOURCE).convert("RGBA")
pixels = image.load()
for y in range(image.height):
    for x in range(image.width):
        red, green, blue, alpha = pixels[x, y]
        is_green_key = green > 90 and green > red * 1.22 and green > blue * 1.16
        if is_green_key:
            pixels[x, y] = (red, green, blue, 0)

alpha = image.getchannel("A")
bbox = alpha.getbbox()
if bbox is None:
    raise SystemExit("Icon source became fully transparent")

subject = image.crop(bbox)
margin = max(subject.width, subject.height) // 24
canvas_size = max(subject.width, subject.height) + margin * 2
canvas = Image.new("RGBA", (canvas_size, canvas_size), (0, 0, 0, 0))
canvas.alpha_composite(
    subject,
    ((canvas_size - subject.width) // 2, (canvas_size - subject.height) // 2),
)
canvas.resize((512, 512), Image.Resampling.LANCZOS).save(TARGET, optimize=True)
print(TARGET)
