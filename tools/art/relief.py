"""Renders every creature as a solid, lit object, and saves the pictures for the app.

    python3 tools/art/relief.py            (all of them, a few minutes)
    python3 tools/art/relief.py whale      (just one)

shapes.js says what each creature is made of. This works out how far every point of the skin stands out, adds pores,
wrinkles and scales, and then lights it from six directions with wet highlights and light through the thin parts. The
app only ever shows the finished pictures, so none of this work is done on the phone.
"""
import base64, io, os, sys
import cv2
import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../../app/src/main/assets/art")
FINE, SAVE = 10, 5          # pixels a unit while working, and in the saved picture
W, H, OX, OY = 480, 300, 260, 150
TURNS = [0, 60, 120, 180, 240, 300]  # where the light is: 0 is ahead, 90 is above
LIGHT = {"whale": (168, 208, 255), "manta": (150, 226, 255), "angler": (186, 240, 226), "squid": (255, 214, 196), "turtle": (206, 255, 224), "jelly": (214, 190, 255)}

def inflate(m):
    """Height of a balloon held at the edges of the mask: a circle becomes a ball."""
    h, w = m.shape; u = None
    for k in (16, 8, 4, 2, 1):
        s = cv2.resize(m, (max(3, w // k), max(3, h // k)), interpolation=cv2.INTER_AREA); u = np.zeros_like(s) if u is None else cv2.resize(u, (s.shape[1], s.shape[0]), interpolation=cv2.INTER_LINEAR)
        s = np.pad((s > .5).astype(np.float32), 1); u = np.pad(u, 1)
        for _ in range(400 if k > 4 else 160 if k > 1 else 60):
            u[1:-1, 1:-1] = (.25 * (u[:-2, 1:-1] + u[2:, 1:-1] + u[1:-1, :-2] + u[1:-1, 2:]) + k * k) * s[1:-1, 1:-1]
        u = u[1:-1, 1:-1]
    return np.sqrt(np.maximum(u, 0))

def noise(shape, size, seed, stretch=1.0):
    r = np.random.default_rng(seed); h, w = shape; g = r.standard_normal((max(2, int(h / size) + 3), max(2, int(w / size / stretch) + 3))).astype(np.float32)
    return cv2.resize(g, (int(g.shape[1] * size * stretch), int(g.shape[0] * size)), interpolation=cv2.INTER_CUBIC)[:h, :w]

def cells(shape, size, seed):
    """Distance to the nearest cell wall, for scales and leathery skin."""
    r = np.random.default_rng(seed); h, w = shape; n = int(h * w / size ** 2) + 8; p = r.random((n, 2)) * (h, w)
    yy, xx = np.mgrid[0:h, 0:w]; d, _ = cKDTree(p).query(np.stack([yy, xx], -1).reshape(-1, 2), k=2); return ((d[:, 1] - d[:, 0]) / size).reshape(h, w).astype(np.float32)

def skin(kind, shape, seed):
    f = FINE
    if kind == "whale": return .10 * noise(shape, 3 * f, seed, 5) + .05 * noise(shape, .9 * f, seed + 1, 6) + .028 * noise(shape, .25 * f, seed + 2, 2)
    if kind == "ray": return .035 * noise(shape, .22 * f, seed) + .05 * noise(shape, .6 * f, seed + 1) + .12 * noise(shape, 4 * f, seed + 2)
    if kind == "wart": return .06 * noise(shape, .3 * f, seed) + .15 * noise(shape, 1.1 * f, seed + 1) + .2 * noise(shape, 3 * f, seed + 2) + .10 * np.minimum(cells(shape, 1.6 * f, seed), .5)
    if kind == "squid": return .02 * noise(shape, .25 * f, seed) + .07 * noise(shape, 1.6 * f, seed + 1, 3)
    if kind == "scale": return .42 * np.minimum(cells(shape, 2.9 * f, seed), .34) / .34 + .04 * noise(shape, .3 * f, seed + 1)
    if kind == "shell": return .035 * noise(shape, .25 * f, seed) + .06 * noise(shape, 1.2 * f, seed + 1)
    if kind == "nose": return .16 * np.minimum(cells(shape, .75 * f, seed), .4) + .03 * noise(shape, .3 * f, seed)
    if kind == "bark": return .30 * noise(shape, .5 * f, seed, 1) + .16 * noise(shape, 1.4 * f, seed + 1) + .06 * noise(shape, .2 * f, seed + 2)
    return np.zeros(shape, np.float32)

def picture(uri): return np.asarray(Image.open(io.BytesIO(base64.b64decode(uri))).convert("RGBA")).astype(np.float32) / 255

JS = """([kind, part, i]) => { const s = SHAPES[kind][part]()[i], K = %d, W = %d, H = %d;
  const make = (f) => { const c = window.sheet ??= document.createElement('canvas'); c.width = W * K; c.height = H * K; const g = c.getContext('2d', { willReadFrequently: true }); g.scale(K, K); g.translate(%d, %d); g.lineCap = 'round'; g.lineJoin = 'round'; f(g); return c.toDataURL('image/png').split(',')[1]; };
  const col = 'rgb(' + s.c.join(',') + ')';
  return { mask: make((g) => { g.fillStyle = '#fff'; g.fill(s.p); }), col: make((g) => { g.fillStyle = col; g.fillRect(-W, -H, 2 * W, 2 * H); if (s.paint) s.paint(g); }), bump: s.bump ? make((g) => { g.fillStyle = 'rgb(128,128,128)'; g.fillRect(-W, -H, 2 * W, 2 * H); s.bump(g); }) : null, glow: s.glow ? make((g) => { g.save(); g.clip(s.p); s.glow(g); g.restore(); }) : null,
    z: s.z, a: s.a ?? 1, skin: s.skin ?? '', gloss: s.gloss ?? 1, bumpBy: s.bumpBy ?? 1, thin: s.thin ?? 0, sheen: s.sheen ?? 0, lamp: s.lamp ?? 0, fade: s.fade ?? null, key: s.key ?? 1, dark: !!s.dark, plain: !!s.plain }; }""" % (FINE, W, H, OX, OY)

def surface(s, seed):
    m = picture(s["mask"])[..., 3]; ys, xs = np.where(m > .01); p = 14
    if len(ys) == 0: return None
    y0, y1, x0, x1 = max(0, ys.min() - p), min(m.shape[0], ys.max() + p), max(0, xs.min() - p), min(m.shape[1], xs.max() + p); m = m[y0:y1, x0:x1].copy()
    body = inflate(m) * s["z"]; h = body.copy()
    if s["bump"]: h += (cv2.GaussianBlur(picture(s["bump"])[y0:y1, x0:x1, 0], (0, 0), 1.6) - .502) * 2 * s["bumpBy"] * FINE * .85
    if not s["plain"]: h += skin(s["skin"], m.shape, seed) * FINE * np.clip(body / (2.2 * FINE), 0, 1)
    h = cv2.GaussianBlur(h, (0, 0), 1.0); gy, gx = np.gradient(h); lim = 5.0; gx, gy = np.clip(gx, -lim, lim), np.clip(gy, -lim, lim); l = np.sqrt(gx * gx + gy * gy + 1)
    if s["fade"]:                                                 # melts into whatever it grows out of
        a, b, c, d = [(v + o) * FINE for v, o in zip(s["fade"], (OX, OY, OX, OY))]; yy, xx = np.mgrid[y0:y1, x0:x1]; t = np.clip(((xx - a) * (c - a) + (yy - b) * (d - b)) / ((c - a) ** 2 + (d - b) ** 2), 0, 1); m = m * (t * t * (3 - 2 * t)).astype(np.float32)
    return dict(m=m, box=(y0, y1, x0, x1), n=np.stack([-gx / l, -gy / l, 1 / l], -1).astype(np.float32), h=body, col=picture(s["col"])[y0:y1, x0:x1, :3] ** 2.2, glow=picture(s["glow"])[y0:y1, x0:x1].copy() if s["glow"] else None, s=s)

def shine(q, ang, tint, lamp):
    """Light falls across the body at a low angle, so that most of it stays in the dark and the edge catches it."""
    s, n, col = q["s"], q["n"], q["col"]; a = np.radians(ang); d = np.array([np.cos(a) * .97, -np.sin(a) * .97, .16]); d = (d / np.linalg.norm(d)).astype(np.float32); tint = ((np.array(tint) / 255) ** 1.6).astype(np.float32)
    nl = n @ d; nz = np.clip(n[..., 2], 0, 1); edge = 1 - nz
    lit = np.clip((nl + .06) / 1.06, 0, 1) ** 1.9 * 1.5
    rim = edge ** 2.6 * np.clip(n[..., 0] * d[0] + n[..., 1] * d[1] + .22, 0, 1) * 1.15
    hold = edge ** 4.0 * .15                                      # a trace of light all round, which holds the shape together
    hv = d + np.array([0, 0, 1.0]); hv = (hv / np.linalg.norm(hv)).astype(np.float32); nh = np.clip(n @ hv, 0, 1)
    spec = (nh ** 70 * .55 + nh ** 16 * .10) * s["gloss"] * np.clip(nl * 4, 0, 1)
    out = col * (lit * .92 + .012)[..., None] * (tint * .55 + .45) + (rim + hold)[..., None] * (tint * .62 + col * .9) + spec[..., None] * tint
    out *= 0.0 if s["dark"] else s["key"]
    if s["thin"]: out += col * (s["thin"] * (np.clip(-nl, 0, 1) * .35 + .10 + .10 * edge))[..., None]
    if s["sheen"]:                                                # the colours that slide across a squid's skin
        ph = (n[..., 0] * 2.2 + n[..., 1] * 3.1 + ang / 80)[..., None] + np.array([0, 2.1, 4.2], np.float32); out += (.5 + .5 * np.cos(ph)) ** 2 * (s["sheen"] * .20 * np.clip(lit + rim, 0, 1.4))[..., None] * np.array([.55, 1, .95], np.float32)
    if lamp and s["lamp"]:                                        # the anglerfish is also lit by its own lure
        y0, y1, x0, x1 = q["box"]; yy, xx = np.mgrid[y0:y1, x0:x1]; v = np.stack([(lamp[0] + OX) * FINE - xx, (lamp[1] + OY) * FINE - yy, np.full(xx.shape, 26.0 * FINE) - q["h"]], -1).astype(np.float32); r = np.linalg.norm(v, axis=-1) / FINE; v /= (r * FINE)[..., None]
        fall = np.clip(1 - r / 122, 0, 1) ** 2.4 * 2.6; w = np.array([1.0, .62, .22], np.float32); lv = np.clip((n * v).sum(-1), 0, 1); hh = v + np.array([0, 0, 1], np.float32); hh /= np.linalg.norm(hh, axis=-1, keepdims=True); sp = np.clip((n * hh).sum(-1), 0, 1) ** 46 * .5 * s["gloss"]
        out += ((lv * fall)[..., None] * (col * 1.5 + .012) + (sp * fall)[..., None] * .55) * w * s["lamp"]
    return out

def build(kind, part, page, lamp=None):
    n = page.evaluate("([k, p]) => SHAPES[k][p]().length", [kind, part]); qs = [q for q in (surface(page.evaluate(JS, [kind, part, i]), 100 + 17 * i) for i in range(n)) if q]
    k = FINE // SAVE * 8; Y0, X0 = (min(q["box"][i] for q in qs) // k * k for i in (0, 2)); Y1, X1 = (-(-max(q["box"][i] for q in qs) // k) * k for i in (1, 3)); pics = []
    for ang in TURNS:
        rgb = np.zeros((Y1 - Y0, X1 - X0, 3), np.float32); al = np.zeros((Y1 - Y0, X1 - X0), np.float32)
        for q in qs:
            y0, y1, x0, x1 = q["box"]; y0 -= Y0; y1 -= Y0; x0 -= X0; x1 -= X0; c = shine(q, ang, LIGHT[kind], lamp)
            if q["glow"] is not None: g = q["glow"]; c = c * (1 - g[..., 3:]) + (g[..., :3] ** 2.2) * g[..., 3:] * 1.35
            k = q["m"] * q["s"]["a"]; near = al[y0:y1, x0:x1]
            sh = 1 - .55 * cv2.GaussianBlur(q["m"], (0, 0), 1.6 * FINE) * (1 - q["m"])      # a soft shadow on whatever it lies over
            rgb[y0:y1, x0:x1] = rgb[y0:y1, x0:x1] * sh[..., None] * (1 - k[..., None]) + c * k[..., None]; al[y0:y1, x0:x1] = near * (1 - k) + k
        f = finish(rgb, al); r = FINE // SAVE; full = np.zeros((H * SAVE, W * SAVE, 4), np.uint8); full[Y0 // r:Y0 // r + f.shape[0], X0 // r:X0 // r + f.shape[1]] = f; pics.append(full)
    return pics

def finish(rgb, al):
    """rgb is already multiplied by al. Rolls off the highlights, and lets the darkest parts fall to true black."""
    r = FINE // SAVE; rgb = cv2.resize(rgb, None, fx=1 / r, fy=1 / r, interpolation=cv2.INTER_AREA); al = cv2.resize(al, None, fx=1 / r, fy=1 / r, interpolation=cv2.INTER_AREA)
    c = rgb / np.maximum(al, 1e-3)[..., None]; c = c * 1.9; c = c * (1 + c / 5.5) / (1 + c); c = np.clip(c, 0, 1) ** (1 / 2.2); c = np.clip((c - .07) / .93, 0, 1)
    return np.dstack([c * 255 + .5, np.clip(al, 0, 1) * 255 + .5]).astype(np.uint8)

if __name__ == "__main__":
    from playwright.sync_api import sync_playwright
    from jelly import jelly
    PARTS = {"whale": ["body", "fin"], "manta": ["body"], "angler": ["body", "pect", "lure"], "squid": ["arms", "body"], "turtle": ["rear1", "rear2", "far", "body", "near"], "jelly": ["tent", "bell"]}
    only = sys.argv[1:] or list(PARTS); os.makedirs(OUT, exist_ok=True); table = os.path.join(OUT, "parts.txt"); rows = {}
    if os.path.exists(table) and len(only) < len(PARTS): rows = {tuple(l.split()[:2]): l.strip() for l in open(table) if l.split()[0] not in only}
    for f in os.listdir(OUT):
        if f.split("_")[0] in only: os.remove(os.path.join(OUT, f))
    with sync_playwright() as p:
        b = p.chromium.launch(); page = b.new_page(); page.on("pageerror", lambda e: sys.exit(str(e))); page.set_content("<body></body>")
        page.add_script_tag(content=open(os.path.join(HERE, "art.js")).read() + open(os.path.join(HERE, "shapes.js")).read() + ";window.SHAPES=SHAPES;")
        for kind in only:
            for part in PARTS[kind]:
                pics = jelly(part, FINE, SAVE, W, H, OX, OY, finish) if kind == "jelly" else build(kind, part, page, (88, -34) if kind == "angler" else None)
                a = np.max([q[..., 3] for q in pics], 0); ys, xs = np.where(a > 2); y0, y1, x0, x1 = max(0, ys.min() - 3), ys.max() + 4, max(0, xs.min() - 3), xs.max() + 4; size = 0
                for i, q in enumerate(pics): f = os.path.join(OUT, f"{kind}_{part}_{i}.webp"); Image.fromarray(q[y0:y1, x0:x1]).save(f, lossless=True, method=5, exact=False); size += os.path.getsize(f)
                rows[(kind, part)] = f"{kind} {part} {x0 / SAVE - OX:.2f} {y0 / SAVE - OY:.2f} {(x1 - x0) / SAVE:.2f} {(y1 - y0) / SAVE:.2f} {len(pics)}"; print(rows[(kind, part)], f"{size // 1024} KB", flush=True)
        b.close()
    open(table, "w").write("\n".join(rows.values()) + "\n")
