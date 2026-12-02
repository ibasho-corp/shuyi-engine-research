"""Side-by-side crops of the engine's own art for the 2901 report.

Each figure: four panels left to right, 8 px black gaps, all at 4x:
nearest, EPX x4 (Scale2x twice), Real-ESRGAN anime_6B, realesr-animevideov3.
Transparent pixels are composited over flat grey (128, 128, 128).

Usage: python figures.py
"""

import pathlib

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[2]
PX = ROOT / "target" / "images" / "upscale" / "pixel"
FIG = ROOT / "figures"
PANELS = ["nearest-x4", "epx-x4", "realesrgan-anime6b-x4", "realesr-animevideov3-x4"]
F = 4
GAP = 8

# name -> (source crop x, y, w, h) in source pixels
CROPS = {
    "shore": (96, 40, 64, 56),
    "tiles": (24, 0, 96, 24),
    "options": (90, 78, 96, 44),
}


def panel(method: str, name: str, box) -> Image.Image:
    x, y, w, h = box
    im = Image.open(PX / method / f"{name}.png").convert("RGBA")
    im = im.crop((x * F, y * F, (x + w) * F, (y + h) * F))
    bg = Image.new("RGBA", im.size, (128, 128, 128, 255))
    return Image.alpha_composite(bg, im).convert("RGB")


def main() -> None:
    FIG.mkdir(parents=True, exist_ok=True)
    for name, box in CROPS.items():
        ps = [panel(m, name, box) for m in PANELS]
        w = sum(p.width for p in ps) + GAP * (len(ps) - 1)
        h = ps[0].height
        out = Image.new("RGB", (w, h), (0, 0, 0))
        x = 0
        for p in ps:
            out.paste(p, (x, 0))
            x += p.width + GAP
        path = FIG / f"upscale-{name}.png"
        out.save(path, optimize=True)
        print(path.name, out.size, path.stat().st_size)


if __name__ == "__main__":
    main()
