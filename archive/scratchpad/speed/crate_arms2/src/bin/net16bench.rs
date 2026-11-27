//! Converter, tests and speed measurements of the 16-bit and 8-bit network (src/net16.rs).
//!   net16bench convert SRC DST BITS PCT [TABLES|all] [LOW] [LAW]   f32 file -> G2048N16 file
//!   net16bench dist F32 [MAXBOARDS]                            |w - 5000| of the entries and of the entries that real boards read
//!   net16bench speed f32|16|8 FILE a|b single|batch REPS [N]   time REPS passes over N afterstates (a: consecutive
//!                                                              afterstates of the games, b: leaves of move, spawn, move)
//!   net16bench decode N16 F32OUT BITS                          G2048N16 file -> f32 file of the decoded weights, with a check
//!   net16bench test F32 N16 BITS [MAXBOARDS]                   compare the values and the picks on afterstates of the trace
#[path = "../net16.rs"] #[allow(dead_code)] mod net16;
#[allow(unused_imports)] use g2048::board::*;
#[allow(unused_imports)] use g2048::net::*;

fn parse_low(s: &str) -> [u8; 8] { let v: Vec<u8> = s.bytes().map(|c| c - b'0').collect(); assert_eq!(v.len(), 8, "one digit per tuple"); assert!(v.iter().all(|&d| d < 6)); v.try_into().unwrap() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("convert") => {
            let (src, dst, bits, pct) = (&a[2], &a[3], a[4].parse::<u32>().unwrap(), a[5].parse::<f64>().unwrap());
            let tables: Vec<usize> = match a.get(6).map(|s| s.as_str()) { None | Some("all") => vec![], Some(s) => s.split(',').map(|x| x.parse().unwrap()).collect() };
            let low = a.get(7).map_or([0u8; 8], |s| parse_low(s)); let law: u32 = a.get(8).map_or(0, |s| s.parse().unwrap());
            let t0 = std::time::Instant::now();
            let st = if bits == 16 { net16::convert::<i16>(src, dst, pct, &tables, low, law) } else { net16::convert::<u8>(src, dst, pct, &tables, low, law) };
            println!("table  trained     min        max        window     step      exceptions  share%   rms_err");
            for s in &st { println!("{:5} {:9} {:10.1} {:10.1} {:10.1} {:9.4} {:10} {:8.4} {:8.4}", s.table, s.trained, s.min, s.max, s.window, s.step, s.exc, 100.0 * s.exc as f64 / net16::TL as f64, s.rms); }
            let ne: u64 = st.iter().map(|s| s.exc).sum();
            println!("exceptions {} ({:.4}% of {} entries), file {} bytes, {:.1} s", ne, 100.0 * ne as f64 / (st.len() * net16::TL) as f64, st.len() * net16::TL, std::fs::metadata(dst).unwrap().len(), t0.elapsed().as_secs_f64());
        }
        Some("test") => { if a[4] == "16" { test::<i16>(&a[2], &a[3], &a) } else { test::<u8>(&a[2], &a[3], &a) } }
        Some("dist") => dist(&a[2], a.get(3).map_or(usize::MAX, |s| s.parse().unwrap())),
        Some("speed") => speed(&a),
        Some("decode") => {
            // write the f32 file, then read back 4,096 random entries per stage table and compare them with NetQ::entry
            use std::os::unix::fs::FileExt;
            let (src, dst, bits) = (&a[2], &a[3], a[4].parse::<u32>().unwrap());
            let t0 = std::time::Instant::now();
            let stages = if bits == 16 { net16::decode::<i16>(src, dst) } else { net16::decode::<u8>(src, dst) };
            let len = std::fs::metadata(dst).unwrap().len();
            println!("decode: {stages} stage tables, {len} bytes, {:.1} s", t0.elapsed().as_secs_f64());
            assert_eq!(len as usize, 4 * stages * net16::TL);
            let f = std::fs::File::open(dst).unwrap(); let (mut r, mut n, mut bad, mut nz) = (Rng(0x51), 0u64, 0u64, 0u64);
            for t in 0..stages {
                let ent: Box<dyn Fn(usize) -> f32> = if bits == 16 { let q = net16::Net16::load_tables(src, Some(&[t])); Box::new(move |i| q.entry(t, i)) } else { let q = net16::Net8::load_tables(src, Some(&[t])); Box::new(move |i| q.entry(t, i)) };
                for _ in 0..4096 {
                    let i = (r.next() % net16::TL as u64) as usize; let mut b = [0u8; 4];
                    f.read_exact_at(&mut b, (4 * (t * net16::TL + i)) as u64).unwrap();
                    let (w, e) = (f32::from_le_bytes(b), ent(i)); n += 1; bad += (w.to_bits() != e.to_bits()) as u64; nz += (w != 5000.0) as u64;
                }
            }
            println!("check: {n} random entries read back from the f32 file, {bad} differ from NetQ::entry, {nz} of them are not 5000.0");
        }
        _ => eprintln!("usage: net16bench convert|test|dist|speed ..."),
    }
}

