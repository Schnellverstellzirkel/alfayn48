import sys
p = sys.argv[1]; s = open(p).read()
a = "        std::thread::spawn(move || f.run()); tmem_start();"
assert s.count(a) == 1
s = s.replace(a, "        std::thread::spawn(move || f.run()); tmem_start(); mallstat_start();")
a = "pub fn tmem_start() {"
assert s.count(a) == 1
s = s.replace(a, '''/// G2048_MALLSTAT=SECS (architecture agent, 2026-11-24, scratch): every SECS seconds one line on stderr with glibc's mallinfo2
/// (summed over all arenas): heap bytes held, bytes in use, free bytes inside the heap, mmapped bytes, plus RssAnon and the
/// T1/T2 bytes (TCAP). Measurement only.
#[repr(C)] struct MallInfo2 { arena: usize, ordblks: usize, smblks: usize, hblks: usize, hblkhd: usize, usmblks: usize, fsmblks: usize, uordblks: usize, fordblks: usize, keepcost: usize }
extern "C" { fn mallinfo2() -> MallInfo2; }
pub fn mallstat_start() { let Some(sec) = std::env::var("G2048_MALLSTAT").ok().and_then(|v| v.parse::<u64>().ok()) else { return };
    let t0 = std::time::Instant::now();
    std::thread::spawn(move || loop { std::thread::sleep(Duration::from_secs(sec));
        let m = unsafe { mallinfo2() }; let mb = |x: usize| x as f64 / 1048576.0;
        let anon = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("RssAnon:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())).unwrap_or(0.0) / 1024.0;
        eprintln!("mallstat {} s | heap {:.0} MB, in use {:.0}, free in heap {:.0} ({} free chunks), mmapped {:.0} ({} maps) | RssAnon {:.0} MB | T1/T2 {:.0} MB",
            t0.elapsed().as_secs(), mb(m.arena), mb(m.uordblks), mb(m.fordblks), m.ordblks, mb(m.hblkhd), m.hblks, anon, TCAP.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1048576.0); }); }
pub fn tmem_start() {''')
open(p, "w").write(s)
