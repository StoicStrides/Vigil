"""The same storm over the sea. The water is worked out from the sky above it."""
import numpy as np, cv2, sys
from storm import *
from moths import fbm, noise, sm
HZ = 268
def serpent_sea():
    q = []; z = 175; p = lambda s: (150 + 560 * s, 268 + 40 - 150 * np.abs(sin(s * 8.2 + .25)) ** .8 * (.34 + .30 * s + .30 * s * s)); r = lambda s: 24 * np.interp(s, [0, .2, .7, 1], [.25, .6, 1, .95]); q += tube(line(110, lambda s: (*p(s), z + 40 * cos(s * 8), r(s))), 1, 4)
    n = [(p(1)[0], p(1)[1] + 30, z, 23), (742, 250, z, 22), (762, 190, z, 20), (760, 136, z, 18), (778, 96, z, 18), (812, 78, z, 20), (850, 84, z, 14), (888, 98, z, 7)]; t = np.linspace(0, 1, 30); u = np.linspace(0, 1, len(n)); n = [tuple(np.interp(k, u, [v[j] for v in n]) for j in range(4)) for k in t]; q += tube(n, 1, 8) + tube([(806, 92, z, 11), (850, 108, z, 7), (878, 116, z, 3.5)], 1, 6)
    for w in (-1, 1): q += tube([(806, 62, z + 10 * w, 6), (776, 34, z + 24 * w, 4), (738, 14 - 7 * w, z + 30 * w, 1.4)], 1, 4)
    for k in range(70):
        s = .03 + .95 * k / 69; a = p(s); q += [(a[0], a[1] - r(s) * .7, z + 40 * cos(s * 8), 3, a[0] - 12, a[1] - r(s) - 18, z + 40 * cos(s * 8), .8, 1, 3)] if a[1] < 262 else []
    for k in range(14): a = n[3 + k]; q += [(a[0] - a[3] * .8, a[1], z, 3, a[0] - a[3] - 20, a[1] + 8, z, .8, 1, 3)]
    return q
def crown_sea(): return [tuple(np.array(c) * [1, .84, 1, .9, 1, .84, 1, .9, 1, 1] + [0, -14, 0, 0, 0, -14, 0, 0, 0, 0]) for c in crown()]
up = lambda q, dy, k=1.: [(c[0], c[1] * k + dy, *c[2:5], c[5] * k + dy, *c[6:]) for c in q]
def breach():
    """The whale, halfway out of the water and in no hurry: leaning back, with its long fins out."""
    z = 175; C = np.array([[430, 360], [470, 268], [522, 176], [590, 98], [664, 46]], float); u = np.linspace(0, 1, 5); from_ = lambda s: np.array([np.interp(s, np.linspace(0, 1, 200), np.convolve(np.pad(np.interp(np.linspace(0, 1, 200), u, C[:, k]), 20, 'reflect', reflect_type='odd'), np.ones(41) / 41, 'valid')) for k in (0, 1)])
    prof = lambda s: WT(.42 + .58 * s) * 1.12; low = lambda s: WB(.42 + .58 * s) * 1.0; q = body(from_, prof, low, z)
    def at(s, o): d = from_(min(1, s + .01)) - from_(max(0, s - .01)); d = d / np.hypot(*d); return from_(s) + np.array([-d[1], d[0]]) * o
    a = at(.50, 40); q += fin(a, a + np.array([92, -58]), a + np.array([196, 44]), lambda t: 46 * (1 - t) ** .62 * (.82 + .5 * t) + 3, (z - 20, z - 90), 120, 4.6, .45)
    a = at(.52, -30); q += fin(a, a + np.array([-84, -72]), a + np.array([-178, -6]), lambda t: 42 * (1 - t) ** .62 * (.82 + .5 * t) + 3, (z + 10, z + 60), 120, 4.4, .55)
    for k in range(11): s = .14 + .030 * k; h = sin(pi * (k + 1) / 12); q += tube([(*at(s, -prof(s) + 4), z, 3.4), (*at(s - .022, -prof(s) - 13 * h), z, .9)], 1, 3)
    for k in range(9): s = .80 + .02 * k; q += tube([(*at(s, -prof(s) + 1), z, 2.2), (*at(s, -prof(s) - 1.4), z, 1.5)], 1, 2)
    R = np.random.default_rng(3)
    for k in range(70): s = R.uniform(.10, .92); a = at(s, low(s) * R.uniform(.2, .98)); l = R.uniform(10, 74); q += tube([(*a, z + 40, 1.1), (a[0] + R.uniform(-2, 2), a[1] + l, z + 40, .5)], 1, 1.5)
    for k in range(420): a = R.normal(0, .42); x = 452 + a * 96; h = abs(R.normal(0, 26)) * np.exp(-a * a); r = R.uniform(.35, 1.1); q += [(x, 266 - h, z + 30 * R.uniform(-1, 1), r, x + .3, 266 - h - R.uniform(0, 3), z, r * .7, 1, .4)]
    return q
