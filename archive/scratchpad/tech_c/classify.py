# classify.py DIS [MINGAP]: patterns of the disagreements (played move -> strong move), counted in lost and won boards
import sys, collections
from feat import *
mg = float(sys.argv[2]) if len(sys.argv) > 2 else 0
rows = [l.split() for l in open(sys.argv[1]) if float(l.split()[9]) > mg]
def pat(w):
    b = int(w[0], 16); pd, sd = int(w[7]), int(w[8]); f = describe(b, pd, sd)
    s = f['sum']; m = f['maxexp']
    stage = 'after 32768 sum' if s >= 32768 else ('last 128' if s >= 32640 else ('32256-32640' if s >= 32256 else ('31744-32256' if s >= 31744 else '29696-31744')))
    shape = 'max in corner' if f['corner'] else 'max off corner'
    mv = f"{f['kind_a']}->{f['kind_b']}"
    who = ('played merges more' if f['nmerge_a'] > f['nmerge_b'] else 'strong merges more' if f['nmerge_b'] > f['nmerge_a'] else 'same merges')
    chain = ('played shortens chain' if f['prefix_a'] < f['prefix_b'] else 'strong shortens chain' if f['prefix_b'] < f['prefix_a'] else 'same chain')
    return stage, shape, mv, who, chain, f
for name, key in (('stage', 0), ('shape', 1), ('move kind', 2), ('merges', 3), ('chain', 4)):
    c = collections.Counter((pat(w)[key], w[4]) for w in rows)
    ks = sorted(set(k for k, _ in c))
    print(f"\n{name}: (lost, won)")
    for k in ks: print(f"  {k:28s} {c[(k, '0')]:5d} {c[(k, '1')]:5d}")
