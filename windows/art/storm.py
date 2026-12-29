"""What's in the clouds: each shape is a list of tapering limbs (x, y, z, r, x, y, z, r, squash, blend), facing right."""
import numpy as np, subprocess, cv2, time, sys, os
FINE = int(os.environ.get('FINE', 1)) # more slices to each limb, for larger pictures
def tube(pts, sq=1., bl=8.): return [(*pts[i][:4], *pts[i + 1][:4], min(sq, max(.3, min(pts[i][3], pts[i + 1][3]) / 4)), bl if i == 0 else .05 if FINE > 1 and len(pts) > 30 else min(bl, .45 * min(pts[i][3], pts[i + 1][3]) + .05)) for i in range(len(pts) - 1)] # thin ones aren't blended along their length, or every joint shows
def fin(a, m, b, chord, z=(175, 175), n=70, knob=0., back=.55):
    """A flat, tapering, curved limb: a flipper, a fluke or an ear. [chord] is how broad it is along its length."""
    a, m, b = (np.array(p, float) for p in (a, m, b)); q = []
    for t in np.linspace(0, 1, n * FINE):
        c = (1 - t) ** 2 * a + 2 * t * (1 - t) * m + t * t * b; d = 2 * (1 - t) * (m - a) + 2 * t * (b - m); d /= np.hypot(*d); nx, ny = -d[1], d[0]; w = chord(t); e = w * (1 - back) + knob * abs(np.sin(t * 9 * np.pi)) * (1 - .5 * t) * (t > .12); f = w * back; zz = z[0] + (z[1] - z[0]) * t; rr = .8 + .10 * w; q.append((c[0] - nx * e, c[1] - ny * e, zz, rr, c[0] + nx * f, c[1] + ny * f, zz, rr * .6, .22, .8))
    return q
