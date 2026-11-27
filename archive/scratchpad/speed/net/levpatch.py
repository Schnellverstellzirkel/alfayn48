import sys
p = sys.argv[1] + '/src/fastgpu.rs'
s = open(p).read()
def rep(old, new, cnt=1):
    global s
    n = s.count(old)
    assert n == cnt, (n, old[:120])
    s = s.replace(old, new)
def rep_tape(old, new):
    global s
    a = s.index('fn ensure_tape('); i = s.index(old, a); assert s.count(old, a) == 1
    s = s[:i] + new + s[i + len(old):]
L = s.split('\n')
# E1: lever bits after tpf()
i = [k for k, l in enumerate(L) if l.startswith('fn tpf() -> u32 {')]; assert len(i) == 1
L.insert(i[0] + 1, '''/// G2048_LEV (architecture agent, 2026-11-24): bytes-equal speed levers under test, as bits. 1 = the coroutine switch in own
/// assembly, without glibc's rt_sigprocmask per switch; 2 = the .zo offsets of the block tables through a file mapping, and 32 = the
/// .zk frames too (repr_zread; a failed mapping falls back to pread); 4 = a filter of the depth-1 leaves already popped in this call
/// of the one walk, checked when the children are pushed (G2048_LEVF = log2 of its slots, default 10); 8 = the server's request
/// split in one pass and its busy time from the TSC; 16 = the games of a worker write their requests into one buffer per worker.
pub fn lev() -> u32 { static V: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_LEV").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) }
fn levf() -> u32 { static V: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_LEVF").ok().and_then(|v| v.parse().ok()).unwrap_or(10u32).clamp(4, 20)) }
pub static SERVE_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
thread_local! { static WBUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) }; }''')
s = '\n'.join(L)
# E2: server timing
rep('while let Ok(first) = rx.recv() { if prof { tp = Instant::now(); } let tserve = Instant::now();',
    'while let Ok(first) = rx.recv() { if prof { tp = Instant::now(); } let tserve = if lev() & 8 != 0 { None } else { Some(Instant::now()) }; let tsc_s = tsc();')
rep('''        }
        SERVE_NS.fetch_add(tserve.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    }''', '''        }
        match tserve { Some(t) => { SERVE_NS.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); }
            None => { SERVE_TSC.fetch_add(tsc().saturating_sub(tsc_s), std::sync::atomic::Ordering::Relaxed); } }
    }''')
# E3: one-pass split
L = s.split('\n')
ia = [k for k, l in enumerate(L) if l.strip().startswith('let all: Vec<u64> = mine.iter().flat_map(')]; assert len(ia) == 1; ia = ia[0]
assert L[ia + 1].strip().startswith('let fzv: Vec<u64> = mine.iter().flat_map(')
ea = L[ia].strip()[len('let all: Vec<u64> = '):-1]; ef = L[ia + 1].strip()[len('let fzv: Vec<u64> = '):-1]
ind = L[ia][:len(L[ia]) - len(L[ia].lstrip())]
L[ia:ia + 2] = [ind + 'let (all, fzv): (Vec<u64>, Vec<u64>) = if lev() & 8 != 0 { let tot: usize = mine.iter().map(|r| if r.0 == 2 { r.1.len() / 2 } else { r.1.len() }).sum();',
    ind + '    let (mut all, mut fzv) = (Vec::with_capacity(tot), Vec::with_capacity(tot));',
    ind + '    for r in &mine { if r.0 == 2 { for c in r.1.chunks_exact(2) { all.push(c[0]); fzv.push(c[1]); } } else { all.extend_from_slice(&r.1); fzv.resize(fzv.len() + r.1.len(), 0); } } (all, fzv) }',
    ind + 'else { (' + ea + ', ' + ef + ') };']
s = '\n'.join(L)
# E4: report
rep('SERVE_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e9, tcap_report())',
    'SERVE_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e9 + SERVE_TSC.load(std::sync::atomic::Ordering::Relaxed) as f64 * self.t0.elapsed().as_secs_f64() / tsc().saturating_sub(self.tsc0).max(1) as f64, tcap_report())')
