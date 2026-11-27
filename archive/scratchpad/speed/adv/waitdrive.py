# waitdrive.py N SECS: wait up to SECS for tdrive.txt to hold N "tdrive:" lines or for the driver to end; print them
import time, sys, subprocess
A = "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"
want, lim = int(sys.argv[1]), float(sys.argv[2]); t0 = time.time()
def ls():
    try: return [l.rstrip() for l in open(f"{A}/tdrive.txt") if l.startswith("tdrive:")]
    except FileNotFoundError: return []
while time.time() - t0 < lim and len(ls()) < want and subprocess.run(["pgrep", "-f", "tdrive.sh"], capture_output=True).returncode == 0: time.sleep(10)
print(time.strftime("%H:%M"), len(ls()))
for l in ls()[-2:]: print(l[:400])