SEA = dict(whale=breach, ray=lambda: up(ray(), -4, .62), antler=lambda: up(antler(), 6, .86), strider=lambda: [tuple(np.array(c) + [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) for c in strider(True)], serpent=serpent_sea, crown=crown_sea)
def water(sky, k, seed=3):
    big = water1(cv2.resize(sky.astype(np.float32), None, fx=2, fy=2, interpolation=cv2.INTER_CUBIC), k * 2, seed); return cv2.resize(big, (sky.shape[1], sky.shape[0]), interpolation=cv2.INTER_AREA)
def water1(sky, k, seed=3):
    """[sky] is what's above; everything below the horizon mirrors it, broken up by the swell."""
    h, w = sky.shape; hz = int(HZ * k); y, x = np.mgrid[0:h, 0:w].astype(np.float32); d = np.maximum(y - hz, .5) / k; far = 1 / (d + 3.0); X = (x / k - 700) * far * 60; Zz = 40 * np.log(d + 9); far = 1 / (d + 7); X = (x / k - 700) * far; sx = (fbm(X * 1.6 + 5, Zz * .20, seed, 4) - .5) * 1.5 + (fbm(X * 15, Zz * .95, seed + 9, 5) - .5) * 1.25; sy = (fbm(X * 1.6 + 45, Zz * .20 + 9, seed + 20, 4) - .5) * 1.5 + (fbm(X * 15 + 9, Zz * .95, seed + 29, 5) - .5) * 1.55; amp = np.clip(d / 30, .1, 1); mx = x + sx * 46 * k * amp; my = 2 * hz - y - (sy + .35) * 95 * k * amp; soft = cv2.GaussianBlur(sky[:hz], (0, 0), 1.6 * k); ref = cv2.remap(soft, mx.astype(np.float32), np.clip(my, 0, hz - 2).astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    crest = np.clip(sy * 1.5 + .1, 0, 1); fr = np.clip(.72 * np.exp(-d / 62) + .16, 0, 1) * (.35 + .95 * np.clip(.5 - sy, 0, 1)); out = sky.copy(); s = ref * fr; q = np.clip((y - hz) / k / .9 + .5, 0, 1); return out * (1 - q) + s * q
def rain(shape, k, seed=1):
    h, w = shape; r = np.random.default_rng(seed); im = np.zeros((h, w), np.float32)
    for n, l, b in ((2600, 26, .20), (1000, 46, .32)):
        for _ in range(n): x, y = r.uniform(-60, w), r.uniform(-60, h); q = l * k * r.uniform(.6, 1.3); cv2.line(im, (int(x * 16), int(y * 16)), (int((x - q * .22) * 16), int((y + q) * 16)), float(b * r.uniform(.3, 1)), 1, cv2.LINE_AA, 4)
    return im
if __name__ == '__main__':
    k = float(sys.argv[1]) if len(sys.argv) > 1 else .5; out = []
    for i, (n, f) in enumerate(SEA.items()):
        if len(sys.argv) > 3 and n not in sys.argv[3:]: continue
        a = go(move(f()), [(450, 150, 300, 44, 14000), (950, 165, 300, 44, 14000), (710, 170, 345, 80, 30000)], 41 + i, 1, k=k, D=int(sys.argv[2]) if len(sys.argv) > 2 else 76); b = np.stack([water(a[..., j], k, 3 + i) for j in range(3)], 2); g = cv2.GaussianBlur(b, (0, 0), 14 * k); b = b + rain(b.shape[:2], k, i)[..., None] * g * 1.1; np.save(f'sea_{n}.npy', b.astype(np.float16)); out.append(np.hstack([(tone(b[..., j], 1.8) * 255).astype(np.uint8) for j in range(3)]))
    cv2.imwrite('/tmp/s/sea.png', cv2.resize(np.vstack(out), (2100, 600), interpolation=cv2.INTER_AREA))
