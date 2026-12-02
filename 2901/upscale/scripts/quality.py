"""Ticket 2901 upscaling quality run: shrink each set picture by the model's
factor (box average), upscale it back with each model and with two plain
baselines, write 8-bit RGBA PNGs, and time the models.

Usage: python quality.py
"""

import json
import pathlib
import time

import numpy as np
import torch
from PIL import Image
from spandrel import ImageModelDescriptor, ModelLoader

ROOT = pathlib.Path(__file__).resolve().parents[2]
SET = ROOT / "target" / "images" / "set"
OUT = ROOT / "target" / "images" / "upscale"
SCRATCH = ROOT / "upscale"
WEIGHTS = SCRATCH / "weights"

PAINTED = [
    "zonked-foggy", "kutejnikov-ruins", "zonked-breeze", "zonked-canyon",
    "codeinferno-halloween", "cole-oxbow", "hiroshige-shono", "duncanson-kashmir",
]
PORTRAIT = [
    "zonked-portrait", "wesnoth-gwiti", "pauliuw-demon", "hyptosis-faces",
    "vermeer-study", "boucher-head", "sharaku-oniji",
]
IDS = PAINTED + PORTRAIT

MODELS = [
    ("realesrgan-anime6b", WEIGHTS / "RealESRGAN_x4plus_anime_6B.pth"),
    ("realesr-animevideov3", WEIGHTS / "realesr-animevideov3.pth"),
    ("realcugan-up2x-nodenoise", WEIGHTS / "up2x-latest-no-denoise.pth"),
]


