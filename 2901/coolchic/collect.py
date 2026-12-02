"""Collect every finished encode under run/work into run/encodes.tsv.

Wall time: from encode_times.tsv when the batch wrote it, else from the
encode log's creation time to the bitstream's last write (batch killed).
"""
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
RUN = os.path.join(HERE, "run")


def main():
    walls = {}
    p = os.path.join(RUN, "encode_times.tsv")
    if os.path.exists(p):
        for line in open(p):
            f = line.rstrip("\n").split("\t")
            walls[(f[0], f[1])] = float(f[5])
    rows = ["id\trate\tlambda\tn_itr\tcfg\tw\th\tbytes\tbpp_file\tbpp_cc\tpsnr_cc\tmac_px\twall_s\twall_src\tgpu_gb\tconcurrent_note"]
    for rate in sorted(os.listdir(os.path.join(RUN, "work"))):
        for pid in sorted(os.listdir(os.path.join(RUN, "work", rate))):
            work = os.path.join(RUN, "work", rate, pid)
            cool = os.path.join(RUN, rate, pid + ".cool")
            dec = os.path.join(work, "0000-results_decoder.tsv")
            if not (os.path.exists(cool) and os.path.exists(dec)):
                continue
            log = open(os.path.join(work, "encode.log"), encoding="utf-8", errors="replace").read()
            cmd = log.split("\n", 1)[0]
            lmbda = re.search(r"--lmbda=(\S+)", cmd).group(1)
            n_itr = re.search(r"--n_itr=(\S+)", cmd).group(1)
            cfg = re.search(r"intra/(\w+)\.cfg", cmd).group(1)
            gpu = re.search(r"Maximum GPU memory allocated \[GBytes\]:\s+([\d.]+)", log)
            h, v = open(dec).read().split("\n")[:2]
            d = dict(zip(h.split(), v.split()))
            h, v = open(os.path.join(work, "0000-results_encoder.tsv")).read().split("\n")[:2]
            e = dict(zip(h.split(), v.split()))
            hh, ww = (int(x) for x in e["img_size"].split("x"))
            size = os.path.getsize(cool)
            if (pid, rate) in walls:
                wall, src = walls[(pid, rate)], "batch"
            else:
                start = os.stat(os.path.join(work, "encode.log")).st_ctime
                wall, src = os.path.getmtime(cool) - start, "file-times"
            rows.append("\t".join([
                pid, rate, lmbda, n_itr, cfg, str(ww), str(hh), str(size),
                f"{size * 8 / (ww * hh):.4f}", d["rate_bpp"], d["psnr_db"], e["mac_decoded_pixel"],
                f"{wall:.0f}", src, gpu.group(1) if gpu else "", "",
            ]))
    text = "\n".join(rows) + "\n"
    open(os.path.join(RUN, "encodes.tsv"), "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