# E5: Co fields
rep('struct Co { ctx: Box<Ctx>, stack: *mut u8, job: Option<Box<dyn FnOnce()>>, done: bool, pending: Option<Vec<u64>>, reply: Option<Vec<f32>> }',
    'struct Co { ctx: Box<Ctx>, stack: *mut u8, job: Option<Box<dyn FnOnce()>>, done: bool, pending: Option<Vec<u64>>, reply: Option<Vec<f32>>, sp: *mut u8, ws: usize, wn: usize }')
rep('let mut co = Box::new(Co { ctx: Box::new(Ctx([0; CTX_BYTES])), stack, job: Some(job), done: false, pending: None, reply: None });',
    'let mut co = Box::new(Co { ctx: Box::new(Ctx([0; CTX_BYTES])), stack, job: Some(job), done: false, pending: None, reply: None, sp: std::ptr::null_mut(), ws: 0, wn: 0 });')
# E6: the switch
rep('const CTX_BYTES: usize = 4096;', '''// G2048_LEV bit 1: the switch saves the callee-saved registers, MXCSR and the x87 control word on the stack it leaves, stores
// that stack pointer at *from and resumes the stack `to`; a new game's stack starts at g2048_co_tramp, which runs co_entry_fast
std::arch::global_asm!(
    ".globl g2048_co_switch", ".type g2048_co_switch,@function", "g2048_co_switch:",
    "push rbp", "push rbx", "push r12", "push r13", "push r14", "push r15", "sub rsp, 8", "stmxcsr [rsp]", "fnstcw [rsp+4]",
    "mov [rdi], rsp", "mov rsp, rsi",
    "ldmxcsr [rsp]", "fldcw [rsp+4]", "add rsp, 8", "pop r15", "pop r14", "pop r13", "pop r12", "pop rbx", "pop rbp", "ret",
    ".globl g2048_co_tramp", ".type g2048_co_tramp,@function", "g2048_co_tramp:", "call {entry}", "ud2",
    entry = sym co_entry_fast);
extern "C" { fn g2048_co_switch(from: *mut *mut u8, to: *mut u8); fn g2048_co_tramp(); }
extern "C" fn co_entry_fast() {
    let co = CUR.with(|c| c.get());
    let job = unsafe { (*co).job.take().unwrap() };
    job();
    unsafe { (*co).done = true; let s = *(SCHED.with(|s| s.get()) as *mut *mut u8); g2048_co_switch(&mut (*co).sp, s); }
    std::process::abort();
}
/// the stack of a new game for g2048_co_switch: the frame it pops (control words, six registers) and then the address of the trampoline
unsafe fn co_frame(stack: *mut u8) -> *mut u8 { unsafe {
    let top = stack.add(CO_STACK); let a = top.sub(24); (a as *mut u64).write(g2048_co_tramp as usize as u64);
    let sp0 = a.sub(56); for i in 1..7 { (sp0 as *mut u64).add(i).write(0); }
    std::arch::asm!("stmxcsr [{0}]", "fnstcw [{0}+4]", in(reg) sp0); sp0 } }
#[inline(always)] unsafe fn co_yield(co: *mut Co) { unsafe { if lev() & 1 != 0 { g2048_co_switch(&mut (*co).sp, *(SCHED.with(|s| s.get()) as *mut *mut u8)); } else { swapcontext((*co).ctx.0.as_mut_ptr(), SCHED.with(|s| s.get())); } } }
/// G2048_LEV bit 16: a game whose `n` nodes (pairs) are in the worker's buffer from pair index ws asks for their values
fn co_request_w(ws: usize, n: usize) -> Vec<f32> {
    let co = CUR.with(|c| c.get());
    let fz = crate::search::FREEZE.with(|f| f.get());
    unsafe { (*co).ws = ws; (*co).wn = n; (*co).pending = Some(Vec::new()); co_yield(co); crate::search::FREEZE.with(|f| f.set(fz)); (*co).reply.take().expect("a game was resumed without its values") }
}
const CTX_BYTES: usize = 4096;''')
rep('unsafe { (*co).pending = Some(nodes); swapcontext((*co).ctx.0.as_mut_ptr(), SCHED.with(|s| s.get())); crate::search::FREEZE',
    'unsafe { (*co).pending = Some(nodes); co_yield(co); crate::search::FREEZE')
