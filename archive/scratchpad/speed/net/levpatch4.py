import sys
p = sys.argv[1] + '/src/fastgpu.rs'
s = open(p).read()
def rep(old, new, a=None):
    global s
    st = s.index(a) if a else 0
    assert s.count(old, st) == 1, (s.count(old, st), old[:100])
    i = s.index(old, st); s = s[:i] + new + s[i + len(old):]
# constants and helpers
rep('pub static SERVE_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);', '''pub static SERVE_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// G2048_LEV bit 64 (architecture agent, 2026-11-24): the one walk sends the depth-2 nodes it would expand, flagged by D2F in
/// their freeze word (bits 16 to 31 of the word are free); the server answers each with its depth-2 value. A T2 entry of a node
/// sent in this call holds D2N | its reply index until the reply comes.
pub const D2F: u64 = 1 << 31;
const D2N: u32 = 0x8000_0000;
fn fz_unword(w: u64) -> (u64, u32) { if w == 0 { (0, 0) } else { ((0..16).fold(0u64, |m, i| m | (((w >> i) & 1) * 0xF) << (4 * i)), (w >> 32) as u32) } }
/// GS::fz_ok for the server
fn fz_ok_w(fz: (u64, u32), s: u64, x4: &[u64; 4], r4: &[u32; 4]) -> u8 {
    let (mut ok, mut legal) = (0u8, 0u8);
    for d in 0..4 { if x4[d] == s { continue; } legal |= 1 << d; if fz.0 == 0 || (x4[d] ^ s) & fz.0 == 0 || r4[d] >= fz.1 { ok |= 1 << d; } }
    if ok == 0 { legal } else { ok } }''')
# server, stage 1: expand on the host
rep('''            let anyfz = kind == 1 && fzv.iter().any(|&m| m != 0);''', '''            // G2048_LEV bit 64, stage 1 (on the host): a flagged node of depth 2 has its depth-1 children appended as nodes of
            // depth 1 (its own slot is served as a node of depth 1 and overwritten); its value is summed once the card answered
            let (mut all, mut fzv) = (all, fzv);
            let mut d2: Vec<(usize, Vec<(u32, [u32; 4], [u32; 4])>)> = Vec::new();
            if kind == 1 && fzv.iter().any(|&w| w & D2F != 0) { let tbl = tbl.get_or_insert_with(crate::board::Tables::new);
                for i in 0..all.len() { let w = fzv[i]; if w & D2F == 0 { continue; } let w0 = w & !D2F; fzv[i] = w0;
                    let a = all[i]; let fz = fz_unword(w0); let sp = tbl.spawned(a); let mut spw = Vec::new();
                    for c in 0..16 { if (a >> (4 * c)) & 0xF != 0 { continue; } for tile in [1u64, 2u64] { let sb = a | tile << (4 * c); let (x4, r4) = tbl.mv4(&sp, c, tile);
                        let ok = fz_ok_w(fz, sb, &x4, &r4); let mut ci = [0u32; 4];
                        for q in 0..4 { if ok >> q & 1 != 0 { all.push(x4[q]); fzv.push(w0); ci[q] = all.len() as u32; } }
                        spw.push((tile as u32, ci, r4)); } }
                    d2.push((i, spw)); } }
            let anyfz = kind == 1 && fzv.iter().any(|&m| m != 0);''')
rep('''            let mut off = 0;
            for r in mine {''', '''            for (i, spw) in &d2 { let ne = spw.len() / 2; let mut sum = 0.0f64;
                for &(tile, ci, r4) in spw { let p = if tile == 1 { 0.9f64 } else { 0.1f64 }; let mut best: Option<f32> = None;
                    for q in 0..4 { if ci[q] == 0 { continue; } let vv = r4[q] as f32 + v[ci[q] as usize - 1]; if best.map_or(true, |b| vv > b) { best = Some(vv); } }
                    sum += p * best.map_or(0.0, |x| x) as f64; }
                v[*i] = (sum / ne as f64) as f32; }
            let mut off = 0;
            for r in mine {''')
