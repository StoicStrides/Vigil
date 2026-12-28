"""The animals in the forest: their faces, hair by hair, and their eyes.     python3 tools/art/forest.py [fox wolf ...]"""
import base64, io, os, subprocess, sys
import cv2
import numpy as np
from PIL import Image
import relief
from relief import inflate, noise, shine, FINE

HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, "../../app/src/main/assets/forest"); os.makedirs(OUT, exist_ok=True)
W, H, OX, OY, SAVE = 230, 250, 115, 160, 5; relief.OX, relief.OY = OX, OY
LIGHTS = (58, 122)
def picture(u): return np.asarray(Image.open(io.BytesIO(base64.b64decode(u))).convert("RGBA")).astype(np.float32) / 255
MAKE = """const make = (f) => { const c = window.sheet ??= document.createElement('canvas'); c.width = %d; c.height = %d; const g = c.getContext('2d', { willReadFrequently: true }); g.scale(%d, %d); g.translate(%d, %d); g.lineCap = 'round'; g.lineJoin = 'round'; f(g); return c.toDataURL('image/png').split(',')[1]; };""" % (W * FINE, H * FINE, FINE, FINE, OX, OY)
def ask(page, body, *a): return page.evaluate("(a) => { %s %s }" % (MAKE, body), list(a))
def tone(c, by=1.9): c = c * by; c = c * (1 + c / 5.5) / (1 + c); return np.clip((np.clip(c, 0, 1) ** (1 / 2.2) - .06) / .94, 0, 1)

