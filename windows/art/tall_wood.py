"""The forest from ../../tools/art/wood.py, painted again for a laptop's taller screen. The trees that animals stop between are
in the same places, with more height above them, more ground in front, and more trees at the sides.

python3 tall_wood.py [pixels for each unit] [which forest] [only this row]"""
import cv2, numpy as np, os, subprocess, sys, struct, tempfile
F, HY, EYE, CX = 520, 222, 1.15, 440
# How far the picture reaches to the left of the old one's zero, and above it, and how big it is.
LEFT, UP, WIDE, HIGH = 160, 165, 1200, 625
R = np.random.default_rng(int(sys.argv[2]) if len(sys.argv) > 2 else 5); rods = []

def trunk(sx, z, w, lean=None, bend=.020):
    """[sx] is where it stands on the screen at eye height, and [w] is half its width there."""
    x = (sx - CX) * z / F; r = w * z / F; seed = int(R.integers(1, 9000)); lean = R.normal(0, .028) if lean is None else lean; top = EYE + (HY + UP + 30) * z / F; low = EYE - (HIGH - UP - HY + 60) * z / F; step = max(.03, r * .5); mine = []
    h = max(-.12, low); X = x - np.sin(lean) * (EYE - h); a = lean; s = 0; pts = [(X, h)]
    while pts[-1][1] < top: a += R.normal(0, bend) * np.sqrt(step / .12) * .5 + (lean - a) * .05; pts.append((pts[-1][0] + np.sin(a) * step, pts[-1][1] + np.cos(a) * step))
    flare = R.uniform(1.35, 1.8); rad = lambda q: r * (1 - .035 * (q - EYE)) * (1 + (flare - 1) * np.exp(-max(0, q + .10) / (.10 + r * .55)))
    for k in range(int(3 + R.integers(0, 4))):        # roots, running off into the leaves
        d = R.uniform(-1.3, 1.3); a = -np.pi / 2 + d; px, py = pts[0][0] + d * r * .75, .10 + r * .5; l = r * R.uniform(1.6, 3.0); q = r * R.uniform(.28, .42); m = 14
        for i in range(m): a += R.normal(0, .10) + (np.sign(d) * .055 if a > -np.pi or a < 0 else 0); nx, ny = px + np.cos(a) * l / m, max(-.10, py + np.sin(a) * l / m); mine.append((px, py, z - .01, q * (1 - i / m * .75), nx, ny, z - .01, q * (1 - (i + 1) / m * .75), i * l / m, seed + 50 + k, 0, 0)); px, py = nx, ny
    for k in range(R.poisson(1.1 if w > 9 else .4)):    # where a branch broke off long ago
        i = int(R.uniform(.35, .98) * (len(pts) - 1)); way = R.choice([-1, 1]); a = np.pi / 2 - way * R.uniform(.7, 1.4); px, py = pts[i]; l = r * R.uniform(1.3, 2.6); q = r * R.uniform(.10, .22); m = 7
        for j in range(m): nx, ny = px + np.cos(a) * l / m, py + np.sin(a) * l / m; mine.append((px, py, z + .005, q * (1 - j / m * .45), nx, ny, z + .005, q * (1 - (j + 1) / m * .45), j * l / m, seed + 90 + k, 0, 0)); px, py = nx, ny; a += R.normal(0, .12)
    for (p, q) in zip(pts, pts[1:]): mine.append((p[0], p[1], z, rad(p[1]), q[0], q[1], z, rad(q[1]), s, seed, 0, 0)); s += step
    return z, mine

def row(n, z0, z1, w0, w1, jitter=.30, x0=-172, x1=1052):
    gap = (x1 - x0) / n; return [trunk(x0 + gap * (i + .5 + R.uniform(-jitter, jitter)), R.uniform(z0, z1), R.uniform(w0, w1)) for i in range(n)]

def leaf(m, x, y, z, a, l, w, tone): m.append((x, y, z, w, x + np.cos(a) * l, y + np.sin(a) * l, z, w, 0, R.uniform(0, 6.28), 1, tone))
def at(sx, z): return (sx - CX) * z / F

def stem(m, x, y, z, a, l, r0, r1, curl=0., n=8, seed=None, wobble=.06):
    """A bare stalk or stick. Gives back the places along it."""
    seed = seed or int(R.integers(1, 9000)); out = [(x, y, a)]
    for i in range(n):
        a += curl / n + R.normal(0, wobble); nx, ny = x + np.cos(a) * l / n, y + np.sin(a) * l / n; m.append((x, y, z, r0 + (r1 - r0) * i / n, nx, ny, z, r0 + (r1 - r0) * (i + 1) / n, i * l / n, seed, 0, 0)); x, y = nx, ny; out.append((x, y, a))
    return out

