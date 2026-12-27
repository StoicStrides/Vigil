"""The rest of space: a ringed planet that turns, a comet, a far galaxy, a planet seen from orbit, and the black hole.

    python3 tools/art/worlds.py [ringed comet galaxy orbit hole station probe astronaut]
"""
import os, subprocess, sys
import cv2
import numpy as np
from PIL import Image
from relief import finish

HERE = os.path.dirname(os.path.abspath(__file__)); APP = os.path.join(HERE, "../../app/src/main/assets"); OUT = os.path.join(APP, "art"); SCENE = os.path.join(APP, "scene"); os.makedirs(OUT, exist_ok=True); os.makedirs(SCENE, exist_ok=True)
S = 4                                                   # pixels a unit in the saved picture
rng = np.random.default_rng(11); T = rng.random((64, 64, 64)).astype(np.float32)

def value(x, y, z):
    i, j, k = np.floor(x).astype(int), np.floor(y).astype(int), np.floor(z).astype(int); a, b, c = x - i, y - j, z - k; a, b, c = (t * t * (3 - 2 * t) for t in (a, b, c)); r = 0
    for q in range(8): r = r + T[(i + (q & 1)) % 64, (j + (q >> 1 & 1)) % 64, (k + (q >> 2)) % 64] * (a if q & 1 else 1 - a) * (b if q & 2 else 1 - b) * (c if q & 4 else 1 - c)
    return r
def fbm(x, y, z, n=5, g=.5):
    s, a = 0, .5
    for _ in range(n): s = s + a * value(x, y, z); x, y, z, a = x * 2.03 + 3.1, y * 2.03 + 1.7, z * 2.03 + 5.3, a * g
    return s