def soft(v, n=200, w=17): u = np.linspace(0, 1, n); p = np.interp(u, *v); return lambda s, g=np.convolve(np.pad(p, w // 2, 'reflect', reflect_type='odd'), np.ones(w) / w, 'valid'): float(np.interp(s, u, g))
def body(at, top, low, z=175, n=120, deep=44):
    """Any outline at all: [top] and [low] are how far it reaches either side of its middle."""
    q = []
    for s in np.linspace(0, 1, n * FINE):
        d = at(min(1, s + .01)) - at(max(0, s - .01)); d /= np.hypot(*d); nx, ny = -d[1], d[0]; t, l = top(s), low(s); r = min(deep, (t + l) / 2); c = at(s); q.append((c[0] - nx * (t - r), c[1] - ny * (t - r), z, r, c[0] + nx * (l - r), c[1] + ny * (l - r), z, r, 1.1, 1.5))
    return q
WT = soft(([0, .08, .22, .34, .40, .45, .60, .76, .88, .95, 1], [5, 8, 18, 28, 38, 36, 43, 40, 29, 19, 6])); WB = soft(([0, .08, .22, .40, .60, .74, .86, .95, 1], [5, 9, 24, 46, 60, 66, 58, 36, 9]))
def line(n, fn): n = (n - 1) * FINE + 1; return [fn(i / (n - 1)) for i in range(n)]
sin, cos, pi = np.sin, np.cos, np.pi
def whale():
    x0, l = 190, 640; at = lambda s: np.array([x0 + l * s, 208 - 46 * sin(pi * (s * .92 + .04)) + 26 * (1 - s) ** 3]); q = body(at, WT, WB); z = 175; tx, ty = at(0)
    for e, m, w, zz in (((-92, -74), (-30, -14), 1, 215), ((-86, 44), (-34, 14), .86, 140)): q += fin((tx + 14, ty), (tx + m[0], ty + m[1]), (tx + e[0], ty + e[1]), lambda t: w * (12 * (1 - t) + 52 * t ** .55 * (1 - t) ** .8 + 1.5), (z, zz), 60, back=.38)
    r = at(.70); q += fin((r[0] + 6, r[1] + 40), (r[0] - 14, r[1] + 120), (r[0] - 142, r[1] + 176), lambda t: 47 * (1 - t) ** .62 * (.82 + .5 * t) + 3, (z - 36, z - 95), 110, 4.6)
    r = at(.735); q += fin((r[0] + 8, r[1] + 44), (r[0] + 26, r[1] + 112), (r[0] - 36, r[1] + 158), lambda t: 32 * (1 - t) ** .62 * (.82 + .5 * t) + 2, (z + 36, z + 105), 80, 3.4)
    for k in range(17): u = k / 16; a = .15 + .22 * u; h = 5 + 19 * sin(pi * (u * .9 + .08)); c = at(a); e = at(a - .034); q += tube([(c[0], c[1] - WT(a) + 3, z, 3), ((c[0] + e[0]) / 2 + 2, c[1] - WT(a) - .55 * h, z, 1.9), (e[0], e[1] - WT(a) - h, z, .7)], 1, 2)
    for k in range(7): a = .985 - .021 * k; c = at(a); L = 34 + 26 * sin(k * 1.7) ** 2; q += tube(line(12, lambda t: (c[0] - 30 * t ** 2 + 3 * sin(t * 6 + k), c[1] + WB(a) - 3 + L * t, z + 9 * (k - 3), 1.9 * (1 - t) ** .8 + .5)), 1, 2)
    return q
def serpent():
    p = lambda s: (150 + 690 * s, 205 + 96 * sin(s * 9.4 + .5) * (1 - .25 * s), 185 + 80 * cos(s * 9.4 + .5)); r = lambda s: 27 * np.interp(s, [0, .3, .6, .9, 1], [.05, .55, 1, .9, .8]); q = tube(line(90, lambda s: (*p(s), r(s))), 1, 6); hx, hy, hz = p(1)
    q += tube([(hx, hy, hz, 22), (hx + 34, hy - 8, hz, 27), (hx + 74, hy + 2, hz, 17), (hx + 112, hy + 14, hz, 8)], 1, 14) + tube([(hx + 30, hy + 12, hz, 13), (hx + 72, hy + 32, hz, 8), (hx + 100, hy + 40, hz, 4)], 1, 8)
    for z in (-1, 1): q += tube([(hx + 28, hy - 26, hz + 12 * z, 6), (hx - 4, hy - 56, hz + 24 * z, 4), (hx - 46, hy - 74 - 8 * z, hz + 30 * z, 1.4)], 1, 4); q += tube(line(9, lambda t: (hx + 100 - 40 * t, hy + 20 + 66 * t + 12 * sin(t * 6 + z), hz + 18 * z, 2.4 * (1 - t) + .7)), 1, 3)
    for k in range(64):
        s = .10 + .88 * k / 63; a = p(s); b = p(s - .012); dx, dy = a[0] - b[0], a[1] - b[1]; m = np.hypot(dx, dy) + 1e-6; h = 9 + 24 * sin(pi * k / 63); q += [(a[0], a[1] - r(s) * .7, a[2], 3.4, a[0] - 14, a[1] - r(s) - h, a[2], .8, 1, 3)]
    return q
def ray():
    q = []; cx, cy, z = 590, 196, 175 # seen from below, heading right
    for w in (-1, 1):
        for k in range(150 * FINE):
            u = k / (150 * FINE - 1); yy = cy + w * 214 * u ** .96; lead = cx + 96 - 34 * u - 150 * u ** 2.3; trail = cx - 104 + 70 * sin(pi * u) ** 1.2 * (1 - u * .35) - 96 * u ** 2.2; zz = z - w * 60 * u + 50 * u * u; r = 13 * (1 - u) ** .8 + 1.8; q += tube([(lead, yy, zz, r * .6), (lead * .6 + trail * .4, yy, zz, r), (min(trail, lead - 2), yy, zz, r * .35 + 1)], 1.1, 6)
    q += tube([(cx + 104, cy, z, 15), (cx + 40, cy, z, 27), (cx - 50, cy, z, 24), (cx - 128, cy, z, 7)], 1.2, 14); q += tube(line(30, lambda t: (cx - 120 - 340 * t, cy + 24 * sin(t * 5), z + 20 * t, 6 * (1 - t) ** 1.3 + 1)), 1, 4)
    for s in (-1, 1): q += tube([(cx + 88, cy + 34 * s, z, 10), (cx + 122, cy + 42 * s, z, 8), (cx + 154, cy + 34 * s, z, 5), (cx + 172, cy + 22 * s, z, 2)], 1, 6)
    return q
def strider(sea=False):
    q = []; cx, cy, z = 560, 128, 175; end = 300 if sea else 480; q += tube([(cx - 104, cy + 10, z, 12), (cx - 62, cy, z, 26), (cx - 6, cy - 6, z, 33), (cx + 48, cy, z, 25), (cx + 92, cy + 12, z, 13), (cx + 128, cy + 34, z, 8), (cx + 140, cy + 52, z, 4)], 1.1, 18)
    for k in range(16): t = k / 15; h = sin(pi * (.06 + .9 * t)); q += tube([(cx - 84 + 150 * t, cy - 18 - 10 * h, z, 4), (cx - 96 + 154 * t, cy - 30 - 22 * h, z, 2.2), (cx - 112 + 156 * t, cy - 38 - 36 * h, z, .8)], 1, 4)
    for (hx, kx, ky, fx, dz) in ((-66, -236, 62, -318, -40), (-46, -150, 34, -196, 36), (-14, -84, 46, -92, -60), (22, 104, 40, 70, 52), (44, 186, 30, 214, -36), (62, 262, 66, 352, 30)):
        k = (cx + kx, ky, z + dz); f = (cx + fx, end, z + dz); q += tube(line(24, lambda t: (cx + hx + (kx - hx) * t, cy + 8 + (ky - cy - 8) * t - 14 * sin(pi * t), z + dz * t, 9 - 3.4 * t)), 1, 6) + [(*k, 7.5, k[0] + .1, k[1], k[2], 7.5, 1, 6)] + tube(line(40, lambda t: (k[0] + (f[0] - k[0]) * t + 16 * np.sign(kx) * sin(pi * t), k[1] + (f[1] - k[1]) * t, k[2], 5.6 - 3.2 * t + 2.6 * np.exp(-((t - .55) / .05) ** 2))), 1, 5)
    for k in range(13): q += tube(line(20, lambda t: (cx - 40 + 11 * k + 9 * sin(t * 3 + k), cy + 18 + (44 + 34 * sin(k * 2.1) ** 2) * t, z + 6 * (k % 3 - 1), 2.4 * (1 - t) + .7)), 1, 3)
    return q
def crown():
    q = []; cx, cy, z = 560, 128, 175; w, h = 150, 84
    for k in range(64): t = k * 2 * pi / 64; q += tube([(cx + w * sin(u) ** .9 * cos(t) * (1 - .10 * max(0, u - 1.35)), cy - h * cos(u), z + 100 * sin(u) * sin(t), 11 - 3.4 * u) for u in np.linspace(.02, 1.75, 10 * FINE + 1)], 1, 6 if FINE == 1 else .05)
    for k in range(40): t = k * 2 * pi / 40; R = np.random.default_rng(k); l = R.uniform(140, 290); ph = R.uniform(0, 6); q += tube(line(18, lambda s: (cx + (143 - 50 * s) * cos(t) + 16 * sin(s * 5 + ph) * s - 70 * s * s, cy + 12 + l * s, z + 90 * sin(t), 2.7 * (1 - s) + .8)), 1, 2.5)
    for k in range(5): q += tube(line(24, lambda s: (cx - 40 + 20 * k + 16 * sin(s * 8 + k * 2) - 60 * s * s, cy - 10 + 268 * s, z + 14 * (k - 2), (12 + 3 * sin(s * 40 + k)) * (1 - s) ** 1.2 + 1.4)), 1, 6)
    return q
def antler():
    """A head seen from in front, far too high up, under a great many antlers."""
    cx, z = 560, 175; q = tube([(cx, 196, z, 27), (cx, 236, z, 25), (cx, 282, z - 8, 15), (cx, 304, z - 10, 12)], 1.1, 10) + tube([(cx, 250, z + 20, 30), (cx, 330, z + 24, 50), (cx, 440, z + 26, 92)], 1.1, 26); R = np.random.default_rng(9)
    for s in (-1, 1): q += fin((cx + 18 * s, 206), (cx + 62 * s, 194), (cx + 104 * s, 232), lambda t: 25 * sin(pi * (.16 + .84 * t)) ** .8 + 1, back=.5 - .12 * s); grow = [(cx + 14 * s, 182, z, 8.5, -pi / 2 + .62 * s, 0)]
    for s in (-1, 1):
        def branch(x, y, r, a, depth, n):
            for i in range(n):
                nx, ny = x + cos(a) * 13, y + sin(a) * 13; nr = max(.8, r * .94); q.append((x, y, z, r, nx, ny, z, nr, 1, .6)); x, y, r = nx, ny, nr; a += (-.055 * s if depth == 0 else .05 * s * (-1) ** depth) + R.normal(0, .03)
                if depth < 2 and i % 3 == 2: branch(x, y, r * .74, a + (-.75 * s if (i // 3) % 2 == 0 else .62 * s), depth + 1, 6 - 2 * depth)
        branch(cx + 14 * s, 184, 8.5, -pi / 2 + 1.02 * s, 0, 19)
    return q
CAST = dict(whale=whale, serpent=serpent, ray=ray, strider=strider, crown=crown, antler=antler)
def go(caps, lights, seed=5, sea=0, W=1400, H=400, k=1., D=76):
    w, h = int(W * k), int(H * k); np.array(lights, np.float32).tofile('s.l'); np.array(caps, np.float32).reshape(-1, 10).tofile('s.c'); t = time.time(); subprocess.run(list(map(str, ['./storm', w, h, D, 1 / k, 380 / D, seed, sea, 's.l', len(lights), 's.c', len(caps), 's.bin'])), check=True); print(len(caps), round(time.time() - t, 1), flush=True); return np.fromfile('s.bin', np.float32).reshape(h, w, -1)
FLASH = [(480, 150, 295, 48, 9000), (940, 235, 295, 48, 9000), (710, 200, 345, 90, 14000)]
move = lambda q: [(c[0] + 150, *c[1:4], c[4] + 150, *c[5:]) for c in q]
tone = lambda v, g=1.: np.clip(1 - np.exp(-v * g), 0, 1) ** (1 / 2.2)
if __name__ == '__main__':
    k = float(sys.argv[1]) if len(sys.argv) > 1 else .5; r = []
    for i, (n, f) in enumerate(CAST.items()):
        if len(sys.argv) > 3 and n not in sys.argv[3:]: continue
        a = go(move(f()), FLASH, dict(ray=31, strider=22, whale=62).get(n, 5 + i), k=k, D=int(sys.argv[2]) if len(sys.argv) > 2 else 76); np.save(f'storm_{n}.npy', a.astype(np.float16)); r.append(np.hstack([(tone(a[..., j], 1.8) * 255).astype(np.uint8) for j in (0, 1, 2)]))
    cv2.imwrite('/tmp/s/storm.png', cv2.resize(np.vstack(r), (2100, 1000), interpolation=cv2.INTER_AREA))