# E7: par_games
rep('''                unsafe { let c = co.ctx.0.as_mut_ptr(); getcontext(c);''', '''                if lev() & 1 != 0 { co.sp = unsafe { co_frame(stack) }; } else {
                unsafe { let c = co.ctx.0.as_mut_ptr(); getcontext(c);''')
rep('''                    makecontext(c, co_entry, 0); }
                cos.push(co); }''', '''                    makecontext(c, co_entry, 0); } }
                cos.push(co); }''')
rep('unsafe { swapcontext(sched.0.as_mut_ptr(), co.ctx.0.as_ptr()); }',
    'unsafe { if lev() & 1 != 0 { g2048_co_switch(sched.0.as_mut_ptr() as *mut *mut u8, co.sp); } else { swapcontext(sched.0.as_mut_ptr(), co.ctx.0.as_ptr()); } }')
rep('''                let mut lens: Vec<usize> = Vec::with_capacity(cos.len());
                for co in cos.iter_mut() { let p = co.pending.take().expect("a game that neither ended nor asked"); lens.push(p.len() / 2);
                    if auto.is_some() && !p.is_empty() { asked += 1; if let Some((sm, _)) = auto { if tsum(p[0]) >= sm { late += 1; } } }
                    all.extend_from_slice(&p); co.pending = Some(Vec::new()); }''',
'''                // (start pair, pairs) of each game in `all`; G2048_LEV bit 16: the games wrote theirs into the worker's buffer WBUF
                let mut lens: Vec<(usize, usize)> = Vec::with_capacity(cos.len());
                let wb = WBUF.with(|w| { let mut w = w.borrow_mut(); let c = w.len() + w.len() / 4 + 1024; std::mem::replace(&mut *w, if lev() & 16 != 0 { Vec::with_capacity(c) } else { Vec::new() }) });
                let base = all.len() / 2; if all.is_empty() { all = wb; } else { all.extend_from_slice(&wb); }
                for co in cos.iter_mut() { let p = co.pending.take().expect("a game that neither ended nor asked");
                    let (st, n) = if !p.is_empty() { let st = all.len() / 2; all.extend_from_slice(&p); (st, p.len() / 2) } else if co.wn > 0 { let x = (base + co.ws, co.wn); co.wn = 0; x } else { (all.len() / 2, 0) };
                    lens.push((st, n));
                    if auto.is_some() && n > 0 { asked += 1; if let Some((sm, _)) = auto { if tsum(all[2 * st]) >= sm { late += 1; } } }
                    co.pending = Some(Vec::new()); }''')
rep('''for (co, &n) in grp[*mg].iter_mut().zip(lens) { co.reply = Some(v[off..off + n].to_vec()); off += n; }''',
    '''for (co, &(st, n)) in grp[*mg].iter_mut().zip(lens) { co.reply = Some(v[st..st + n].to_vec()); }''')