def face(kind, page):
    f = "const F = FACES[a[0]];"; m = ask(page, f + "return { n: F.bulk().length, h: F.hard().length, hairs: F.hairs, wide: F.wide, nose: F.nose, eyes: F.eyes, len: F.len, round: !!F.round, mouth: F.mouth, whiskers: F.whiskers, rim: F.rim };", kind)
    hgt = np.zeros((H * FINE, W * FINE), np.float32); mask = np.zeros_like(hgt)
    for i in range(m["n"]):
        s = ask(page, f + "const s = F.bulk()[a[1]]; return { m: make((g) => { g.fillStyle = '#fff'; g.fill(s.p); }), z: s.z, lift: s.lift ?? 0 };", kind, i); k = picture(s["m"])[..., 3]; z = inflate(k) * s["z"]; z = np.where(k > .5, z + s["lift"] * FINE * np.clip(z / (6 * FINE), 0, 1), 0); hgt = np.maximum(hgt, z); mask = np.maximum(mask, k)
    ex, ey, ew, eh, tilt = m["eyes"]; hole = picture(ask(page, f + "return make((g) => { g.fillStyle = '#fff'; both((s) => g.fill(F.round ? circle(s * a[1], a[2], a[3], a[4]) : almond(a[1], a[2], a[3], a[4], a[5], s))); });", kind, ex, ey, ew, eh, tilt))[..., 3]
    hgt = cv2.GaussianBlur(hgt, (0, 0), 1.5 * FINE); hgt -= cv2.GaussianBlur(hole, (0, 0), .9 * FINE) * 2.2 * FINE; hgt = cv2.GaussianBlur(hgt, (0, 0), .45 * FINE)
    col = picture(ask(page, f + "return make((g) => F.paint(g));", kind))[..., :3] ** 2.2; ln = picture(ask(page, f + "return make((g) => F.long(g));", kind))[..., 0] * m["len"]
    yy, xx = np.mgrid[0:H * FINE, 0:W * FINE].astype(np.float32); X = xx / FINE - OX; Y = yy / FINE - OY; nx, ny = m["nose"]
    if kind == "owl":                                            # feathers spread from each eye, then fall away down the head
        q = [np.stack([X - s * ex, Y - ey], -1) for s in (1, -1)]; d = [np.linalg.norm(v, axis=-1) for v in q]; w = np.clip((37 - np.minimum(*d)) / 6, 0, 1)[..., None]; near = np.where((d[0] < d[1])[..., None], q[0], q[1]); out = np.stack([X * .7, (Y + 60) * .75 + 6], -1); flow = near * w + out * (1 - w); up = (Y < -44) * np.clip((np.abs(X) - 20) / 14, 0, 1); flow = flow * (1 - up[..., None]) + np.stack([X * .45, -np.abs(X) * 1.1], -1) * up[..., None]; key = np.minimum(*d) + 20
        crown = (np.clip((-40 - Y) / 9, 0, 1) * np.clip((24 - np.abs(X)) / 8, 0, 1))[..., None]; flow = flow * (1 - crown) + np.stack([X * .55, np.full_like(Y, -24)], -1) * crown      # and sweep back over the crown
        flow = flow / (np.linalg.norm(flow, axis=-1, keepdims=True) + 1e-3) * key[..., None]
    else:
        flow = np.stack([X - nx, Y - ny], -1); side = np.clip((np.abs(X) - 30) / 24, 0, 1) * np.clip((Y + 24) / 30, 0, 1); flow[..., 1] += side * (34 if kind == "lynx" else 18)
        ears = np.clip((-Y - 34) / 16, 0, 1) * (np.abs(X) > 12)
        if kind == "stag": ears = np.clip((np.abs(X) - 36) / 10, 0, 1); flow[..., 0] += ears * np.sign(X) * 60; flow[..., 1] += ears * 26
        else: flow[..., 1] -= ears * 26
    keep = mask * (1 - cv2.GaussianBlur(hole, (0, 0), .25 * FINE)); raw = np.stack([hgt, *(col[..., i] for i in range(3)), ln * (hole < .02), keep, flow[..., 0], flow[..., 1]]).astype(np.float32); raw.tofile("/tmp/fur.raw"); pics = []
    hard = [relief.surface(ask(page, f + "const s = F.hard()[a[1]]; return { mask: make((g) => { g.fillStyle = '#fff'; g.fill(s.p); }), col: make((g) => { g.fillStyle = 'rgb(' + s.c.join(',') + ')'; g.fillRect(-300, -300, 600, 600); if (s.paint) s.paint(g); }), bump: s.bump ? make((g) => { g.fillStyle = 'rgb(128,128,128)'; g.fillRect(-300, -300, 600, 600); s.bump(g); }) : null, glow: null, z: s.z, a: 1, skin: s.skin ?? '', gloss: s.gloss ?? 1, bumpBy: s.bumpBy ?? 1, thin: 0, sheen: 0, lamp: 0, fade: null, key: 1, dark: false, plain: !!s.plain };", kind, i), 40 + i * 13) for i in range(m["h"])]
    edge = np.clip(cv2.GaussianBlur(hole, (0, 0), .42 * FINE) * 3.2, 0, 1) - cv2.GaussianBlur(hole, (0, 0), .12 * FINE)
    for ang in LIGHTS:
        subprocess.run(["/tmp/fur", "/tmp/fur.raw", str(W * FINE), str(H * FINE), str(FINE), str(m["hairs"]), str(m["wide"]), ".45", "7", str(ang), "/tmp/face.raw"], check=True); o = np.fromfile("/tmp/face.raw", np.float32).reshape(H * FINE, W * FINE, 4); rgb, al = o[..., :3], o[..., 3]
        if m["mouth"]:
            line = np.zeros_like(al); p = np.array(m["mouth"], np.float64); t = np.linspace(0, len(p) - 1, 80); q = np.stack([np.interp(t, range(len(p)), p[:, i]) for i in (0, 1)], -1); q = cv2.GaussianBlur(q.reshape(-1, 1, 2).astype(np.float32), (1, 9), 0).reshape(-1, 2); cv2.polylines(line, [((q + (OX, OY)) * FINE).astype(np.int32)], False, 1.0, int(.9 * FINE), cv2.LINE_AA) if False else cv2.polylines(line, [((q + (OX, OY)) * FINE).astype(np.int32)], False, 1.0, int(.9 * FINE)); line = cv2.GaussianBlur(line, (0, 0), .35 * FINE); rgb *= (1 - .9 * np.clip(line, 0, 1))[..., None]
        for h in hard:
            y0, y1, x0, x1 = h["box"]; k = h["m"][..., None]; sh = 1 - .6 * cv2.GaussianBlur(h["m"], (0, 0), 1.2 * FINE) * (1 - h["m"]); rgb[y0:y1, x0:x1] = rgb[y0:y1, x0:x1] * sh[..., None] * (1 - k) + shine(h, ang, (214, 228, 255), None) * k; al[y0:y1, x0:x1] = np.maximum(al[y0:y1, x0:x1], h["m"])
        # the wet dark skin round the eyes, which catches a thin line of light along the lower lid
        lid = np.clip(edge, 0, 1)[..., None]; rgb[:] = rgb * (1 - lid) + lid * .004; g = np.gradient(cv2.GaussianBlur(hole, (0, 0), .3 * FINE)); wet = np.clip(-(g[0] * 1.0) * FINE * 1.2, 0, 1) * np.clip(edge * 1.5, 0, 1); rgb += (wet * .10)[..., None]
        for x0, y0, x1, y1, c in m["whiskers"]:
            w = np.zeros((H * FINE, W * FINE), np.float32); t = np.linspace(0, 1, 26); px = x0 + (x1 - x0) * t; py = y0 + (y1 - y0) * t + 9 * t * (1 - t) * -1 + 5 * t * t; pts = ((np.stack([px, py], -1) + (OX, OY)) * FINE * 16).astype(np.int32)
            for i in range(25): cv2.line(w, tuple(int(v) for v in pts[i]), tuple(int(v) for v in pts[i + 1]), float(1 - .7 * t[i]), max(1, int(.42 * FINE * (1 - t[i] * .8))), cv2.LINE_AA if False else cv2.LINE_8, 4)
            w = cv2.GaussianBlur(w, (0, 0), .8); v = np.clip(w, 0, 1)[..., None] * .8; tint = np.array([.62, .64, .68] if c == "pale" else [.10, .10, .11]); rgb[:] = rgb * (1 - v) + v * tint * (.35 + .65 * np.clip((X * np.cos(np.radians(ang)) + 40) / 80, 0, 1))[..., None]; al[:] = np.maximum(al, v[..., 0])
        cut = 1 - np.clip(cv2.GaussianBlur(hole, (0, 0), .10 * FINE), 0, 1); r = FINE // SAVE; a = cv2.resize(al * cut, None, fx=1 / r, fy=1 / r, interpolation=cv2.INTER_AREA); c = cv2.resize(rgb * cut[..., None], None, fx=1 / r, fy=1 / r, interpolation=cv2.INTER_AREA); pics.append(np.dstack([tone(c / np.maximum(a, 1e-3)[..., None]), np.clip(a, 0, 1)]))
    a = np.max([q[..., 3] for q in pics], 0); ys, xs = np.where(a > .01); b = (ys.min() - 2, ys.max() + 3, xs.min() - 2, xs.max() + 3); b = (max(0, b[0]), b[1], max(0, b[2]), b[3])
    for i, q in enumerate(pics): Image.fromarray((q[b[0]:b[1], b[2]:b[3]] * 255 + .5).astype(np.uint8)).save(os.path.join(OUT, f"{kind}_face_{i}.webp"), quality=91, alpha_quality=100, method=6)
    # Black with two holes in it, which is all there is to see until the animal steps forward.
    r = FINE // SAVE; mk = cv2.resize(1 - np.clip(cv2.GaussianBlur(hole, (0, 0), .14 * FINE), 0, 1), None, fx=1 / r, fy=1 / r, interpolation=cv2.INTER_AREA); m0 = (int((ey + OY - eh * 1.5 - 5) * SAVE), int((ey + OY + eh * 1.5 + 5) * SAVE), int((OX - ex - ew * 1.5 - 5) * SAVE), int((OX + ex + ew * 1.5 + 5) * SAVE)); mk = mk[m0[0]:m0[1], m0[2]:m0[3]]; Image.fromarray(np.dstack([np.zeros(mk.shape + (3,), np.uint8), (mk * 255 + .5).astype(np.uint8)])).save(os.path.join(OUT, f"{kind}_dark.webp"), lossless=True)
    return f"{kind} {b[2] / SAVE - OX:.2f} {b[0] / SAVE - OY:.2f} {(b[3] - b[2]) / SAVE:.2f} {(b[1] - b[0]) / SAVE:.2f} {m0[2] / SAVE - OX:.2f} {m0[0] / SAVE - OY:.2f} {(m0[3] - m0[2]) / SAVE:.2f} {(m0[1] - m0[0]) / SAVE:.2f} {ex} {ey} {ew} {eh}"

