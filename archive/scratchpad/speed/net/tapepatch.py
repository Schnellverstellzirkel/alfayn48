import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (a[:90], s.count(a)); s = s.replace(a, b)
rep("fn tshrink() -> bool {", """/// G2048_TAPE=1 (architecture agent, 2026-11-24): one walk of the search tree instead of two. ensure records every node it expands
/// (its spawns, the moves the freeze keeps, their rewards, a reference to each child) and, once the card has answered, computes the
/// values of the expanded nodes from that record, depth 2 first, with the sums of fchance and fbest in the same order. The public calls
/// then find the values in T2. A leaf's reference is its index in the reply (kept in the NaN of its T1 slot while the request is on
/// the way) or its value; an expanded node's reference is its record (kept in its T2 slot until its value is there). Off with
/// G2048_MAXLAM, whose mix reads LASTMEAN between the calls.
fn tape() -> bool { static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_TAPE").map_or(false, |v| v == "1") && crate::search::maxlam() == 0.0) }
#[derive(Clone, Copy)] struct Sp { ok: u32, r: [u32; 4], c: [u64; 4] }
#[derive(Clone, Copy)] struct Tn { a: u64, depth: u32, slot: u32, kd: u32, start: u32, ne: u32 }
const RLIT: u64 = 0; const RREP: u64 = 1 << 62; const RNODE: u64 = 2 << 62; const RMASK: u64 = 3 << 62;
const QNAN: u32 = 0x7fc0_0000;
fn tshrink() -> bool {""")
# T2 moved flag
rep("struct T2 { e: Vec<E2>, gen: u32, len: usize }", "struct T2 { e: Vec<E2>, gen: u32, len: usize, moved: bool }")
rep("T2 { e: vec![Self::EMPTY; 1 << bits], gen: 1, len: 0 }", "T2 { e: vec![Self::EMPTY; 1 << bits], gen: 1, len: 0, moved: false }")
rep("let old = std::mem::replace(&mut self.e, vec![Self::EMPTY; n]); let g = self.gen; self.len = 0;\n", "let old = std::mem::replace(&mut self.e, vec![Self::EMPTY; n]); let g = self.gen; self.len = 0; self.moved = true;\n")
# Tb fields
rep("struct Tb { t1: T1, t2: T2, stack: Vec<(u64, u32, f32)>, pslot: Vec<u32>, epoch: u32, plast: usize,",
    "struct Tb { t1: T1, t2: T2, stack: Vec<(u64, u32, f32)>, pslot: Vec<u32>, epoch: u32, plast: usize, tape: Vec<Sp>, tn: Vec<Tn>, tst: Vec<(u64, u32, f32, u32)>, tv: Vec<f32>,")
rep("stack: Vec::with_capacity(256), pslot: Vec::new(), epoch: 0,", "stack: Vec::with_capacity(256), pslot: Vec::new(), tape: Vec::new(), tn: Vec::new(), tst: Vec::new(), tv: Vec::new(), epoch: 0,")
# the tape walk
rep("""        let pfm = tpf(); let ep = tb.epoch; let mut pending""", """        if tape() { return self.ensure_tape(tb, roots); }
        let pfm = tpf(); let ep = tb.epoch; let mut pending""")
