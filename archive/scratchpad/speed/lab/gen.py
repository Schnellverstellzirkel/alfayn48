# gen.py: copies of src/net.rs and src/search.rs of g2048 for the lab crate, with the line relabelling in the index code.
# FOLD (set at build time by the environment variable LAB_FOLD): the weight of index i sits at i ^ (i >> 7) (two operations). The
# 16 weights of a line stay in one line: line L of a pattern block sits at line L ^ (L >> 7). The lab's main permutes the loaded tables to match.
G = "/home/amipo/workspace/Glass-of-water/g2048"
s = open(G + "/src/net.rs").read()
def rep(s, old, new, n=1):
    assert s.count(old) == n, (old, s.count(old)); return s.replace(old, new)
s = rep(s, "use crate::board::*;", "use g2048::board::*;\npub const FOLD: bool = option_env!(\"LAB_FOLD\").is_some();\n#[inline(always)] pub fn fold(i: usize) -> usize { if FOLD { i ^ (i >> 7) } else { i } }")
old = """    unsafe { [_pext_u64(x, M8[0]) as usize, _pext_u64(x, M8[1]) as usize, _pext_u64(x, M8[2]) as usize, _pext_u64(x, M8[3]) as usize,
              _pext_u64(x, M8[4]) as usize, _pext_u64(x, M8[5]) as usize, _pext_u64(x, M8[6]) as usize, _pext_u64(x, M8[7]) as usize] }"""
new = """    unsafe { [fold(_pext_u64(x, M8[0]) as usize), fold(_pext_u64(x, M8[1]) as usize), fold(_pext_u64(x, M8[2]) as usize), fold(_pext_u64(x, M8[3]) as usize),
              fold(_pext_u64(x, M8[4]) as usize), fold(_pext_u64(x, M8[5]) as usize), fold(_pext_u64(x, M8[6]) as usize), fold(_pext_u64(x, M8[7]) as usize)] }"""
s = rep(s, old, new)
s = rep(s, """        for (j, &c) in self.pats[p].iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
        i
    }""", """        for (j, &c) in self.pats[p].iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
        fold(i)
    }""")
open("src/netf.rs", "w").write(s)
t = open(G + "/src/search.rs").read()
t = rep(t, "use crate::{board::*, gpuleaf::GpuLeaf, net::Net};", "use g2048::{board::*, gpuleaf::GpuLeaf}; use crate::netf::Net;")
t = t.replace("crate::sq::", "g2048::sq::").replace("crate::net::", "crate::netf::")
assert "crate::" not in t.replace("crate::netf::", ""), [l for l in t.splitlines() if "crate::" in l and "netf" not in l][:3]
open("src/searchf.rs", "w").write(t)
print("generated")
