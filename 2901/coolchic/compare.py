"""Compare zencoolchic (native, wasm32) and Cool-chic Python decodes.

Usage: python compare.py <out_root> <rate> [<rate> ...]
Reads:
  <out_root>/timing/native-<rate>.tsv, <out_root>/timing/wasm-<rate>.tsv (harness output)
  <out_root>/rsdec/<rate>/<id>.ppm  (zencoolchic native decode)
  <out_root>/pydec/<rate>/<id>.png  (Cool-chic Python decode)
  <out_root>/encode_times.tsv
Prints one row per file and writes <out_root>/summary-<rate>.tsv.
"""
import os
import sys

import numpy as np
from PIL import Image


def read_harness(path):
    rows = {}
    with open(path) as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            if len(p) != 6 or p[0] == "file":
                continue
            pid = os.path.splitext(os.path.basename(p[0].replace("\\", "/")))[0]
            rows[pid] = dict(w=int(p[1]), h=int(p[2]), fast=int(p[3]), med=int(p[4]), fnv=p[5])
    return rows


def main():
    root = sys.argv[1]
    enc = {}
    with open(os.path.join(root, "encodes.tsv")) as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            # id rate lambda n_itr cfg w h bytes bpp_file bpp_cc psnr mac wall
            enc[(p[0], p[1])] = [p[0], p[1], p[2], p[3], p[4], p[12], "", p[7], p[8], p[10], p[11]]
    for rate in sys.argv[2:]:
        nat = read_harness(os.path.join(root, "timing", f"native-{rate}.tsv"))
        was = read_harness(os.path.join(root, "timing", f"wasm-{rate}.tsv"))
        out = [
            "id\tlambda\tn_itr\tbytes\tbpp\tpsnr_cc\tmac_px\tencode_s\tw\th\tnative_fast_ms\tnative_med_ms"
            "\twasm_fast_ms\twasm_med_ms\tnative_ms_per_mp\twasm_ms_per_mp\tfnv_native\tfnv_wasm"
            "\tnative_eq_wasm\tpy_eq_rs\tpy_diff_samples\tpy_max_diff"
        ]
        for pid in sorted(nat):
            n, w = nat[pid], was.get(pid)
            e = enc[(pid, rate)]
            mp = n["w"] * n["h"] / 1e6
            rs = np.asarray(Image.open(os.path.join(root, "rsdec", rate, pid + ".ppm")).convert("RGB"))
            pyp = os.path.join(root, "pydec", rate, pid + ".png")
            if os.path.exists(pyp):
                py = np.asarray(Image.open(pyp).convert("RGB"))
                d = np.abs(rs.astype(np.int16) - py.astype(np.int16))
                ndiff, mdiff = int((d > 0).sum()), int(d.max())
            else:
                ndiff, mdiff = -1, -1
            row = [
                pid, e[2], e[3], e[7], e[8], e[9], e[10], e[5], str(n["w"]), str(n["h"]),
                f"{n['fast'] / 1e6:.1f}", f"{n['med'] / 1e6:.1f}",
                f"{w['fast'] / 1e6:.1f}" if w else "", f"{w['med'] / 1e6:.1f}" if w else "",
                f"{n['med'] / 1e6 / mp:.0f}", f"{w['med'] / 1e6 / mp:.0f}" if w else "",
                n["fnv"], w["fnv"] if w else "",
                str(bool(w) and n["fnv"] == w["fnv"]), str(ndiff == 0), str(ndiff), str(mdiff),
            ]
            out.append("\t".join(row))
        text = "\n".join(out) + "\n"
        with open(os.path.join(root, f"summary-{rate}.tsv"), "w") as f:
            f.write(text)
        print(f"== {rate}\n{text}")


if __name__ == "__main__":
    main()
