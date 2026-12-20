#!/usr/bin/env python3
"""Render docs/demo/demo.gif: a terminal recording of an agent fixing a chart, using the real `plot` binary.
Usage: PYTHONPATH=<dir with pillow> scripts/make_demo.py [path/to/plot]   (pip install --target DIR pillow)
No external services: frames are drawn with Pillow from the actual output of `plot`."""
import os, re, subprocess, sys, tempfile, textwrap
from PIL import Image, ImageDraw, ImageFont

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
plot = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.join(root, 'bin', 'plot')
W, H, COLS, FS = 880, 500, 94, 15
FONT = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', FS)
BOLD = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf', FS)
CW = int(FONT.getlength('M')); LH = FS + 7
BG, FG, DIM, GRN, YEL, BLU = '#1b1d23', '#d8dce5', '#7d8590', '#7fd88f', '#f2c35b', '#7ab7ff'

tmp = tempfile.mkdtemp()
sales = 'quarter,north,south\nQ1,12,9\nQ2,18,14\nQ3,31,22\nQ4,44,38\n'
script = ('title Revenue by quarter\ndata sales.csv\n'
          'line x=quarter y=north color=#d95f02 label=North\n'
          'line x=quarter y=south color=#e6550d label=South\nylabel USD k\n')
open(f'{tmp}/sales.csv', 'w').write(sales); open(f'{tmp}/chart.plot', 'w').write(script)
def run(): 
    p = subprocess.run([plot, 'chart.plot', '-o', 'chart.png'], cwd=tmp, capture_output=True, text=True)
    return (p.stdout + p.stderr).splitlines()
out1 = run()
fixed = script.replace('#e6550d', '#1b9e77'); sed = "sed -i 's/#e6550d/#1b9e77/' chart.plot"
open(f'{tmp}/chart.plot', 'w').write(fixed)
out2 = run()
assert any('warning' in l for l in out1) and not any('warning' in l for l in out2), (out1, out2)
chart = Image.open(f'{tmp}/chart.png').convert('RGB')

# a line is a list of (text, color); screen is a list of lines
def colorize(l):
    parts = re.split(r'(warning:|fix:)', l)
    return [(t, YEL if t == 'warning:' else GRN if t == 'fix:' else FG) for t in parts if t]
def wrap_out(lines):
    res = []
    for l in lines:
        for ch in textwrap.wrap(l, COLS - 2, subsequent_indent='  '): res.append(colorize(ch))
    return res
def render(screen, cursor=True, img=None):
    im = Image.new('RGB', (W, H), BG); d = ImageDraw.Draw(im)
    d.rectangle([0, 0, W, 30], fill='#2a2d36')
    for i, c in enumerate(('#ff5f57', '#febc2e', '#28c840')): d.ellipse([14 + i * 22, 9, 26 + i * 22, 21], fill=c)
    d.text((W // 2 - 60, 8), 'agent: terminal', font=FONT, fill=DIM)
    y = 44
    for ln in screen:
        x = 18
        for t, c in ln:
            d.text((x, y), t, font=BOLD if c == BLU else FONT, fill=c); x += CW * len(t)
        y += LH
    if cursor:
        x = 18 + CW * sum(len(t) for t, _ in screen[-1]) if screen else 18
        d.rectangle([x, y - LH + 2, x + CW - 1, y - 4], fill=FG)
    if img: im.paste(img, (W // 2 - img.width // 2, 70))
    return im
frames = []  # (image, seconds)
def hold(screen, s, **k): frames.append((render(screen, **k), s))
def prompt(): return [('$ ', BLU)]
def typed(screen, cmd, per=2, dt=0.07):
    base = screen[:-1]
    for i in range(per, len(cmd) + per, per):
        hold(base + [prompt() + [(cmd[:i], FG)]], dt)
    return base + [prompt() + [(cmd, FG)]]

scr = [prompt()]; hold(scr, 0.5)
scr = typed(scr, 'cat chart.plot', per=2)
hold(scr, 0.15, cursor=False)
scr = scr + [[(l, FG)] for l in script.splitlines()] + [prompt()]
hold(scr, 1.6)
scr = typed(scr, 'plot chart.plot -o chart.png', per=3)
scr = scr + wrap_out(out1) + [prompt()]
hold(scr, 2.6)
scr = typed(scr, '# warning from plot: the two colors look alike. fixing', per=4, dt=0.05)
scr = scr + [prompt()]; hold(scr, 0.3)
scr = typed(scr, sed, per=4, dt=0.05); scr = scr + [prompt()]; hold(scr, 0.3)
scr = typed(scr, 'plot chart.plot -o chart.png', per=3)
scr = scr + wrap_out(out2) + [prompt()]
hold(scr, 1.3)
scr = typed(scr, 'imgcat chart.png', per=2)
thumb = chart.resize((560, 350), Image.LANCZOS)
frames.append((render([prompt() + [('imgcat chart.png', FG)]], cursor=False, img=thumb.resize((560, 350))), 3.2))

# top-left prompt line sits above the image: shift image below it
os.makedirs(os.path.join(root, 'docs/demo'), exist_ok=True)
outp = os.path.join(root, 'docs/demo/demo.gif')
pal = [f.convert('P', palette=Image.ADAPTIVE, colors=128) for f, _ in frames]
pal[0].save(outp, save_all=True, append_images=pal[1:], duration=[int(s * 1000) for _, s in frames], loop=0, optimize=True, disposal=1)
print(outp, os.path.getsize(outp) // 1024, 'KB', round(sum(s for _, s in frames), 1), 's', len(frames), 'frames')
