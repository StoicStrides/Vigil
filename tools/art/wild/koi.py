"""Koi from straight above, swimming to the right, plus lily pads and a flower. Straight here: the app bends them."""
import numpy as np, cv2, sys
from scipy.interpolate import PchipInterpolator as Curve
from moths import noise, fbm, sm, C, mix, bump
import os; L = int(os.environ.get('LONG', 960)); W, H = L, round(L * 440 / 960); OUT = os.environ.get('OUT', 'out'); Y, X = np.mgrid[0:H, 0:W].astype(np.float32); s = 1 - (X + .5) / L; v = (Y + .5 - H / 2) / L   # s runs from the nose to the end of the tail
half = Curve([0, .012, .04, .09, .16, .26, .36, .50, .64, .74, .80, .84], [.0, .026, .046, .066, .084, .094, .092, .076, .050, .030, .023, .020])
def cover(d, soft=1.4): return np.clip(d * L / soft + .5, 0, 1)
def fan(ox, oy, a0, a1, reach, rays, seed, curl=0.):
    """A thin fin: rays spreading from one place, see-through towards the edge."""
    x = -(s - ox); y = v - oy; r = np.hypot(x, y) + 1e-6; a = np.degrees(np.arctan2(y, -x)); a = a + curl * r; q = (a - a0) / (a1 - a0); inside = (q > 0) & (q < 1); R = reach(np.clip(q, 0, 1)); t = r / R
    ray = .5 + .5 * np.cos(q * rays * 2 * np.pi + noise(q * 9, t * 3, seed) * 1.5); edge = np.clip((R * (1 + .03 * ray) - r) * L / 2 + .5, 0, 1); a = edge * inside * np.clip(np.minimum(q, 1 - q) * r * np.radians(abs(a1 - a0)) * L / 2 + .3, 0, 1)
    return a * (.84 - .66 * sm(.1, 1, t)) * (.55 + .55 * ray), .55 + .5 * ray * (1 - .4 * t)
