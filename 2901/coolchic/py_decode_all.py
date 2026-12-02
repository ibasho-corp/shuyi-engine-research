"""Decode every .cool under <out_root>/<rate>/ with Cool-chic's Python decoder.

Usage: python py_decode_all.py <out_root> <rate> [<rate> ...]
Writes <out_root>/pydec/<rate>/<id>.png and prints, per file:
rate, id, width, height, wall seconds, FNV-1a 64 of the RGB8 bytes.
"""
import os
import subprocess
import sys
import time

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
CC = os.path.join(HERE, "Cool-Chic")


def fnv1a64(data: bytes) -> int:
    h = 0xCBF29CE484222325
    for b in data:
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def main():
    out_root = sys.argv[1]
    for rate in sys.argv[2:]:
        src = os.path.join(out_root, rate)
        dst = os.path.join(out_root, "pydec", rate)
        os.makedirs(dst, exist_ok=True)
        for name in sorted(os.listdir(src)):
            if not name.endswith(".cool"):
                continue
            pid = name[:-5]
            png = os.path.join(dst, pid + ".png")
            cmd = [sys.executable, "-W", "ignore", os.path.join(HERE, "run_nocompile.py"),
                   "cc_decode.py", "-i", os.path.join(src, name), "-o", png]
            t0 = time.perf_counter()
            if os.path.exists(png) and os.path.getmtime(png) > os.path.getmtime(os.path.join(src, name)):
                code = 0  # decoded already, after the bitstream was written
            else:
                code = subprocess.call(cmd, cwd=CC, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            wall = time.perf_counter() - t0
            if code != 0:
                print(f"{rate}\t{pid}\tFAILED {code}", flush=True)
                continue
            a = np.asarray(Image.open(png).convert("RGB"))
            print(f"{rate}\t{pid}\t{a.shape[1]}\t{a.shape[0]}\t{wall:.2f}\t{fnv1a64(a.tobytes()):016x}",
                  flush=True)


if __name__ == "__main__":
    main()
