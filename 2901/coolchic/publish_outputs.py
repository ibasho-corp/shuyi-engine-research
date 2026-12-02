"""Copy results into ROOT/target/images/coolchic/<rate>/.

For each <out_root>/<rate>/<id>.cool: copy the bitstream, and write
<id>.png from zencoolchic's decode (<out_root>/rsdec/<rate>/<id>.ppm) as an
8-bit RGBA PNG with alpha 255, checking its size against the set picture.

Usage: python publish_outputs.py <out_root> <rate> [<rate> ...]
"""
import os
import shutil
import sys

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SET = os.path.join(ROOT, "target", "images", "set")
DEST = os.path.join(ROOT, "target", "images", "coolchic")


def main():
    out_root = sys.argv[1]
    for rate in sys.argv[2:]:
        src = os.path.join(out_root, rate)
        dst = os.path.join(DEST, rate)
        os.makedirs(dst, exist_ok=True)
        for name in sorted(os.listdir(src)):
            if not name.endswith(".cool"):
                continue
            pid = name[:-5]
            ppm = os.path.join(out_root, "rsdec", rate, pid + ".ppm")
            im = Image.open(ppm).convert("RGBA")
            ref = Image.open(os.path.join(SET, pid + ".png"))
            assert im.size == ref.size, (pid, im.size, ref.size)
            im.save(os.path.join(dst, pid + ".png"))
            shutil.copyfile(os.path.join(src, name), os.path.join(dst, name))
            print(rate, pid, im.size, os.path.getsize(os.path.join(dst, name)))


if __name__ == "__main__":
    main()
