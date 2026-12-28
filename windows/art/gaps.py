"""Finds the gaps between the painted trees, where animals stop and their names are read. src/swim.rs has the answers."""
import cv2, os
d = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets/forest/")
front = cv2.imread(d + "front_cover.webp", 0) / 255.; mid = cv2.imread(d + "mid_cover.webp", 0) / 255.; px = front.shape[0] / 625
# The heights are those of their eyes and names, for each of the two rows of animals.
for name, cover, top, low in (("near", front, 445, 512), ("far", 1 - (1 - front) * (1 - mid), 420, 465)):
    free = (cover[int(top * px):int(low * px)] > .3).mean(0) < .08; at = 0; out = []
    while at < len(free):
        end = at
        while end < len(free) and free[end]: end += 1
        if (end - at) / px > 24: out.append((round((at + end) / 2 / px - 600, 1), round((end - at) / px, 1)))
        at = end + 1
    print(name, out)
