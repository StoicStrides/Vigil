"""Renders the clock's numbers as lit glass, in each weight, for the app to tint. Run: python3 tools/art/digits.py

Red holds how much of the clock's colour to show, and green how much white, so that any colour can go through them.
"""
import os
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from relief import inflate

HERE = os.path.dirname(os.path.abspath(__file__)); APP = os.path.join(HERE, "../../app/src/main"); OUT = os.path.join(APP, "assets/clock")
SIZE, UP = 760, 2                                      # the height of the letters in the saved picture, and how much finer they're drawn

def glass(m):
    h = inflate(m) ; h = cv2.GaussianBlur(h, (0, 0), 2.2); gy, gx = np.gradient(h); gx, gy = np.clip(gx, -4, 4), np.clip(gy, -4, 4); l = np.sqrt(gx * gx + gy * gy + 1); nx, ny, nz = -gx / l, -gy / l, 1 / l
    d = np.array([-.42, -.72, .55]); d /= np.linalg.norm(d); hv = d + (0, 0, 1); hv /= np.linalg.norm(hv); nl = nx * d[0] + ny * d[1] + nz * d[2]; nh = np.clip(nx * hv[0] + ny * hv[1] + nz * hv[2], 0, 1)
    v = np.linspace(0, 1, m.shape[0])[:, None]; edge = 1 - nz
    colour = .50 + .42 * nz ** 1.4 + .30 * np.clip(nl, 0, 1) - .10 * v                                # brighter down the middle, like a lit tube
    colour += .34 * edge ** 2 * np.clip(-(nx * d[0] + ny * d[1]), 0, 1)                               # and where light leaves it on the far side
    white = nh ** 60 * .62 + nh ** 12 * .12 + .10 * nz ** 6
    return np.clip(colour, 0, 1), np.clip(white, 0, 1)

os.makedirs(OUT, exist_ok=True); [os.remove(os.path.join(OUT, f)) for f in os.listdir(OUT)]; rows = []; total = 0
for weight in (200, 300, 400, 500):
    font = ImageFont.truetype(os.path.join(APP, f"res/font/saira_{weight}.ttf"), SIZE * UP)
    for name, ch in [(str(i), str(i)) for i in range(10)] + [("colon", ":")]:
        x0, y0, x1, y1 = font.getbbox(ch, anchor="ls"); p = 6 * UP; w, h = (x1 - x0 + 2 * p) // UP * UP, (y1 - y0 + 2 * p) // UP * UP; im = Image.new("L", (w, h)); ImageDraw.Draw(im).text((p - x0, p - y0), ch, font=font, fill=255, anchor="ls")
        m = np.asarray(im).astype(np.float32) / 255; c, s = glass(m); small = lambda a: cv2.resize((a * m).astype(np.float32), (w // UP, h // UP), interpolation=cv2.INTER_AREA); a = cv2.resize(m, (w // UP, h // UP), interpolation=cv2.INTER_AREA); k = np.maximum(a, 1e-3)
        f = os.path.join(OUT, f"{weight}_{name}.webp"); Image.fromarray((np.dstack([np.clip(small(c) / k, 0, 1), np.clip(small(s) / k, 0, 1), np.zeros_like(a), a]) * 255 + .5).astype(np.uint8)).save(f, lossless=True, method=6, exact=False); total += os.path.getsize(f)
        e = SIZE * UP; rows.append(f"{weight} {ch} {(x0 - p) / e:.5f} {(y0 - p) / e:.5f} {w / e:.5f} {h / e:.5f} {font.getlength(ch) / e:.5f}")
open(os.path.join(OUT, "digits.txt"), "w").write("\n".join(rows) + "\n"); print(len(rows), "numbers,", total // 1024, "KB")
