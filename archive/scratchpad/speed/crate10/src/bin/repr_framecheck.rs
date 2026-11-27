//! repr_framecheck (data agent, 2026-11-21): FrameIndex (src/repr_frames.rs) against the walk of Tb::norm over all
//! frames, on the boards of a trace and their afterstates.
//!   repr_framecheck TRACE MAXBOARDS --tb SPEC:POL ...   (the --tb arguments of runs/player.sh; the policy files are not read)
use g2048::board::Tables;
use g2048::repr_frames::FrameIndex;
use g2048::tb::Tb;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let maxb: usize = a[2].parse().unwrap();
    let tbs: Vec<Tb> = a.iter().enumerate().filter(|(_, x)| *x == "--tb").map(|(i, _)| { let p: Vec<&str> = a[i + 1].split(':').collect(); Tb::load(p[0], p.get(2).filter(|x| !x.is_empty()).map_or(usize::MAX, |x| x.parse().unwrap())) }).collect();
    let r: Vec<&Tb> = tbs.iter().collect(); let ix = FrameIndex::new(tbs.iter());
    let raw = g2048::repr_trace::read_any(&a[1]); let t = Tables::new();
    let mut boards: Vec<u64> = Vec::new(); let mut k = 0usize;
    for &w in &raw { if w == 0 { k = 0; continue; } if k % 2 == 0 { boards.push(w); for d in 0..4 { let x = t.mv(w, d).0; if x != w { boards.push(x); } } } k += 1; if boards.len() >= maxb { break; } }
    println!("repr_framecheck: {} frames, {} thresholds, {} boards", tbs.len(), ix.n_g(), boards.len());
    // the same answer, and the same list of frames whose norm is Some
    let (mut some, mut diff) = (0u64, 0u64); let mut v = Vec::new();
    for &b in &boards { let lin: Vec<usize> = (0..r.len()).filter(|&k| r[k].norm(b).is_some()).collect(); ix.frames(b, &mut v);
        let fast: Vec<usize> = v.iter().map(|&k| k as usize).filter(|&k| r[k].norm(b).is_some()).collect();
        if lin != fast { diff += 1; } if !lin.is_empty() { some += 1; }
        let l1 = (0..r.len()).find_map(|k| r[k].norm(b).map(|x| (k, x))); if l1 != ix.first(&r, b) { diff += 1; } }
    println!("boards in some frame {some}, differences {diff}"); assert_eq!(diff, 0);
    let mut avg = 0usize; for &b in &boards { ix.frames(b, &mut v); avg += v.len(); }
    println!("frames listed per board {:.2} of {}", avg as f64 / boards.len() as f64, r.len());
    for round in 0..3 { let t0 = std::time::Instant::now(); let mut c = 0usize; for &b in &boards { if let Some(x) = (0..r.len()).find_map(|k| r[k].norm(b).map(|x| (k, x))) { c += x.0 + 1; } } let tl = t0.elapsed().as_secs_f64();
        let t1 = std::time::Instant::now(); let mut c2 = 0usize; for &b in &boards { if let Some(x) = ix.first(&r, b) { c2 += x.0 + 1; } } let tf = t1.elapsed().as_secs_f64(); assert_eq!(c, c2);
        println!("round {round}: walk of 55 Tb::norm {:.1} ns per board, FrameIndex {:.1} ns ({:.1} times)", 1e9 * tl / boards.len() as f64, 1e9 * tf / boards.len() as f64, tl / tf); }
}
