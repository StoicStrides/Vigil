"""The shape of each animal in the dark: never seen, only what it hides. Soft, with just a hint of ears."""
import cv2, numpy as np, os
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../app/src/main/assets/forest/"); Q = 2; W, H = 220 * Q, 330 * Q; Y, X = np.mgrid[0:H, 0:W].astype(np.float32); X = (X + .5) / Q - 110; Y = (Y + .5) / Q - 170

def blob(x, y, rx, ry, hard): d = np.sqrt(((X - x) / rx) ** 2 + ((Y - y) / ry) ** 2); return np.clip((1 - d) / (1 - hard), 0, 1)

for line in open(OUT + "faces.txt"):
    k, *v = line.split(); fx, fy, fw, fh, _, _, _, _, ex, ey, ew, eh = map(float, v); m = np.zeros((H, W), np.float32)
    if fw: a = cv2.imread(f"{OUT}{k}_face_0.webp", -1)[..., 3].astype(np.float32) / 255; m = cv2.warpAffine(a, np.float32([[fw * Q / a.shape[1], 0, (fx + 110) * Q], [0, fh * Q / a.shape[0], (fy + 170) * Q]]), (W, H), flags=cv2.INTER_AREA) * .9
    r = max(66, (ex + ew + 13) / .58); m = np.maximum(m, np.maximum(blob(0, 4, r, 58, .58), blob(0, 74, max(88, r), 92, .5))); m = cv2.GaussianBlur(m, (0, 0), 4.6 * Q); m *= np.clip((110 - np.abs(X)) / 12, 0, 1) * np.clip((160 - Y) / 14, 0, 1)
    m = cv2.resize(np.clip(m * 1.06, 0, 1), (110, 165), interpolation=cv2.INTER_AREA); cv2.imwrite(f"{OUT}{k}_body.webp", np.dstack([np.zeros((165, 110, 3), np.uint8), (m * 255 + .5).astype(np.uint8)]), [cv2.IMWRITE_WEBP_QUALITY, 101])
