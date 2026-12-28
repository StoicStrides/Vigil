"""Moths, seen from above with their wings open. Each wing is worked out scale by scale from where it is on the wing."""
import numpy as np, cv2, sys
from scipy.interpolate import PchipInterpolator as Curve
import os; S = int(os.environ.get('BIG', 460)); X0, X1, Y0, Y1 = -.03, 1.13, -.86, 1.06; CROP = os.environ.get('CROP'); X0, X1, Y0, Y1 = map(float, CROP.split(',')) if CROP else (X0, X1, Y0, Y1); W, H = int((X1 - X0) * S), int((Y1 - Y0) * S); Y, X = np.mgrid[0:H, 0:W].astype(np.float32); X = (X + .5) / S + X0; Y = (Y + .5) / S + Y0
rng = np.random.default_rng(4)
def noise(u, v, seed=0):
    """Smooth random numbers over any two coordinates."""
    r = np.random.default_rng(seed).random((256, 256), np.float32); i = np.floor(u).astype(int); j = np.floor(v).astype(int); a = u - i; b = v - j; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b)
    g = lambda p, q: r[(j + q) & 255, (i + p) & 255]; return (g(0, 0) * (1 - a) + g(1, 0) * a) * (1 - b) + (g(0, 1) * (1 - a) + g(1, 1) * a) * b
def fbm(u, v, seed=0, n=4):
    s, t, k = 0, 0, .5
    for i in range(n): s = s + k * noise(u, v, seed + i); t += k; k *= .5; u = u * 2.03 + 11; v = v * 2.03 + 5
    return s / t
sm = lambda a, b, v: (lambda q: q * q * (3 - 2 * q))(np.clip((v - a) / (b - a), 0, 1))
C = lambda h: np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255
def mix(a, b, k): k = np.asarray(k)[..., None]; return a * (1 - k) + b * k
bump = lambda v, c, w: np.exp(-((v - c) / w) ** 2)

class Wing:
    """[edge] is how far it reaches at each angle from its root, and [apex] is where the leading edge stops."""
    def __init__(s, root, edge, apex, ribs, wavy=0., seed=0, twist=0.):
        x, y = X - root[0], Y - root[1]; s.x, s.y = x, y; s.r = np.hypot(x, y) + 1e-6; s.a = np.degrees(np.arctan2(y, x)); s.a = s.a + twist * np.maximum(0, s.r - .55) ** 1.4 * sm(45, 60, s.a); s.far = lambda d, t: t * float(s.reach0(np.clip(d, s.lo - 30, s.hi))); d, q = zip(*edge); s.lo, s.hi = d[0], d[-1]
        reach = Curve(d, q)(np.clip(s.a, s.lo, s.hi)).astype(np.float32) * (1 + wavy * np.sin(np.radians(s.a) * 40)); far = [(b, c) for b, c in edge if b >= apex]; b, c = zip(*far); s.edge = reach
        base = Curve((s.lo - 30,) + b, (c[0] * 1.0,) + c)(np.clip(s.a, s.lo - 30, s.hi)).astype(np.float32); hair = (noise(s.a * 3.2, s.r * 9, seed + 50) - .5) * .008; s.reach0 = Curve((s.lo - 30,) + b, (c[0] * 1.0,) + c)
        s.mask = np.clip((reach * (1 + hair) - s.r) * S + .5, 0, 1) * ((s.a > s.lo) & (s.a < s.hi)); s.t = s.r / base; s.u = (s.a - apex) / (s.hi - apex)
        s.rib = np.zeros_like(X); bend = 3.0 * np.sin(s.t * 3)
        for i in range(ribs): k = apex - 2 + (s.hi - apex) * (i + .35) / ribs; s.rib = np.maximum(s.rib, np.exp(-((s.a + bend - k) * np.pi / 180 * s.r / .0042) ** 2) * sm(.05, .25, s.t))
        s.lead = np.exp(-(np.maximum(0, reach - s.r) / .012) ** 2) * (s.a < apex + 1)
    def at(s, deg, t): q = s.far(deg, t); return np.hypot(s.x - q * np.cos(np.radians(deg)), s.y - q * np.sin(np.radians(deg)))   # how far from a place on the wing

