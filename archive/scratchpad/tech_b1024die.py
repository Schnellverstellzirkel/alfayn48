# techniques agent A: the boards where the 1024 build dies, in canon, with the board 40 moves before; and the loose sum at death.
import sys, numpy as np, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_b1024cmp.py').read().split("def report")[0])
def show(c): return " / ".join(" ".join(f"{(1<<int(v)) if v else 0:5d}" for v in c[4*r:4*r+4]) for r in range(4))
for arg in sys.argv[1:]:
    nm, fs = arg.split('='); ls = []; out = []
    for path in fs.split(','):
        for d in chunks(path, 200):
            F, sd, ng = feats(d)
            for g in np.flatnonzero(sd):
                m = np.flatnonzero(F['g'] == g); ls.append(int(F['loose'][m[-1]]))
                out.append((show(F['cc'][m[-1]]), show(F['cc'][m[max(len(m) - 41, 0)]]), int(F['loose'][m[-1]]), int(F['emp'][m[max(len(m)-41,0)]])))
    print(f"{nm}: {len(ls)} deaths; loose sum at death: " + ", ".join(f"{a}-{b-1}: {sum(a <= x < b for x in ls)}" for a, b in ((0,128),(128,384),(384,640),(640,896),(896,1024),(1024,4096))))
    for o in out[:12]: print(f"  dies at loose {o[2]}: {o[0]}\n      40 moves before ({o[3]} empty): {o[1]}")
