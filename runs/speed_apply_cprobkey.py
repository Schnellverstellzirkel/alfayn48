# runs/speed_apply_cprobkey.py FILE: the pruned search (--cprob) as a pure function (speed agent, 2026-11-18, SPEED.md
# "Ready to merge" item 12). Apply to src/search.rs. It stops if a line it needs is not found.
#
# Before: the table of the fast path keeps a chance node under (board, depth). With --cprob the value of a node of
# depth 3 and more depends on the probability of the path that reached it (the cuts below it), so the stored value was
# the one of the first visit, and the same games gave other --out bytes with 1 thread than with 2.
# After: with cprob > 0 a node of depth 3 is kept under (board, 3, which of its two kinds of children are cut), a node
# of depth 4 to 7 under (board, depth, path probability), a node of depth 8 and more is not kept. A stored value is
# then a function of its key alone: the same for any order of visits, any number of threads, and on the GPU.
# Without --cprob (cprob = 0) the key is the depth as before: same values, same bytes (runs/speed_check_cprobkey.sh).
# With --cprob the values change a little against the old binary (which had no fixed values), so a gain measured
# with the old rule has to be measured again.
# Only the fast path (`fchance`) is changed; the path of G2048_FASTSEARCH=0 and the old GPU leaf path are as before.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "fn pkey" not in s, "already applied"
rep("""        let k = ((a ^ (depth as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> c.tsh) as usize;
        let e = unsafe { *c.tt.get_unchecked(k) };
        if e.0 == a && e.1 == depth { return e.2; }""", """        let kd = self.pkey(a, depth, prob);
        let k = ((a ^ (kd as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> c.tsh) as usize;
        let e = unsafe { *c.tt.get_unchecked(k) };
        if e.0 == a && e.1 == kd { return e.2; }""")
rep("""        unsafe { *c.tt.get_unchecked_mut(k) = (a, depth, v); }
        v
    }""", """        if kd != u32::MAX { unsafe { *c.tt.get_unchecked_mut(k) = (a, kd, v); } }
        v
    }
    /// The key of a chance node in the table of the fast path (runs/speed_apply_cprobkey.py). Without pruning: its depth.
    /// With pruning the value of a node of depth 3 and more depends on the path probability through the cuts below it.
    /// Depth 3: its children of depth 2 are cut or not (one bit for the tile 2, one for the tile 4), nothing else below
    /// depends on the probability. Depth 4 to 7: the probability itself (at most 1.0, so its two top bits are free for
    /// the depth). Depth 8 and more: u32::MAX, not stored. `depth` is the depth after the node's own cut.
    #[inline(always)] fn pkey(&self, a: u64, depth: u32, prob: f32) -> u32 {
        if depth < 3 || !(self.cprob > 0.0) { return depth; }
        if depth == 3 { let ne = count_empty(a) as f32;
            return 3 | ((prob * 0.9f64 as f32 / ne < self.cprob) as u32) << 8 | ((prob * 0.1f64 as f32 / ne < self.cprob) as u32) << 9; }
        if depth >= 8 || !(prob <= 1.0) { return u32::MAX; }
        prob.to_bits() | (depth - 4) << 30
    }""")
open(p, 'w').write(s)
print("speed_apply_cprobkey: the pruned search keyed by path probability in " + p)
