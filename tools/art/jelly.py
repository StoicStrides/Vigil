"""The jellyfish. It's glass rather than skin, so what matters is how much of it the light passes through."""
import cv2
import numpy as np

def rnd(n): x = np.sin(n * 127.1 + 311.7) * 43758.5453; return x - np.floor(x)
def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

def jelly(part, F, S, W, H, OX, OY, finish):
    """Works in a small window, then puts the result where the other creatures' pictures have it."""
    x0, y0, w, h = -64, -60, 128, 192; out = []
    for q in draw(part, F, w, h, -x0, -y0, finish):
        full = np.zeros((H * S, W * S, 4), np.uint8); a, b = (y0 + OY) * S, (x0 + OX) * S; full[a:a + h * S, b:b + w * S] = q; out.append(full)
    return out

def draw(part, F, W, H, OX, OY, finish):
    yy, xx = np.mgrid[0:H * F, 0:W * F].astype(np.float32); X = (xx + .5) / F - OX; Y = (yy + .5) / F - OY
    glow = np.zeros((H * F, W * F, 3), np.float32); al = np.zeros((H * F, W * F), np.float32)
    deep, mid, pale = (np.array(c, np.float32) ** 2.2 for c in ([.30, .16, .66], [.52, .36, .95], [.88, .80, 1.0]))
    def thread(pts, wid, a, col, soft=1.0):
        """Adds a fine glowing line, thinning and fading as it goes."""
        c = np.zeros((H * F, W * F), np.float32); p = [((x + OX) * F, (y + OY) * F) for x, y in pts]; n = len(p)
        for i in range(n - 1):
            v = i / (n - 1); t = np.zeros_like(c) if False else None
            cv2.line(c, tuple(int(q * 16) for q in p[i]), tuple(int(q * 16) for q in p[i + 1]), float(a * (1 - .75 * v)), max(1, int(round(wid(v) * F))), cv2.LINE_AA if False else cv2.LINE_8, 4)
        c = cv2.GaussianBlur(c, (0, 0), .055 * F * soft + .4); glow[:] += c[..., None] * col; al[:] = np.maximum(al, np.clip(c * 2.2, 0, 1))
    w, h = 50.4, 44.6
    if part == "tent":
        for i in range(46):                                                   # hair-fine stinging threads, beaded with light
            u = i / 45; x0 = -w * .95 + 2 * w * .95 * u; ln = 58 + 56 * rnd(i + 3); f = 3 + 2 * rnd(i + 8); q = rnd(i + 5) * 6
            pts = [(x0 * (1 - v * .3) + np.sin(q - v * f) * v * 5 + np.sin(q * 2 - v * 9) * v * 1.2, 4 + v * ln) for v in np.linspace(0, 1, 60)]
            thread(pts, lambda v: .30 - .2 * v, .15 + .16 * rnd(i), mid)
            for k in range(int(1 + 5 * rnd(i + 2))): v = rnd(i * 31 + k); a, b = pts[int(v * 59)]; d = np.hypot; r = .2 + .22 * rnd(k + i); y0, x0_ = int((b + OY) * F), int((a + OX) * F); s = slice(max(0, y0 - 9), y0 + 10), slice(max(0, x0_ - 9), x0_ + 10); g = np.exp(-(((X[s] - a) ** 2 + (Y[s] - b) ** 2) / (r * r))) * (1 - .7 * v) * .42; glow[s] += g[..., None] * pale; al[s] = np.maximum(al[s], np.clip(g * 2, 0, 1))
        for i in range(5):                                                    # frilled arms, like wet lace
            x0 = -16 + i * 8; ln = 90 + 18 * rnd(i + 11); q = 2.2 + i * 1.3; vs = np.linspace(0, 1, 260)
            cx = x0 * (1 - vs * .5) + np.sin(q - vs * 5) * vs * 5.4; cy = -6 + vs * ln; width = (5.4 - 4.3 * vs) * (1 + .28 * np.sin(vs * 46 + i * 2))
            col = np.zeros((H * F, W * F), np.float32)
            v = np.clip((Y + 6) / ln, 0, 1); mx = x0 * (1 - v * .5) + np.sin(q - v * 5) * v * 5.4; hw = (5.4 - 4.3 * v) * (1 + .30 * np.sin(v * 31 + i * 2) + .20 * np.sin(v * 67 + i)); t = np.abs(X - mx) / np.maximum(hw, .2); on = smooth(-13, 4, Y) * (Y < -6 + ln)
            fold = .5 + .5 * np.sin(v * 150 + (X - mx) * 2.4 * np.sign(X - mx) + i * 3); edge = np.exp(-((t - .93) / .10) ** 2)
            col = on * ((t < 1) * (.055 + .11 * fold * t) + edge * .52 + np.exp(-(t / .16) ** 2) * .20) * (1 - .72 * v) * np.where(np.sign(X - mx) > 0, 1, .8)
            glow += col[..., None] * (mid * .75 + pale * .4); al = np.maximum(al, np.clip(col * 1.8, 0, 1))
        rgb = glow * 1.5
        a = np.clip(al, 0, 1); return [finish(np.where(a[..., None] > 0, rgb, 0) * 1.0 * np.minimum(1, a[..., None] * 4), a)]
    # The bell: a hollow dome, brightest where you look along its wall rather than through it.
    lob = 5 + 7 * np.abs(np.cos(np.pi * 6.5 * np.clip(X / w, -1, 1))) ** .6 * (1 - (X / w) ** 2 * .75)
    dome = np.where(Y < 5, (np.abs(X) / w) ** 2.25 + (np.clip(5 - Y, 0, None) / (h + 5)) ** 2.1, (np.abs(X) / w) ** 2.25); inside = (dome < 1) & (Y < lob); d = np.clip(1 - dome, 0, 1); nz = np.sqrt(np.clip(d, 0, 1)) ** .9
    out = []
    ang = np.arctan2(X / w, np.clip((5 - Y) / (h + 5), .02, None)); R = np.sqrt(np.clip(dome, 0, 1))
    ribs = np.exp(-((np.abs(((ang / (np.pi / 2) * 14) % 1) - .5) - .5) / .085) ** 2) * smooth(.12, .6, R)
    fork = np.exp(-((np.abs(((ang / (np.pi / 2) * 28 + .5) % 1) - .5) - .5) / .11) ** 2) * smooth(.62, .9, R)
    rng = np.random.default_rng(5); g = cv2.resize(rng.standard_normal((H // 3, W // 3)).astype(np.float32), (W * F, H * F), interpolation=cv2.INTER_CUBIC)
    muscle = .5 + .5 * np.sin(R * 95 + g * .8)
    organs = np.zeros_like(X)                                                 # four horseshoes, the way a real moon jelly has them
    for x, y, r in ((-17, -h * .48, .9), (17, -h * .48, -.9), (-7.5, -h * .70, .3), (7.5, -h * .33, 3.4)):
        c, s = np.cos(-r), np.sin(-r); a, b = (X - x) * c - (Y - y) * s, ((X - x) * s + (Y - y) * c) / .62; rr = np.hypot(a, b); th = np.abs(np.arctan2(b, a)); ruff = 7.4 + .28 * np.sin(np.arctan2(b, a) * 16) + .18 * np.sin(np.arctan2(b, a) * 37); organs += np.exp(-((rr - ruff) / 1.15) ** 2) * smooth(.55, 1.1, th) * .85 + .10 * smooth(8, 5, rr) * smooth(.55, 1.2, th)
    lipl = np.exp(-((Y - lob + .5) / .75) ** 2) * (np.abs(X) < w * .99)
    beads = np.zeros_like(X)
    for i in range(27): u = -w * .955 + 2 * w * .955 * i / 26; b = 5.2 + 4.6 * (1 - (u / w) ** 2); beads += np.exp(-(((X - u) ** 2 + (Y - b) ** 2) / .62)) * (.7 + .5 * rnd(i))
    for turn in (0, 60, 120, 180, 240, 300):
        a = np.radians(turn); side = np.clip((X / w) * np.cos(a) + ((5 - Y) / (h + 5) * 1.5 - .75) * np.sin(a), -1, 1)
        wall = (1 - nz) ** 2.1; lit = .5 + .5 * side
        v = wall * (.26 + 1.05 * lit ** 1.5) + .030 + .035 * d + ribs * (.10 + .20 * lit) * (1 - .3 * R) + fork * .10 + muscle * .028 * smooth(.2, .7, R) + np.exp(-((R - .985) / .014) ** 2) * (.25 + 1.1 * lit ** 2) * (Y < 6)
        gl = np.exp(-(((X - w * .46 * np.cos(a)) / 15) ** 2 + ((Y + h * (.42 + .22 * np.sin(a))) / 5.4) ** 2)) * .10 * (np.sin(a) > -.2)
        rgb = v[..., None] * (deep * .7 + mid * .8) + (wall * lit ** 2 * .5)[..., None] * pale + organs[..., None] * (mid * .75 + pale * .28) * (.55 + .5 * lit)[..., None] + (lipl * (.35 + .6 * lit))[..., None] * (mid * .6 + pale * .45) + (beads * .95)[..., None] * pale + gl[..., None] * mid * 1.6
        aa = cv2.GaussianBlur((inside | (beads > .15)).astype(np.float32), (0, 0), .8); op = np.clip(.40 + wall * .5 + organs * .5 + lipl * .5 + beads, 0, 1) * aa
        out.append(finish(rgb * aa[..., None] * op[..., None] ** .5, op))
    return out
