"""The great moth and its eyes at any size, a piece at a time. great.py BIG out"""
import sys, os, subprocess, cv2, numpy as np
S, OUT = int(sys.argv[1]), sys.argv[2]; T = os.path.join(OUT, 'pieces'); os.makedirs(T, exist_ok=True); os.makedirs(OUT, exist_ok=True); X0, X1, Y0, Y1 = -.03, 1.13, -.86, 1.06; W, H = int((X1 - X0) * S), int((Y1 - Y0) * S); M = 64
def run(big, crop, name, body=False): e = dict(os.environ, BIG=str(big), OUT=T, NAME=name, CROP=','.join(map(repr, crop))); e.update({} if body else dict(NOBODY='1')); subprocess.run(['python3', os.path.dirname(os.path.abspath(__file__)) + '/moths.py', 'emperor'], env=e, check=True, stdout=subprocess.DEVNULL); return cv2.imread(f'{T}/{name}_wing.webp', -1)
def rgba(i): return i if i.shape[2] == 4 else np.dstack([i, np.full(i.shape[:2], 255, np.uint8)])
wing = np.zeros((H, W, 4), np.uint8); nx, ny = 3, 5
for j in range(ny):
    for i in range(nx):
        a, b, c, d = W * i // nx, W * (i + 1) // nx, H * j // ny, H * (j + 1) // ny; p, q = min(M, a), min(M, c); r, s = min(M, W - b), min(M, H - d); t = rgba(run(S, ((a - p) / S + X0, (b + r + .5) / S + X0, (c - q) / S + Y0, (d + s + .5) / S + Y0), 'tile')); wing[c:d, a:b] = t[q:q + d - c, p:p + b - a]; print('tile', i, j, t.shape, flush=True)
cv2.imwrite(f'{OUT}/great_wing.webp', wing, [cv2.IMWRITE_WEBP_QUALITY, 90])
for n, x, y, old in (('eyef', .44, -.142, 'eyef'), ('eyeh', .388, .192, 'eyeh')):
    big = 4500; t = rgba(run(big, (x - .14, x + .14 + .5 / big, y - .14, y + .14 + .5 / big), n))[..., :3].astype(np.float32) * 1.14; h, w = t.shape[:2]; o = cv2.imread(os.environ.get('OLD', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../app/src/main/assets/moth')) + f'/{old}.webp', -1)[320, 320:, 3].astype(np.float32); yy, xx = np.mgrid[0:h, 0:w]; r = np.hypot(xx - w / 2 + .5, yy - h / 2 + .5) / (w / 2) * 320; a = np.interp(r, np.arange(320), o, right=0); cv2.imwrite(f'{OUT}/{n}.webp', np.dstack([np.clip(t, 0, 255), a]).round().astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 92]); print(n, t.shape, flush=True)
run(S, (0, .02, 0, .02), 'great', True); os.replace(f'{T}/great_body.webp', f'{OUT}/great_body.webp')
