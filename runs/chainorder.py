#!/usr/bin/env python3
"""runs/chainorder.py PREFIX [LO [HI]]: the spec files PREFIX_<chain>.txt in the order runs/tbchain.sh needs (later
in the game first: larger tile sum of the chain, then fewer chain tiles), for the chains whose tile sum is at least
LO and below HI. The first frame of the game in the list gets :novalues (nothing chains into it). Prints the list
on one line and the total number of states on stderr."""
import sys, glob, os
prefix = sys.argv[1]; lo = int(sys.argv[2]) if len(sys.argv) > 2 else 0; hi = int(sys.argv[3]) if len(sys.argv) > 3 else 1 << 30
items = []; tot = 0
for f in glob.glob(prefix + '_*.txt'):
    L = open(f).read().split('\n'); G = int(L[0]); chain = [int(x) for x in L[1].split()]
    s = sum(1 << e for e in chain)
    if not (lo <= s < hi): continue
    npl = sum(1 for x in L[2:] if x.strip()); st = npl * G ** (16 - len(chain)); tot += st
    items.append((s, -len(chain), f))
items.sort(reverse=True)
out = [f for _, _, f in items]
if out: out[-1] += ':novalues'
print(' '.join(out)); print('%d frames, %.3g states' % (len(out), tot), file=sys.stderr)
