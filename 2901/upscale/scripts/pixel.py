"""Ticket 2901 pixel-art run on the engine's own art: nearest, EPX/Scale2x,
Scale3x (written from the rules at scale2x.it/algorithm), MMPX (a Python port
of the MIT-licensed JavaScript in the MMPX paper's supplement,
Copyright 2020 Morgan McGuire & Mara Gagiu), and neural models; counts the
colours of every result.

Usage: python pixel.py
"""

import json
import pathlib
import time

import numpy as np
import torch
from PIL import Image
from spandrel import ImageModelDescriptor, ModelLoader

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "images" / "upscale" / "pixel"
SCRATCH = ROOT / "upscale"
WEIGHTS = SCRATCH / "weights"

SOURCES = {
    "tiles": ROOT / "target" / "images" / "set" / "hello-grid-tiles.png",
    "shore": ROOT / "target" / "images" / "set" / "shore-corners.png",
    "options": ROOT / "target" / "images" / "set" / "hello-grid-options.png",
    "atlas": ROOT / "target" / "images" / "set" / "font-atlas.png",
}

MODELS = [
    ("realesrgan-anime6b", WEIGHTS / "RealESRGAN_x4plus_anime_6B.pth"),
    ("realesr-animevideov3", WEIGHTS / "realesr-animevideov3.pth"),
    ("realcugan-up2x-nodenoise", WEIGHTS / "up2x-latest-no-denoise.pth"),
]


# ---- packing: R | G<<8 | B<<16 | A<<24, as a canvas Uint32 on little-endian ----

def pack(im: Image.Image) -> np.ndarray:
    a = np.asarray(im.convert("RGBA"), dtype=np.uint32)
    return a[..., 0] | (a[..., 1] << 8) | (a[..., 2] << 16) | (a[..., 3] << 24)


def unpack(p: np.ndarray) -> Image.Image:
    a = np.stack([(p >> s) & 0xFF for s in (0, 8, 16, 24)], axis=-1).astype(np.uint8)
    return Image.fromarray(a, "RGBA")


# ---- nearest ----

def nearest(p: np.ndarray, f: int) -> np.ndarray:
    return np.repeat(np.repeat(p, f, axis=0), f, axis=1)


# ---- EPX / Scale2x and Scale3x, from https://www.scale2x.it/algorithm ----
#   A B C
#   D E F
#   G H I      edges clamp to the border

def neighbours(p: np.ndarray):
    q = np.pad(p, 1, mode="edge")
    A, B, C = q[:-2, :-2], q[:-2, 1:-1], q[:-2, 2:]
    D, E, F = q[1:-1, :-2], q[1:-1, 1:-1], q[1:-1, 2:]
    G, H, I = q[2:, :-2], q[2:, 1:-1], q[2:, 2:]
    return A, B, C, D, E, F, G, H, I


def scale2x(p: np.ndarray) -> np.ndarray:
    _, B, _, D, E, F, _, H, _ = neighbours(p)
    ok = (B != H) & (D != F)
    e0 = np.where(ok & (D == B), D, E)
    e1 = np.where(ok & (B == F), F, E)
    e2 = np.where(ok & (D == H), D, E)
    e3 = np.where(ok & (H == F), F, E)
    h, w = p.shape
    out = np.empty((2 * h, 2 * w), dtype=p.dtype)
    out[0::2, 0::2], out[0::2, 1::2] = e0, e1
    out[1::2, 0::2], out[1::2, 1::2] = e2, e3
    return out


