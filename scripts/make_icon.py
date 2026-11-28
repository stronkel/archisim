"""Draws ArchiSim's application icon (an original design, W6): the section
of a house under a gable roof, in white on a blue tile, with one wall cut
in terracotta and hatched — what the program is about: building, cut and
drawn with its layers — and the swing of a door on the floor. Writes
crates/archisim-app/assets/icon.png (1024 × 1024), from which the macOS
.icns and the window icon are made, and crates/archisim-app/assets/icon.ico
(16 to 256 px) for Windows: the program's icon in Explorer, the taskbar and
the installer, and the icon of .archisim files. The same drawing is the
mark of the top bar and the start screen (`app/logo.rs`).

    python3 scripts/make_icon.py        # requires Pillow
"""
from pathlib import Path
from PIL import Image, ImageDraw

S = 4  # supersampling
N = 1024 * S


def px(v):
    return int(round(v * S))


def pts(*ps):
    return [(px(x), px(y)) for x, y in ps]


# The drawing, in a 1024 square; shared with app/logo.rs (keep in step).
ROOF = [(214, 500), (512, 236), (810, 500)]
ROOF_W = 64
LEFT_WALL = (318, 410, 380, 784)    # x0, y0, x1, y1
RIGHT_WALL = (644, 410, 706, 784)   # cut, in terracotta
GROUND = (220, 784, 804, 806)
DOOR_HINGE = (380, 784)
DOOR_R = 170

img = Image.new("RGBA", (N, N), (0, 0, 0, 0))

# Tile: macOS icon grid, 824 px square with ~185 px corner radius, blue
# going lighter towards the top.
tile = Image.new("RGBA", (N, N), (0, 0, 0, 0))
td = ImageDraw.Draw(tile)
top, bottom = (59, 130, 246), (29, 78, 216)
for y in range(px(100), px(924)):
    t = (y - px(100)) / (px(824))
    c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3)) + (255,)
    td.line([(0, y), (N, y)], fill=c)
mask = Image.new("L", (N, N), 0)
ImageDraw.Draw(mask).rounded_rectangle([px(100), px(100), px(924), px(924)], radius=px(185), fill=255)
img.paste(tile, (0, 0), mask)

d = ImageDraw.Draw(img)
white = (255, 255, 255, 255)
terracotta = (232, 120, 84, 255)
hatch = (255, 236, 226, 255)

# Ground and the left wall, in white.
d.rectangle([px(GROUND[0]), px(GROUND[1]), px(GROUND[2]), px(GROUND[3])], fill=white)
x0, y0, x1, y1 = LEFT_WALL
d.rectangle([px(x0), px(y0), px(x1), px(y1)], fill=white)

# The right wall, cut: terracotta with a light hatch at 45°.
x0, y0, x1, y1 = RIGHT_WALL
d.rectangle([px(x0), px(y0), px(x1), px(y1)], fill=terracotta)
hl = Image.new("RGBA", (N, N), (0, 0, 0, 0))
hd = ImageDraw.Draw(hl)
for k in range(-400, 1400, 30):
    hd.line([(px(k), px(0)), (px(k + 1024), px(1024))], fill=hatch, width=px(7))
wm = Image.new("L", (N, N), 0)
ImageDraw.Draw(wm).rectangle([px(x0), px(y0), px(x1), px(y1)], fill=255)
img.paste(hl, (0, 0), Image.composite(hl, Image.new("RGBA", (N, N)), wm).split()[3])

# The gable roof, a thick white band with square eaves.
d.line(pts(*ROOF), fill=white, width=px(ROOF_W), joint="curve")

# A door on the floor: its leaf and its swing.
hx, hy = DOOR_HINGE
r = DOOR_R
d.rectangle([px(hx), px(hy - r), px(hx + 12), px(hy)], fill=white)
d.arc([px(hx - r), px(hy - r), px(hx + r), px(hy + r)], start=270, end=360,
      fill=white, width=px(8))

out = img.resize((1024, 1024), Image.LANCZOS)
path = Path(__file__).resolve().parent.parent / "crates/archisim-app/assets/icon.png"
out.save(path, optimize=True)
print(path)
ico = path.with_suffix(".ico")
out.save(ico, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print(ico)
