# runs/speed_apply_fold.py NET_RS LUCK_RS: give luck the option --fold (speed agent, 2026-11-17, SPEED.md "Ready to merge"
# item 6). Apply it to src/net.rs and src/bin/luck.rs. It stops if a line it needs is not found and writes nothing then.
#
# --fold: after the load, the weights of the networks of luck are relabelled in memory: the weight of table index i
# sits at i ^ (i >> 7) inside its pattern block (a one-to-one map; the 16 weights of a cache line stay in one line).
# Every read goes through the same map, so every value is the same f32 as before. Why: the digits of the index are
# tile exponents, far from uniform, so in file order the hot weights use few cache sets and few TLB sets; the fold
# brings the high digits into the low address bits and spreads them (SPEED.md has the model and the measurements).
#
# src/net.rs: a network knows if it is relabelled (a bit per network id, no new field in the struct), `Net::index`,
# `Net::v` and `Net::v_batch_k` apply the map, `Net::relabel` does the move. A network that is not relabelled reads
# exactly as before (the shift is 63, and i >> 63 is 0 for a table index).
# src/bin/luck.rs: `--fold` relabels the network and the network of --luck2 right after the load; with --gpuflight the
# GPU gets the weights back in file order.
# Code that reads `net.w` by itself (src/gpuleaf.rs, tools that save a network) must not get a relabelled network:
# only luck relabels, and only with --fold.
import sys
pn, pl = sys.argv[1], sys.argv[2]; n = open(pn).read(); l = open(pl).read()
def rep(s, old, new):
    assert s.count(old) == 1, "not found exactly once: " + old
    return s.replace(old, new)
# 1. the register of relabelled networks
old = [x for x in n.splitlines() if x.startswith("pub fn fresh_id() -> usize {")]
assert len(old) == 1, "fresh_id"
n = rep(n, old[0], old[0] + """
/// networks whose weights are relabelled in memory (bit = network id; runs/speed_apply_fold.py)
pub static FOLDED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// the shift of the relabelling: the weight of table index i sits at i ^ (i >> FOLD_SH) inside its pattern block
pub const FOLD_SH: u32 = 7;""")
# 2. the generic index
n = rep(n, """        for (j, &c) in self.pats[p].iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
        i
    }""", """        for (j, &c) in self.pats[p].iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
        i ^ (i >> self.fsh())
    }""")
# 3. Net::v
n = rep(n, "            for x in syms(b) { let i = idx8(x); for p in 0..8 { v += unsafe { *w.add((p << 24) | i[p]) }; } }",
           "            let sh = self.fsh();\n            for x in syms(b) { let i = idx8(x); for p in 0..8 { v += unsafe { *w.add((p << 24) | (i[p] ^ (i[p] >> sh))) }; } }")
# 4. Net::v_batch_k
n = rep(n, "        let w = self.w.as_ptr();\n        if idx.len() < 64 * 16 { idx.resize(64 * 16, 0); }", "        let w = self.w.as_ptr(); let sh = self.fsh();\n        if idx.len() < 64 * 16 { idx.resize(64 * 16, 0); }")
n = rep(n, "for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let i = base + ((p << 24) | i8[p]);", "for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let i = base + ((p << 24) | (i8[p] ^ (i8[p] >> sh)));")
# 5. the two new methods
n = rep(n, "impl Net {\n    /// the values of several boards:", """impl Net {
    /// 63 for a network in file order (i >> 63 is 0 for a table index), FOLD_SH for a relabelled one
    #[inline(always)] pub fn fsh(&self) -> u32 { if self.id < 64 && FOLDED.load(std::sync::atomic::Ordering::Relaxed) >> self.id & 1 != 0 { FOLD_SH } else { 63 } }
    /// move every weight to its relabelled place (once). Blocks that hold only zeros (tables that were not loaded) are
    /// left untouched, so they stay unallocated. The pattern blocks are done in parallel, one block of scratch memory each.
    pub fn relabel(&mut self) {
        use rayon::prelude::*;
        assert!(self.fast8 && self.sh == 24 && self.id < 64 && self.fsh() == 63, "relabel: an 8x6 network in file order is needed");
        self.w.par_chunks_mut(1 << 24).for_each(|blk| { if blk.len() < (1 << 24) || blk.iter().all(|&x| x == 0.0) { return; }
            let tmp = blk.to_vec(); for i in 0..(1usize << 24) { blk[i ^ (i >> FOLD_SH)] = tmp[i]; } });
        FOLDED.fetch_or(1u64 << self.id, std::sync::atomic::Ordering::Relaxed);
    }
    /// the values of several boards:""")
# 6. luck: --fold after the load of the two networks
old = [x for x in l.splitlines() if x.startswith("    let net2: Option<Net> = opt(\"--luck2\")")]
assert len(old) == 1, "the --luck2 line of luck.rs"
l = rep(l, old[0], old[0] + """
    // --fold: the weights of both networks are relabelled in memory (runs/speed_apply_fold.py)
    let (net, net2) = if a.iter().any(|x| x == "--fold") { let (mut n, mut n2) = (net, net2); let t0 = std::time::Instant::now(); n.relabel(); if let Some(m) = n2.as_mut() { m.relabel(); }
        eprintln!("--fold: weights relabelled in {:.1} s", t0.elapsed().as_secs_f64()); (n, n2) } else { (net, net2) };""")
# 7. with --gpuflight (runs/speed_apply_gpuflight.py applied before or after): the GPU gets the file order
if "g2048::fastgpu::Flight::from_args(&net, &a[2])" in l:
    l = rep(l, "g2048::fastgpu::Flight::from_args(&net, &a[2])", "g2048::fastgpu::Flight::from_args_folded(&net, &a[2], net.fsh())")
open(pn, 'w').write(n); open(pl, 'w').write(l)
print("speed_apply_fold: applied to %s and %s" % (pn, pl))
