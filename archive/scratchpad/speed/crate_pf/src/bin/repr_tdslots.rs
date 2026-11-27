//! repr_tdslots NET ARCH LO HI T,T,.. FILE... (data agent, 2026-11-21): the data path of tdtrace on a trace mix, measured.
//! Per file: read time, the rebuild of afterstates for "b:" files (boards to move only), games, words, records (an
//! afterstate x with LO <= tile sum < HI whose table is in T, as tdtrace). Over all files: the distinct weight slots that
//! the records' afterstates update (8 symmetries x the tuples), per trained table. The network is the shared mapping.
use g2048::{board::Tables, net::{Net, W, tile_sum, syms}};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (path, arch) = (&a[1], &a[2]);
    let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let tr: Vec<usize> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    let pats = g2048::net::patterns(arch); let tl = pats.len() << (4 * pats[0].len());
    let net = Net::from_weights(W::load_tables(path, tl, &[]), arch); let t = Tables::new(); let np = net.pats.len(); let sh = net.sh;
    let nt = net.stages; let mut bits: Vec<Vec<u64>> = (0..nt).map(|k| if tr.contains(&k) { vec![0u64; (np << sh) / 64] } else { Vec::new() }).collect();
    let (mut tg, mut tw, mut trc, mut tread, mut tre) = (0u64, 0u64, 0u64, 0f64, 0f64);
    for f0 in &a[6..] {
        let (bonly, f) = match f0.strip_prefix("b:") { Some(x) => (true, x), None => (false, f0.as_str()) };
        let t0 = std::time::Instant::now();
        let w: Vec<u64> = g2048::repr_trace::read_any(f); let rd = t0.elapsed().as_secs_f64(); let t1 = std::time::Instant::now();
        let w: Vec<u64> = if !bonly { w } else {   // the rebuild of tdtrace, as it is
            let mut o = Vec::with_capacity(2 * w.len()); let mut s = 0usize;
            while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } let g = &w[s..e]; s = e + 1;
                for k in 0..g.len() { o.push(g[k]); if k + 1 == g.len() { break; }
                    let nx = (0..4).find_map(|d| { let (m, _) = t.mv(g[k], d); if m == g[k] { return None; }
                        let df = m ^ g[k + 1]; let mut cells = 0; let mut ok = true;
                        for i in 0..16 { if (df >> (4 * i)) & 15 != 0 { cells += 1; let (a0, a1) = ((m >> (4 * i)) & 15, (g[k + 1] >> (4 * i)) & 15); if a0 != 0 || (a1 != 1 && a1 != 2) { ok = false; } } }
                        if ok && cells == 1 { Some(m) } else { None } });
                    match nx { Some(m) => o.push(m), None => break } }
                o.push(0); }
            o };
        let re = t1.elapsed().as_secs_f64();
        let (mut games, mut recs) = (0u64, 0u64); let mut s = 0usize;
        while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } let g = &w[s..e]; s = e + 1; if g.is_empty() { continue; } games += 1;
            for k in (1..g.len()).step_by(2) { let x = g[k]; let ts = tile_sum(x); if ts < lo || ts >= hi { continue; } let tx = net.table_of(x); if !tr.contains(&tx) { continue; }
                if k + 2 < g.len() || (0..4).all(|d| t.mv(g[g.len() - 1], d).0 == g[g.len() - 1]) && k + 2 >= g.len() {
                    recs += 1; let bm = &mut bits[tx]; for y in syms(x) { for p in 0..np { let i = (p << sh) | net.index(y, p); bm[i / 64] |= 1 << (i % 64); } } } } }
        println!("{f0}: {} MB on disk, {} words, {games} games, {recs} records, read {rd:.2} s, rebuild {re:.2} s", std::fs::metadata(f).unwrap().len() / 1_000_000, w.len());
        tg += games; tw += w.len() as u64; trc += recs; tread += rd; tre += re;
    }
    let mut tot = 0u64; let (mut tpg, mut tpg2) = (0u64, 0u64); for &k in &tr { let c: u64 = bits[k].iter().map(|x| x.count_ones() as u64).sum(); tot += c; let pg = bits[k].chunks(16).filter(|ch| ch.iter().any(|&x| x != 0)).count(); let pg2 = bits[k].chunks(8192).filter(|ch| ch.iter().any(|&x| x != 0)).count(); tpg += pg as u64; tpg2 += pg2 as u64; println!("table {k:2}: {pg} of {} 4 KB pages touched, {pg2} of {} 2 MB pages", bits[k].len() / 16, bits[k].len() / 8192); println!("table {k:2}: {c:10} slots updated of {} ({:.1}%)", np << sh, 100.0 * c as f64 / (np << sh) as f64); }
    println!("all: {tg} games, {tw} words, {trc} records, read {tread:.1} s, rebuild {tre:.1} s | {tot} slots updated ({:.0} MB as f32), dense trained tables {:.0} MB | pages touched: {:.0} MB in 4 KB pages, {:.0} MB in 2 MB pages", tot as f64 * 4.0 / 1e6, (tr.len() * (np << sh)) as f64 * 4.0 / 1e6, tpg as f64 * 4096.0 / 1e6, tpg2 as f64 * 2097152.0 / 1e6);
}
