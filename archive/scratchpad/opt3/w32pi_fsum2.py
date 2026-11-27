# data agent 2026-11-27 05:25: w32pi_fsum.py without the mean-sum stop (coordinator 05:20: the run length decides, in w32pi_loopG.sh). One summary line for frontier pass I (args: SCRATCH/opt3 I), appended to w32pi_Fsum.txt, and the checks of
# the coordinator (04:50): alert if dead > 0.177 or floor > 0.15; stop if unknown < 0.01, or if two passes in a row move the frontier's mean
# sum by less than 16 and also remove less than 10% of the unknown mass. Prints ALERT, STOP or GO as the last line.
import sys, re, os
S, I = sys.argv[1], int(sys.argv[2]); D = f'{S}/w32pi'; t = open(f'{S}/w32pi_F{I}.txt').read()
m = re.search(r'clean masses .*?won ([\d.]+) dead ([\d.]+) under the floor ([\d.]+) unknown ([\d.]+)', t)
won, dead, fl, unk = map(float, m.groups())
mean = float(re.search(r'mean tile sum ([\d.]+)', t).group(1)); nb = int(re.search(r'; (\d+) policy boards, (\d+) deviation-only', t).group(1))
nd = int(re.search(r'; (\d+) policy boards, (\d+) deviation-only', t).group(2))
tm = re.search(r'([\d.]+) s ([\d.]+) user ([\d.]+) sys (\d+) KB', t); pc = (float(tm.group(2)) + float(tm.group(3))) / 60
J = I - 1; done = f'{D}/blistF{J}.done'; rdy = f'{D}/poolF{J}.ready' if os.path.exists(f'{D}/poolF{J}.ready') else f'{D}/poolF{J}_000.bin'
bw = (os.path.getmtime(done) - os.path.getmtime(rdy)) / 60 if os.path.exists(done) else float('nan')
line = f'F{I} won {won:.5f} dead {dead:.5f} floor {fl:.5f} unknown {unk:.5f} mean sum {mean:.1f} frontier {nb} (dev {nd}) pass CPU {pc:.1f} min, batch F{J} wall {bw:.1f} min (x3 cores {3 * bw:.0f} CPU min at most) peak {int(tm.group(4)) / 1e6:.2f} GB'
open(f'{S}/w32pi_Fsum.txt', 'a').write(line + '\n'); print(line)
rows = [l.split() for l in open(f'{S}/w32pi_Fsum.txt') if l.startswith('F')]
hist = [(int(r[0][1:]), float(r[8]), float(r[11])) for r in rows]   # (I, unknown, mean)
hist = sorted({h[0]: h for h in hist}.values())
def slow(a, b): return abs(b[2] - a[2]) < 16 and (a[1] - b[1]) < 0.1 * a[1]
if dead > 0.177 or fl > 0.15: print('ALERT')
elif unk < 0.01 or nb == 0: print('STOP')
# (no mean-sum stop)
else: print('GO')
