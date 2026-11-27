# waitlines.py N SECS: wait up to SECS for the proof logs to hold N result lines or for every proof job to end; print them
import time, subprocess, sys
A = "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"
want, lim = int(sys.argv[1]), float(sys.argv[2]); t0 = time.time()
def lines():
    out = []
    for f in ("v43dproof", "v43c3000", "v43bc3000", "v43bcpu", "v43dseed"):
        try: out += [f"{f}: " + l for l in open(f"{A}/{f}.txt") if l.startswith("v43")]
        except FileNotFoundError: pass
    return out
while time.time() - t0 < lim:
    if len(lines()) >= want: break
    if subprocess.run(["pgrep", "-f", "v43dproof.sh|v43c3000.sh|v43bc3000.sh|v43bcpu.sh|v43dseed.sh"], capture_output=True).returncode != 0: break
    time.sleep(10)
print(time.strftime("%H:%M"), len(lines()), "lines")
for l in lines(): print(l[:1100].rstrip())