def shingle(w, seed):
    """The scales themselves, laid like roof tiles in rows out from the root. Only worth it when you can see them."""
    q = w.r * 230 + .8 * noise(w.a * 2, w.r * 30, seed + 61); row = np.floor(q); f = q - row; u = np.radians(w.a) * w.r * 210 + .5 * (row % 2) + .7 * noise(row * .37, w.a * .9, seed + 62); col = np.floor(u); x = (u - col) * 2 - 1; tip = f - .30 * x * x; tone = noise(row * 1.7 + .5, col * 2.3 + .5, seed + 63); k = min(1, max(0, (S - 600) / 700)); return 1 + k * ((tone - .5) * .42 + .30 * (np.clip(tip, 0, 1) - .45) - .34 * sm(.72, 1., np.abs(x)) * sm(.1, .5, f) - .30 * sm(.90, 1., f))
def finish(w, c, seed, dark=.35, soft=1.):
    """Veins, scales and the light across it."""
    c = c * shingle(w, seed)[..., None]; grain = noise(w.a * 5.2 + 3, w.r * 150, seed) * .6 + noise(X * 300, Y * 300, seed + 1) * .4; fold = np.sin(w.a * .55 + w.t * 2) * .5 + .5; h = w.rib * .7 + fold * .55 + fbm(X * 9, Y * 9, seed + 3) * 1.5; h = h.astype(np.float32); gx = cv2.Sobel(h, cv2.CV_32F, 1, 0, ksize=3); gy = cv2.Sobel(h, cv2.CV_32F, 0, 1, ksize=3); lit = np.clip(.86 - (gx * .55 + gy * .8) * 1.5, .45, 1.35)
    c = c * (1 - dark * w.rib[..., None] * .8) * (.70 + .60 * grain[..., None]) * lit[..., None]; c = c * (1 - .5 * w.lead[..., None] * .3); return np.clip(c * (.92 + .16 * fbm(X * 14, Y * 14, seed + 7)[..., None]), 0, 1)

def eye(c, d, r, rings):
    """Rings, from the outside in: (how big, what colour)."""
    for k, col in rings: c = mix(c, C(col), np.clip((r * k - d) * min(S / 2.2, 230) + .5, 0, 1))
    return c

# each gives back (hind wing, fore wing) as (wing, colour)
def death():
    h = Wing((.05, .04), [(-32, .02), (-24, .50), (-14, .66), (0, .68), (14, .64), (30, .56), (46, .44), (60, .30), (72, .02)], -16, 7, .012, 1); w = h.t + (fbm(h.a * .08, h.t * 3, 2) - .5) * .12
    c = mix(C('d9932b'), C('b8701c'), fbm(X * 8, Y * 8, 5)); c = mix(c, C('1b120c'), np.clip(bump(w, .66, .045) + bump(w, .86, .06) * 1.1 + sm(.96, 1, w) * .8, 0, 1)); c = mix(c, C('1b120c'), h.rib * sm(.6, .9, w) * .8)
    f = Wing((.045, -.05), [(-52, .02), (-46, .42), (-41, .78), (-36, .985), (-32, 1.0), (-24, .90), (-12, .74), (2, .58), (14, .46), (26, .33), (36, .02)], -33, 9, .006, 3); w = f.t + (fbm(f.a * .10, f.t * 4, 9) - .5) * .16; m = fbm(X * 13, Y * 13, 21, 5)
    d = mix(C('2a1d16'), C('5d4230'), m); d = mix(d, C('16100d'), np.clip(bump(w, .30, .05) + bump(w, .52, .035) * .8 + bump(w, .74, .05), 0, 1) * .85); d = mix(d, C('a88a62'), np.clip(bump(w, .40, .022) + bump(w, .815, .018) * .9, 0, 1) * sm(.35, .6, m) * .8); d = mix(d, C('8d8fa0'), sm(.55, .75, fbm(X * 22, Y * 22, 31, 4)) * .30); d = mix(d, C('e2c184'), np.clip(1 - f.at(-22, .44) / .013, 0, 1))
    return (h, c), (f, d)
