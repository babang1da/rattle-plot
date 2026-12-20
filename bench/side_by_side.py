#!/usr/bin/env python3
"""Compose plot (left) and matplotlib (right) PNGs side by side: side_by_side.py NAME... (needs Pillow, which matplotlib installs)"""
import sys
from PIL import Image
for n in sys.argv[1:]:
    a = Image.open("out/plot-%s.png" % n).convert("RGB"); b = Image.open("out/mpl-%s.png" % n).convert("RGB")
    h = max(a.height, b.height)
    im = Image.new("RGB", (a.width + b.width + 10, h), (128, 128, 128))
    im.paste(a, (0, 0)); im.paste(b, (a.width + 10, 0))
    im.save("out/cmp-%s.png" % n)