EYES = {  # inner, middle and outer colour, how fine the fibres are, and how strongly it shines back
    "fox": ((1.0, .62, .10), (.95, .42, .04), (.42, .13, .01), 60), "wolf": ((1.0, .90, .46), (.86, .70, .26), (.30, .20, .05), 70), "lynx": ((.80, .92, .30), (.46, .76, .26), (.10, .26, .08), 80),
    "stag": ((.30, .95, .82), (.10, .52, .50), (.05, .12, .13), 46), "owl": ((1.0, .70, .06), (1.0, .42, .02), (.62, .14, .0), 90), "other": ((.86, .95, 1.0), (.52, .70, .86), (.10, .18, .28), 34)}
def eye(kind):
    """An iris, close up: fibres, pits, a dark outer ring, and the glow from behind that makes eyes shine at night."""
    n = 420; y, x = np.mgrid[0:n, 0:n].astype(np.float32); x = (x + .5) / n * 2 - 1; y = (y + .5) / n * 2 - 1; r = np.hypot(x, y); a = np.arctan2(y, x); c0, c1, c2, fine = EYES[kind]; g = np.random.default_rng(sum(map(ord, kind)))
    def wave(k, seed, rs): t = np.random.default_rng(seed).random((rs, k)).astype(np.float32); u = (a / (2 * np.pi) % 1) * k; v = np.clip(r, 0, 1) * (rs - 1); i, j = np.floor(u).astype(int), np.minimum(np.floor(v).astype(int), rs - 2); f, h = u - i, v - j; f, h = f * f * (3 - 2 * f), h * h * (3 - 2 * h); return (t[j, i % k] * (1 - f) + t[j, (i + 1) % k] * f) * (1 - h) + (t[j + 1, i % k] * (1 - f) + t[j + 1, (i + 1) % k] * f) * h
    fib = .55 * wave(fine, 1, 4) + .30 * wave(fine * 2, 2, 5) + .15 * wave(fine * 4, 3, 6); pits = wave(max(7, fine // 7), 5, 6); t = np.clip(r + (pits - .5) * .14, 0, 1)[..., None]; col = np.where(t < .55, np.array(c0) + (np.array(c1) - np.array(c0)) * t / .55, np.array(c1) + (np.array(c2) - np.array(c1)) * np.clip((t - .55) / .45, 0, 1)); col = col * (.42 + 1.05 * fib ** 1.3)[..., None] * (1 - .55 * np.clip((.40 - pits) * 4, 0, 1) * np.clip(1.4 - np.abs(r - .6) * 4, 0, 1))[..., None]
    col *= (1 - .92 * np.clip((r - .84) / .15, 0, 1) ** 1.4)[..., None]; col += (np.exp(-((r - .40) / .10) ** 2) * .16 * (.5 + fib))[..., None] * np.array(c0); shade = (1 - .50 * np.clip((-y - .05) * 1.2, 0, 1)) * (1 + .22 * np.clip(y, 0, 1)); col *= shade[..., None]; al = np.clip((1 - r) * n / 2, 0, 1); Image.fromarray((np.dstack([np.clip(col, 0, 1) ** .88, al]) * 255 + .5).astype(np.uint8)).resize((210, 210), Image.LANCZOS).save(os.path.join(OUT, f"{kind}_eye.webp"), quality=94, alpha_quality=100, method=6)

def other(page):
    """Whatever this one is, there's nothing to see but its eyes."""
    ex, ey, ew, eh, tilt = 17, 0, 9.2, 5.4, -13; hole = picture(ask(page, "return make((g) => { g.fillStyle = '#fff'; both((s) => g.fill(almond(a[0], a[1], a[2], a[3], a[4], s))); });", ex, ey, ew, eh, tilt))[..., 3]; mk = cv2.resize(1 - np.clip(cv2.GaussianBlur(hole, (0, 0), .22 * FINE), 0, 1), None, fx=.5, fy=.5, interpolation=cv2.INTER_AREA)
    m0 = (int((ey + OY - eh * 1.5 - 8) * SAVE), int((ey + OY + eh * 1.5 + 8) * SAVE), int((OX - ex - ew * 1.5 - 5) * SAVE), int((OX + ex + ew * 1.5 + 5) * SAVE)); mk = mk[m0[0]:m0[1], m0[2]:m0[3]]; Image.fromarray(np.dstack([np.zeros(mk.shape + (3,), np.uint8), (mk * 255 + .5).astype(np.uint8)])).save(os.path.join(OUT, "other_dark.webp"), lossless=True)
    return f"other 0 0 0 0 {m0[2] / SAVE - OX:.2f} {m0[0] / SAVE - OY:.2f} {(m0[3] - m0[2]) / SAVE:.2f} {(m0[1] - m0[0]) / SAVE:.2f} {ex} {ey} {ew} {eh}"

if __name__ == "__main__":
    from playwright.sync_api import sync_playwright
    subprocess.run(["cc", "-O3", "-march=native", "-ffast-math", os.path.join(HERE, "fur.c"), "-o", "/tmp/fur", "-lm"], check=True); todo = sys.argv[1:] or ["fox", "wolf", "lynx", "stag", "owl", "other"]; table = os.path.join(OUT, "faces.txt"); rows = {l.split()[0]: l.strip() for l in open(table)} if os.path.exists(table) else {}
    for k in EYES: eye(k)
    with sync_playwright() as p:
        b = p.chromium.launch()
        for k in todo:
            page = b.new_page(); page.on("pageerror", lambda e: sys.exit(str(e))); page.set_content("<body></body>"); page.add_script_tag(content="".join(open(os.path.join(HERE, f)).read() for f in ("art.js", "shapes.js", "faces.js")) + ";window.FACES=FACES;"); rows[k] = other(page) if k == "other" else face(k, page); print(rows[k], flush=True); page.close()
        b.close()
    open(table, "w").write("\n".join(rows.values()) + "\n")