def luna():
    h = Wing((.045, .05), [(-34, .02), (-24, .44), (-10, .58), (8, .62), (24, .58), (40, .55), (52, .57), (57, .63), (60, .76), (62, .95), (63.6, 1.03), (65.4, 1.0), (67.4, .80), (70, .58), (76, .36), (84, .02)], -14, 8, .0, 11, 26.); c = mix(C('bfe6b4'), C('93cf9c'), sm(.2, .9, h.r)); c = mix(c, C('e9f3cf'), bump(h.t, .97, .02) * .8); c = mix(c, C('dfeec0'), sm(.55, .95, h.r) * .6); c = eye(c, h.at(24, .60), .036, [(1, '4a2a3a'), (.86, 'e8c35a'), (.60, '7a3b52'), (.38, 'dfeadf')])
    f = Wing((.04, -.05), [(-56, .02), (-50, .44), (-44, .80), (-38, .985), (-34.5, 1.0), (-28, .86), (-16, .72), (-2, .62), (12, .50), (26, .36), (38, .02)], -35, 9, .004, 13); d = mix(C('c4eab8'), C('9ad6a4'), sm(.1, .9, f.t)); d = mix(d, C('6d3047'), np.clip(f.lead * 1.8, 0, 1)); d = mix(d, C('eef6d8'), bump(f.t, .975, .018) * .8); d = eye(d, f.at(-27, .52), .030, [(1, '4a2a3a'), (.84, 'e8c35a'), (.56, '7a3b52'), (.32, 'dfeadf')]); d = mix(d, C('83bf90'), bump(f.t + .01 * np.sin(f.a), .80, .012) * .5)
    return (h, c), (f, d)
def atlas():
    h = Wing((.05, .05), [(-30, .02), (-22, .56), (-8, .72), (10, .78), (26, .78), (42, .72), (56, .60), (68, .42), (80, .02)], -14, 8, .008, 15); q = h.t + .018 * np.sin(h.a * .5)
    def tone(w, q, tri, seed):
        m = fbm(X * 10, Y * 10, seed); c = mix(C('8a3a17'), C('b65a22'), m); c = mix(c, C('5e2110'), sm(.38, .30, q) * .8); c = mix(c, C('f0ddb8'), bump(q, .40, .012)); c = mix(c, C('2a0f0a'), bump(q, .425, .012)); c = mix(c, C('c96f4a'), sm(.44, .60, q) * .55); c = mix(c, C('e9c9a8'), bump(q, .70, .040) * sm(.35, .6, noise(X * 90, Y * 90, seed + 3)) * .8); c = mix(c, C('2a0f0a'), bump(q, .755, .012)); c = mix(c, C('f3e3c4'), bump(q, .735, .010)); c = mix(c, C('d79a45'), sm(.84, .88, q)); c = mix(c, C('3a1610'), bump(q, .925 + .018 * np.sin(w.a * 1.1), .010)); c = mix(c, C('7a3d1c'), sm(.965, .99, q) * .8)
        d = w.at(*tri); a = np.arctan2(np.sin(np.radians(w.a - tri[0])) * w.r, (w.t - tri[1]) * w.r / np.maximum(w.t, .05)); rr = .074 * (.62 + .38 * np.cos(3 * a) ** 2 * np.where(np.cos(3 * a) > 0, 1, .3)); k = np.clip((rr - d) * S / 2 + .5, 0, 1); c = mix(c, C('240d08'), np.clip((rr + .012 - d) * S / 2 + .5, 0, 1)); return mix(c, C('e6cfae') * (.86 + .2 * m[..., None]), k)
    c = tone(h, q, (12, .54), 41)
    f = Wing((.04, -.05), [(-50, .02), (-45, .50), (-40, .86), (-34, 1.08), (-28, 1.10), (-23, 1.02), (-17, .86), (-6, .74), (8, .66), (20, .54), (30, .36), (40, .02)], -30, 9, .004, 17); q = f.t + .014 * np.sin(f.a * .6); d = tone(f, q, (-14, .54), 47)
    d = mix(d, C('e7b25a'), sm(.80, .92, f.t) * sm(-19, -25, f.a)); d = mix(d, C('c4506a'), bump(f.t, .84, .035) * sm(-19, -24, f.a) * .8); d = eye(d, f.at(-25.5, .90), .020, [(1, '1a0b08'), (.5, '5a3a30')]); d = mix(d, C('5a1e12'), bump(f.a, -29 + 9 * (f.t - .85), 1.2) * sm(.8, .86, f.t) * .7)
    return (h, c), (f, d)
