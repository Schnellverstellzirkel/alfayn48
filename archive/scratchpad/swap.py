# swap.py BASE DONOR OUT TABLES: OUT = BASE with the listed stage tables copied from DONOR
import sys, shutil, numpy as np
b, d, out = sys.argv[1:4]; tabs = [int(t) for t in sys.argv[4].split(',')]; T = 536870912
shutil.copyfile(b, out)
with open(d, 'rb') as fd, open(out, 'r+b') as fo:
    for t in tabs:
        fd.seek(t * T); fo.seek(t * T); fo.write(fd.read(T)); print(f"table {t} from {d}", flush=True)
