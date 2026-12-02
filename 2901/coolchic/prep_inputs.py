"""Write RGB copies of the 13 test pictures (alpha dropped) for Cool-chic."""
import os
import sys

from PIL import Image

IDS = (
    "zonked-foggy kutejnikov-ruins zonked-breeze zonked-canyon codeinferno-halloween "
    "cole-oxbow hiroshige-shono duncanson-kashmir zonked-portrait wesnoth-gwiti "
    "vermeer-study boucher-head sharaku-oniji"
).split()

SET = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "target", "images", "set")
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "inputs")

os.makedirs(OUT, exist_ok=True)
for i in IDS:
    im = Image.open(os.path.join(SET, i + ".png"))
    im.convert("RGB").save(os.path.join(OUT, i + ".png"))
    print(i, im.size)
sys.exit(0)