rep('let mut wait: Vec<Option<(Receiver<Vec<f32>>, Vec<(usize, Vec<usize>)>)>>', 'let mut wait: Vec<Option<(Receiver<Vec<f32>>, Vec<(usize, Vec<(usize, usize)>)>)>>')
rep('let mut all: Vec<u64> = Vec::new(); let mut mem: Vec<(usize, Vec<usize>)> = Vec::new();', 'let mut all: Vec<u64> = Vec::new(); let mut mem: Vec<(usize, Vec<(usize, usize)>)> = Vec::new();')
# E8: Tb fields
rep('epoch: u32, plast: usize, tape: Vec<Sp>,', 'epoch: u32, plast: usize, lf: Vec<(u64, u64, u32)>, lft: u32, tape: Vec<Sp>,')
rep('tv: Vec::new(), epoch: 0, plast: 0, fz: (0, 0) })', 'tv: Vec::new(), epoch: 0, plast: 0, lf: Vec::new(), lft: 0, fz: (0, 0) })')
# E9: ensure_tape
rep('''        let pfm = tpf(); let ep = tb.epoch; let mut pending: Vec<u64> = Vec::with_capacity(2 * (tb.plast + tb.plast / 4 + 16)); tb.pslot.clear(); tb.t1.moved = false; tb.t2.moved = false;
        let (fz, fw) = (tb.fz, Self::fz_word(tb.fz));
        tb.tape.clear(); tb.tn.clear(); let lazy = tapem() == 2; let base = if lazy { tb.t1.rv.len() as u32 } else { 0 };''',
'''        let lazy = tapem() == 2; let wmode = !lazy && lev() & 16 != 0 && CUR.with(|c| !c.get().is_null());
        let pfm = tpf(); let ep = tb.epoch; let mut pending: Vec<u64> = if wmode { WBUF.with(|w| std::mem::take(&mut *w.borrow_mut())) } else { Vec::with_capacity(2 * (tb.plast + tb.plast / 4 + 16)) };
        let p0 = pending.len(); tb.pslot.clear(); tb.t1.moved = false; tb.t2.moved = false;
        let (fz, fw) = (tb.fz, Self::fz_word(tb.fz));
        tb.tape.clear(); tb.tn.clear(); let base = if lazy { tb.t1.rv.len() as u32 } else { 0 };
        let lfon = lev() & 4 != 0; let lfb = levf(); let lfh = |x: u64| (x.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - lfb)) as usize;
        if lfon { if tb.lf.len() != 1 << lfb { tb.lf = vec![(0, 0, 0); 1 << lfb]; tb.lft = 0; } tb.lft = tb.lft.wrapping_add(1); if tb.lft == 0 { for x in tb.lf.iter_mut() { x.2 = 0; } tb.lft = 1; } }
        let lft = tb.lft;''')
rep('if depth == 1 { let j = (pending.len() / 2) as u32;', 'if depth == 1 { let j = ((pending.len() - p0) / 2) as u32;')
rep('''                  if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = r; } }
                  continue; }''', '''                  if rf != u32::MAX { let k = rf as usize; unsafe { tb.tape.get_unchecked_mut(k >> 2).c[k & 3] = r; } }
                  if lfon { unsafe { *tb.lf.get_unchecked_mut(lfh(a)) = (a, r, lft); } }
                  continue; }''')
rep_tape('''                  if pfm & 1 != 0 { let dc = self.cut(depth - 1, pq); for q in 0..4 { if ok >> q & 1 != 0 {''',
'''                  let dc = self.cut(depth - 1, pq); let (mut push, mut cc) = (ok, [0u64; 4]);
                  if lfon && dc == 1 { for q in 0..4 { if ok >> q & 1 != 0 { let e = unsafe { tb.lf.get_unchecked(lfh(x4[q])) }; if e.2 == lft && e.0 == x4[q] { cc[q] = e.1; push &= !(1 << q); } } } }
                  if pfm & 1 != 0 { for q in 0..4 { if push >> q & 1 != 0 {''')
rep('''                  let k = tb.tape.len() as u32; tb.tape.push(Sp { ok: ok as u32, r: r4, c: [0; 4] });
                  for q in 0..4 { if ok >> q & 1 != 0 { tb.tst.push(''', '''                  let k = tb.tape.len() as u32; tb.tape.push(Sp { ok: ok as u32, r: r4, c: cc });
                  for q in 0..4 { if push >> q & 1 != 0 { tb.tst.push(''')
rep('''        let vals: Vec<f32> = if pending.is_empty() { Vec::new() } else {
            tb.plast = pending.len() / 2;''', '''        let np = (pending.len() - p0) / 2;
        let vals: Vec<f32> = if np == 0 { if wmode { WBUF.with(|w| *w.borrow_mut() = pending); } Vec::new() } else {
            tb.plast = np;''')
rep('''            if tb.t1.moved { for (j, &a) in pending.iter().step_by(2).enumerate() { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } }
            let vals = fl.request(pending, &self.chan);''', '''            if tb.t1.moved { for (j, &a) in pending[p0..].iter().step_by(2).enumerate() { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } }
            let vals = if wmode { WBUF.with(|w| *w.borrow_mut() = pending); co_request_w(p0 / 2, np) } else { fl.request(pending, &self.chan) };''')
open(p, 'w').write(s)
print('fastgpu ok')