def scale3x(p: np.ndarray) -> np.ndarray:
    A, B, C, D, E, F, G, H, I = neighbours(p)
    ok = (B != H) & (D != F)
    e = [
        np.where(ok & (D == B), D, E),
        np.where(ok & (((D == B) & (E != C)) | ((B == F) & (E != A))), B, E),
        np.where(ok & (B == F), F, E),
        np.where(ok & (((D == B) & (E != G)) | ((D == H) & (E != A))), D, E),
        E,
        np.where(ok & (((B == F) & (E != I)) | ((H == F) & (E != C))), F, E),
        np.where(ok & (D == H), D, E),
        np.where(ok & (((D == H) & (E != I)) | ((H == F) & (E != G))), H, E),
        np.where(ok & (H == F), F, E),
    ]
    h, w = p.shape
    out = np.empty((3 * h, 3 * w), dtype=p.dtype)
    for k in range(9):
        out[k // 3::3, k % 3::3] = e[k]
    return out


# ---- MMPX, port of runMMPX2X from the MMPX supplement's js-demo.html (MIT) ----

def mmpx(p: np.ndarray) -> np.ndarray:
    hgt, wid = p.shape
    s = p.tolist()

    def src(x, y):
        x = 0 if x < 0 else (wid - 1 if x >= wid else x)
        y = 0 if y < 0 else (hgt - 1 if y >= hgt else y)
        return s[y][x]

    def luma(c):
        alpha = (c >> 24) & 0xFF
        return (((c >> 16) & 0xFF) + ((c >> 8) & 0xFF) + (c & 0xFF) + 1) * (256 - alpha)

    out = np.empty((2 * hgt, 2 * wid), dtype=np.uint32)
    for y in range(hgt):
        for x in range(wid):
            A, B, C = src(x - 1, y - 1), src(x, y - 1), src(x + 1, y - 1)
            D, E, F = src(x - 1, y), src(x, y), src(x + 1, y)
            G, H, I = src(x - 1, y + 1), src(x, y + 1), src(x + 1, y + 1)
            Q, R = src(x - 2, y), src(x + 2, y)
            J = K = L = M = E
            if not (A == E and B == E and C == E and D == E and F == E and G == E and H == E and I == E):
                P, S = src(x, y - 2), src(x, y + 2)
                Bl, Dl, El, Fl, Hl = luma(B), luma(D), luma(E), luma(F), luma(H)

                # 1:1 slopes
                if (D == B and D != H and D != F) and (El >= Dl or E == A) and (E in (A, C, G)) and ((El < Dl) or A != D or E != P or E != Q):
                    J = D
                if (B == F and B != D and B != H) and (El >= Bl or E == C) and (E in (A, C, I)) and ((El < Bl) or C != B or E != P or E != R):
                    K = B
                if (H == D and H != F and H != B) and (El >= Hl or E == G) and (E in (A, G, I)) and ((El < Hl) or G != H or E != S or E != Q):
                    L = H
                if (F == H and F != B and F != D) and (El >= Fl or E == I) and (E in (C, G, I)) and ((El < Fl) or I != H or E != R or E != S):
                    M = F

                # intersections
                if (E != F and E == C == I == D == Q and F == B == H) and (F != src(x + 3, y)):
                    K = M = F
                if (E != D and E == A == G == F == R and D == B == H) and (D != src(x - 3, y)):
                    J = L = D
                if (E != H and E == G == I == B == P and H == D == F) and (H != src(x, y + 3)):
                    L = M = H
                if (E != B and E == A == C == H == S and B == D == F) and (B != src(x, y - 3)):
                    J = K = B

                # tips of bright triangles on dark backgrounds
                if Bl < El and E == G == H == I == S and E not in (A, D, C, F):
                    J = K = B
                if Hl < El and E == A == B == C == P and E not in (D, G, I, F):
                    L = M = H
                if Fl < El and E == A == D == G == Q and E not in (B, C, I, H):
                    K = M = F
                if Dl < El and E == C == F == I == R and E not in (B, A, G, H):
                    J = L = D

                # 2:1 slopes
                if H != B:
                    if H != A and H != E and H != C:
                        if H == G == F == R and H != D and H != src(x + 2, y - 1):
                            L = M
                        if H == I == D == Q and H != F and H != src(x - 2, y - 1):
                            M = L
                    if B != I and B != G and B != E:
                        if B == A == F == R and B != D and B != src(x + 2, y + 1):
                            J = K
                        if B == C == D == Q and B != F and B != src(x - 2, y + 1):
                            K = J
                if F != D:
                    if D != I and D != E and D != C:
                        if D == A == H == S and D != B and D != src(x + 1, y + 2):
                            J = L
                        if D == G == B == P and D != H and D != src(x + 1, y - 2):
                            L = J
                    if F != E and F != A and F != G:
                        if F == C == H == S and F != B and F != src(x - 1, y + 2):
                            K = M
                        if F == I == B == P and F != H and F != src(x - 1, y - 2):
                            M = K
            out[2 * y, 2 * x] = J
            out[2 * y, 2 * x + 1] = K
            out[2 * y + 1, 2 * x] = L
            out[2 * y + 1, 2 * x + 1] = M
    return out


# ---- colour counts ----

def colours(out: np.ndarray, palette: set) -> dict:
    flat = out.reshape(-1)
    uniq, counts = np.unique(flat, return_counts=True)
    alpha = (flat >> 24) & 0xFF
    rgb_visible = np.unique(flat[alpha > 0] & 0xFFFFFF)
    new = [int(u) for u in uniq if int(u) not in palette]
    new_px = int(sum(int(c) for u, c in zip(uniq, counts) if int(u) not in palette))
    return {
        "size": [int(out.shape[1]), int(out.shape[0])],
        "rgba_colours": int(len(uniq)),
        "rgb_colours_where_alpha_gt_0": int(len(rgb_visible)),
        "alpha_values": int(len(np.unique(alpha))),
        "rgba_colours_not_in_source": len(new),
        "pixels_not_in_source_palette_pct": round(100.0 * new_px / flat.size, 2),
        "keeps_palette": len(new) == 0,
    }


def save(p: np.ndarray, method: str, name: str) -> None:
    path = OUT / method / f"{name}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    unpack(p).save(path)


def main() -> None:
    report = {"sources": {}, "results": {}}
    srcs = {}
    for name, path in SOURCES.items():
        p = pack(Image.open(path))
        srcs[name] = p
        report["sources"][name] = {"path": str(path.relative_to(ROOT)).replace("\\", "/"), **colours(p, set(int(v) for v in np.unique(p)))}

    classic = {
        "nearest-x2": lambda p: nearest(p, 2),
        "nearest-x3": lambda p: nearest(p, 3),
        "nearest-x4": lambda p: nearest(p, 4),
        "epx-x2": scale2x,
        "scale3x-x3": scale3x,
        "epx-x4": lambda p: scale2x(scale2x(p)),
        "mmpx-x2": mmpx,
    }
    for method, fn in classic.items():
        for name, p in srcs.items():
            t0 = time.perf_counter()
            out = fn(p)
            dt = time.perf_counter() - t0
            save(out, method, name)
            pal = set(int(v) for v in np.unique(p))
            report["results"].setdefault(method, {})[name] = {**colours(out, pal), "cpu_s_python": round(dt, 4)}

    for mname, wpath in MODELS:
        model = ModelLoader().load_from_file(str(wpath))
        assert isinstance(model, ImageModelDescriptor)
        f = model.scale
        model.cuda().eval()
        method = f"{mname}-x{f}"
        for name, p in srcs.items():
            im = unpack(p)
            rgb = np.asarray(im.convert("RGB"), dtype=np.float32) / 255.0
            x = torch.from_numpy(rgb).permute(2, 0, 1).unsqueeze(0).cuda()
            with torch.inference_mode():
                y = model(x)
            rgb8 = (y[0].clamp(0, 1).permute(1, 2, 0).cpu().numpy() * 255.0).round().astype(np.uint8)
            # alpha: nearest-neighbour, to keep the pixel-art mask hard
            alpha = np.asarray(im.getchannel("A").resize((im.width * f, im.height * f), Image.NEAREST))
            rgba = np.dstack([rgb8, alpha]).astype(np.uint32)
            out = rgba[..., 0] | (rgba[..., 1] << 8) | (rgba[..., 2] << 16) | (rgba[..., 3] << 24)
            save(out, method, name)
            pal = set(int(v) for v in np.unique(p))
            report["results"].setdefault(method, {})[name] = colours(out, pal)
        del model
        torch.cuda.empty_cache()

    (SCRATCH / "pixel-report.json").write_text(json.dumps(report, indent=2), encoding="utf-8", newline="\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
