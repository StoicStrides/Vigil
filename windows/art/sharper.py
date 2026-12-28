"""Paints again whatever the phone's pictures are too small for. This screen has 2.88 dots to a unit, and a creature that's being
read is nearly twice its usual size. It's the phone's own generators in ../../tools/art with finer numbers put in, and what they
make goes in ../assets, where it's used instead of the phone's. audit.py says which pictures need it.

python3 sharper.py WHAT ...      station probe astronaut ringed galaxy hole digits bodies other pads"""
import os, re, sys, tempfile, types
HERE = os.path.dirname(os.path.abspath(__file__)); TOOLS = os.path.normpath(os.path.join(HERE, "../../tools/art")); PHONE = os.path.normpath(os.path.join(HERE, "../../app/src/main")); OUT = os.path.normpath(os.path.join(HERE, "../assets")); sys.path[:0] = [TOOLS, os.path.join(TOOLS, "wild")]
TMP = tempfile.mkdtemp(prefix="sharper_")

def load(name, *changes):
    """One of the generators, with some of its words changed. It stops if they aren't there any more."""
    path = os.path.join(TOOLS, name); s = open(path).read()
    for a, b in changes:
        assert a in s, f"{name} has changed: {a}"
        s = s.replace(a, b)
    m = types.ModuleType(os.path.basename(name)[:-3]); m.__file__ = path; exec(compile(s, path, "exec"), m.__dict__); return m

def keep(table, rows):
    """The table of where each part goes, with only what's been painted again in it."""
    path = os.path.join(OUT, table); old = {}
    if os.path.exists(path): old = {tuple(l.split()[:2]) if "parts" in table else l.split()[0]: l.strip() for l in open(path) if l.strip()}
    old.update(rows); open(path, "w").write("\n".join(old.values()) + "\n")

for what in sys.argv[1:]:
    if what in ("station", "probe", "astronaut", "ringed", "galaxy", "hole"):
        w = load("worlds.py", ("S = 4 ", "S = 6 "), ('"../../app/src/main/assets"', repr(OUT)), ('"/tmp/', f'"{TMP}/'), ("w, h = 1536, 640", "w, h = 2304, 960"), ("c * q * 2.2", "c * q * 3.6"), ("c * q * .35", "c * q * .57"), ("hw, hh, k, n = 330, 190, 3, 6", "hw, hh, k, n = 330, 190, 4.25, 6"), ("W, H = 2 * hw * k, 2 * hh * k", "W, H = round(2 * hw * k), round(2 * hh * k)"))
        if what == "hole":
            # Six by six rays for each dot rather than three by three, or the thin ring of light nearest the middle breaks up.
            c = open(os.path.join(TOOLS, "hole.c")).read(); assert "SS = 3;" in c; open(f"{TMP}/hole.c", "w").write(c.replace("SS = 3;", "SS = 6;")); w.HERE = TMP
        (w.solid(what) if what in ("station", "probe", "astronaut") else getattr(w, what)()); keep("art/parts.txt", w.rows)
    elif what == "digits":
        s = os.path.join(OUT, "clock"); load("digits.py", ("SIZE, UP = 760, 2", "SIZE, UP = 960, 2"), ("(0, 0), 2.2)", "(0, 0), 2.8)"), ('OUT = os.path.join(APP, "assets/clock")', f"OUT = {s!r}"), ("[os.remove(os.path.join(OUT, f)) for f in os.listdir(OUT)]; ", ""))
    elif what == "bodies":
        d = os.path.join(OUT, "forest") + "/"
        # The last is much the largest when it's close, so it's painted by itself, and larger.
        for q, high, who in ((6, 1584, 'if not line.startswith("other")'), (10, 2640, 'if line.startswith("other")')): load("bodies.py", ("Q = 2;", f"Q = {q};"), ('for line in open(OUT + "faces.txt")', f'for line in [line for line in open("{PHONE}/assets/forest/faces.txt") {who}]'), ('f"{OUT}{k}_face_0.webp"', f'f"{PHONE}/assets/forest/{{k}}_face_0.webp"'), ('OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../app/src/main/assets/forest/")', f"OUT = {d!r}"), ("(110, 165), interpolation", f"({high * 2 // 3}, {high}), interpolation"), ("(165, 110, 3)", f"({high}, {high * 2 // 3}, 3)"), ("cv2.IMWRITE_WEBP_QUALITY, 101", "cv2.IMWRITE_WEBP_QUALITY, 90"))
    elif what == "other":
        from playwright.sync_api import sync_playwright
        d = os.path.join(OUT, "forest"); f = load("forest.py", ("SAVE = 230, 250, 115, 160, 5", "SAVE = 230, 250, 115, 160, 10"), ('os.path.join(HERE, "../../app/src/main/assets/forest")', repr(d)), ("None, fx=.5, fy=.5, interpolation", "None, fx=1, fy=1, interpolation"))
        with sync_playwright() as p:
            b = p.chromium.launch(); page = b.new_page(); page.set_content("<body></body>"); page.add_script_tag(content="".join(open(os.path.join(TOOLS, n)).read() for n in ("art.js", "shapes.js", "faces.js")) + ";window.FACES=FACES;"); keep("forest/faces.txt", {"other": f.other(page)}); b.close()
    elif what == "pads":
        os.environ["LONG"] = "1440"; import cv2, numpy as np; k = load("wild/koi.py", ("else 680", "else 900"))
        for i, (sd, nt) in enumerate(((1, .6), (5, 2.6), (9, -1.4))): cv2.imwrite(os.path.join(OUT, f"pond/pad{i}.webp"), (np.clip(k.pad(sd, nt), 0, 1) * 255 + .5).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 90])
    else: sys.exit(f"I don't know how to paint {what}")
    print("painted", what, flush=True)
