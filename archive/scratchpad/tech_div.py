import sys, numpy as np
exec(open(sys.argv[0].replace('tech_div.py','tech_view.py')).read().split("gi = int")[0])
def load(f):
    d = np.fromfile(f, dtype='<u8'); gs=[]; cur=[]
    for x in d:
        if x == 0: gs.append(cur); cur=[]
        else: cur.append(int(x))
    return gs
A, B = load(sys.argv[1]), load(sys.argv[2])
for gi, (a, b) in enumerate(zip(A, B)):
    for t in range(0, min(len(a), len(b)) - 1, 2):
        if a[t] != b[t]: print(gi, "boards differ first at", t); break
        if a[t+1] != b[t+1]:
            R = [rows(a[t]), rows(a[t+1]), rows(b[t+1])]
            print(f"game {gi} move {t//2}: board | base after | tactic after")
            for r in range(4): print('   '.join(x[r] for x in R))
            break