def fern(sx, z, size, n=9, tone=1.):
    x = at(sx, z); m = []; base = R.uniform(-.02, .02)
    for k in range(n):
        d = np.linspace(-1.25, 1.25, n)[k] + R.normal(0, .10); l = size * R.uniform(.75, 1.15) * (1 - .18 * abs(d)); zz = z + R.uniform(-.06, .06); c = 30; a = np.pi / 2 - d * .75; tn = tone * R.uniform(.45, 1)
        px, py = x + base, -.03
        for i in range(c):
            u = (i + 1) / c; a -= np.sign(d) * (.024 + .068 * u) * (.4 + abs(d)); nx, ny = px + np.cos(a) * l / c, py + np.sin(a) * l / c; m.append((px, py, zz, .0035 * (1 - u * .7), nx, ny, zz, .003 * (1 - u * .7), 0, 5, 0, 0)); px, py = nx, ny
            w = l * .30 * np.sin(np.pi * min(1, .10 + u * .92)) ** .75 * (1 - .45 * u)
            for s in (-1, 1): leaf(m, px, py, zz + .001 * s, a + s * R.uniform(1.0, 1.25), w, max(.0028, l / c * .36), tn * R.uniform(.7, 1.1))
    return z, m

def bush(sx, z, wide, tall, n=900, tone=1., big=.030):
    """Thin stems with small leaves all over them, thickest near the outside."""
    x = at(sx, z); wide = wide * z / F; m = []; tips = []
    for k in range(int(10 + wide * 26)):
        d = R.uniform(-1, 1); a = np.pi / 2 - d * 1.05; l = tall * R.uniform(.65, 1.12) * (1 - .30 * abs(d)); pts = stem(m, x + d * wide * .45, -.04, z + R.uniform(-.12, .10), a, l, .006, .002, -d * .5, 9, wobble=.10); tips += [(p, i) for i, p in enumerate(pts) if i > 2]
        for i in (3, 5, 7): p = pts[i]; more = stem(m, p[0], p[1], z + R.uniform(-.12, .10), p[2] + R.choice([-1, 1]) * R.uniform(.5, 1.1), l * R.uniform(.2, .4), .004, .0015, 0, 5, wobble=.12); tips += [(w, 6) for w in more[1:]]
    for _ in range(n):
        (px, py, a), i = tips[int(R.integers(len(tips)))]; h = py / tall; leaf(m, px + R.normal(0, .012), py + R.normal(0, .012), z + R.uniform(-.16, .14), a + R.normal(0, .9), big * R.uniform(.7, 1.4), big * R.uniform(.22, .34), tone * R.uniform(.25, 1) * (.35 + .75 * min(1, h)))
    stems = [q for q in m if q[10] == 0]; leaves = sorted((q for q in m if q[10] == 1), key=lambda q: -q[2]); return z, stems + leaves

def tuft(sx, z, n=26, tall=.20, spread=.10, tone=1.): return z, blades([], at(sx, z), z, n, tall, spread, tone)

def blades(m, x, z, n, tall, spread, tone):
    for _ in range(n):
        d = R.normal(0, .42); l = tall * R.uniform(.5, 1.1); px, py, a = x + R.normal(0, spread), -.02, np.pi / 2 - d; leaf(m, px, py, z + R.uniform(-.05, .05), a, l * .6, R.uniform(.0028, .005), tone * R.uniform(.3, 1)); leaf(m, px + np.cos(a) * l * .5, py + np.sin(a) * l * .5, z, a - np.sign(d) * R.uniform(.25, .7), l * .5, R.uniform(.002, .004), tone * R.uniform(.3, 1))
    return m

def log(sx0, sx1, z, r, y=.02, tilt=.03):
    """A trunk that came down years ago."""
    m = []; x0, x1 = at(sx0, z), at(sx1, z); seed = int(R.integers(1, 9000)); n = 26; l = x1 - x0; py = r + y; px = x0; a = tilt
    pts = stem(m, px, py, z, a, l, r, r * .74, R.normal(0, .05), n, seed, .012)
    for k in range(6): p = pts[int(R.uniform(.08, .95) * n)]; way = R.choice([1, 1, -1]); stem(m, p[0], p[1] + r * .5 * way, z + .01, way * R.uniform(.9, 2.1), r * R.uniform(1.4, 3.2), r * R.uniform(.14, .26), r * .06, R.normal(0, .5), 9, seed + k + 1, .10)
    for _ in range(int(l * 420)): p = pts[int(R.integers(n))]; leaf(m, p[0] + R.uniform(-.06, .06), p[1] + r * R.uniform(.55, .98), z - r * .9, R.uniform(-.4, 3.5), R.uniform(.010, .022), .0045, R.uniform(.3, .9))      # moss
    return z, m

