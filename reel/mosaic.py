"""The 65,536 games on the GPU as a 256x256 mosaic, each pixel = one game's biggest tile."""
import os, numpy as np
from PIL import Image
from viz import PAL, BG, EMPTY
HERE = os.path.dirname(os.path.abspath(__file__))
LUT = np.zeros((32, 3), np.uint8)
LUT[0] = EMPTY
for e, c in PAL.items(): LUT[e] = c
class Mosaic:
    def __init__(self, d):
        self.d = os.path.join(HERE, "..", "out", d)
        self.t = np.array([float(l.split()[1]) for l in open(os.path.join(self.d, "times.txt"))])
        self.cache = {}
    def frame_at(self, ts):
        k = int(np.clip(np.searchsorted(self.t, ts) , 0, len(self.t) - 1))
        if k not in self.cache:
            a = np.fromfile(os.path.join(self.d, "f%05d.bin" % k), np.uint8).reshape(256, 256)
            self.cache = {k: a}
        return self.cache[k], self.t[k]
    def image(self, ts, size=1024):
        a, t = self.frame_at(ts)
        img = Image.fromarray(LUT[a]).resize((size, size), Image.NEAREST)
        return img, t
    def hist(self, ts):
        a, _ = self.frame_at(ts)
        return np.bincount(a.ravel(), minlength=18)
if __name__ == "__main__":
    m = Mosaic("mosaic_main")
    ims = [m.image(t, 512)[0] for t in (0.5, 5, 20, 60, 140)]
    out = Image.new("RGB", (5 * 520, 520), BG)
    for i, im in enumerate(ims): out.paste(im, (i * 520 + 4, 4))
    out.save(os.path.join(HERE, "out_mosaic.png"))
    a = Mosaic("mosaic_atomic"); print("atomic hist t=10:", a.hist(10)[:13])
    print("main hist t=140:", m.hist(140)[:16])
