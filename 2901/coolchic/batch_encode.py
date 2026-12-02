"""Encode pictures with Cool-chic 5.0.1, several processes at once on one GPU.

Usage:
  python batch_encode.py <out_root> <parallel> <n_itr> <dec_cfg> job [job ...]
  job = <id>:<rate-name>:<lambda>

Each job writes <out_root>/<rate-name>/<id>.cool, keeps its work folder in
<out_root>/work/<rate-name>/<id>/ (log, archi, results), and appends one line
to <out_root>/encode_times.tsv: id, rate, lambda, n_itr, cfg, wall seconds,
exit code, bytes, bpp, psnr (Cool-chic's own decode), MAC/pixel.
"""
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
CC = os.path.join(HERE, "Cool-Chic")
INPUTS = os.path.join(HERE, "inputs")
PY = sys.executable


def run(job, out_root, n_itr, cfg):
    pid, rate, lmbda = job.split(":")
    work = os.path.join(out_root, "work", rate, pid)
    os.makedirs(work, exist_ok=True)
    os.makedirs(os.path.join(out_root, rate), exist_ok=True)
    out = os.path.join(out_root, rate, pid + ".cool")
    if os.path.exists(out):
        os.remove(out)  # Cool-chic appends to an existing file on Windows
    for f in os.listdir(work):
        os.remove(os.path.join(work, f))
    cmd = [
        PY, "-W", "ignore", os.path.join(HERE, "run_nocompile.py"), "cc_encode.py",
        f"--input={os.path.join(INPUTS, pid + '.png')}",
        f"--output={out}",
        f"--workdir={work}",
        f"--dec_cfg_residue=cfg/dec/intra/{cfg}.cfg",
        f"--n_itr={n_itr}",
        f"--lmbda={lmbda}",
    ]
    t0 = time.perf_counter()
    with open(os.path.join(work, "encode.log"), "w", encoding="utf-8") as log:
        log.write(" ".join(cmd) + "\n")
        log.flush()
        env = dict(os.environ, PYTHONUNBUFFERED="1")
        code = subprocess.call(cmd, cwd=CC, stdout=log, stderr=subprocess.STDOUT, env=env)
    wall = time.perf_counter() - t0
    size = os.path.getsize(out) if os.path.exists(out) else -1
    bpp = psnr = mac = ""
    try:
        with open(os.path.join(work, "0000-results_decoder.tsv")) as f:
            head, vals = f.read().split("\n")[:2]
        d = dict(zip(head.split(), vals.split()))
        bpp, psnr = d["rate_bpp"], d["psnr_db"]
        with open(os.path.join(work, "0000-results_encoder.tsv")) as f:
            head, vals = f.read().split("\n")[:2]
        mac = dict(zip(head.split(), vals.split()))["mac_decoded_pixel"]
    except Exception as e:  # noqa: BLE001
        print("no results for", job, e, flush=True)
    line = f"{pid}\t{rate}\t{lmbda}\t{n_itr}\t{cfg}\t{wall:.1f}\t{code}\t{size}\t{bpp}\t{psnr}\t{mac}\n"
    with open(os.path.join(out_root, "encode_times.tsv"), "a") as f:
        f.write(line)
    print(line, end="", flush=True)


def main():
    out_root, par, n_itr, cfg = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    jobs = sys.argv[5:]
    os.makedirs(out_root, exist_ok=True)
    t0 = time.perf_counter()
    with ThreadPoolExecutor(max_workers=par) as ex:
        for j in jobs:
            ex.submit(run, j, out_root, n_itr, cfg)
    print(f"batch wall {time.perf_counter() - t0:.1f} s", flush=True)


if __name__ == "__main__":
    main()
