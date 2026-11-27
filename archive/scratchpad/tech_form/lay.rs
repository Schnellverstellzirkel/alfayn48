// techniques agent 2026-11-20: the build step of a chain tile, solved exactly by layers of loose tile sum, streamed to disk
// (analysis only, not a player). Same rules as form.rs: the chain cells (tiles of the tail's rank or more on the start boards) are
// fixed, a move is allowed only when no chain cell changes and no loose tile goes above the target T, the step is won when a tile
// T stands on an allowed cell next to the tail, lost on no allowed move or a loose tile sum over CAP.
// A move keeps the loose sum and a new tile adds 2 or 4, so layer k (loose sum 2k) depends only on layers k+1 and k+2.
// Forward pass: the reachable boards to move, layer by layer, sorted and unique, written to OUT/L{k}.bin (runs merged from disk).
// Backward pass: values from the top layer down, OUT/V{k}.bin (f32, in the order of L{k}), with the two layers above mapped.
// Usage: lay STARTS TAIL T CAP WIN OUT THREADS [count]   (STARTS: lines of 16 exponents; WIN: any or 5,8; count: forward only)
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::fs::File;
fn get(x: u64, i: usize) -> u64 { (x >> (4 * i)) & 15 }
fn line(x: u64, idx: [usize; 4]) -> [u64; 4] {
    let mut t = [0u64; 4]; let mut n = 0; for &i in &idx { let e = get(x, i); if e != 0 { t[n] = e; n += 1; } }
    let mut o = [0u64; 4]; let (mut i, mut k) = (0, 0);
    while i < n { if i + 1 < n && t[i] == t[i + 1] { o[k] = t[i] + 1; i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    o }
fn mv(x: u64, d: usize) -> u64 {
    let mut y = 0u64;
    for r in 0..4 { let idx: [usize; 4] = match d { 0 => [r*4, r*4+1, r*4+2, r*4+3], 1 => [r*4+3, r*4+2, r*4+1, r*4], 2 => [r, r+4, r+8, r+12], _ => [r+12, r+8, r+4, r] };
        let o = line(x, idx); for k in 0..4 { y |= o[k] << (4 * idx[k]); } }
    y }
struct P { cm: u64, t: u64, cap: u64, win: Vec<usize> }
impl P {
    fn loose(&self, x: u64) -> u64 { (0..16).filter(|&i| self.cm >> (4 * i) & 15 == 0).map(|i| get(x, i)).filter(|&e| e > 0).map(|e| 1u64 << e).sum() }
    fn won(&self, x: u64) -> bool { self.win.iter().any(|&j| get(x, j) == self.t) }
    fn moves(&self, b: u64) -> Vec<u64> { let mut v = Vec::with_capacity(4);
        for d in 0..4 { let y = mv(b, d); if y == b || (y & self.cm) != (b & self.cm) { continue; }
            if (0..16).any(|i| self.cm >> (4 * i) & 15 == 0 && get(y, i) > self.t) { continue; }
            if !v.contains(&y) { v.push(y); } } v }
}
fn write_u64s(path: &str, v: &[u64]) { let mut w = BufWriter::with_capacity(1 << 22, File::create(path).unwrap()); for &x in v { w.write_all(&x.to_le_bytes()).unwrap(); } w.flush().unwrap(); }
// k-way merge of sorted run files and one sorted vector into a sorted unique layer file; returns its count
fn merge(out: &str, runs: &[String], mem: &mut Vec<u64>) -> u64 {
    mem.sort_unstable(); mem.dedup();
    let mut rd: Vec<BufReader<File>> = runs.iter().map(|p| BufReader::with_capacity(1 << 20, File::open(p).unwrap())).collect();
    let next = |r: &mut BufReader<File>| -> Option<u64> { let mut b = [0u8; 8]; match r.read_exact(&mut b) { Ok(_) => Some(u64::from_le_bytes(b)), Err(_) => None } };
    let mut heads: Vec<Option<u64>> = rd.iter_mut().map(|r| next(r)).collect();
    let mut mi = 0usize; let mut w = BufWriter::with_capacity(1 << 22, File::create(out).unwrap()); let mut last: Option<u64> = None; let mut n = 0u64;
    loop {
        let mut best: Option<(u64, usize)> = None;
        for (j, h) in heads.iter().enumerate() { if let Some(x) = h { if best.map_or(true, |(b, _)| *x < b) { best = Some((*x, j)); } } }
        let mv_ = if mi < mem.len() { Some(mem[mi]) } else { None };
        let x = match (best, mv_) { (None, None) => break, (Some((b, j)), m) if m.map_or(true, |m| b <= m) => { heads[j] = next(&mut rd[j]); b }, (_, Some(m)) => { mi += 1; m }, _ => unreachable!() };
        if last != Some(x) { w.write_all(&x.to_le_bytes()).unwrap(); n += 1; last = Some(x); } }
    w.flush().unwrap(); for p in runs { let _ = std::fs::remove_file(p); } mem.clear(); mem.shrink_to_fit(); n }
fn read_chunk(r: &mut BufReader<File>, n: usize) -> Vec<u64> { let mut v = Vec::with_capacity(n); let mut b = [0u8; 8];
    while v.len() < n { if r.read_exact(&mut b).is_err() { break; } v.push(u64::from_le_bytes(b)); } v }
extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; fn munmap(a: *mut u8, l: usize) -> i32; }
fn unmap<T>(s: &[T]) { if !s.is_empty() { unsafe { munmap(s.as_ptr() as *mut u8, s.len() * std::mem::size_of::<T>()); } } }
fn map<T>(path: &str) -> &'static [T] { let f = File::open(path).unwrap(); let len = f.metadata().unwrap().len() as usize; if len == 0 { return &[]; }
    let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) }; assert!(m as isize != -1);
    unsafe { std::slice::from_raw_parts(m as *const T, len / std::mem::size_of::<T>()) } }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let starts: Vec<Vec<u64>> = BufReader::new(File::open(&a[1]).unwrap()).lines().map(|l| l.unwrap().split_whitespace().map(|s| s.parse().unwrap()).collect()).filter(|v: &Vec<u64>| v.len() == 16).collect();
    let tail: usize = a[2].parse().unwrap(); let t: u64 = a[3].parse().unwrap(); let cap: u64 = a[4].parse().unwrap(); let out = a[6].clone(); let th: usize = a[7].parse().unwrap();
    let count_only = a.get(8).map_or(false, |s| s == "count"); std::fs::create_dir_all(&out).unwrap();
    let ex0 = &starts[0]; let mut cm = 0u64; for i in 0..16 { if ex0[i] >= ex0[tail] { cm |= 15 << (4 * i); } }
    let (r, k) = (tail / 4, tail % 4); let mut nb = vec![]; if r > 0 { nb.push(tail - 4) } if r < 3 { nb.push(tail + 4) } if k > 0 { nb.push(tail - 1) } if k < 3 { nb.push(tail + 1) }
    nb.retain(|&j| cm >> (4 * j) & 15 == 0);
    let win: Vec<usize> = if a[5] == "any" { nb } else { a[5].split(',').map(|c| c.parse().unwrap()).collect() };
    let p = P { cm, t, cap, win };
    let sb: Vec<u64> = starts.iter().map(|e| { let mut x = 0u64; for i in 0..16 { x |= e[i] << (4 * i); } x }).collect();
    let k0 = (p.loose(sb[0]) / 2) as usize; assert!(sb.iter().all(|&x| p.loose(x) / 2 == k0 as u64), "starts must share one loose sum");
    let kmax = (cap / 2) as usize; let ch: usize = std::env::var("LAY_CH").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000_000);
    let t0 = std::time::Instant::now();
    // forward
    let mut bufs: Vec<Vec<u64>> = (0..=kmax + 2).map(|_| Vec::new()).collect(); let mut runs: Vec<Vec<String>> = (0..=kmax + 2).map(|_| Vec::new()).collect();
    bufs[k0] = sb.clone(); let mut counts = vec![0u64; kmax + 1]; let mut total = 0u64; let mut nrun = 0usize;
    for kk in k0..=kmax {
        let lf = format!("{}/L{}.bin", out, kk); let mut mem = std::mem::take(&mut bufs[kk]); let rr = std::mem::take(&mut runs[kk]);
        let n = merge(&lf, &rr, &mut mem); counts[kk] = n; total += n;
        let du: u64 = (kk..=kmax + 2).map(|j| runs[j].len() as u64).sum();
        eprintln!("forward layer {} (loose sum {}): {} boards, total {}, {:.0} s, open runs {}", kk, 2 * kk, n, total, t0.elapsed().as_secs_f64(), du);
        if n == 0 { continue; }
        let mut rdr = BufReader::with_capacity(1 << 22, File::open(&lf).unwrap());
        loop { let chunk = read_chunk(&mut rdr, 1 << 22); if chunk.is_empty() { break; }
            let per = chunk.len().div_ceil(th);
            let res: Vec<(Vec<u64>, Vec<u64>)> = std::thread::scope(|s| { let hs: Vec<_> = chunk.chunks(per).map(|c| { let p = &p; s.spawn(move || {
                let (mut v1, mut v2) = (Vec::new(), Vec::new());
                for &b in c { for y in p.moves(b) { for i in 0..16 { if get(y, i) != 0 { continue; } for tl in [1u64, 2] { let x = y | tl << (4 * i);
                    if p.won(x) { continue; } let ns = 2 * kk as u64 + (1 << tl); if ns > p.cap { continue; } if tl == 1 { v1.push(x) } else { v2.push(x) } } } } }
                v1.sort_unstable(); v1.dedup(); v2.sort_unstable(); v2.dedup(); (v1, v2) }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
            for (v1, v2) in res { if kk + 1 <= kmax { bufs[kk + 1].extend(v1); } if kk + 2 <= kmax { bufs[kk + 2].extend(v2); } }
            for j in [kk + 1, kk + 2] { if j <= kmax && bufs[j].len() > ch { let mut v = std::mem::take(&mut bufs[j]); v.sort_unstable(); v.dedup();
                let rp = format!("{}/run{}_{}.bin", out, j, nrun); nrun += 1; write_u64s(&rp, &v); runs[j].push(rp); } } }
    }
    eprintln!("forward done: {} boards, {:.1} GB of layer files, {:.0} s", total, total as f64 * 8e-9, t0.elapsed().as_secs_f64());
    if count_only { return; }
    // backward
    for kk in (k0..=kmax).rev() {
        if counts[kk] == 0 { File::create(format!("{}/V{}.bin", out, kk)).unwrap(); continue; }
        let lk = |j: usize| -> (&'static [u64], &'static [f32]) { if j > kmax || counts[j] == 0 { (&[], &[]) } else { (map::<u64>(&format!("{}/L{}.bin", out, j)), map::<f32>(&format!("{}/V{}.bin", out, j))) } };
        let (l1, v1) = lk(kk + 1); let (l2, v2) = lk(kk + 2);
        let mut rdr = BufReader::with_capacity(1 << 22, File::open(format!("{}/L{}.bin", out, kk)).unwrap()); let mut w = BufWriter::with_capacity(1 << 22, File::create(format!("{}/V{}.bin", out, kk)).unwrap());
        loop { let chunk = read_chunk(&mut rdr, 1 << 22); if chunk.is_empty() { break; } let per = chunk.len().div_ceil(th);
            let vals: Vec<Vec<f32>> = std::thread::scope(|s| { let hs: Vec<_> = chunk.chunks(per).map(|c| { let p = &p; s.spawn(move || {
                c.iter().map(|&b| { let mut best = 0.0f64;
                    for y in p.moves(b) { let mut sum = 0.0f64; let mut ne = 0;
                        for i in 0..16 { if get(y, i) != 0 { continue; } ne += 1;
                            for (tl, pr) in [(1u64, 0.9f64), (2, 0.1)] { let x = y | tl << (4 * i);
                                let v = if p.won(x) { 1.0 } else if 2 * kk as u64 + (1 << tl) > p.cap { 0.0 } else { let (l, vv) = if tl == 1 { (l1, v1) } else { (l2, v2) };
                                    match l.binary_search(&x) { Ok(j) => vv[j] as f64, Err(_) => panic!("missing child") } };
                                sum += pr * v; } }
                        let q = if ne == 0 { 0.0 } else { sum / ne as f64 }; if q > best { best = q; } }
                    best as f32 }).collect::<Vec<f32>>() }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
            for v in vals { for x in v { w.write_all(&x.to_le_bytes()).unwrap(); } } }
        w.flush().unwrap(); unmap(l1); unmap(v1); unmap(l2); unmap(v2); eprintln!("backward layer {}: {:.0} s", kk, t0.elapsed().as_secs_f64());
    }
    let (l0, v0) = (map::<u64>(&format!("{}/L{}.bin", out, k0)), map::<f32>(&format!("{}/V{}.bin", out, k0)));
    let vs: Vec<f64> = sb.iter().map(|x| v0[l0.binary_search(x).unwrap()] as f64).collect();
    let m = vs.iter().sum::<f64>() / vs.len() as f64; let mut so = vs.clone(); so.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{} starts | mean {:.4} | median {:.4} | min {:.4} | max {:.4} | {} boards | {:.0} s", vs.len(), m, so[so.len() / 2], so[0], so[so.len() - 1], total, t0.elapsed().as_secs_f64());
    for v in &vs { eprintln!("start value {:.4}", v); }
}
