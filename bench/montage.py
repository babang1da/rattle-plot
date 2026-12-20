#!/usr/bin/env python3
"""montage.py OUT.png COLS IMG...  : grid of PNGs (Pillow)"""
import sys
from PIL import Image
out, cols, imgs = sys.argv[1], int(sys.argv[2]), [Image.open(p).convert("RGB") for p in sys.argv[3:]]
w, h = imgs[0].size; rows = (len(imgs) + cols - 1) // cols
im = Image.new("RGB", (cols * w + (cols - 1) * 8, rows * h + (rows - 1) * 8), (128, 128, 128))
for i, g in enumerate(imgs): im.paste(g, ((i % cols) * (w + 8), (i // cols) * (h + 8)))
im.save(out)
