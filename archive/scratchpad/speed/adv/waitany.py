# waitany.py SECS FILE PREFIX [FILE PREFIX ...]: wait up to SECS for a new line with PREFIX in any FILE; print the new lines
import time, sys
A = "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"
lim = float(sys.argv[1]); pairs = list(zip(sys.argv[2::2], sys.argv[3::2])); t0 = time.time()
def ls():
    out = []
    for f, p in pairs:
        try: out += [l.rstrip() for l in open(f"{A}/{f}") if l.startswith(p)]
        except FileNotFoundError: pass
    return out
n0 = len(ls())
while time.time() - t0 < lim and len(ls()) == n0: time.sleep(10)
print(time.strftime("%H:%M"))
for l in ls()[n0:]: print(l[:420])
