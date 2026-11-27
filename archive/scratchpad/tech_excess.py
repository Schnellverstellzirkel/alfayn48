import sys, collections
exec(open(sys.argv[0].replace('tech_excess.py','tech_view.py')).read().split("gi = int")[0])
lost = [g for g in games if not alive(g[-1])]; won = [g for g in games if alive(g[-1])]
def ntiles(b): return sum(1 for v in cells(b) if v)
def excess(b): return ntiles(b) - bin(tsum(b)).count('1')
B = [31744, 32000, 32256, 32512, 32640, 32704, 32736, 32752, 32760, 32768, 40000]
for name, gs in (("lost", lost), ("won", won)):
    acc = collections.defaultdict(list)
    for g in gs:
        for b in g[0:-1:2]:
            s = tsum(b); k = max(i for i in range(len(B)-1) if s >= B[i]); acc[k].append(excess(b))
    print(name, "mean excess tiles (tiles - popcount of the sum) by band:", ' | '.join(f"{B[k]}: {sum(v)/len(v):.2f} (n {len(v)})" for k, v in sorted(acc.items())))
# lost games: excess k moves before death vs won games at the same tile sum (matched)
import bisect
wonby = collections.defaultdict(list)
for g in won:
    for b in g[0:-1:2]: wonby[tsum(b)].append(excess(b))
for back in (1, 5, 10, 20, 40, 80):
    dl, dw = [], []
    for g in lost:
        bs = g[0:-1:2]
        if len(bs) <= back: continue
        b = bs[-back]; s = tsum(b)
        if wonby.get(s): dl.append(excess(b)); dw.append(sum(wonby[s])/len(wonby[s]))
    print(f"lost, {back} moves before death: excess {sum(dl)/len(dl):.2f}, won games at the same tile sum {sum(dw)/len(dw):.2f} (n {len(dl)})")