rep('''    while let Ok(first) = rx.recv() { if prof''', '''    let mut tbl: Option<crate::board::Tables> = None;
    while let Ok(first) = rx.recv() { if prof''')
# Tb
rep('lf: Vec<(u64, u64, u32)>, lft: u32, tape: Vec<Sp>,', 'lf: Vec<(u64, u64, u32)>, lft: u32, d2s: Vec<(u32, u32, u64)>, tape: Vec<Sp>,')
rep('lf: Vec::new(), lft: 0, fz: (0, 0) })', 'lf: Vec::new(), lft: 0, d2s: Vec::new(), fz: (0, 0) })')
# the walk
A = 'fn ensure_tape('
rep('let p0 = pending.len(); tb.pslot.clear(); tb.t1.moved = false; tb.t2.moved = false;',
    'let p0 = pending.len(); tb.pslot.clear(); tb.t1.moved = false; tb.t2.moved = false; tb.d2s.clear(); let d2on = lev() & 64 != 0 && !lazy;', A)
rep('''                  if e.seen == ep { if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = RNODE | e.v.to_bits() as u64; } } continue; }
                  e.seen = ep; e.v = f32::from_bits(id); slot = i as u32; }''', '''                  if e.seen == ep { let b = e.v.to_bits(); let rr = if d2on && b & D2N != 0 { RREP | (b & !D2N) as u64 } else { RNODE | b as u64 };
                      if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = rr; } } continue; }
                  e.seen = ep;
                  if d2on && depth == 2 { let j = ((pending.len() - p0) / 2) as u32; assert!(j < 1 << 22, "G2048_TAPE: more than 2^22 nodes asked"); e.v = f32::from_bits(D2N | j);
                      pending.push(a); pending.push(fw | D2F); tb.pslot.push(u32::MAX); tb.d2s.push((j, i as u32, a));
                      if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = RREP | j as u64; } } continue; }
                  e.v = f32::from_bits(id); slot = i as u32; }''', A)
rep('''            if tb.t1.moved { for (j, &a) in pending[p0..].iter().step_by(2).enumerate() { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } }''',
    '''            if tb.t1.moved { for (j, &a) in pending[p0..].iter().step_by(2).enumerate() { if tb.pslot[j] != u32::MAX { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } } }''', A)
rep('''                for (j, (&i, &v)) in ps.iter().zip(vals.iter()).enumerate() { if let Some(&n) = ps.get(j + 16) { pfl(unsafe { e.add(n as usize) }); } unsafe { (*e.add(i as usize)).v = v; } } }
            else { for (&i, &v) in tb.pslot.iter().zip(vals.iter()) { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } } }''',
'''                if tb.d2s.is_empty() { for (j, (&i, &v)) in ps.iter().zip(vals.iter()).enumerate() { if let Some(&n) = ps.get(j + 16) { pfl(unsafe { e.add(n as usize) }); } unsafe { (*e.add(i as usize)).v = v; } } }
                else { for (j, (&i, &v)) in ps.iter().zip(vals.iter()).enumerate() { if let Some(&n) = ps.get(j + 16) { if n != u32::MAX { pfl(unsafe { e.add(n as usize) }); } } if i != u32::MAX { unsafe { (*e.add(i as usize)).v = v; } } } } }
            else { for (&i, &v) in tb.pslot.iter().zip(vals.iter()) { if i != u32::MAX { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } } } }
            for &(j, i, a) in &tb.d2s { let i = if tb.t2.moved { tb.t2.find(a, 2).unwrap() } else { i as usize }; let e = unsafe { tb.t2.e.get_unchecked_mut(i) }; e.has = 1; e.v = vals[j as usize]; }''', A)
open(p, 'w').write(s); print('d2 stage 1 ok')