def sticks(sx, z, n=5, size=.5):
    m = []
    for _ in range(n): a = R.normal(0, .30) + (np.pi if R.random() < .5 else 0); p = stem(m, at(sx, z) + R.normal(0, .25), R.uniform(.0, .05), z + R.uniform(-.1, .1), a, size * R.uniform(.5, 1.2), R.uniform(.006, .014), .003, R.normal(0, .4), 9, None, .09); w = p[4]; stem(m, w[0], w[1], z, w[2] + R.choice([-1, 1]) * R.uniform(.4, .9), size * .35, .005, .002, 0, 5, None, .1)
    return z, m

def toadstools(sx, z, n=5):
    m = []
    for _ in range(n): x = at(sx, z) + R.normal(0, .07); h = R.uniform(.035, .075); c = h * R.uniform(.45, .65); zz = z + R.uniform(-.04, .04); m.append((x, -.01, zz, c * .20, x + R.normal(0, .004), h, zz, c * .16, 0, 3, 0, 0)); leaf(m, x - c, h, zz - .01, 0, c * 2, c * .55, 1.5)
    return z, m

def undergrowth():
    """Low in the gaps, so that it hides feet and never faces, and higher against the trunks."""
    a = []
    # behind everybody
    for sx in np.arange(-168, 1052, 34): a.append(fern(sx + R.uniform(-12, 12), R.uniform(6.0, 8.5), R.uniform(.35, .6), 7, .7))
    for sx, w, h in ((30, 70, .50), (150, 60, .55), (268, 74, .50), (392, 60, .60), (520, 80, .52), (650, 66, .58), (740, 60, .50), (870, 70, .55)): a.append(bush(sx, R.uniform(5.95, 6.6), w, h, 700, .75, .026))
    # between the far ones and the near ones
    for sx, z, s in ((66, 4.9, .42), (128, 5.0, .30), (180, 4.7, .46), (238, 5.1, .30), (300, 4.8, .50), (372, 5.0, .40), (420, 5.2, .30), (482, 4.8, .46), (549, 4.9, .48), (628, 5.0, .36), (704, 4.8, .46), (770, 4.9, .40), (842, 4.7, .46)): a.append(fern(sx, z, s, 9, .85))
    for sx, w, h in ((160, 46, .42), (288, 40, .40), (500, 44, .42), (668, 56, .44), (858, 50, .46)): a.append(bush(sx, R.uniform(4.5, 5.2), w, h, 620, .85, .026))
    for sx in np.arange(-166, 1052, 30): a.append(tuft(sx + R.uniform(-10, 10), R.uniform(4.3, 5.7), 22, .20, .08, .7))
    # nearest: these are what the near ones stand behind
    for sx, z, w, h, n in ((150, 3.32, 44, .46, 900), (258, 3.06, 60, .36, 900), (398, 3.42, 40, .44, 800), (522, 2.96, 58, .32, 800), (660, 3.38, 44, .48, 900), (764, 3.07, 48, .34, 800), (882, 2.92, 70, .44, 1100), (8, 2.86, 70, .42, 1100), (-46, 3.3, 50, .44, 700), (930, 3.3, 50, .42, 700)): a.append(bush(sx, z, w, h, n, 1., .024))
    for sx, z, s, n in ((66, 3.05, .40, 13), (112, 3.45, .36, 11), (186, 3.2, .38, 13), (222, 3.55, .34, 11), (318, 3.15, .36, 13), (360, 3.5, .36, 11), (432, 3.2, .36, 13), (474, 3.55, .38, 11), (566, 3.0, .32, 13), (690, 3.2, .38, 13), (724, 3.6, .36, 11), (800, 3.1, .36, 13), (842, 3.55, .38, 11)): a.append(fern(sx, z, s, n, 1.))
    a += [log(540, 700, 3.72, .058, -.01, .075), sticks(210, 3.4, 5, .5), sticks(340, 3.3, 6, .55), sticks(450, 3.15, 4, .45), sticks(806, 3.3, 5, .5), toadstools(618, 3.42, 6), toadstools(300, 2.98, 4), toadstools(716, 3.5, 4)]
    for sx in np.arange(-168, 1052, 26): a.append(tuft(sx + R.uniform(-9, 9), R.uniform(2.85, 3.9), 26, .17, .07, .9))
    # further out to the sides
    for sx, z, w, h in ((-120, 6.2, 66, .52), (985, 6.3, 62, .55), (-96, 4.9, 48, .44), (962, 4.7, 46, .42), (-128, 3.25, 54, .44), (1010, 3.2, 52, .42)): a.append(bush(sx, z, w, h, 800, .9, .024))
    for sx, z, s in ((-150, 3.4, .38), (-84, 3.1, .36), (-22, 3.5, .36), (930, 3.55, .36), (985, 3.05, .38), (1040, 3.4, .36), (-140, 4.8, .44), (905, 4.9, .40), (1030, 5.0, .44)): a.append(fern(sx, z, s, 11, .95))
    # A last row along the bottom, right by your feet, that the smaller screen never had room for.
    for sx in np.arange(-170, 1052, 62): a.append(fern(sx + R.uniform(-22, 22), R.uniform(2.42, 2.78), R.uniform(.24, .36), int(R.integers(9, 13)), .62))
    for sx in np.arange(-170, 1052, 118): a.append(bush(sx + R.uniform(-34, 34), R.uniform(2.45, 2.75), R.uniform(40, 70), R.uniform(.24, .34), 620, .6, .022))
    for sx in np.arange(-172, 1052, 19): a.append(tuft(sx + R.uniform(-8, 8), R.uniform(2.40, 2.85), 24, .16, .07, .6))
    return a

