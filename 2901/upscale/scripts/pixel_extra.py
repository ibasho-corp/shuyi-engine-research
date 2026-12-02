"""Extra pixel-art numbers: pixels that differ from nearest at the same scale,
and how far neural outputs stray from the source palette."""
import json, pathlib
import numpy as np
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[2]
PX = ROOT / "target" / "images" / "upscale" / "pixel"
SRC = {"tiles": "target/images/set/hello-grid-tiles.png", "shore": "target/images/set/shore-corners.png",
       "options": "target/images/set/hello-grid-options.png", "atlas": "target/images/set/font-atlas.png"}
SCALE = {"epx-x2": 2, "scale3x-x3": 3, "epx-x4": 4, "mmpx-x2": 2, "realesrgan-anime6b-x4": 4,
         "realesr-animevideov3-x4": 4, "realcugan-up2x-nodenoise-x2": 2}
out = {}
for m, f in SCALE.items():
    for n, rel in SRC.items():
        a = np.asarray(Image.open(PX / m / f"{n}.png").convert("RGBA")).astype(int)
        near = np.asarray(Image.open(PX / f"nearest-x{f}" / f"{n}.png").convert("RGBA")).astype(int)
        diff = (a != near).any(axis=2)
        src = np.asarray(Image.open(ROOT / rel).convert("RGBA")).astype(int)
        pal = np.unique(src.reshape(-1, 4)[:, :3], axis=0)  # source RGB palette
        vis = a[..., 3] > 0
        rgb = a[..., :3][vis].reshape(-1, 1, 3)
        dist = np.abs(rgb - pal[None, :, :]).max(axis=2).min(axis=1)  # L-inf to nearest palette colour
        out.setdefault(m, {})[n] = {
            "pct_pixels_differing_from_nearest": round(100 * diff.mean(), 2),
            "visible_pct_within_2_levels_of_palette": round(100 * (dist <= 2).mean(), 2),
            "visible_pct_more_than_16_levels_off": round(100 * (dist > 16).mean(), 2),
            "max_levels_off": int(dist.max()),
        }
print(json.dumps(out, indent=1))