const TRACE: &str = "/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_16384.bin";
/// the boards of the trace with a 16384 or more and a tile sum of G2048_LOADFROM or more, in the order of the games
fn trace_boards(max: usize) -> Vec<u64> {
    let ms: u64 = std::env::var("G2048_LOADFROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let raw = std::fs::read(TRACE).expect("trace");
    let mut v = Vec::new();
    for c in raw.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); if b != 0 && max_exp(b) >= 14 && tile_sum(b) >= ms { v.push(b); if v.len() >= max { break; } } }
    v
}

fn test<C: net16::Code>(f32path: &str, qpath: &str, a: &[String]) {
    let max = a.get(5).map_or(usize::MAX, |s| s.parse().unwrap());
    let boards = trace_boards(max); let tb = Tables::new();
    let net = Net::load(f32path, "8x6"); let nq = net16::NetQ::<C>::load(qpath);
    println!("boards {}  stages {}  loaded {:?}  exceptions loaded {}  hash slots {}", boards.len(), nq.hd.stages, nq.loaded, nq.exk.len(), nq.hash.len());
    // entries read back: exceptions exactly, the others within half a step
    let (mut r, mut ne, mut worst, mut bad) = (Rng(7), 0u64, 0f32, 0u64);
    for &t in &nq.loaded {
        for _ in 0..2_000_000 { let i = (r.next() % net16::TL as u64) as usize; let (w, e) = (net.w[t * net16::TL + i], nq.entry(t, i)); let d = (w - e).abs() / nq.step[t]; if d > worst { worst = d; } bad += ((w - e).abs() > 0.5 * nq.step[t] + 0.01) as u64; }
        for j in 0..nq.exk.len() { let k = nq.exk[j] as usize; if k / net16::TL == t { ne += 1; assert_eq!(nq.entry(t, k % net16::TL).to_bits(), net.w[k].to_bits(), "exception {k}"); assert_eq!(nq.exception(k as u32), Some(net.w[k])); } }
    }
    println!("entries: {} exceptions read back bit for bit; 2,000,000 random entries per table: worst error {:.4} step, {} beyond half a step + 0.01", ne, worst, bad);
    let (mut n, mut se, mut mxd, mut tmis, mut hit, mut reads, mut pick, mut nb, mut bmis) = (0u64, 0f64, 0f32, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut tabs = vec![0u64; nq.hd.stages]; let mut sv2 = 0f64; let mut gap_changed = 0f64;
    let mut afters: Vec<u64> = Vec::new(); let mut hitb: Vec<u64> = Vec::new();
    for &b in &boards {
        let (mut bf, mut bq) = ((f32::MIN, 9), (f32::MIN, 9)); let mut vals = [(0f32, 0f32); 4];
        for d in 0..4 {
            let (x, rw) = tb.mv(b, d); if x == b { continue; }
            let (vf, vq) = (net.v(x), nq.v(x)); let df = vq - vf;
            n += 1; se += (df as f64) * (df as f64); sv2 += (vf as f64) * (vf as f64); if df.abs() > mxd { mxd = df.abs(); }
            tmis += (net.table_of(x) != nq.table_of(x)) as u64; tabs[nq.table_of(x)] += 1;
            let e = nq.exc_reads(x); hit += (e > 0) as u64; reads += e as u64; if e > 0 && hitb.len() < 200_000 { hitb.push(x); }
            if afters.len() < 1 << 20 { afters.push(x); }
            vals[d] = (rw as f32 + vf, rw as f32 + vq);
            if vals[d].0 > bf.0 { bf = (vals[d].0, d); } if vals[d].1 > bq.0 { bq = (vals[d].1, d); }
        }
        if bf.1 < 9 { nb += 1; if bf.1 != bq.1 { pick += 1; gap_changed += (bf.0 - vals[bq.1].0) as f64; } }
    }
    // v_batch against v, bit for bit
    let mut out = vec![0f32; afters.len()]; let mut idx = Vec::new(); nq.v_batch(&afters, &mut out, &mut idx);
    for (k, &x) in afters.iter().enumerate() { bmis += (out[k].to_bits() != nq.v(x).to_bits()) as u64; }
    println!("afterstates {}  per stage table {:?}", n, tabs);
    println!("table rule mismatches {}   v_batch mismatches {} of {}", tmis, bmis, afters.len());
    println!("difference to f32: max {:.3}  rms {:.4}   (rms of the f32 value {:.1})", mxd, (se / n as f64).sqrt(), (sv2 / n as f64).sqrt());
    println!("changed picks {} of {} boards ({:.5}%), mean f32 loss of a changed pick {:.3}", pick, nb, 100.0 * pick as f64 / nb as f64, if pick > 0 { gap_changed / pick as f64 } else { 0.0 });
    println!("exceptions: {:.4}% of the evaluations read one or more ({} of {}), {:.5}% of the reads ({} of {})", 100.0 * hit as f64 / n as f64, hit, n, 100.0 * reads as f64 / (64 * n) as f64, reads, 64 * n);
    // the slow path: hash table against binary search, on the afterstates that read an exception
    if !hitb.is_empty() {
        let mut nq = nq; let mut line = String::new();
        for mode in [0u8, 1] {
            nq.exc_mode = mode; let t0 = std::time::Instant::now(); let mut s = 0f64;
            for _ in 0..5 { for &x in &hitb { s += nq.v(x) as f64; } }
            line += &format!("  {} {:.1} ns (sum {:.0})", if mode == 0 { "hash" } else { "sorted" }, t0.elapsed().as_nanos() as f64 / (5 * hitb.len()) as f64, s);
        }
        println!("slow path on {} afterstates with exceptions, per evaluation:{}", hitb.len(), line);
    }
}

/// how far from 5000 the weights are: over all entries of the loaded tables, over the reads of real afterstates, and
/// the largest of the 64 reads of an evaluation
fn dist(f32path: &str, max: usize) {
    let boards = trace_boards(max); let tb = Tables::new(); let net = Net::load(f32path, "8x6");
    let th: Vec<f32> = vec![1e3, 5e3, 21200.0, 5e4, 1e5, 2e5, 3e5, 4e5, 6e5, 8e5, 1.2e6, 1.7e6];
    let (mut ent, mut rd, mut ev) = (vec![0u64; th.len()], vec![0u64; th.len()], vec![0u64; th.len()]);
    let (mut ne, mut n, mut sabs) = (0u64, 0u64, 0f64);
    for t in Net::tables_from_sum(net.stages, std::env::var("G2048_LOADFROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) {
        for &w in &net.w[t * net16::TL..(t + 1) * net16::TL] { let d = (w - 5000.0).abs(); ne += 1; for (k, &x) in th.iter().enumerate() { ent[k] += (d > x) as u64; } }
    }
    for &b in &boards { for d in 0..4 {
        let (x, _) = tb.mv(b, d); if x == b { continue; }
        let base = net.stage_base(x); let mut m = 0f32; n += 1;
        for y in syms(x) { let i = idx8(y); for p in 0..8 { let d = (net.w[base + ((p << 24) | i[p])] - 5000.0).abs(); sabs += d as f64; if d > m { m = d; } for (k, &t) in th.iter().enumerate() { rd[k] += (d > t) as u64; } } }
        for (k, &t) in th.iter().enumerate() { ev[k] += (m > t) as u64; }
    } }
    println!("afterstates {}   mean |w - 5000| of a read {:.1}", n, sabs / (64 * n) as f64);
    println!("  window    entries beyond %   reads beyond %   evaluations with a read beyond %   step16   step8");
    for (k, &t) in th.iter().enumerate() { println!("{:9.0} {:14.5} {:16.5} {:20.5} {:20.3} {:8.1}", t, 100.0 * ent[k] as f64 / ne as f64, 100.0 * rd[k] as f64 / (64 * n) as f64, 100.0 * ev[k] as f64 / n as f64, t / 32767.0, t / 127.0); }
}

/// the afterstates to time. a: the legal afterstates of each board of the trace, in order. b: for each board, every
/// legal move, every spawn (2 and 4 on each empty cell), every legal move: the leaves of a 3-ply search.
fn stream(kind: &str, n: usize) -> Vec<u64> {
    let boards = trace_boards(usize::MAX); let tb = Tables::new(); let mut v = Vec::with_capacity(n + 4096);
    // stream b takes one board in 16 so that the leaves cover the whole trace like stream a
    for (j, &b) in boards.iter().enumerate() {
        if v.len() >= n { break; }
        if kind == "a" { for d in 0..4 { let (x, _) = tb.mv(b, d); if x != b { v.push(x); } } continue; }
        if j % 16 != 0 { continue; }
        for d in 0..4 {
            let (x, _) = tb.mv(b, d); if x == b { continue; }
            for c in 0..16 { if (x >> (4 * c)) & 0xF != 0 { continue; } for t in 1..=2u64 {
                let y = x | (t << (4 * c));
                for e in 0..4 { let (z, _) = tb.mv(y, e); if z != y { v.push(z); } }
            } }
        }
    }
    v.truncate(n); v
}

fn speed(a: &[String]) {
    let (kind, file, st, mode, reps) = (a[2].as_str(), &a[3], a[4].as_str(), a[5].as_str(), a[6].parse::<usize>().unwrap());
    let n = a.get(7).map_or(4_000_000, |s| s.parse().unwrap());
    let xs = stream(st, n); let mut out = vec![0f32; xs.len()]; let mut idx: Vec<u32> = Vec::new();
    let mut run = |f: &mut dyn FnMut(&[u64], &mut [f32])| -> (f64, f64) {
        let t0 = std::time::Instant::now(); let mut s = 0f64;
        for _ in 0..reps { f(&xs, &mut out); s += out.iter().map(|&v| v as f64).sum::<f64>(); }
        (t0.elapsed().as_secs_f64(), s)
    };
    let batch = mode == "batch";
    let (t, sum) = match kind {
        "f32" => { let net = Net::load(file, "8x6"); run(&mut |xs, out| if batch { for (cx, co) in xs.chunks(256).zip(out.chunks_mut(256)) { net.v_batch(cx, co, &mut idx); } } else { for (o, &x) in out.iter_mut().zip(xs) { *o = net.v(x); } }) }
        "16" => { let net = net16::Net16::load(file); run(&mut |xs, out| if batch { for (cx, co) in xs.chunks(256).zip(out.chunks_mut(256)) { net.v_batch(cx, co, &mut idx); } } else { for (o, &x) in out.iter_mut().zip(xs) { *o = net.v(x); } }) }
        _ => { let net = net16::Net8::load(file); run(&mut |xs, out| if batch { for (cx, co) in xs.chunks(256).zip(out.chunks_mut(256)) { net.v_batch(cx, co, &mut idx); } } else { for (o, &x) in out.iter_mut().zip(xs) { *o = net.v(x); } }) }
    };
    let ne = (reps * xs.len()) as f64;
    println!("speed kind {kind} stream {st} mode {mode}: {} afterstates x {reps}: {:.1} ns per evaluation, {:.3} M evaluations/s, sum {:.0}", xs.len(), 1e9 * t / ne.max(1.0), ne / t / 1e6, sum);
}