def wall():
    all = []
    # In front, set by hand, so that there's always somewhere for a pair of eyes to be.
    for sx, z, w, lean in ((-70, 3.2, 30, .02), (14, 3.0, 40, -.02), (152, 3.5, 25, .025), (268, 3.2, 33, -.03), (398, 3.6, 21, .02), (524, 3.1, 36, .035), (652, 3.55, 22, -.03), (770, 3.25, 28, .015), (889, 3.1, 34, -.012), (968, 3.4, 26, .01), (-172, 3.45, 27, -.015), (1062, 3.15, 35, .02)): all.append(trunk(sx, z, w, lean))
    for sx, z, w, lean in ((50, 4.6, 19, .02), (165, 5.0, 15, -.02), (300, 4.7, 17, .01), (384, 5.4, 11, -.01), (482, 5.2, 15, .01), (549, 4.6, 19, -.01), (640, 5.3, 12, .01), (704, 5.1, 14, -.04), (842, 4.8, 17, .02), (-122, 4.9, 16, .01), (-24, 5.2, 13, -.02), (925, 5.1, 14, .02), (1014, 4.7, 18, -.01)): all.append(trunk(sx, z, w, lean))
    all += row(21, 6.4, 8.4, 9, 15) + row(32, 9, 12, 6, 10) + row(54, 13, 19, 3.5, 6.5) + row(73, 20, 30, 2, 4)
    all += undergrowth()
    for z, mine in sorted(all, key=lambda q: -q[0]): rods.extend(mine)

if __name__ == "__main__":
    # Wider than any screen, so that there's always something at the edges.
    px = float(sys.argv[1]) if len(sys.argv) > 1 else 2.88; W, H = round(WIDE * px), round(HIGH * px); wall(); a = np.array(rods, np.float32); print(len(a), "rods", W, H)
    work = tempfile.mkdtemp(prefix="tall_wood_"); here = os.path.dirname(os.path.abspath(__file__)); prog, rodfile, light = (os.path.join(work, n) for n in ("wood", "wood.bin", "wood.f32"))
    subprocess.run(["gcc", "-O3", "-march=native", "-ffast-math", "-fopenmp", os.path.join(here, "tall_wood.c"), "-o", prog, "-lm"], check=True); open(rodfile, "wb").write(struct.pack("ii", len(a), 0) + a.tobytes())
    out = os.environ.get("OUT") or os.path.join(here, "../assets/forest"); grain = np.random.default_rng(1).uniform(-.5, .5, (H, W)).astype(np.float32); enc = lambda v: np.clip(np.clip(v, 0, 1) ** (1 / 2.2) * 255 + grain * (v > .0003), 0, 255).astype(np.uint8)
    for name, n, f, g, b in (("back", 5.8, 99, 1, .55), ("mid", 4.2, 5.8, 0, .22), ("front", 0, 4.2, 0, -.30)):
        if len(sys.argv) > 3 and sys.argv[3] != name: continue
        subprocess.run([prog, rodfile, light, str(W), str(H), str(px), str(n), str(f), str(g), str(b), str(LEFT), str(UP)], check=True)
        v = np.fromfile(light, np.float32).reshape(H, W, 5); a = v[..., 4]; u = v / np.maximum(a, 1e-3)[..., None]
        for what, k, gain in (("moon", 0, .42), ("left", 1, .85), ("right", 2, .85)): cv2.imwrite(f"{out}/{name}_{what}.webp", enc(u[..., k] * gain), [cv2.IMWRITE_WEBP_QUALITY, 80])
        if name != "back": cv2.imwrite(f"{out}/{name}_cover.webp", (np.clip(a, 0, 1) * 255 + .5).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 90])
        print(name, flush=True)
