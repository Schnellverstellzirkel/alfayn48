import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (a[:80], s.count(a)); s = s.replace(a, b)
# helpers
rep("fn tshrink() -> bool {", """/// G2048_TPF (architecture agent, 2026-11-24): software prefetch of the game tables, bit mask. 1: the T1/T2 slots of the children
/// when ensure expands a node; 2: the T1 slots 16 ahead when the card's values are written back; 4: the slots of the children of a
/// chance node in fchance before its loop reads them. A prefetch changes no value, so the bytes are those of 0.
fn tpf() -> u32 { static V: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_TPF").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) }
#[inline(always)] fn pfl<T>(p: *const T) { unsafe { core::arch::x86_64::_mm_prefetch(p as *const i8, core::arch::x86_64::_MM_HINT_T0); } }
fn tshrink() -> bool {""")
rep("""    #[inline(always)] fn slot(&self, k: u64) -> usize { (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }""",
"""    #[inline(always)] fn slot(&self, k: u64) -> usize { (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }
    #[inline(always)] fn pf(&self, k: u64) { pfl(unsafe { self.e.as_ptr().add(self.slot(k)) }); }""")
rep("""    #[inline(always)] fn slot(&self, k: u64, kd: u32) -> usize { ((k ^ (kd as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }""",
"""    #[inline(always)] fn slot(&self, k: u64, kd: u32) -> usize { ((k ^ (kd as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }
    #[inline(always)] fn pf(&self, k: u64, kd: u32) { pfl(unsafe { self.e.as_ptr().add(self.slot(k, kd)) }); }""")
# ensure: children
rep("""                  for q in 0..4 { if ok >> q & 1 != 0 { tb.stack.push((x4[q], depth - 1, pq)); } } } } } }""",
"""                  if pfm & 1 != 0 { let dc = self.cut(depth - 1, pq); for q in 0..4 { if ok >> q & 1 != 0 { if dc == 1 { tb.t1.pf(x4[q]); } else { let kd = self.pkey(x4[q], dc, pq); if kd != u32::MAX { tb.t2.pf(x4[q], kd); } } } } }
                  for q in 0..4 { if ok >> q & 1 != 0 { tb.stack.push((x4[q], depth - 1, pq)); } } } } } }""")
rep("""        let ep = tb.epoch; let mut pending""", """        let pfm = tpf(); let ep = tb.epoch; let mut pending""")
rep("""        for (&i, v) in tb.pslot.iter().zip(vals) { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } }""",
"""        if pfm & 2 != 0 { let (ps, e) = (&tb.pslot, tb.t1.e.as_mut_ptr());
            for (j, (&i, v)) in ps.iter().zip(vals).enumerate() { if let Some(&n) = ps.get(j + 16) { pfl(unsafe { e.add(n as usize) }); } unsafe { (*e.add(i as usize)).v = v; } } }
        else { for (&i, v) in tb.pslot.iter().zip(vals) { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } } }""")
# fchance pre-pass
rep("""        let ne = count_empty(a);
        let v = if ne == 0 { self.s.net.v(a) } else { let mut sum = 0.0f64;""",
"""        let ne = count_empty(a);
        if ne > 0 && tpf() & 4 != 0 { let t = self.t(); let sp = t.spawned(a);
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let pq = prob * p as f32 / ne as f32; let dc = self.cut(depth - 1, pq); let (x4, _) = t.mv4(&sp, i, tile);
                for q in 0..4 { if dc == 1 { tb.t1.pf(x4[q]); } else { let kd = self.pkey(x4[q], dc, pq); if kd != u32::MAX { tb.t2.pf(x4[q], kd); } } } } } }
        let v = if ne == 0 { self.s.net.v(a) } else { let mut sum = 0.0f64;""")
open(p, 'w').write(s); print('patched')
