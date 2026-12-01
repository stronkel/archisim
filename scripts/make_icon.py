"""Draws ArchiSim's application icon (an original design, W6): a north
arrow whose arms have come down to its feet, so it reads as an A pointing
north, in paper on an ink tile. Writes crates/archisim-app/assets/icon.png
(1024 × 1024), from which the macOS .icns and the window icon are made, and
crates/archisim-app/assets/icon.ico (16 to 256 px) for Windows: the
program's icon in Explorer, the taskbar and the installer, and the icon of
.archisim files. The same drawing is the mark of the top bar and the start
screen (`app/logo.rs`: keep the outline there and here in step).

    python3 scripts/make_icon.py        # requires Pillow
"""
from pathlib import Path
from PIL import Image, ImageDraw

S = 4  # supersampling
N = 1024 * S
INK = (18, 18, 18, 255)
PAPER = (244, 242, 236, 255)

# The mark in a 100 square, as in app/logo.rs.
TIP = (50.0, 6.0)
RIGHT_FLANK = [(53.12, 42.66), (59.72, 60.7), (80.0, 88.0)]
BASE_RIGHT = [(60.5, 74.0), (50.0, 72.0)]
BASE_LEFT = [(39.5, 74.0), (20.0, 88.0)]
LEFT_FLANK = [(40.28, 60.7), (46.88, 42.66), (50.0, 6.0)]


def outline(steps=64):
    out = [TIP]

    def cubic(p0, c):
        p = [p0] + c
        for i in range(1, steps + 1):
            t = i / steps
            u = 1 - t
            w = [u ** 3, 3 * u * u * t, 3 * u * t * t, t ** 3]
            out.append((sum(w[k] * p[k][0] for k in range(4)), sum(w[k] * p[k][1] for k in range(4))))

    def quad(p0, c):
        p = [p0] + c
        for i in range(1, steps + 1):
            t = i / steps
            u = 1 - t
            w = [u * u, 2 * u * t, t * t]
            out.append((sum(w[k] * p[k][0] for k in range(3)), sum(w[k] * p[k][1] for k in range(3))))

    cubic(TIP, RIGHT_FLANK)
    quad(RIGHT_FLANK[2], BASE_RIGHT)
    quad(BASE_RIGHT[1], BASE_LEFT)
    cubic(BASE_LEFT[1], LEFT_FLANK)
    return out[:-1]


def icon(share):
    """The icon at 1024 px, the mark taking `share` of the tile."""
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # Tile: macOS icon grid, 824 px square with ~185 px corner radius.
    d.rounded_rectangle([100 * S, 100 * S, 924 * S, 924 * S], radius=185 * S, fill=INK)
    size = 824 * share
    x0 = y0 = 100 + 824 * (1 - share) / 2
    d.polygon([((x0 + x * size / 100) * S, (y0 + y * size / 100) * S) for x, y in outline()], fill=PAPER)
    return img.resize((1024, 1024), Image.LANCZOS)


# Large sizes with the mark at 68 % of the tile; below 48 px it grows to
# 80 %, or its fine tip vanishes (app/logo.rs does the same).
out = icon(0.68)
small = icon(0.8)
path = Path(__file__).resolve().parent.parent / "crates/archisim-app/assets/icon.png"
out.save(path, optimize=True)
print(path)
ico = path.with_suffix(".ico")
sizes = [16, 24, 32, 48, 64, 128, 256]
frames = [(small if n < 48 else out).resize((n, n), Image.LANCZOS) for n in sizes]
frames[-1].save(ico, sizes=[(n, n) for n in sizes], append_images=frames[:-1])
print(ico)