def koi(kind, only=False):
    w = half(np.clip(s, 0, .84)); u = np.clip(v / np.maximum(w, 1e-4), -1, 1); n = np.sqrt(np.maximum(0, 1 - u * u)); body = cover(w - np.abs(v)) * (s < .84)
    wob = (fbm(s * 9 + 3, v * 9 + 3, 5) - .5); sd = dict(kohaku=3, sanke=8, showa=14, ogon=1, asagi=2, tancho=1)[kind]
    white, red, black = C('efe9df'), C('d8371a'), C('17151a'); red2 = mix(C('e2481f'), C('b92410'), fbm(s * 14, v * 14, 7))
    def patch(blobs, size=1.):   # soft lumps with a crisp edge
        q = 0
        for cs, cv, rs, rv in blobs: q = np.maximum(q, 1.2 - np.hypot((s - cs) / rs, (u - cv) / rv) + (fbm(s * 17 + cs * 40, v * 17, sd + 60) - .5) * 1.1)
        return np.clip((q - .2) * (14 if L < 1000 else 34), 0, 1)
    g_ = {}
    c = np.broadcast_to(white, s.shape + (3,)).copy(); c = mix(c, C('e8d9d0'), sm(.4, 1, np.abs(u)) * .5)
    if kind == 'kohaku': c = mix(c, red2, patch([(.11, 0, .060, .62), (.30, -.2, .085, .95), (.50, .25, .070, .9), (.69, -.1, .050, 1.1)]))
    if kind == 'sanke': c = mix(c, red2, patch([(.10, .05, .058, .7), (.27, .15, .10, 1.0), (.56, -.1, .10, 1.0)])); c = mix(c, black, patch([(.24, -.55, .024, .30), (.40, .30, .028, .34), (.47, -.45, .020, .30), (.62, .35, .022, .4), (.70, -.3, .018, .45)]))
    if kind == 'showa': c = mix(c, red2, patch([(.09, -.1, .06, .8), (.34, .2, .11, .95), (.60, -.2, .07, 1.1)])); c = mix(c, black, patch([(.05, .5, .06, .36), (.20, -.35, .055, .75), (.23, .75, .06, .40), (.45, -.55, .07, .55), (.50, .62, .045, .45), (.70, .2, .055, .9), (.14, 0, .012, 1.1)]))
    if kind == 'ogon': c = mix(C('d99a2c'), C('f4d27a'), n ** 2)
    if kind == 'asagi': c = mix(C('4d6a86'), C('8ba6bb'), sm(.1, .02, s) * .7); c = mix(c, C('c8542a'), sm(.72, .94, np.abs(u) + (fbm(s * 20, v * 20, 71) - .5) * .4) * (s < .8)); c = mix(c, C('c9d3da'), sm(.17, .11, s) * .8)
    if kind == 'tancho': c = mix(c, red2, np.clip((1 - np.hypot((s - .098) / .040, v / .040)) * 14, 0, 1))
    fine = 1 if L > 1000 else 0; c = c * (1 + fine * (.10 * (fbm(s * 90, v * 90, 81) - .5) + .10 * (noise(s * 420, v * 420, 83) - .5)))[..., None]; c = mix(c, C('c9604e'), fine * .16 * np.exp(-((fbm(s * 26 + 9, v * 26, 85, 4) - .5) / .012) ** 2) * sm(.2, .05, s) * (kind in ('kohaku', 'sanke', 'tancho')))
    raw = c.copy()
    # scales, in offset rows that get smaller towards the tail
    k = .019 * (.55 + .45 * w / .094); row = s / .0165; col = np.arcsin(np.clip(u, -1, 1)) * (w / k) * 1.05; j = np.floor(row); col = col + .5 * (j % 2); fx = (row - j); fy = col - np.floor(col) - .5; d = np.hypot((fx - .05) * .9, fy * 1.25); rim = sm(.40, .62, d); on = sm(.155, .21, s) * sm(.86, .80, s)
    net = {'asagi': .95, 'ogon': .55}.get(kind, .30); c = c * (1 - net * .62 * (rim * on)[..., None]); shine = np.clip(1 - d * 1.5, 0, 1) * on * n ** 2 * ({'ogon': .5}.get(kind, .22))
    c = c * (1 + fine * .10 * np.cos(d * 26) * on)[..., None]; glint = noise(j * 7.3 + np.floor(col) * 3.1, j * 1.7, 90) ** 3; lit = (.20 + .88 * n ** .8) * (1 - .22 * sm(.17, .02, s)); c = c * lit[..., None] + (shine * (.5 + glint))[..., None] * C('ffffff') * .6; c = c + (np.exp(-((u + .22) / .16) ** 2) * n * .11 * sm(0, .05, s) * sm(.84, .7, s))[..., None]
    # the head: gill edge, nostrils, eyes and whiskers
    gill = np.exp(-((s - (.168 - .05 * np.abs(u) ** 2.2)) / .0032) ** 2) * sm(.25, .6, np.abs(u)); c = c * (1 - .55 * gill)[..., None]; mouth = np.exp(-((s - .010) / .003) ** 2) * (np.abs(v) < .018); c = c * (1 - .4 * mouth)[..., None]
    for z in (-1, 1):
        ex, ey = (s - .068), (v - z * .0545); e = np.hypot(ex * .80, ey); c = mix(c, C('2a2220'), cover(.0098 - e, 2.4) * .55); c = mix(c, C('b98a3e') * (.75 + .5 * noise(np.arctan2(ey, ex) * 7 + 50, e * 900, 91))[..., None], cover(.0078 - e)); c = mix(c, C('060507'), cover(.0050 - e)); c = mix(c, C('ffffff'), cover(.0011 - np.hypot(ex - .0016, ey + .0020)) * .9); c = mix(c, C('3a3230'), cover(.0022 - np.hypot(s - .028, v - z * .018)) * .8)
    ridge = np.exp(-(v / .0042) ** 2) * sm(.33, .37, s) * sm(.68, .60, s); c = c * (1 - .35 * np.exp(-(v / .010) ** 2) * sm(.33, .37, s) * sm(.68, .60, s))[..., None]; c = c + (ridge * .30)[..., None] * mix(c * 0 + C('ffffff'), c, .5 * np.ones_like(s))
    fin = {'showa': '6b6a72', 'ogon': 'e2b050', 'asagi': 'c07a58', 'kohaku': 'e6dfd6', 'sanke': 'ddd6ce', 'tancho': 'ece6de'}[kind]; A = np.zeros_like(s); F = np.zeros(s.shape + (3,), np.float32)
    def add(a, q, col):
        nonlocal A, F
        a = np.clip(a, 0, 1); F = F * (1 - a[..., None]) + C(col) * q[..., None] * a[..., None]; A = A * (1 - a) + a
    for z in (-1, 1):
        g = fan(.815, z * .004, z * .4 if z > 0 else -37, 37 if z > 0 else -.4, lambda q, z=z: (.150 + .040 * np.sin(np.pi * np.clip((q if z > 0 else 1 - q) * 1.1, 0, 1) ** 1.0)), 9, 11 + z, 40 * z); add(*g, fin)
        g = fan(.215, z * .080, 28 if z > 0 else -100, 100 if z > 0 else -28, lambda q: .112 * np.sin(np.pi * (.14 + .74 * q)) ** .8 + .016, 10, 17 + z); add(*g, fin)
        g = fan(.545, z * .062, 18 if z > 0 else -66, 66 if z > 0 else -18, lambda q: .050 * np.sin(np.pi * (.2 + .7 * q)) ** .7 + .01, 6, 23 + z); add(*g, fin)
        wh = np.exp(-((v - z * (.024 + .30 * np.maximum(0, .03 - s) * 1.2 + .012 * np.sin((s) * 60))) / .0013) ** 2) * (s < .030) * (s > .003); add(wh * .8, np.ones_like(s) * .7, fin)
    if only:
        L_ = raw @ np.float32([.3, .5, .2]); redness = np.clip((raw[..., 0] - raw[..., 2] * 1.25 - .28) * 6, 0, 1); edge_ = np.exp(-((1 - np.abs(u)) * w * L / 5.5) ** 2) * (s < .84); m = {'kohaku': redness, 'sanke': redness, 'showa': np.clip((L_ - .18) * 8, 0, 1) * (.55 + .45 * redness), 'ogon': .10 + rim * on * 1.1 + .6 * sm(.17, .12, s) * n ** 3, 'asagi': np.clip(rim * on * 1.2, 0, 1) * .9 + .8 * sm(.72, .94, np.abs(u)) * (s < .8) * (s > .1), 'tancho': redness}[kind]
        c = c * np.clip(m + .035 + .30 * edge_ * sm(0, .05, s), 0, 1)[..., None]; F = F * .42
    a = body + A * (1 - body); col = (c * body[..., None] + F * (1 - body[..., None])) / np.maximum(a, 1e-3)[..., None]; return np.dstack([np.clip(col, 0, 1)[..., ::-1], a])
