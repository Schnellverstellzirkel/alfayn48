#!/usr/bin/env python3
"""Count the states of a frame with near-binary large free tiles and a limit on the sum of the small free tiles.
Free cells have a ceiling (largest exponent). Big free tiles: exponents BIG..ceiling, pairwise distinct except that
the smallest big value present may appear twice. Small free tiles: exponents 0..BIG-1 (under the ceiling), with tile
sum at most J. Usage: bscount.py"""
import itertools, functools, sys
BIG = 6
def count(caps, J, dup=True):
    """caps: dict cell -> ceiling. Returns the number of states."""
    cells = sorted(caps)
    bigcells = [c for c in cells if caps[c] >= BIG]
    # small configs: for a set of small cells, the number of fillings with exponents 0..min(5,cap) and tile sum <= J
    @functools.lru_cache(None)
    def small(key):
        # key = tuple of small ceilings (sorted): polynomial count by tile sum
        poly = {0: 1}
        for cap in key:
            new = {}
            for s, n in poly.items():
                for e in range(0, min(cap, BIG - 1) + 1):
                    v = 0 if e == 0 else 1 << e
                    if s + v <= J: new[s + v] = new.get(s + v, 0) + n
            poly = new
        return sum(poly.values())
    total = 0
    # choose which big cells hold a big tile and which values: enumerate value sets, then injective placements under ceilings
    vals_all = list(range(BIG, max(caps.values()) + 1))
    @functools.lru_cache(None)
    def placements(vals, cellset):
        # number of ways to place the multiset vals (tuple, descending) on distinct cells of cellset under ceilings,
        # together with the count of small fillings of the remaining cells. Returns dict: frozenset(used cells) -> ways
        res = {frozenset(): 1}
        for v in vals:
            new = {}
            for used, n in res.items():
                for c in cellset:
                    if c in used or caps[c] < v: continue
                    k = used | {c}; new[k] = new.get(k, 0) + n
            res = new
        return res
    for r in range(0, len(vals_all) + 1):
        for S in itertools.combinations(vals_all, r):
            variants = [tuple(sorted(S, reverse=True))]
            if dup and S: variants.append(tuple(sorted(S + (min(S),), reverse=True)))
            for vals in variants:
                pl = placements(vals, tuple(bigcells))
                for used, n in pl.items():
                    if len(vals) != len(set(vals)): n //= 2      # the two equal tiles are not ordered
                    key = tuple(sorted(caps[c] for c in cells if c not in used))
                    total += n * small(key)
    return total
def prod(caps):
    p = 1
    for c in caps.values(): p *= c + 1
    return p
row2 = {8: 6, 9: 6, 10: 7, 11: 8}; row3 = {12: 3, 13: 3, 14: 3, 15: 3}
L3 = {3: 11, 4: 11, 5: 11, 6: 11, 7: 11, **row2, **row3}
print('L3 (14 13 12 fixed, 13 free cells): product of ceilings %.3e' % prod(L3))
for J in (96, 128, 160, 192, 256, 10**6):
    print('  near-binary, small sum <= %-7s: %.3e states' % (J if J < 10**6 else 'none', count(L3, J)))
# the third large tile free on three cells: three placements, each with its own free cells (same ceilings by role)
A = L3
B = {2: 11, 3: 11, 5: 11, 6: 11, 7: 11, **row2, **row3}        # 12 under the 14 (cell 4)
C = {2: 11, 3: 11, 4: 11, 6: 11, 7: 11, **row2, **row3}        # 12 under the 13 (cell 5)
for J in (128, 160, 192):
    print('three placements of the 4096 (cells 2, 4, 5), small sum <= %d: %.3e states, policy %.0f GB' % (J, count(A, J) + count(B, J) + count(C, J), (count(A, J) + count(B, J) + count(C, J)) / 4e9))
# two fixed tiles (14 13), the 4096 anywhere among cells 2..7, fully general ceilings there