def step(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def grid(x0, y0, x1, y1, k): xs = np.arange(int((x1 - x0) * k)); ys = np.arange(int((y1 - y0) * k)); X, Y = np.meshgrid(x0 + (xs + .5) / k, y0 + (ys + .5) / k); return X.astype(np.float32), Y.astype(np.float32)
def tone(c, by=1.9): c = c * by; c = c * (1 + c / 5.5) / (1 + c); return np.clip((np.clip(c, 0, 1) ** (1 / 2.2) - .05) / .95, 0, 1)
def png(c, a): return (np.dstack([np.clip(c, 0, 1), np.clip(a, 0, 1)]) * 255 + .5).astype(np.uint8)

rows = {}
def save(kind, part, pics, x0, y0, k=S):
    a = np.max([q[..., 3] for q in pics], 0); ys, xs = np.where(a > 2); b = (max(0, ys.min() - 3), min(a.shape[0], ys.max() + 4), max(0, xs.min() - 3), min(a.shape[1], xs.max() + 4)); size = 0
    for i, q in enumerate(pics): f = os.path.join(OUT, f"{kind}_{part}_{i}.webp"); Image.fromarray(q[b[0]:b[1], b[2]:b[3]]).save(f, lossless=True, method=5, exact=False); size += os.path.getsize(f)
    rows[(kind, part)] = f"{kind} {part} {x0 + b[2] / k:.2f} {y0 + b[0] / k:.2f} {(b[3] - b[2]) / k:.2f} {(b[1] - b[0]) / k:.2f} {len(pics)}"; print(rows[(kind, part)], size // 1024, "KB", flush=True)

def solid(kind):
    """The hard-edged things, traced by solid.c at three times the size and shrunk."""
    exe = "/tmp/solid"; subprocess.run(["cc", "-O3", "-march=native", "-ffast-math", "-fopenmp", os.path.join(HERE, "solid.c"), "-o", exe, "-lm"], check=True)
    x0, y0, x1, y1 = {"station": (-104, -80, 136, 76), "probe": (-126, -76, 100, 108), "astronaut": (-124, -66, 64, 90)}[kind]; k = S * 3
    for part, name in ((0, "body"),) + (((2, "lamp"),) if kind != "astronaut" else ()):
        subprocess.run([exe, kind, str(part), *map(str, (x0, y0, x1, y1)), str(k), "/tmp/solid.raw"], check=True, stderr=subprocess.DEVNULL); w, h = (x1 - x0) * k, (y1 - y0) * k; raw = np.memmap("/tmp/solid.raw", np.float32, "r", shape=(6, h, w, 4)); pics = []
        for i in range(6 if part == 0 else 1): q = cv2.resize(np.asarray(raw[i]), (w // 3, h // 3), interpolation=cv2.INTER_AREA); a = q[..., 3]; pics.append(png(tone(q[..., :3] / np.maximum(a, 1e-3)[..., None]), a))
        save(kind, name, pics, x0, y0)

def ringed():
    """A gas giant. Its clouds are a map that the app wraps round and turns, under shadows that stay where they are."""
    w, h = 1536, 640; lon = np.arange(w) / w * 2 * np.pi; lat = (np.arange(h) + .5) / h * np.pi - np.pi / 2; lon, lat = np.meshgrid(lon, lat); x, y, z = np.cos(lat) * np.cos(lon), np.sin(lat), np.cos(lat) * np.sin(lon); R = 3.2
    wob = fbm(x * R + 9, y * R * 3 + 9, z * R + 9, 5) - .47; fine = fbm(x * 9 + wob * 4 + 20, y * 30 + wob * 9 + 20, z * 9 + 20, 6) - .47; swirl = fbm(x * 16 + fine * 5 + 30, y * 22 + fine * 5 + 30, z * 16 + 30, 5) - .47
    v = y + wob * .055 + fine * .030; b = np.interp(v, np.linspace(-1, 1, 29), [.25, .3, .42, .34, .55, .7, .5, .38, .62, .85, .92, .74, .48, .30, .44, .8, 1.0, .9, .66, .42, .34, .52, .72, .6, .44, .36, .42, .3, .25]) + fine * .55 + swirl * .22
    d = np.hypot(np.angle(np.exp(1j * (lon - 2.1))) * np.cos(lat) / .30, (lat - .36) / .125); storm = np.exp(-d ** 4) ; ringy = np.sin(d * 15 + swirl * 9) * np.exp(-(d - .75) ** 2 * 5)
    b = np.clip(b * (1 - .5 * storm) + .30 * storm + .13 * ringy, 0, 1.25)[..., None]; c = np.where(b < .5, np.array([.20, .085, .035]) + (np.array([.66, .36, .16]) - np.array([.20, .085, .035])) * b * 2, np.array([.66, .36, .16]) + (np.array([1.0, .84, .62]) - np.array([.66, .36, .16])) * (b * 2 - 1)); c = c + storm[..., None] * np.array([.20, -.03, -.05]) * .9
    Image.fromarray((np.clip(tone(np.clip(c, 0, 2) * .72), 0, 1) * 255).astype(np.uint8)).save(os.path.join(OUT, "ringed_map.webp"), quality=93, method=6)
    r, lean, open_ = 41.0, -.36, .27; k = S * 3; X, Y = grid(-112, -62, 112, 62, k); c_, s_ = np.cos(lean), np.sin(lean); U, V = X * c_ + Y * s_, -X * s_ + Y * c_; si, co = open_, np.sqrt(1 - open_ ** 2); rho = np.hypot(U, V / si); ang = np.arctan2(V / si, U)
    prof = np.arange(0, 120, .02); n1 = np.convolve(rng.random(len(prof)), np.ones(9) / 9, "same"); n2 = np.convolve(rng.random(len(prof)), np.ones(60) / 60, "same"); n3 = np.convolve(rng.random(len(prof)), np.ones(300) / 300, "same"); den = np.clip(.30 + 2.6 * (n1 - .5) + 5 * (n2 - .5) + 11 * (n3 - .5), .03, 1) * step(53, 57, prof) * step(108, 103, prof) * (1 - .97 * step(83.4, 84, prof) * step(88.4, 87.8, prof)) * (1 - .8 * step(99.1, 99.3, prof) * step(100.3, 100.1, prof)) * np.interp(prof, [53, 60, 70, 83, 89, 104, 108], [.25, .45, .95, 1.0, .7, .55, .3]); D = np.interp(rho, prof, den); globe = np.hypot(X, Y) < r
    ringcol = np.array([.98, .80, .58]) * (.8 + .4 * np.interp(rho, prof, n3)[..., None]); sets = {"back": [], "shade": [], "front": []}
    for q in range(6):
        a = q * np.pi / 3; L = np.array([np.cos(a), np.sin(a), .42]); L /= np.linalg.norm(L)                       # up is +
        # the ring's own axes, to see which of its rocks sit in the planet's shadow
        px, py = X, -Y; pz = np.where(True, -(V) * co / si, 0); P = np.stack([px, py, pz], -1); t = -(P @ L); near = np.linalg.norm(P + t[..., None] * L, axis=-1); dark = step(r - 1.2, r + 1.2, np.where(P @ L < 0, near, 1e3)); N = np.array([-s_ * co * -1, c_ * co, si]); lit = .22 + .9 * abs(N @ L)
        shade = dark * lit * (.75 + .35 * np.cos(ang - a)); col = ringcol * (D * shade * .95)[..., None]; al = np.clip(D * 1.35, 0, 1)
        for name, on in (("back", V < 0), ("front", V >= 0)): m = on & ~(globe & (name == "back")); sets[name].append(png(tone(cv2.resize((col * m[..., None]).astype(np.float32), None, fx=1 / 3, fy=1 / 3, interpolation=cv2.INTER_AREA) / np.maximum(cv2.resize((al * m).astype(np.float32), None, fx=1 / 3, fy=1 / 3, interpolation=cv2.INTER_AREA), 1e-3)[..., None]), cv2.resize((al * m).astype(np.float32), None, fx=1 / 3, fy=1 / 3, interpolation=cv2.INTER_AREA)))
        # shadow over the clouds: night side, thicker air at the edge, and the ring's shadow
        zz = np.sqrt(np.clip(r * r - X * X - Y * Y, 0, None)); n = np.stack([X, -Y, zz], -1) / r; nl = n @ L; day = np.clip((nl + .10) / 1.05, 0, 1) ** 1.25; Q = n * r; tt = -(Q @ N) / (L @ N + 1e-6); hit = Q + tt[..., None] * L; rr = np.linalg.norm(hit, axis=-1); ringsh = np.where(tt > 0, np.interp(rr, prof, den), 0); day = day * (1 - .82 * np.clip(ringsh * 1.25, 0, 1)) * (.55 + .45 * np.clip(zz / r * 1.5, 0, 1)); m = cv2.resize(globe.astype(np.float32), None, fx=1 / 3, fy=1 / 3, interpolation=cv2.INTER_AREA); dk = cv2.resize(((1 - np.clip(day, 0, 1) ** .62) * 1.0).astype(np.float32), None, fx=1 / 3, fy=1 / 3, interpolation=cv2.INTER_AREA)
        sets["shade"].append(png(np.zeros(m.shape + (3,)), np.maximum(dk, step(r - .2, r + .5, np.hypot(*grid(-112, -62, 112, 62, S)))) * (np.hypot(*grid(-112, -62, 112, 62, S)) < r + 1.4)))
    for name in ("back", "shade", "front"): save("ringed", name, sets[name], -112, -62)

def galaxy():
    k = S * 2; X, Y = grid(-108, -108, 108, 108, k); R = np.hypot(X, Y); A = np.arctan2(Y, X); wind = 4.4 * np.log(np.maximum(R, 2) / 9); nz = fbm(X * .07 + 40, Y * .07 + 40, X * 0 + 3, 6) - .47; fz = fbm(X * .30 + 50, Y * .30 + 50, X * 0 + 7, 6, .58) - .47
    arm = np.cos(2 * (A - wind) + nz * 5.5); arm2 = np.cos(4 * (A - wind) + 1.1 + nz * 7); disc = np.exp(-R / 33) * step(107, 74, R); stars = np.clip(.16 + .62 * np.clip(arm, 0, 1) ** 1.7 + .24 * np.clip(arm2, 0, 1) ** 3 + fz * .8, 0, None) * disc; dust = np.clip(np.cos(2 * (A - wind) - .85 + nz * 6) * 1.2 + fz * 3.2 - .25, 0, 1) * step(5, 18, R) * step(100, 60, R)
    old = np.exp(-(R / 11) ** 1.15); col = stars[..., None] * np.array([.42, .58, 1.25]) * 2.0 + (disc * (.10 + .25 * np.clip(nz + .2, 0, 1)))[..., None] * np.array([1.0, .78, .62]) + old[..., None] * np.array([1.5, 1.06, .62]) * 1.35; col *= (1 - .86 * dust)[..., None]
    img = col.astype(np.float32); g = np.random.default_rng(3); n = 26000; rr = -33 * np.log(1 - g.random(n) * .955); th = 4.4 * np.log(np.maximum(rr, 2) / 9) + g.integers(0, 2, n) * np.pi + g.normal(0, .34, n) + (g.random(n) < .3) * g.random(n) * 6.3; sx, sy = rr * np.cos(th), rr * np.sin(th); b = g.pareto(1.7, n) * .10
    for x, y, q, h in zip(((sx + 108) * k).astype(int), ((sy + 108) * k).astype(int), np.minimum(b, 3.2), g.random(n)):
        if 1 < x < img.shape[1] - 2 and 1 < y < img.shape[0] - 2: c = np.array([.7, .85, 1.3] if h < .72 else [1.3, .9, .55] if h < .93 else [1.5, .35, .55]); img[y, x] += c * q * 2.2; img[y - 1:y + 2, x - 1:x + 2] += c * q * .35
    img = cv2.resize(img, None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA); c = tone(np.clip(img - .055, 0, None) ** 1.35 * .95); a = np.clip(c.max(-1) * 1.6, 0, 1); save("galaxy", "disc", [png(c / np.maximum(a, 1e-3)[..., None], a)], -108, -108)

def comet():
    """Faces right, with its dust curling away behind and its gas streaming straight back."""
    k = S * 2; X, Y = grid(-262, -46, 14, 74, k); back = np.clip(-X, 0, None); u = back / 250
    curve = 34 * u ** 1.55; wide = 2.2 + 30 * u ** .92; v = (Y - curve) / wide; st = fbm(v * 5.2 + 7, u * 1.7 + 3, v * 0 + 2, 6, .62) - .47; fine = fbm(v * 26 + 11, u * 3.0 + 3, v * 0 + 5, 5, .6) - .47; band = .5 + .5 * np.sin(u * 46 + v * 7 + st * 9)
    dust = np.exp(-np.abs(v) ** 2.2 * 1.5) * np.clip(.50 + st * 2.4 + fine * 1.7, 0, None) ** 1.7 * np.exp(-u * 2.5) * step(0, 3, back) * (1 - .35 * band * step(.25, .7, u)) * (1.4 / (1 + u * 5) + .16) * step(.95, .4, u)
    line = -11 * u + 5 * np.sin(u * 9 + 1) * u; gw = 1.1 + 7.5 * u; g = (Y - line) / gw; kn = fbm(u * 21 + 3, g * 2.2 + 9, g * 0 + 8, 5, .6) - .47; th = fbm(g * 9 + 1, u * 4 + 4, g * 0 + 1, 4) - .47; gas = np.exp(-g * g * 1.1) * np.clip(.42 + kn * 2.6 + th * 2.6, 0, None) ** 2 * np.exp(-u * 2.6) * step(0, 4, back) * step(.92, .45, u) * .75
    col = dust[..., None] * np.array([1.0, .90, .74]) * 1.25 + gas[..., None] * np.array([.22, .62, 1.35]) * 1.5; col = cv2.resize(col.astype(np.float32), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA); c = tone(col); a = np.clip(c.max(-1) * 1.5, 0, 1); save("comet", "tail", [png(c / np.maximum(a, 1e-3)[..., None], a)], -262, -46)
    X, Y = grid(-16, -16, 16, 16, k); R = np.hypot(X - .5, Y); A = np.arctan2(Y, X - .5); jet = fbm(np.cos(A) * 3 + 5, np.sin(A) * 3 + 5, R * .25, 5) - .47; coma = np.exp(-R / 2.6) * (1 + 1.6 * jet) * step(15, 7, R); core = np.exp(-(R / 1.15) ** 2) * 6; col = coma[..., None] * np.array([.55, .95, 1.15]) * 2.4 + core[..., None] * np.array([1, .98, .92]); col = cv2.resize(col.astype(np.float32), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA); c = tone(col); a = np.clip(c.max(-1) * 1.5, 0, 1); save("comet", "head", [png(c / np.maximum(a, 1e-3)[..., None], a)], -16, -16)

def orbit():
    """The night side of a planet from orbit: towns along the coasts, and a hair-thin line of air catching the sun."""
    k = 4; X, Y = grid(-500, -8, 500, 116, k * 2); R = 1000.0; top = R - np.sqrt(R * R - X * X); t = Y - top; g = 1 / np.maximum(t + 1.1, .4); far = 150 * g; side = X * g * 1.35; land = fbm(side * .11 + 11, far * .16 + 7, X * 0 + 2, 6) - .47; coast = np.exp(-((land - .015) / .035) ** 2) * (land > -.01); inland = np.clip(land * 5, 0, 1) * .3
    town = fbm(side * .55 + 3, far * .8 + 3, X * 0 + 5, 4) - .47; dens = np.clip((coast + inland) * np.clip(town * 6 + .35, 0, 1.2), 0, 1.2); web = np.abs(fbm(side * 1.15 + 8, far * 1.7 + 2, X * 0 + 9, 4) - .47); road = np.exp(-(web / .012) ** 2) * dens * .55
    g2 = np.random.default_rng(8); dens = dens * (.35 + .65 * step(4, 40, t)); spark = (g2.random(X.shape) < dens * .13) * g2.pareto(1.5, X.shape).clip(0, 7) * .55; spark = spark + cv2.GaussianBlur(spark.astype(np.float32), (0, 0), 1.3) * 1.7; lamps = (spark + road + dens * .035) * step(1.5, 22, t) * step(128, 88, Y) * (t > 0); warm = np.array([1.25, .74, .34]); cold = np.array([1.05, .98, .88]); mixv = (fbm(side * .3, far * .4, X * 0 + 12, 3) - .47)[..., None] * 3; col = lamps[..., None] * (warm + (cold - warm) * np.clip(mixv, 0, 1))
    cloud = np.clip(fbm(side * .22 + 30, far * .5 + 30, X * 0 + 4, 6) * 2.3 - 1.05, 0, 1) * step(0, 10, t); col = col * (1 - .75 * cloud[..., None]); col = cv2.resize(col.astype(np.float32), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA); c = tone(col, 1.5); a = np.clip(c.max(-1) * 1.5, 0, 1); q = png(c / np.maximum(a, 1e-3)[..., None], a); Image.fromarray(q).save(os.path.join(SCENE, "orbit_towns.webp"), lossless=True, method=5)
    sun = 172.0; s = np.exp(-(np.abs(X - sun) / 210) ** 1.25) * .9 + .10 * np.exp(-(np.abs(X) / 360) ** 4); air = np.exp(-(t / .8) ** 2) * 1.5 + np.where(t > 0, np.exp(-t / 3.0) * .34 + cloud * np.exp(-t / 9) * .16, np.exp(np.minimum(t, 0) / .8) * .5); hot = np.exp(-(np.abs(X - sun) / 46) ** 1.4) * np.exp(-(t / 1.0) ** 2); disc = np.exp(-(np.hypot(X - sun, (t + .4) * 1.0) / 2.6) ** 4) * 2.4; colour = np.clip(air * s, 0, 3); white = air * s ** 4 * .35 + hot * 1.4 + disc
    colour, white = (cv2.resize(v.astype(np.float32), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA) for v in (colour, white)); colour, white = colour / (1 + colour * .4), white / (1 + white * .5); colour, white = np.clip(colour, 0, 1) ** (1 / 1.8), np.clip(white, 0, 1) ** (1 / 1.8); a = np.clip(np.maximum(colour, white), 0, 1); a = np.where(a < .02, 0, a); k_ = np.maximum(a, 1e-3); Image.fromarray(png(np.dstack([colour / k_, white / k_, 0 * a]), a)).save(os.path.join(SCENE, "orbit_air.webp"), lossless=True, method=5); print("orbit", colour.shape)

def hole():
    exe = "/tmp/hole"; subprocess.run(["cc", "-O3", "-march=native", "-ffast-math", "-fopenmp", os.path.join(HERE, "hole.c"), "-o", exe, "-lm"], check=True); hw, hh, k, n = 330, 190, 3, 6; subprocess.run([exe, str(hw), str(hh), str(k), str(n), "/tmp/hole.raw"], check=True); W, H = 2 * hw * k, 2 * hh * k; raw = np.memmap("/tmp/hole.raw", np.float32, "r", shape=(n, H, W, 2)); size = 0
    for i in range(n): c, w = raw[i, ..., 0] * 1.0, raw[i, ..., 1] * 1.0; c, w = c * .62 / (1 + c * .62), w * .34 / (1 + w * .34); c, w = (np.clip((np.clip(v, 0, 1) ** (1 / 1.9) - .045) / .955, 0, 1) for v in (c, w)); a = np.maximum(c, w); k_ = np.maximum(a, 1e-3); f = os.path.join(SCENE, f"hole_{i}.webp"); Image.fromarray(png(np.dstack([c / k_, w / k_, 0 * a]), a)).save(f, lossless=True, method=4); size += os.path.getsize(f)
    print("hole", W, H, size // 1024, "KB")

if __name__ == "__main__":
    todo = sys.argv[1:] or ["ringed", "comet", "galaxy", "orbit", "hole", "station", "probe", "astronaut"]
    for f in os.listdir(OUT):
        if f.split("_")[0] in todo: os.remove(os.path.join(OUT, f))
    for t in todo: solid(t) if t in ("station", "probe", "astronaut") else globals()[t]()
    table = os.path.join(OUT, "parts.txt"); old = {tuple(l.split()[:2]): l.strip() for l in open(table)} if os.path.exists(table) else {}
    old = {k: v for k, v in old.items() if k[0] not in todo}; old.update(rows); open(table, "w").write("\n".join(old.values()) + "\n")
