"""stills.py OUT.png T1 T2 ...: contact sheet of frames at those times (scaled to 1/3)"""
import sys
from PIL import Image
import build
ts = [float(x) for x in sys.argv[2:]]
ims = [build.frame(int(t * build.FPS)).resize((360, 640)) for t in ts]
sheet = Image.new("RGB", (360 * len(ims), 640))
for i, im in enumerate(ims): sheet.paste(im, (360 * i, 0))
sheet.save(sys.argv[1])
print([round(s, 1) for s in build.starts], round(build.END, 1))