def pad(seed, notch):
    n = 460 if L < 1000 else 680; y, x = np.mgrid[0:n, 0:n].astype(np.float32); x = (x + .5) / n * 2 - 1; y = (y + .5) / n * 2 - 1; r = np.hypot(x, y) + 1e-6; a = np.arctan2(y, x) - notch; a = (a + np.pi) % (2 * np.pi) - np.pi; R = .93 + .018 * np.sin(a * 5 + seed) + .012 * np.sin(a * 9 + 2 * seed); cut = np.abs(a) * r - (.018 + .10 * r ** 2.2); m = np.clip((R - r) * n / 3, 0, 1) * np.clip(cut * n / 3 + .5, 0, 1)
    k = 17; q = (a / (2 * np.pi) + .5) * k; f = np.abs(q - np.floor(q) - .5) * 2 * np.pi / k * r; vein = np.exp(-(f / (.010 * (1.15 - r))) ** 2); q2 = q * 2; br = np.exp(-((np.abs((q - np.floor(q)) - .5) * r * .37 - np.maximum(0, r - .52) * .20) / .007) ** 2) * sm(.5, .6, r); veins = np.maximum(vein, br * .7)
    h = -veins * .5 + fbm(x * 5 + 7, y * 5 + 7, seed + 200) * .45 + sm(.78, 1, r / R) * 1.4; gx = cv2.Sobel(h.astype(np.float32), cv2.CV_32F, 1, 0, ksize=3); gy = cv2.Sobel(h.astype(np.float32), cv2.CV_32F, 0, 1, ksize=3); lit = np.clip(.62 + gx * 1.7 + gy * 1.9, .1, 1.6)
    c = mix(C('24503a'), C('3c6b44'), fbm(x * 4, y * 4, seed + 210)); c = mix(c, C('5d3a34'), sm(.55, .8, fbm(x * 3, y * 3, seed + 220)) * .5 + sm(.9, 1, r / R) * .5); c = mix(c, C('7fa277'), veins * .45); c = c * lit[..., None]; rng = np.random.default_rng(seed)
    for _ in range(9):
        t, d, z = rng.uniform(-2.6, 2.6), rng.uniform(.2, .8), rng.uniform(.010, .026); bx, by = d * np.cos(t + notch), d * np.sin(t + notch); e = np.hypot(x - bx, y - by); c = mix(c, C('16301f'), np.clip((z - e) * n / 3, 0, 1) * .5); c = mix(c, C('dff0e6'), np.exp(-(np.hypot(x - bx + z * .4, y - by + z * .4) / (z * .28)) ** 2) * .9)
    return np.dstack([np.clip(c, 0, 1)[..., ::-1], m])
