"""The storms for a 16:10 screen: 1400 x 500 of the phone's units, from 50 above its top to 50 below its bottom. laptop.py k D [sky|sea] [names]"""
import numpy as np, cv2, sys, subprocess, time, os, storm, sea
from moths import fbm
TOP, W, H = -50, 1400, 500; A = os.environ.get('OUT', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../assets/storm/')); N = dict(whale='leviathan', ray='wraith', serpent='wyrm', crown='crown', strider='strider', antler='antler')
def go(caps, lights, seed, s, k, D):
    w, h = round(W * k), round(H * k); np.array(lights, np.float32).tofile('l.l'); np.array(caps, np.float32).reshape(-1, 10).tofile('l.c'); t = time.time(); subprocess.run(list(map(str, ['./bigstorm', w, h, D, 1 / k, 380 / D, seed, s, 'l.l', len(lights), 'l.c', len(caps), 'l.bin', TOP])), check=True); print(len(caps), 'rendered in', round(time.time() - t), 's', flush=True); return np.fromfile('l.bin', np.float32).reshape(h, w, -1)
def water(sky, k, seed):
    """Everything below the horizon mirrors what's above it, broken up by the swell. Worked out at twice the size, only where there's water."""
    h, w = sky.shape; hz = round((sea.HZ - TOP) * k); K = k * 2; up = cv2.resize(cv2.GaussianBlur(sky[:hz], (0, 0), .8 * k), (w * 2, hz * 2), interpolation=cv2.INTER_LINEAR); n = (h - hz) * 2; y, x = np.mgrid[0:n, 0:w * 2].astype(np.float32); d = np.maximum(y, .5) / K; del y; far = 1 / (d + 7); X = (x / K - 700) * far; Z = 40 * np.log(d + 9)
    sx = (fbm(X * 1.6 + 5, Z * .20, seed, 4) - .5) * 1.5 + (fbm(X * 15, Z * .95, seed + 9, 6) - .5) * 1.25; sy = (fbm(X * 1.6 + 45, Z * .20 + 9, seed + 20, 4) - .5) * 1.5 + (fbm(X * 15 + 9, Z * .95, seed + 29, 6) - .5) * 1.55; del X, Z, far
    amp = np.clip(d / 30, .1, 1); mx = x + sx * 46 * K * amp; my = np.clip(2 * hz - d * K - (sy + .35) * 95 * K * amp, 0, 2 * hz - 2); ref = cv2.remap(up, mx.astype(np.float32), my.astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT); fr = np.clip(.72 * np.exp(-d / 62) + .16, 0, 1) * (.35 + .95 * np.clip(.5 - sy, 0, 1)); out = sky.copy(); out[hz:] = cv2.resize((ref * fr).astype(np.float32), (w, h - hz), interpolation=cv2.INTER_AREA); return out
def rain(shape, k, seed):
    h, w = shape; r = np.random.default_rng(seed); im = np.zeros((h, w), np.float32); t = max(1, round(k / 1.8))
    for n, l, b in ((3250, 26, .20), (1250, 46, .32)):
        for _ in range(n): x, y = r.uniform(-60, w), r.uniform(-60, h); q = l * k * r.uniform(.6, 1.3); cv2.line(im, (int(x * 16), int(y * 16)), (int((x - q * .22) * 16), int((y + q) * 16)), float(b * r.uniform(.3, 1)), t, cv2.LINE_AA, 4)
    return cv2.GaussianBlur(im, (0, 0), .5) if t > 1 else im
def bake(a, name, p, g):
    w = a.shape[1]; f = np.clip(np.minimum(np.arange(w), w - 1 - np.arange(w)) / (w / 36), 0, 1); f = f * f * (3 - 2 * f)
    for j in range(3):
        v = a[..., j].astype(np.float32); t = np.percentile(v, 99); v = v * (.36 / max(.02, t)) if p == 'sky' else v * np.clip(.34 / max(.02, t), .6, 2.4); q = np.clip(1 - np.exp(-np.maximum(v, 0) * g), 0, 1) ** (1 / 2.2) * f * 255 + (np.random.default_rng(j).random(v.shape) - .5) * .9; cv2.imwrite(f'{A}{p}_{N[name]}_{j}.webp', np.clip(q + .5, 0, 255).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 92])
if __name__ == '__main__':
    k, D = float(sys.argv[1]), int(sys.argv[2]); what = sys.argv[3] if len(sys.argv) > 3 else ''; only = sys.argv[4:]; os.makedirs(A, exist_ok=True)
    if what != 'sea':
        for i, (n, f) in enumerate(storm.CAST.items()):
            if only and n not in only: continue
            bake(go(storm.move(f()), storm.FLASH, dict(ray=31, strider=22, whale=62).get(n, 5 + i), 0, k, D), n, 'sky', 1.9)
    if what != 'sky':
        for i, (n, f) in enumerate(sea.SEA.items()):
            if only and n not in only: continue
            a = go(storm.move(f()), [(450, 150, 300, 44, 14000), (950, 165, 300, 44, 14000), (710, 170, 345, 80, 30000)], 41 + i, 1, k, D); b = np.stack([water(a[..., j], k, 3 + i) for j in range(3)], 2); del a; g = np.stack([cv2.GaussianBlur(b[..., j], (0, 0), 14 * k) for j in range(3)], 2); b += rain(b.shape[:2], k, i)[..., None] * g * 1.1; bake(b, n, 'sea', 1.7)
