"""The owl's eyes again, as Windows wants them."""
import os
from PIL import Image, ImageDraw
here = os.path.dirname(os.path.abspath(__file__)); owl = Image.open(os.path.join(here, "../../app/src/main/res/drawable-xxxhdpi/owl.webp")).convert("RGBA")
w = owl.width; cut = round(w * .165); owl = owl.crop((cut, cut, w - cut, w - cut)); big = 1024
face = Image.new("RGBA", (big, big), (0, 0, 0, 255)); face.alpha_composite(owl.resize((big, big), Image.LANCZOS))
mask = Image.new("L", (big, big), 0); ImageDraw.Draw(mask).rounded_rectangle((0, 0, big - 1, big - 1), big * .2, fill=255); face.putalpha(mask)
face.resize((256, 256), Image.LANCZOS).save(os.path.join(here, "../vigil.ico"), sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
