#!/usr/bin/env python3
"""runs/speed_apply_prunedtables.py [SEARCH_RS]: small search tables for the pruned deep searches (speed agent, 2026-11-19).

The fast path of src/search.rs keeps per-thread tables by depth class: ply up to 3, 4 and 5, 6 and more. The classes of
4 plies and more were sized for unpruned trees (a leaf table of 2^22 entries = 64 MB per thread at 4 and 5 plies). A
search pruned by path probability (--cprob) is small, and in those tables every leaf lookup is a memory miss: the depth
rule `--plyempty 0:5,1:5,2:5 --cprob 0.2` paid 0.345 microseconds a value against 0.288 for the plain 3-ply search.
This script gives a pruned search of 4 plies or more its own class with a tree table of 2^14 and a leaf table of 2^16
entries (G2048_PTTBITS and G2048_PLCBITS override them). The tables compare the full board and key, so every value is
the same at any size: same --out bytes. Unpruned searches and the 3-ply search keep their tables.
Check: runs/speed_check_prunedtables.sh OLD_LUCK NEW_LUCK.
"""
import sys
p = sys.argv[1] if len(sys.argv) > 1 else 'src/search.rs'
s = open(p).read()
if 'G2048_PTTBITS' in s: print('already applied'); sys.exit(0)
def rep(old, new, cnt=1):
    global s
    assert s.count(old) == cnt, (old[:70], s.count(old)); s = s.replace(old, new)
rep("thread_local! { static FCTX: RefCell<[Option<Box<Ctx>>; 3]> = RefCell::new([None, None, None]); }", "thread_local! { static FCTX: RefCell<[Option<Box<Ctx>>; 4]> = RefCell::new([None, None, None, None]); }")
rep("    let d = [(12, 13), (18, 22), (19, 20)][class];\n    (e.0.unwrap_or(d.0), e.1.unwrap_or(d.1))",
    "    // class 3 (runs/speed_apply_prunedtables.py): a search of 4 plies or more pruned by path probability. Measured on the depth\n"
    "    // rule --plyempty 0:5,1:5,2:5 --cprob 0.2 with --fold, 48 games: 2^14 and 2^16 give 3.87 s a game against 4.57 with the\n"
    "    // tables of class 1, 3.97 with 2^12 and 2^13, 4.07 with 2^16 and 2^18\n"
    "    if class == 3 { static P: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();\n"
    "        return *P.get_or_init(|| (std::env::var(\"G2048_PTTBITS\").ok().and_then(|v| v.parse().ok()).unwrap_or(14), std::env::var(\"G2048_PLCBITS\").ok().and_then(|v| v.parse().ok()).unwrap_or(16))); }\n"
    "    let d = [(12, 13), (18, 22), (19, 20)][class];\n    (e.0.unwrap_or(d.0), e.1.unwrap_or(d.1))")
rep("            let k = if ply <= 3 { 0 } else if ply <= 5 { 1 } else { 2 };", "            let k = if ply <= 3 { 0 } else if self.cprob > 0.0 { 3 } else if ply <= 5 { 1 } else { 2 };")
open(p, 'w').write(s); print('applied to', p)
