import pickle, sys, numpy as np
BN = ['16384-20479', '20480-24575', '24576-28671', '28672-30719', '30720-31743', '31744-32767']
for w in sys.argv[1:]:
    A = pickle.load(open(f'trace_{w}.pkl', 'rb'))
    print(w, ': per band and empty cells, boards share / game-loss rate on those boards / loss within 100 moves, for clean | CUT, slot occupied | CUT, slot empty | OFF')
    for bd in range(6):
        tot = sum(v[0][0] for k, v in A.items() if k[0] == bd)
        if not tot: continue
        line = f"  {BN[bd]:12s}"
        for e in (0, 1, 2, 3, 4):
            cells = []
            for lb in (0, 1, 3, 2):
                v = A.get((bd, e, lb))
                cells.append('-' if v is None else f"{100*v[0][0]/tot:4.1f}% {100*v[0][1]/v[0][0]:5.1f} {100*v[0][2]/v[0][0]:5.2f}")
            line += f" | e{e if e < 4 else '4+'}: " + ' ; '.join(cells)
        print(line)
    for bd in range(6):
        tot = sum(v[0][0] for k, v in A.items() if k[0] == bd); 
        if not tot: continue
        r = []
        for lb in (0, 1, 3, 2):
            n = sum(v[0][0] for k, v in A.items() if k[0] == bd and k[2] == lb); l = sum(v[0][1] for k, v in A.items() if k[0] == bd and k[2] == lb); g = sum(v[1] for k, v in A.items() if k[0] == bd and k[2] == lb)
            r.append(f"{['clean','CUT occupied','OFF','CUT empty slot'][lb]} {100*n/tot:5.1f}% of boards, loss {100*l/max(n,1):5.1f}%, games touching {g}")
        print(f"  {BN[bd]:12s} all empties: " + ' | '.join(r))
