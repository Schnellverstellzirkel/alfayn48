#!/usr/bin/env python3
# Read a trainer log of a frozen-teacher regression run (runs/fvi.sh): per window, the late-stage boards, the live
# conversion of the restarted games, the share of boards where the student's 1-ply move is not the teacher's 2-ply
# move, and the mean absolute error of the student against the teacher's one-move-deeper value, on the afterstate of
# the teacher's 2-ply move and on the other afterstates.
# Usage: fvirate.py LOG WINDOW_SECONDS [SKIP_SECONDS]
import sys, math
log, w = sys.argv[1], float(sys.argv[2]); skip = float(sys.argv[3]) if len(sys.argv) > 3 else 0
out = {}
for l in open(log):
    p = l.strip().split(',')
    if len(p) < 19: continue
    try: r = [float(x) for x in p[:19]]
    except ValueError: continue
    if r[0] < skip or r[18] == 0: continue
    o = out.setdefault(int((r[0] - skip) // w), [0.0] * 7)
    for i, c in enumerate((12, 13, 14, 15, 16, 17, 18)): o[i] += r[c]
for k in sorted(out):
    made, died, dis, e2, eo, no, nb = out[k]; n = made + died; p = made / n if n else 0.0
    print("%6.0f-%6.0f s | %6.2f M boards | made %5d died %5d | rate %5.2f%% +- %.2f | differ %5.2f%% | mean abs error: teacher's move %6.0f, other moves %6.0f" % (
        skip + k * w, skip + (k + 1) * w, nb / 1e6, made, died, 100 * p, 100 * math.sqrt(p * (1 - p) / n) if n else 0, 100 * dis / nb, e2 / nb, eo / no if no else 0))