def lily():
    n = 420; y, x = np.mgrid[0:n, 0:n].astype(np.float32); x = (x + .5) / n * 2 - 1; y = (y + .5) / n * 2 - 1; col = np.zeros((n, n, 3), np.float32); al = np.zeros((n, n), np.float32)
    for ring, (num, len_, wid, tone, off) in enumerate([(9, .92, .20, 'b86a86', 0), (9, .78, .19, 'd793aa', .35), (8, .60, .17, 'ecbccb', .1), (7, .42, .14, 'f6dbe2', .5)]):
        for i in range(num):
            t = (i + off) * 2 * np.pi / num + .05 * np.sin(i * 5); p = x * np.cos(t) + y * np.sin(t); q = -x * np.sin(t) + y * np.cos(t); k = np.clip(p / len_, 0, 1); w = wid * np.sin(np.pi * np.clip(k, 0, 1) ** .72) ** .75 * (1 - .25 * k); m = np.clip((w - np.abs(q)) * n / 3 + .5, 0, 1) * (p > 0) * (p < len_); u = q / np.maximum(w, 1e-3); lit = (.30 + .55 * k) * (1 - .45 * np.abs(u) ** 2.5) * (.82 + .22 * np.cos(u * 14) * (1 - np.abs(u))) * (.85 + .3 * np.clip(-np.sin(t) * .5 - np.cos(t) * .3 + .3, 0, 1)); shadow = np.clip(1 - np.abs(u), 0, 1); c = C(tone) * lit[..., None] * 1.15; col = col * (1 - m[..., None]) + c * m[..., None]; al = np.maximum(al, m)
            edge = np.exp(-((np.abs(q) - w) * n / 3.5) ** 2) * (p > 0) * (p < len_); col = col * (1 - .35 * edge[..., None])
    r = np.hypot(x, y); a = np.arctan2(y, x)
    for i in range(46): t = i * 2.399; d = .035 + .15 * np.sqrt(i / 46); e = np.hypot(x - d * np.cos(t), y - d * np.sin(t)); k = np.clip((.017 - e) * n / 3 + .5, 0, 1); col = mix(col, C('e8a83c') * (.55 + .5 * (i % 3) / 2), k)
    return np.dstack([np.clip(col, 0, 1)[..., ::-1], al])
if __name__ == "__main__":
    q = lambda f: (np.clip(f, 0, 1) * 255 + .5).astype(np.uint8); show = lambda f: (f[..., :3] * f[..., 3:] * 255).astype(np.uint8); rows = []
    for k in ('kohaku', 'sanke', 'showa', 'ogon', 'asagi', 'tancho'): f = koi(k, True); cv2.imwrite(f'{OUT}/mark_{k}.webp', q(f), [cv2.IMWRITE_WEBP_QUALITY, 90]); rows.append(show(f))
    for k in ('kohaku', 'sanke', 'showa', 'ogon', 'asagi', 'tancho'): f = koi(k); cv2.imwrite(f'{OUT}/koi_{k}.webp', q(f), [cv2.IMWRITE_WEBP_QUALITY, 90]); rows.append(show(f))
    small = []
    for i, (sd, nt) in enumerate(((1, .6), (5, 2.6), (9, -1.4))): f = pad(sd, nt); cv2.imwrite(f'{OUT}/pad{i}.webp', q(f), [cv2.IMWRITE_WEBP_QUALITY, 88]); small.append(show(f))
    f = lily(); cv2.imwrite(f'{OUT}/lily.webp', q(f), [cv2.IMWRITE_WEBP_QUALITY, 90]); small.append(cv2.resize(show(f), (460, 460)))
    if L > 1000: raise SystemExit
    t = np.vstack([np.hstack(rows[i:i + 2]) for i in range(0, 12, 2)] + [np.hstack(small + [small[0][:, :80] * 0])]); cv2.imwrite('out/koi.png', cv2.resize(t, None, fx=.8, fy=.8, interpolation=cv2.INTER_AREA)); print(t.shape)
