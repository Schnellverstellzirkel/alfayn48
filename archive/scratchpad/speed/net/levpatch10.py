import sys
p = sys.argv[1] + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
rep('pub static SERVE_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);', '''pub static SERVE_TSC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// G2048_D2AUTO=T (architecture agent, 2026-11-24, with G2048_LEV bit 64): the share of calls that send their depth-2 nodes is
/// steered so the server stays busy about T percent of the time. Every 100 ms the server reads its busy fraction b over the
/// window and moves the share p by G2048_D2GAIN (default 0.5) x (T/100 - b), within 0 to 1. A call picks depth 2 by a running
/// sum per thread (p in 1/65536), so p = 1 is every call. Both kinds of call give the same values, so the bytes do not depend on p.
pub static D2P: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(65536);
/// calls with depth 2 and all calls (for the log line)
pub static D2N_CALLS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
pub fn d2auto() -> Option<f64> { static V: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("G2048_D2AUTO").ok().and_then(|v| v.parse::<f64>().ok()).map(|t| t / 100.0)) }
fn d2gain() -> f64 { static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_D2GAIN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5)) }
fn d2_pick() -> bool {
    if d2auto().is_none() { return true; }
    thread_local!(static ACC: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    let p = D2P.load(std::sync::atomic::Ordering::Relaxed);
    let on = ACC.with(|a| { let x = a.get() + p; if x >= 65536 { a.set(x - 65536); true } else { a.set(x); false } });
    D2N_CALLS[0].fetch_add(on as u64, std::sync::atomic::Ordering::Relaxed); D2N_CALLS[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed); on }''')
rep('tb.d2s.clear(); let d2on = lev() & 64 != 0 && !lazy;', 'tb.d2s.clear(); let d2on = lev() & 64 != 0 && !lazy && d2_pick();')
rep('''    while let Ok(first) = rx.recv() { if prof { tp = Instant::now(); } let tserve = Some(Instant::now());''',
    '''    let d2t = d2auto(); let mut d2win = (Instant::now(), 0u64); let mut d2p = 1.0f64;
    while let Ok(first) = rx.recv() { if prof { tp = Instant::now(); } let tserve = Some(Instant::now());''')
rep('''        match tserve { Some(t) => { SERVE_NS.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); }
            None => { SERVE_TSC.fetch_add(tsc().saturating_sub(tsc_s), std::sync::atomic::Ordering::Relaxed); } }''',
    '''        match tserve { Some(t) => { SERVE_NS.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); }
            None => { SERVE_TSC.fetch_add(tsc().saturating_sub(tsc_s), std::sync::atomic::Ordering::Relaxed); } }
        if let (Some(tgt), Some(t)) = (d2t, tserve) { d2win.1 += t.elapsed().as_nanos() as u64; let el = d2win.0.elapsed().as_nanos() as u64;
            if el >= 100_000_000 { let busy = d2win.1 as f64 / el as f64; d2p = (d2p + d2gain() * (tgt - busy)).clamp(0.0, 1.0);
                D2P.store((d2p * 65536.0).round() as u32, std::sync::atomic::Ordering::Relaxed); d2win = (Instant::now(), 0); } }''')
rep('''            + &(if LFN[0].load(std::sync::atomic::Ordering::Relaxed) > 0 {''', '''            + &(if D2N_CALLS[1].load(std::sync::atomic::Ordering::Relaxed) > 0 { format!(" | depth-2 calls (G2048_D2AUTO): {:.1}% of {}", 100.0 * D2N_CALLS[0].load(std::sync::atomic::Ordering::Relaxed) as f64 / D2N_CALLS[1].load(std::sync::atomic::Ordering::Relaxed) as f64, D2N_CALLS[1].load(std::sync::atomic::Ordering::Relaxed)) } else { String::new() })
            + &(if LFN[0].load(std::sync::atomic::Ordering::Relaxed) > 0 {''')
open(p, 'w').write(s); print('d2auto ok')
