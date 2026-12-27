"""Draws every creature's parts from art.js and saves them where the app can load them.

Run it after changing art.js:  python3 tools/art/bake.py
Each part is drawn lit from ahead, from above and from behind, so the app can move the light as a creature passes the clock.
"""
import base64, io, os, sys
from PIL import Image
from playwright.sync_api import sync_playwright

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../../app/src/main/assets/art")
SCALE = 5  # pixels for each unit of the drawing
PARTS = {
    "jelly": ["tent", "bell"], "manta": ["body"], "angler": ["body", "pect"], "squid": ["arms", "body"],
    "turtle": ["rear1", "rear2", "far", "body", "near"], "whale": ["body", "fin"],
}
LIGHTS = {"ahead": "[.85,-.5]", "top": "[0,-1]", "behind": "[-.85,-.5]"}
JS = """([kind, part, light]) => {
  const W = 480, H = 300, c = document.createElement('canvas'); c.width = W * %d; c.height = H * %d;
  const g = c.getContext('2d'); g.scale(%d, %d); g.translate(W / 2 + 20, H / 2); g.lineCap = 'round'; g.lineJoin = 'round';
  const kin = KIN[kind].map(rgb); LIT = light;
  ART[kind](g, 2.4, { rest: true, part, light: .95, lc: mix([190, 236, 255], kin[1], .78), c: kin[0], gl: kin[1] });
  return c.toDataURL('image/png').split(',')[1]; }""" % (SCALE, SCALE, SCALE, SCALE)

os.makedirs(OUT, exist_ok=True)
for f in os.listdir(OUT): os.remove(os.path.join(OUT, f))
lines, total = [], 0
with sync_playwright() as p:
    b = p.chromium.launch(); page = b.new_page(); page.on("pageerror", lambda e: sys.exit(str(e)))
    page.set_content("<body></body>"); page.add_script_tag(content=open(os.path.join(HERE, "art.js")).read() + ";window.ART=ART;window.KIN=KIN;")
    for kind, parts in PARTS.items():
        for part in parts:
            pics = {}
            for name, vec in LIGHTS.items():
                if kind == "jelly" and name != "top": continue
                pics[name] = Image.open(io.BytesIO(base64.b64decode(page.evaluate("(a) => (%s)([a[0], a[1], eval(a[2])])" % JS, [kind, part, vec])))).convert("RGBA")
            box = None
            for im in pics.values():
                q = im.getchannel("A").point(lambda v: 255 if v > 3 else 0).getbbox()
                box = q if box is None else (min(box[0], q[0]), min(box[1], q[1]), max(box[2], q[2]), max(box[3], q[3]))
            box = (box[0] - 4, box[1] - 4, box[2] + 4, box[3] + 4)
            for name, im in pics.items():
                path = os.path.join(OUT, f"{kind}_{part}_{name}.webp"); im.crop(box).save(path, lossless=True, method=6, exact=False); total += os.path.getsize(path)
            x, y = box[0] / SCALE - 260, box[1] / SCALE - 150
            lines.append(f"{kind} {part} {x:.2f} {y:.2f} {(box[2] - box[0]) / SCALE:.2f} {(box[3] - box[1]) / SCALE:.2f} {len(pics)}")
    b.close()
open(os.path.join(OUT, "parts.txt"), "w").write("\n".join(lines) + "\n")
print("\n".join(lines)); print(f"{total / 1024:.0f} KB")
