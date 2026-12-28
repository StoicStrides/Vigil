"""How evenly the clock wears the screen: thirty days of real minutes, drawn from the numbers' own pictures, in light and
not in signal. 1 would be a dot that's never off and as bright as the numbers ever get. Follows src/swim.rs and src/view.rs.

python3 wear.py"""
import cv2, numpy as np, os
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../app/src/main/assets/"); W, H, Z = 1000, 625, 1.5
rows = {(int(l[0]), l[1]): (list(map(float, l[2:7])), A + f"clock/{l[0]}_{'colon' if l[1] == ':' else l[1]}.webp") for l in (r.split() for r in open(A + "clock/digits.txt"))}
lin = lambda a: (a / 255.) ** 2.2; tri = lambda t: 4 * abs((t % 1) - .5) - 1

def face(text, size, weight=200):
    w, h = int(size * 3.2 * Z), int(size * 1.3 * Z); out = np.zeros((h, w), np.float32); at = w / Z / 2 - sum(rows[weight, c][0][4] - .02 for c in text) * size / 2; line = h / Z / 2 + size * .352
    for c in text:
        (ox, oy, ow, oh, st), f = rows[weight, c]; im = cv2.imread(f, -1).astype(np.float32); L = lin(im[..., :3].max(2)) * im[..., 3] / 255; ww, hh = max(1, round(ow * size * Z)), max(1, round(oh * size * Z)); L = cv2.resize(L, (ww, hh), interpolation=cv2.INTER_AREA)
        x, y = round((at + ox * size) * Z), round((line + oy * size) * Z); out[y:y + hh, x:x + ww] = np.maximum(out[y:y + hh, x:x + ww], L); at += (st - .02) * size
    return out

def wear(path, size, cy, step=7, days=30):
    acc = np.zeros((int(H * Z), int(W * Z)), np.float32); n = 0; memo = {}
    for m in range(0, days * 1440, step):
        t = f"{m // 60 % 24:02d}:{m % 60:02d}"; f = memo.get(t)
        if f is None: f = memo[t] = face(t, size)
        dx, dy = path(m); x = round((W / 2 + dx) * Z - f.shape[1] / 2); y = round((cy + dy) * Z - f.shape[0] / 2); acc[y:y + f.shape[0], x:x + f.shape[1]] += f; n += 1
    return acc / n

if __name__ == "__main__":
    roam = lambda X, Y: (lambda m: (X * tri(m / 193), Y * tri(m / 109))); phone = lambda X, Y: (lambda m: (X * tri(m / 101), Y * tri(m / 67))); still = lambda m: (0, 0)
    for name, p, s, cy in (("never moves", still, 188, 306), ("the phone's wander", phone(48, 22), 188, 306), ("this wander", roam(88, 46), 188, 306), ("hole, still", still, 94, 250), ("hole, the phone's", phone(40, 18), 94, 250), ("hole, this", roam(62, 34), 94, 250)):
        a = wear(p, s, cy); print(f"{name:20s} hottest spot {a.max():.3f}  top 0.1% {np.sort(a.ravel())[-a.size // 1000]:.3f}  average {a.mean():.4f}", flush=True)