def emperor():
    def rings(c, w, deg, t, r):
        q = w.far(deg, t); ang = np.arctan2(w.y - q * np.sin(np.radians(deg)), w.x - q * np.cos(np.radians(deg))); d = w.at(deg, t); fib = .74 + .52 * noise(ang * 30 + 200, d * 90, 7) + .22 * np.sin(ang * 3 + 1.2) * sm(.02, .06, d); e = eye(c, d, r, [(1.28, '2a2427'), (1.12, 'd9c7ad'), (1.0, '7a2f33'), (.86, '15100f'), (.52, '3b2a22'), (.30, '0a0808')]); lit = C('8a5a3a') * (np.exp(-((d - r * .69) / (r * .12)) ** 2) * fib)[..., None]; return e * np.where(d < r * 1.28, fib, 1)[..., None] + lit * .62
    h = Wing((.045, .04), [(-32, .02), (-22, .52), (-8, .66), (10, .70), (28, .66), (46, .56), (60, .40), (74, .02)], -14, 8, .006, 21); m = fbm(X * 12, Y * 12, 23); q = h.t + .022 * np.sin(h.a * .75) ; c = mix(C('8d8784'), C('5b5554'), m); c = mix(c, C('d08a3a'), sm(.55, .15, h.t) * .0 + bump(h.t, .55, .30) * .25); c = mix(c, C('241f21'), bump(q, .76, .014) + bump(q, .80, .010) * .8); c = mix(c, C('ddd3c6'), bump(q, .88, .035)); c = mix(c, C('4a3f3d'), sm(.94, .97, q)); c = rings(c, h, 24, .56, .064)
    f = Wing((.04, -.05), [(-54, .02), (-48, .46), (-42, .80), (-36, .97), (-32, .98), (-24, .90), (-10, .80), (4, .70), (18, .56), (30, .38), (42, .02)], -33, 9, .004, 23); m = fbm(X * 12, Y * 12, 27); q = f.t + .022 * np.sin(f.a * .8); d = mix(C('9a9390'), C('625a5a'), m); d = mix(d, C('b5484f'), bump(f.t, .80, .10) * sm(-14, -30, f.a) * .6); d = mix(d, C('241f21'), np.clip(bump(q, .27, .018) + bump(q, .74, .012) + bump(q, .775, .010) * .8, 0, 1)); d = mix(d, C('c9584f'), bump(q, .245, .016) * .7); d = mix(d, C('e4dbce'), bump(q, .87, .035)); d = mix(d, C('4a3f3d'), sm(.935, .96, q)); d = rings(d, f, -13, .50, .070)
    return (h, c), (f, d)
