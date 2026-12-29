"""The black hole's three pieces: how bright its disc is (glow.webp), where each point of the picture sees it (where.bin),
and the gas that goes round on it (gas.webp). The shader in Fx.kt puts them together.

    cc -O3 -march=native -ffast-math -fopenmp tools/art/hole.c -o hole -lm ; ./hole 330 190 4.5 4 hole4.raw ; python3 tools/art/hole.py app/src/main/assets/scene"""
import numpy as np, cv2, sys
from scipy.ndimage import distance_transform_edt, gaussian_filter1d
OUT = sys.argv[1]; K = 4.5; W, H = round(660 * K), round(380 * K); RIN, ROUT = 5.7, 15.5; TOP = 9.0
raw = np.fromfile('hole4.raw', np.float32).reshape(H, W, 7)
# Brightness is squeezed so that the dark parts, where the eye sees steps, get most of the 256 there are.
g = raw[..., 4:7]; print('brightest', g.reshape(-1, 3).max(0)); q = np.clip(g / TOP, 0, 1) ** .4 * 255; cv2.imwrite(f'{OUT}/hole_glow.webp', np.clip(q[..., ::-1] + .5, 0, 255).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 101])
# Where it sees the disc changes slowly, so a quarter of the points in each direction would do; this keeps 1.5 to a unit.
w, h = 990, 570; out = np.zeros((h, w, 4), np.int16)
for m in range(2):
    p = raw[..., m * 2:m * 2 + 2]; bad = p[..., 0] > 1e8; i = distance_transform_edt(bad, return_distances=False, return_indices=True); p = p[tuple(i)]
    # The part that's lit matters more than what's next to it.
    lit = (g[..., m] > .002).astype(np.float32) + 1e-4; f = np.dstack([cv2.resize(p[..., j] * lit, (w, h), interpolation=cv2.INTER_AREA) / cv2.resize(lit, (w, h), interpolation=cv2.INTER_AREA) for j in range(2)]); out[..., m * 2:m * 2 + 2] = np.clip(np.round(f * 512), -32767, 32767)
d = out.astype(np.int32); d[:, 1:] -= out[:, :-1]; u = (d & 0xFFFF).astype(np.uint16)
import zlib
b = b''.join((u[..., j] >> s & 255).astype(np.uint8).tobytes() for j in range(4) for s in (0, 8)); open(f'{OUT}/hole_where.bin', 'wb').write(b); print('where', len(b), len(zlib.compress(b, 9)))
# The gas: five layers of streaks, and rings that are thicker and thinner.
A, R = 2048, 512; rng = np.random.default_rng(7)
def noise(nx, ny, fy, x, y, seed):
    r = np.random.default_rng(seed); g = r.random((ny + 2, nx)); xi = x * nx; yi = y * fy; i = np.floor(xi).astype(int); j = np.floor(yi).astype(int); a = xi - i; b = yi - j; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b); i0 = i % nx; i1 = (i0 + 1) % nx; return (g[j, i0] * (1 - a) + g[j, i1] * a) * (1 - b) + (g[j + 1, i0] * (1 - a) + g[j + 1, i1] * a) * b
x, y = np.meshgrid((np.arange(A) + .5) / A, (np.arange(R) + .5) / R * (ROUT - RIN)); s = 0; k = .5; n = 10
for o in range(5): f = 1.6 + o * 2.6; s = s + k * noise(n, int(f * 9.8) + 3, f, x, y, 40 + o); n *= 2; k *= .56
ring = .5 * noise(1, 72, 7, x * 0, y, 90) + .5 * noise(1, 190, 19, x * 0, y, 91); q = s * (.55 + .95 * ring)
# Smaller and smoother copies are for where the disc is seen nearly edge on. Each is as bright on average as the one before.
target = (q ** 3.1).mean(); rows = []; mean = []; now = q
for l in range(4):
    if l: now = gaussian_filter1d(gaussian_filter1d(now, 2 ** (l - 1), axis=1, mode='wrap'), .6, axis=0, mode='nearest'); now = (now[::2] + now[1::2]) / 2
    z = now * (target / (now ** 3.1).mean()) ** (1 / 3.1); rows.append(np.vstack([z[:1]] * 4 + [z] + [z[-1:]] * 4)); print(l, z.shape, z.min(), z.max(), z.std())
z = np.vstack(rows); print('gas', z.shape, 'average', target * 3.4); m = z.mean(1, keepdims=True); im = np.dstack([z, z, np.repeat(m, A, 1)]) / 1.5 * 255
cv2.imwrite(f'{OUT}/hole_gas.webp', np.clip(im + .5, 0, 255).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 101])
