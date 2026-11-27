# techniques agent A: our 1024-build deaths at loose sum 1024 or more (the join); the boards 40, 20 and 10 moves before the death,
# with the move played (afterstate), for techroll.
import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_b1024cmp.py').read().split("def report")[0])
KS = [int(v) for v in sys.argv[1].split(",")]; out = open(sys.argv[2], "w"); nd = 0
for path in sys.argv[3:]:
    for d in chunks(path, 200):
        F, sd, ng = feats(d)
        for g in np.flatnonzero(sd):
            m = np.flatnonzero(F['g'] == g)
            if F['loose'][m[-1]] < 1024: continue
            for k in KS:
                i = m[max(len(m) - k, 0)]
                out.write(f"{nd} {k} {int(F['raw'][i]):016x} {int(F['rawx'][i]):016x}\n")
            nd += 1
print(nd, "join deaths")