def shrink(pid: str, f: int) -> Image.Image:
    """Crop the set picture to a multiple of f from the top-left, then box-average by f."""
    im = Image.open(SET / f"{pid}.png").convert("RGBA")
    w, h = im.size
    im = im.crop((0, 0, w // f * f, h // f * f))
    return im.reduce(f)


def to_tensor(rgb: Image.Image) -> torch.Tensor:
    a = np.asarray(rgb, dtype=np.float32) / 255.0
    return torch.from_numpy(a).permute(2, 0, 1).unsqueeze(0).contiguous()


def to_rgb8(t: torch.Tensor) -> np.ndarray:
    a = t[0].float().clamp(0, 1).permute(1, 2, 0).cpu().numpy()
    return (a * 255.0).round().astype(np.uint8)


def save_rgba(rgb8: np.ndarray, alpha: Image.Image, path: pathlib.Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    rgb = Image.fromarray(rgb8, "RGB")
    assert rgb.size == alpha.size, (rgb.size, alpha.size)
    out = Image.merge("RGBA", (*rgb.split(), alpha))
    out.save(path)


def baselines() -> None:
    for f in (2, 4):
        for pid in IDS:
            small = shrink(pid, f)
            size = (small.width * f, small.height * f)
            for name, filt in (("lanczos", Image.LANCZOS), ("nearest", Image.NEAREST)):
                p = OUT / f"{name}-x{f}" / f"{pid}.png"
                p.parent.mkdir(parents=True, exist_ok=True)
                # Pillow premultiplies alpha itself when resizing RGBA with a filter other than nearest.
                small.resize(size, filt).save(p)


def sync() -> None:
    torch.cuda.synchronize()


def run_model(name: str, path: pathlib.Path, report: dict) -> None:
    model = ModelLoader().load_from_file(str(path))
    assert isinstance(model, ImageModelDescriptor)
    f = model.scale
    info = {
        "file": path.name,
        "architecture": str(model.architecture.name),
        "scale": f,
        "params": int(sum(p.numel() for p in model.model.parameters())),
        "supports_half": bool(model.supports_half),
        "size_requirements": str(model.size_requirements),
        "images": [],
    }
    model.cuda().eval()
    outdir = OUT / f"{name}-x{f}"
    inputs = {pid: shrink(pid, f) for pid in IDS}

    def forward(x: torch.Tensor) -> tuple[torch.Tensor, float]:
        sync()
        t0 = time.perf_counter()
        with torch.inference_mode():
            y = model(x)
        sync()
        return y, time.perf_counter() - t0

    # warm-up once (not timed)
    first = to_tensor(inputs[IDS[0]].convert("RGB")).cuda()
    forward(first)

    tot_t = 0.0
    tot_mp = 0.0
    outputs = {}
    for pid in IDS:
        small = inputs[pid]
        x = to_tensor(small.convert("RGB")).cuda()
        y, dt = forward(x)
        rgb8 = to_rgb8(y)
        outputs[pid] = rgb8
        size = (small.width * f, small.height * f)
        alpha = small.getchannel("A").resize(size, Image.LANCZOS)
        save_rgba(rgb8, alpha, outdir / f"{pid}.png")
        mp = size[0] * size[1] / 1e6
        tot_t += dt
        tot_mp += mp
        info["images"].append({"id": pid, "in": list(small.size), "out": list(size), "fp32_s": dt})
    info["fp32_total_s"] = tot_t
    info["out_mp"] = tot_mp
    info["fp32_ms_per_out_mp"] = 1000 * tot_t / tot_mp

    # run-to-run check on GPU: second fp32 run of two pictures, compare bytes
    rerun = {}
    for pid in ("zonked-portrait", "zonked-foggy"):
        y, _ = forward(to_tensor(inputs[pid].convert("RGB")).cuda())
        rerun[pid] = int((to_rgb8(y) != outputs[pid]).any(axis=2).sum())
    info["gpu_rerun_pixels_differing"] = rerun

    # fp16 timing (results not written), and how many output pixels differ from fp32
    if model.supports_half:
        model.half()
        forward(first.half())
        t16 = 0.0
        diff16 = {}
        for pid in IDS:
            y, dt = forward(to_tensor(inputs[pid].convert("RGB")).cuda().half())
            t16 += dt
            d = np.abs(to_rgb8(y).astype(int) - outputs[pid].astype(int))
            diff16[pid] = {"pixels_differing": int((d > 0).any(axis=2).sum()), "max_abs": int(d.max())}
        info["fp16_total_s"] = t16
        info["fp16_ms_per_out_mp"] = 1000 * t16 / tot_mp
        info["fp16_vs_fp32"] = diff16
        model.float()

    # CPU timing on two pictures for the compact model, and CPU-vs-GPU difference
    if name == "realesr-animevideov3":
        model.cpu()
        cpu = []
        for pid in ("zonked-portrait", "hiroshige-shono"):
            x = to_tensor(inputs[pid].convert("RGB"))
            with torch.inference_mode():
                model(x)  # warm-up per size
                t0 = time.perf_counter()
                y = model(x)
                dt = time.perf_counter() - t0
            mp = x.shape[2] * x.shape[3] * f * f / 1e6
            d = np.abs(to_rgb8(y).astype(int) - outputs[pid].astype(int))
            cpu.append({
                "id": pid, "out_mp": mp, "cpu_s": dt, "ms_per_out_mp": 1000 * dt / mp,
                "pixels_differing_from_gpu": int((d > 0).any(axis=2).sum()),
                "max_abs_vs_gpu": int(d.max()),
                "threads": torch.get_num_threads(),
            })
        info["cpu"] = cpu

    report[name] = info
    del model
    torch.cuda.empty_cache()


def main() -> None:
    report = {
        "torch": torch.__version__,
        "cuda": torch.version.cuda,
        "cudnn": torch.backends.cudnn.version(),
        "gpu": torch.cuda.get_device_name(0),
        "cudnn_allow_tf32": torch.backends.cudnn.allow_tf32,
        "matmul_allow_tf32": torch.backends.cuda.matmul.allow_tf32,
        "cudnn_benchmark": torch.backends.cudnn.benchmark,
    }
    t0 = time.perf_counter()
    baselines()
    report["baselines_s"] = time.perf_counter() - t0
    for name, path in MODELS:
        run_model(name, path, report)
    (SCRATCH / "quality-report.json").write_text(json.dumps(report, indent=2), encoding="utf-8", newline="\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
