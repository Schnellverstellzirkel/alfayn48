# waitseed.py SECS: wait up to SECS for the v43d seed proof to print "done" (or the watcher to stop); print the new lines in short form
import time, sys, re
A = "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"
t0 = time.time(); lim = float(sys.argv[1])
def rd(f):
    try: return open(f"{A}/{f}").read().splitlines()
    except FileNotFoundError: return []
while time.time() - t0 < lim:
    if any(l.startswith("v43dseed: done") for l in rd("v43dseed.txt")) or any("stop watching" in l for l in rd("yieldseed.txt")): break
    time.sleep(10)
for l in rd("v43dseed.txt"):
    if l.startswith("v43dseed:"): print(re.sub(r"; buffers:.*", "", l)[:200])
print("watcher:", " | ".join(rd("yieldseed.txt")[-2:]))
