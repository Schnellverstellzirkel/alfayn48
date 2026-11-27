//! repr_openmem DIR...: what opening every block-form layer costs (data agent, 2026-11-21): wall time, files, and the
//! process memory before and after (VmRSS, and the kernel's Slab from /proc/meminfo as a rough second number).
fn kb(file: &str, key: &str) -> u64 { std::fs::read_to_string(file).unwrap().lines().find(|l| l.starts_with(key)).map_or(0, |l| l.split_whitespace().nth(1).unwrap().parse().unwrap()) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut hs: Vec<(String, usize)> = Vec::new();
    for d in &a[1..] { for f in std::fs::read_dir(d).unwrap() { let f = f.unwrap().path(); if !f.is_dir() { continue; }
        for g in std::fs::read_dir(&f).unwrap() { let n = g.unwrap().file_name().into_string().unwrap();
            if let Some(h) = n.strip_prefix('L').and_then(|x| x.strip_suffix(".zk")) { hs.push((f.to_str().unwrap().to_string(), h.parse().unwrap())); } } } }
    let (r0, s0) = (kb("/proc/self/status", "VmRSS:"), kb("/proc/meminfo", "Slab:")); let t = std::time::Instant::now();
    let v: Vec<g2048::repr_zread::BlockZ> = hs.iter().map(|(d, h)| g2048::repr_zread::BlockZ::open(d, *h).unwrap()).collect();
    let el = t.elapsed().as_secs_f64(); let (r1, s1) = (kb("/proc/self/status", "VmRSS:"), kb("/proc/meminfo", "Slab:"));
    let nd = v.iter().filter(|b| b.has_dict()).count();
    println!("{} layers ({} with a dictionary), {} files, open {:.2} s, VmRSS +{:.1} MB ({:.1} KB per dictionary), Slab +{:.1} MB", v.len(), nd, 2 * v.len(), el, (r1 - r0) as f64 / 1024.0, (r1 - r0) as f64 / nd.max(1) as f64, (s1 as f64 - s0 as f64) / 1024.0);
}