rep("""    /// Search::fchance for depth >= 1 (the nodes must be held: `ensure` first)""", """    /// ensure with G2048_TAPE=1 (see tape()): the same walk, the same request, and the values of the expanded nodes computed here
    fn ensure_tape(&self, tb: &mut Tb, roots: &[(u64, u32, f32)]) {
        let fl = self.fl.unwrap();
        let pfm = tpf(); let ep = tb.epoch; let mut pending: Vec<u64> = Vec::with_capacity(2 * (tb.plast + tb.plast / 4 + 16)); tb.pslot.clear(); tb.t1.moved = false; tb.t2.moved = false;
        let (fz, fw) = (tb.fz, Self::fz_word(tb.fz));
        tb.tape.clear(); tb.tn.clear();
        { let t = self.t(); tb.tst.clear(); for &(a, d, p) in roots { tb.tst.push((a, d, p, u32::MAX)); }
          while let Some((a, depth, prob, rf)) = tb.tst.pop() {
              let depth = self.cut(depth, prob);
              let r: u64;
              if depth == 1 { let j = (pending.len() / 2) as u32; let (i, new) = tb.t1.put(a, f32::from_bits(QNAN | j));
                  if new { pending.push(a); pending.push(fw); tb.pslot.push(i as u32); r = RREP | j as u64; }
                  else { let v = unsafe { tb.t1.e.get_unchecked(i) }.v; r = if v.is_nan() { RREP | (v.to_bits() & 0x3f_ffff) as u64 } else { RLIT | v.to_bits() as u64 }; }
                  if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = r; } }
                  continue; }
              let kd = self.pkey(a, depth, prob); let id = tb.tn.len() as u32; let mut slot = u32::MAX;
              if kd != u32::MAX { let i = tb.t2.put(a, kd); let e = unsafe { tb.t2.e.get_unchecked_mut(i) };
                  if e.has != 0 { e.seen = ep; if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = RLIT | e.v.to_bits() as u64; } } continue; }
                  if e.seen == ep { if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = RNODE | e.v.to_bits() as u64; } } continue; }
                  e.seen = ep; e.v = f32::from_bits(id); slot = i as u32; }
              if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = RNODE | id as u64; } }
              let sp = t.spawned(a); let ne = count_empty(a);
              tb.tn.push(Tn { a, depth, slot, kd, start: tb.tape.len() as u32, ne });
              for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | tile << (4 * i); let (x4, r4) = t.mv4(&sp, i, tile);
                  let pq = prob * p as f32 / ne as f32; let ok = Self::fz_ok(fz, s, &x4, &r4);
                  if pfm & 1 != 0 { let dc = self.cut(depth - 1, pq); for q in 0..4 { if ok >> q & 1 != 0 { if dc == 1 { tb.t1.pf(x4[q]); } else { let kd = self.pkey(x4[q], dc, pq); if kd != u32::MAX { tb.t2.pf(x4[q], kd); } } } } }
                  let k = tb.tape.len() as u32; tb.tape.push(Sp { ok: ok as u32, r: r4, c: [0; 4] });
                  for q in 0..4 { if ok >> q & 1 != 0 { tb.tst.push((x4[q], depth - 1, pq, 4 * k + q as u32)); } } } } } }
        let vals: Vec<f32> = if pending.is_empty() { Vec::new() } else {
            tb.plast = pending.len() / 2;
            if tb.t1.moved { for (j, &a) in pending.iter().step_by(2).enumerate() { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } }
            let vals = fl.request(pending, &self.chan);
            if pfm & 2 != 0 { let (ps, e) = (&tb.pslot, tb.t1.e.as_mut_ptr());
                for (j, (&i, &v)) in ps.iter().zip(vals.iter()).enumerate() { if let Some(&n) = ps.get(j + 16) { pfl(unsafe { e.add(n as usize) }); } unsafe { (*e.add(i as usize)).v = v; } } }
            else { for (&i, &v) in tb.pslot.iter().zip(vals.iter()) { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } } }
            vals };
        // the values of the expanded nodes: a node of depth d reads only leaves and nodes of depth d - 1
        let (tn, tape, tv) = (&tb.tn, &tb.tape, &mut tb.tv); tv.clear(); tv.resize(tn.len(), 0.0);
        let maxd = tn.iter().map(|n| n.depth).max().unwrap_or(0);
        for d in 2..=maxd { for (id, n) in tn.iter().enumerate() { if n.depth != d { continue; }
            let v = if n.ne == 0 { self.s.net.v(n.a) } else { let mut sum = 0.0f64;
                for k in 0..2 * n.ne as usize { let sp = unsafe { tape.get_unchecked(n.start as usize + k) }; let p = if k & 1 == 0 { 0.9f64 } else { 0.1f64 };
                    let mut best: Option<f32> = None;
                    for q in 0..4 { if sp.ok >> q & 1 == 0 { continue; } let c = sp.c[q];
                        let cv = match c & RMASK { RLIT => f32::from_bits(c as u32), RREP => vals[(c & 0xffff_ffff) as usize], _ => tv[(c & 0xffff_ffff) as usize] };
                        let v = sp.r[q] as f32 + cv; if best.map_or(true, |bv| v > bv) { best = Some(v); } }
                    sum += p * best.map_or(0.0, |v| v) as f64; }
                (sum / n.ne as f64) as f32 };
            tv[id] = v;
            if n.slot != u32::MAX { let i = if tb.t2.moved { tb.t2.find(n.a, n.kd).unwrap() } else { n.slot as usize }; let e = unsafe { tb.t2.e.get_unchecked_mut(i) }; e.has = 1; e.v = v; } } }
    }
    /// Search::fchance for depth >= 1 (the nodes must be held: `ensure` first)""")
open(p, 'w').write(s); print('patched')