def tiger():
    h = Wing((.05, .04), [(-34, .02), (-24, .48), (-10, .62), (8, .64), (26, .60), (44, .50), (60, .36), (74, .02)], -16, 7, .0, 31); c = mix(C('e8541c'), C('c83a12'), fbm(X * 9, Y * 9, 33))
    for a, t, r in ((-6, .46, .052), (10, .80, .062), (-14, .82, .048), (32, .78, .050), (24, .42, .034), (50, .74, .036)): d = h.at(a, t) + (noise(X * 30, Y * 30, 35) - .5) * .02; c = mix(c, C('e9b23a'), np.clip((r + .010 - d) * S / 2, 0, 1)); c = mix(c, C('12142a'), np.clip((r - d) * S / 2, 0, 1)); c = mix(c, C('3a4a8a'), np.clip((r * .5 - d) * S / 6, 0, 1) * .5)
    f = Wing((.045, -.05), [(-54, .02), (-48, .44), (-42, .76), (-36, .93), (-30, .95), (-20, .86), (-6, .74), (8, .62), (20, .48), (32, .32), (42, .02)], -32, 9, .0, 37); u = f.a * .115; v = f.t * 3.4; e = fbm(u * .7 + 3, v * .9, 39, 3); q = np.abs(noise(u + e * 2.2, v + e * 1.6, 43) - .5) ; k = sm(.055, .095, q); d = mix(C('f1e7d2'), C('3f2415'), k); d = mix(d, C('5a3520'), k * fbm(X * 16, Y * 16, 45) * .5)
    return (h, c), (f, d)
def hawk():
    h = Wing((.05, .04), [(-34, .02), (-24, .42), (-12, .52), (4, .52), (20, .47), (38, .36), (54, .22), (66, .02)], -16, 7, .0, 51); c = mix(C('1c1416'), C('d8527a'), sm(.40, .62, h.t + (fbm(X * 12, Y * 12, 53) - .5) * .2)); c = mix(c, C('f0c9cf'), sm(.965, .985, h.t))
    f = Wing((.045, -.05), [(-50, .02), (-44, .46), (-38.5, .82), (-34, .985), (-31, .99), (-24, .82), (-12, .62), (2, .46), (14, .35), (26, .24), (38, .02)], -31.5, 9, .0, 53); q = f.t + (fbm(X * 7, Y * 7, 57) - .5) * .06; line = f.a + 26 * (f.t - .6); d = mix(C('a8964a'), C('8b7a38'), fbm(X * 15, Y * 15, 55)); d = mix(d, C('d9688c'), np.clip(bump(line, -9, 3.2) + bump(line, -25, 2.0) * .8, 0, 1)); d = mix(d, C('cf4f78'), sm(.82, .90, q)); d = mix(d, C('e58aa6'), np.clip(f.lead * 1.6, 0, 1) * .8); d = mix(d, C('f4e6da'), np.clip(1 - f.at(-28, .42) / .010, 0, 1)); d = mix(d, C('241416'), sm(.20, .10, f.t) * .8)
    return (h, c), (f, d)

BODY = { # the thorax, the tail, the head, bands on the tail, how fat, how long, feathery or not
    'death': ('2c211c', 'd39a35', '241a16', '17100e', 1.25, .42, 0), 'luna': ('f3f1e4', 'efece0', 'f0eee2', 'd9d6c6', 1.0, .26, 1), 'atlas': ('8a3518', 'c9793a', '7a2c14', 'f0ddb8', .92, .26, 1), 'emperor': ('6d6563', '8a807c', '5c5453', 'c9beb2', .95, .28, 1), 'tiger': ('5a2c17', 'd8431a', '4a2412', '1a1220', 1.05, .30, 0), 'hawk': ('a3914a', 'cf5b80', '9a8842', 'b09a50', 1.0, .38, 0)}
