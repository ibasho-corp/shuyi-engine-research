"""Steady-state GPU timing: per picture, best of 3 runs after a warm-up at that size.
Also: how many output bytes differ between two fp32 GPU runs (all 15 pictures)."""
import json, pathlib, time
import numpy as np, torch
from PIL import Image
from spandrel import ImageModelDescriptor, ModelLoader

ROOT = pathlib.Path(__file__).resolve().parents[2]
SET = ROOT / "target" / "images" / "set"
W = ROOT / "upscale" / "weights"
IDS = ("zonked-foggy kutejnikov-ruins zonked-breeze zonked-canyon codeinferno-halloween cole-oxbow hiroshige-shono "
       "duncanson-kashmir zonked-portrait wesnoth-gwiti pauliuw-demon hyptosis-faces vermeer-study boucher-head sharaku-oniji").split()
MODELS = [("realesrgan-anime6b", "RealESRGAN_x4plus_anime_6B.pth"), ("realesr-animevideov3", "realesr-animevideov3.pth"),
          ("realcugan-up2x-nodenoise", "up2x-latest-no-denoise.pth")]

def shrink(pid, f):
    im = Image.open(SET / f"{pid}.png").convert("RGBA"); w, h = im.size
    return im.crop((0, 0, w // f * f, h // f * f)).reduce(f)

def tens(im):
    return torch.from_numpy(np.asarray(im.convert("RGB"), dtype=np.float32) / 255).permute(2, 0, 1)[None].cuda()

def u8(y):
    return (y[0].float().clamp(0, 1).permute(1, 2, 0).cpu().numpy() * 255).round().astype(np.uint8)

rep = {}
for name, wf in MODELS:
    m = ModelLoader().load_from_file(str(W / wf)); assert isinstance(m, ImageModelDescriptor)
    f = m.scale; m.cuda().eval()
    r = {}
    for dtype in (torch.float32, torch.float16):
        m.to(dtype)
        tot_t = tot_mp = 0.0
        diffs = {}
        for pid in IDS:
            x = tens(shrink(pid, f)).to(dtype)
            best = 1e9; outs = []
            with torch.inference_mode():
                m(x); torch.cuda.synchronize()
                for _ in range(3):
                    torch.cuda.synchronize(); t0 = time.perf_counter(); y = m(x); torch.cuda.synchronize()
                    best = min(best, time.perf_counter() - t0); outs.append(u8(y))
            d = np.abs(outs[0].astype(int) - outs[1].astype(int))
            diffs[pid] = [int((d > 0).any(axis=2).sum()), int(d.max())]
            tot_t += best; tot_mp += x.shape[2] * x.shape[3] * f * f / 1e6
        r[str(dtype).split(".")[-1]] = {"ms_per_out_mp": round(1000 * tot_t / tot_mp, 2), "total_s": round(tot_t, 4), "out_mp": round(tot_mp, 3),
                                         "rerun_diff_pixels_total": sum(v[0] for v in diffs.values()), "rerun_max_abs": max(v[1] for v in diffs.values())}
    rep[name] = r
    del m; torch.cuda.empty_cache()
print(json.dumps(rep, indent=1))
