import sys
sys.argv += []
exec(open(sys.argv[0].replace('tech_ends.py','tech_view.py')).read().split("gi = int")[0])
lost = [g for g in games if not alive(g[-1])]
lo, hi, k = int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
sel = [(i, g) for i, g in enumerate(lost) if lo <= tsum(g[-1]) < hi]
print(len(sel), "lost games with end sum in", lo, hi)
for j in range(0, min(len(sel), k), 6):
    ch = sel[j:j+6]
    print('   '.join(f"L{i:<3} m{len(g)//2:<4} s{tsum(g[-1]):<6}" for i, g in ch))
    R = [rows(g[-1]) for i, g in ch]
    for r in range(4): print('   '.join(x[r] for x in R))
    print()