def body(k):
    thorax, tail, head, band, fat, long, comb = BODY[k]; Z = 2; w, h = int(.62 * S) * Z, int(1.06 * S) * Z; c = np.zeros((h, w, 4), np.float32); ox, oy = w / 2, .44 * S * Z; u = S * Z; R = np.random.default_rng(len(k))
    im = np.zeros((h, w, 4), np.uint8); P = lambda x, y: (int((ox + x * u) * 16), int((oy + y * u) * 16)); ink = lambda q, a=1.: tuple(float(v) for v in (np.clip(q, 0, 1) * 255)[::-1]) + (255. * a,)
    def line(a, b, col, t=1): cv2.line(im, P(*a), P(*b), ink(col), max(t, round(t * S / 1600)) if t > 1 else 1, cv2.LINE_AA, 4)
    for s in (-1, 1): # antennae
        x, y, a = s * .018, -.172, -np.pi / 2 + s * .62; col = C({'death': 'cbb68e', 'hawk': 'e0b8b4', 'tiger': 'e8dcc6'}.get(k, 'b08a50'))
        for i in range(34):
            q = i / 34; nx, ny = x + np.cos(a) * .0062, y + np.sin(a) * .0062; line((x, y), (nx, ny), col * .9, 5 if not comb else 3)
            if comb: l = .050 * np.sin(np.pi * min(1, q * 1.02 + .06)) ** .7; [line((x, y), (x + np.cos(a + z * 1.0) * l, y + np.sin(a + z * 1.0) * l), col * (.62 + .3 * R.random()), 1 if S < 2400 else 2) for z in (-1, 1) for _ in (0, 1)]
            x, y = nx, ny; a += s * (.018 if comb else .012)
    def fur(cx, cy, rx, ry, n, colour, l, down=1.):
        n = int(n * max(1, S / 1600)) # finer hairs, so more of them
        p = R.uniform(-1, 1, (n * 2, 2)); p = p[(p ** 2).sum(1) < 1][:n]; p = p[np.argsort(-p[:, 1] * down)]
        for x, y in p:
            z = np.sqrt(max(0, 1 - x * x - y * y)); lit = .34 + .85 * max(0, -.45 * y * .8 + .75 * z - .18 * x) ; b = colour(x, y) * lit * R.uniform(.62, 1.25); a = np.arctan2(y * .5 + down * .9, x * 1.1) + R.normal(0, .22); q = l * R.uniform(.6, 1.2); sx, sy = cx + x * rx, cy + y * ry; line((sx, sy), (sx + np.cos(a) * q, sy + np.sin(a) * q), b, 1 if R.random() < .6 else 2)
    def tailc(x, y):
        s = (y + 1) / 2; v = C(tail); b = max(0, np.cos(s * np.pi * 14)) ** 3
        if k == 'death': v = v * 1.0 if abs(x) > .26 else C('5a6276'); v = v * (1 - .85 * b)
        elif k == 'tiger': v = v * (1 - .8 * b * (abs(x) < .55))
        elif k == 'hawk': v = C('a3914a') if abs(x) < .16 or .45 < abs(x) < .60 else v
        else: v = v * (1 - .25 * b) + C(band) * .2 * b
        return v
    def thoraxc(x, y):
        v = C(thorax)
        if k == 'death':
            d = np.hypot(x / .62, (y - .10) / .60); v = C('d9bd84') if d < 1 else v; v = C('1c1210') if min(np.hypot((abs(x) - .27) / .17, (y + .02) / .20), np.hypot(x / .07, (y - .28) / .13)) < 1 else v; v = C('3a2a20') if .52 < y < .62 and abs(x) < .34 and d < 1 else v
        elif k == 'hawk': v = C('d9688c') if .30 < abs(x) < .46 or abs(x) > .9 else v
        elif k == 'tiger': v = v if y > -.55 else C('b8351a')
        elif k in ('atlas',): v = v if abs(y + .45) > .10 else C('f0ddb8')
        return v
    n = 1.0; fur(0, .10 + long * .55, .068 * fat, long * .62, 9000, tailc, .030); fur(0, .005, .098 * fat, .145, 9000, thoraxc, .036); fur(0, -.142, .040 * fat, .040, 2600, lambda x, y: C(head), .024, -.8)
    for s in (-1, 1): cv2.ellipse(im, P(s * .041 * fat, -.150), (int(.012 * u * 16), int(.019 * u * 16)), s * 18, 0, 360, (12, 9, 8, 255), -1, cv2.LINE_AA, 4); cv2.ellipse(im, P(s * .044 * fat, -.156), (int(.005 * u * 16), int(.009 * u * 16)), s * 18, 0, 360, (44, 34, 30, 255), -1, cv2.LINE_AA, 4)
    f = im.astype(np.float32) / 255; f[..., :3] *= f[..., 3:]; f = cv2.resize(f, (w // Z, h // Z), interpolation=cv2.INTER_AREA); a = np.maximum(f[..., 3:], 1e-4); return np.dstack([f[..., :3] / a, f[..., 3]])

MAKE = dict(death=death, luna=luna, atlas=atlas, emperor=emperor, tiger=tiger, hawk=hawk)
OUT = os.environ.get('OUT', 'out'); NAME = os.environ.get('NAME', '')
if __name__ == "__main__":
    sheet = []
    for i, k in enumerate(sys.argv[1:] or MAKE):
        (h, c), (f, d) = MAKE[k](); c = finish(h, c, i * 10 + 100); d = finish(f, d, i * 10 + 105); big = max(1, S / 1600); shade = cv2.GaussianBlur(f.mask.astype(np.float32), (0, 0), 7 * big); shade = np.roll(shade, round(6 * big), 0) * (1 - f.mask); c = c * (1 - .55 * shade[..., None]); fringe = lambda w: 1
        a = 1 - (1 - h.mask) * (1 - f.mask); col = (c * h.mask[..., None] * (1 - f.mask[..., None]) + d * f.mask[..., None]) / np.maximum(a, 1e-3)[..., None]; wing = np.dstack([col[..., ::-1], a]); b = np.zeros((2, 2, 4)) if os.environ.get('NOBODY') else body(k); q = lambda v: (np.clip(v, 0, 1) * 255 + .5).astype(np.uint8)
        cv2.imwrite(f'{OUT}/{NAME or k}_wing.webp', q(wing), [cv2.IMWRITE_WEBP_QUALITY, 90]); cv2.imwrite(f'{OUT}/{NAME or k}_body.webp', q(b), [cv2.IMWRITE_WEBP_QUALITY, 92])
        if CROP or S > 700: print(k, wing.shape); continue
        P = np.zeros((H, int(2.3 * S), 3)); cx = P.shape[1] // 2; o = cx + int(X0 * S); s = P[:, o:o + W]; s[:] = s * (1 - a[..., None]) + wing[..., :3] * a[..., None]; m = P[:, ::-1][:, o:o + W]; m[:] = m * (1 - a[..., None]) + wing[..., :3] * a[..., None]; x, y = cx - b.shape[1] // 2, int((-Y0 - .44) * S); t = P[y:y + b.shape[0], x:x + b.shape[1]]; bb = b[:t.shape[0]]; t[:] = t * (1 - bb[..., 3:]) + bb[..., :3] * bb[..., 3:]; sheet.append(q(P))
    if not sheet: raise SystemExit
    n = len(sheet); r = [np.hstack(sheet[j:j + 3] + [sheet[0] * 0] * (3 - len(sheet[j:j + 3]))) for j in range(0, n, 3)]; t = np.vstack(r); os.environ.get('BIG') or cv2.imwrite('/tmp/s/moths.png', cv2.resize(t, None, fx=.55, fy=.55, interpolation=cv2.INTER_AREA)); print(W, H, b.shape)
