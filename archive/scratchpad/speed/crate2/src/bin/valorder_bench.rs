// valorder_bench NET NETNAME DUMP [REPS] (speed agent, 2026-11-20): times forms and orders of the flight's leaf value kernel
// on leaf lists dumped by the flight (G2048_LEAFDUMP, src/fastgpu.rs). Every form must give the same bits as the live
// form (vb_slot in dump order), leaf by leaf. Prints the summed best-of-REPS kernel time over the dumped requests.
use g2048::{args, cuda::Cuda, net::{Net, patterns}};
use std::time::Instant;
fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let reps: usize = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(5);
    let raw = std::fs::read(&a[3])?; let d: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    if a.get(5).map_or(false, |v| v == "insert") { return insert_bench(&a, &d, reps); }
    if a.get(5).map_or(false, |v| v == "vproxy") { return vproxy(&a, &d); }
    if a.get(5).map_or(false, |v| v == "xreq") { return xreq(&d); }
    if a.get(5).map_or(false, |v| v == "cache") { return cache_bench(&a, &d, reps); }
    let mut reqs: Vec<(usize, Vec<u32>, Vec<u64>)> = vec![]; let mut i = 0;
    while i < d.len() { let (size, m) = (d[i] as usize, d[i + 1] as usize); i += 2;
        let sl: Vec<u32> = (0..m).map(|j| d[i + 2 * j] as u32).collect(); let ks: Vec<u64> = (0..m).map(|j| d[i + 2 * j + 1]).collect(); i += 2 * m;
        reqs.push((size, sl, ks)); }
    let tot: usize = reqs.iter().map(|r| r.2.len()).sum();
    println!("{} requests, {} leaves ({:.0} a request)", reqs.len(), tot, tot as f64 / reqs.len() as f64);
    let net = Net::load(&a[1], &a[2]);
    if a.get(4).map_or(false, |v| v == "proxy") {
        // the CPU proxy: distinct 32-byte sectors per warp load (32 consecutive leaves, one symmetry and tuple), summed over the dump
        use g2048::net::syms;
        let h16 = |x: u64| (((x as u32) as u64).wrapping_mul(0x9E3779B97F4A7C15) >> 48) as u64;
        // G2048_PROXYKEYS="4567,569a,4567|0123": orders by the given cells (hex digits, the first cell highest), "|" for a second key
        if let Ok(spec) = std::env::var("G2048_PROXYKEYS") {
            let mut ords: Vec<(String, Box<dyn Fn(u64) -> u64>)> = vec![];
            for k in spec.split(',') { let cs: Vec<u32> = k.chars().filter(|&c| c != '|').map(|c| c.to_digit(16).unwrap()).collect();
                ords.push((k.to_string(), Box::new(move |x| { let mut v = 0u64; for &c in &cs { v = (v << 4) | ((x >> (4 * c)) & 0xF); } v }))); }
            for (l, f) in &ords { let mut tot = 0usize; let mut warps = 0usize;
                for (_, _, keys) in &reqs { let mut idx: Vec<usize> = (0..keys.len()).collect(); idx.sort_by_key(|&j| f(keys[j]));
                    for w in idx.chunks(32) { warps += 1;
                        let sy: Vec<(usize, [u64; 8])> = w.iter().map(|&j| (net.stage_base(keys[j]), syms(keys[j]))).collect();
                        for k in 0..8 { for p in 0..net.pats.len() { let mut v: Vec<usize> = sy.iter().map(|(b, s)| (b + ((p << net.sh) | net.index(s[k], p))) >> 3).collect(); v.sort_unstable(); v.dedup(); tot += v.len(); } } } }
                println!("cells {l:<14} {:.2} sectors per warp load", tot as f64 / (warps * 64) as f64); }
            return Ok(());
        }
        let ords: Vec<(&str, Box<dyn Fn(u64) -> u64>)> = vec![("dump", Box::new(|_| 0)), ("key", Box::new(|x| x)), ("low 32", Box::new(|x| x & 0xFFFF_FFFF)),
            ("low 24", Box::new(|x| x & 0xFF_FFFF)), ("low 16", Box::new(|x| x & 0xFFFF)), ("low 12", Box::new(|x| x & 0xFFF)),
            ("cells 4-7", Box::new(|x| (x >> 16) & 0xFFFF)), ("hash16 of low 32", Box::new(move |x| h16(x))), ("cells 2-5", Box::new(|x| (x >> 8) & 0xFFFF)),
            ("cells 2-7", Box::new(|x| (x >> 8) & 0xFF_FFFF)), ("low 40", Box::new(|x| x & 0xFF_FFFF_FFFF)), ("high 32", Box::new(|x| x >> 32))];
        for (l, f) in &ords { let mut tot = 0usize; let mut warps = 0usize;
            for (_, _, keys) in &reqs { let mut idx: Vec<usize> = (0..keys.len()).collect(); idx.sort_by_key(|&j| f(keys[j]));
                for w in idx.chunks(32) { warps += 1;
                    let sy: Vec<(usize, [u64; 8])> = w.iter().map(|&j| (net.stage_base(keys[j]), syms(keys[j]))).collect();
                    for k in 0..8 { for p in 0..net.pats.len() { let mut v: Vec<usize> = sy.iter().map(|(b, s)| (b + ((p << net.sh) | net.index(s[k], p))) >> 3).collect(); v.sort_unstable(); v.dedup(); tot += v.len(); } } } }
            println!("{l:<18} {:.2} sectors per warp load", tot as f64 / (warps * 64) as f64); }
        return Ok(());
    }
    let pats: Vec<String> = patterns(&a[2]).iter().map(|s| s.to_string()).collect(); assert_eq!(pats.len(), 8, "vb_warp needs 8 tuples");
    let cu = Cuda::open()?;
    let c = |f: &str| std::fs::read_to_string(format!("{}/kernels/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let src = c("td.cu").replace("#include \"board.cuh\"", &c("board.cuh")) + &c("fastleaf.cu") + &c("valbench.cu");
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let opts = vec![format!("-DTS={}", pats[0].len()), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                    format!("-DSTAGES={}", net.stages), "-DLOADW=__ldg".into(), "-fmad=false".into()];
    let mut opts = opts;   // the choice of the table, as in src/fastgpu.rs
    for (e, dn) in [("G2048_SUMSPLIT", "SUMSPLIT"), ("G2048_TIGHT", "TIGHT"), ("G2048_TMAP", "TMAP")] { if let Ok(v) = std::env::var(e) { opts.push(format!("-D{dn}={v}")); } }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let ks = cu.compile(&src, &["vb_dense", "vb_slot", "vb_warp", "vb_bcast", "vb_hist", "vb_scan", "vb_scatter", "vb_hist2", "vb_scatter2", "vb_scan_a", "vb_scan_b"], &o)?;
    for (k, n) in ks.iter().zip(["vb_dense", "vb_slot", "vb_warp", "vb_bcast"]) { let (r, l) = cu.regs(k); println!("{n}: {r} registers, {l} bytes of spill"); }
    let dw = cu.alloc(net.w.len() * 4)?; cu.upload(dw, &net.w[..])?;
    let maxs = reqs.iter().map(|r| r.0).max().unwrap(); let maxm = reqs.iter().map(|r| r.2.len()).max().unwrap();
    let (dk, dv, dl, dd, ddv) = (cu.alloc(maxs * 8)?, cu.alloc(maxs * 4)?, cu.alloc(maxm * 4)?, cu.alloc(maxm * 8)?, cu.alloc(maxm * 4)?);
    let (dh, dl2) = (cu.alloc((1usize << 20) * 4)?, cu.alloc(maxm * 4)?); let dtot = cu.alloc(4096 * 4)?;
    if a.get(5).map_or(false, |v| v == "card") {
        // the card order by bits SH .. SH + B - 1: (SH, B, warp-aggregated atomics, multi-block scan); steps timed apart, best of REPS each
        let cf: [(u32, u32, i32, bool); 6] = [(16, 16, 0, false), (16, 16, 0, true), (16, 16, 1, true), (12, 20, 1, true), (0, 16, 1, true), (8, 20, 1, true)];
        let mut ref_s = 0f64; let mut st = vec![[0f64; 5]; cf.len()]; let mut bad = vec![0usize; cf.len()];
        for (size, sl, keys) in &reqs { let m = keys.len(); let mi = m as i32; let g = ((m + 127) / 128) as u32;
            let mut table = vec![0u64; *size]; for j in 0..m { table[sl[j] as usize] = keys[j]; }
            cu.upload(dk, &table)?; cu.upload(dl, sl)?;
            let mut best = f64::MAX; for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now(); cu.launch(&ks[1], g, 128, 0, &mut args!(dw, dk, dv, dl, mi))?; cu.sync()?; best = best.min(t.elapsed().as_secs_f64()); }
            ref_s += best; let mut hv = vec![0f32; *size]; cu.download(dv, &mut hv)?; let refv: Vec<u32> = (0..m).map(|j| hv[sl[j] as usize].to_bits()).collect();
            for (f, &(sh, b, agg, multi)) in cf.iter().enumerate() { let nb = 1usize << b; let bm = (nb - 1) as u32; let nbi = nb as i32;
                let mut bs = [f64::MAX; 5];
                for _ in 0..reps + 1 { let mut tt = [0f64; 5];
                    cu.sync()?; let t = Instant::now(); cu.zero(dh, nb * 4)?; cu.sync()?; tt[0] = t.elapsed().as_secs_f64();
                    let t = Instant::now(); cu.launch(&ks[7], g, 128, 0, &mut args!(dk, dl, mi, dh, sh, bm, agg))?; cu.sync()?; tt[1] = t.elapsed().as_secs_f64();
                    let t = Instant::now();
                    if multi { let nbl = (nb / 1024) as u32; cu.launch(&ks[9], nbl, 1024, 0, &mut args!(dh, dtot))?; cu.launch(&ks[10], nbl, 1024, 0, &mut args!(dh, dtot))?; }
                    else { cu.launch(&ks[5], 1, 1024, 0, &mut args!(dh, nbi))?; }
                    cu.sync()?; tt[2] = t.elapsed().as_secs_f64();
                    let t = Instant::now(); cu.launch(&ks[8], g, 128, 0, &mut args!(dk, dl, mi, dh, sh, bm, dl2, agg))?; cu.sync()?; tt[3] = t.elapsed().as_secs_f64();
                    cu.zero(dv, *size * 4)?; cu.sync()?;
                    let t = Instant::now(); cu.launch(&ks[1], g, 128, 0, &mut args!(dw, dk, dv, dl2, mi))?; cu.sync()?; tt[4] = t.elapsed().as_secs_f64();
                    for q in 0..5 { bs[q] = bs[q].min(tt[q]); } }
                for q in 0..5 { st[f][q] += bs[q]; }
                cu.download(dv, &mut hv)?; for j in 0..m { if hv[sl[j] as usize].to_bits() != refv[j] { bad[f] += 1; } }
                let mut l2 = vec![0u32; m]; cu.download(dl2, &mut l2)?; l2.sort(); let mut l1 = sl.clone(); l1.sort(); if l1 != l2 { bad[f] += m; } } }
        let r = reqs.len() as f64; println!("live form: {:.3} ms a request", 1e3 * ref_s / r);
        for (f, &(sh, b, agg, multi)) in cf.iter().enumerate() { let tot: f64 = st[f].iter().sum();
            println!("bits {sh}..{}, agg {agg}, {} scan: zero {:.3} hist {:.3} scan {:.3} scatter {:.3} value {:.3} = {:.3} ms ({:.3} of live){}", sh + b - 1, if multi { "multi-block" } else { "one-block" },
                1e3 * st[f][0] / r, 1e3 * st[f][1] / r, 1e3 * st[f][2] / r, 1e3 * st[f][3] / r, 1e3 * st[f][4] / r, 1e3 * tot / r, tot / ref_s, if bad[f] > 0 { format!("  DIFFERENT: {}", bad[f]) } else { "  same bits".into() }); }
        return Ok(());
    }
    // forms: (label, kernel, order). order 0 = dump, 1 = sorted by key, 2 = random (fixed seed), 3 = sorted by the low 32 bits,
    // 4 / 5 / 6 = by the low 16 / 24 / 12 bits (stable); kernel 4 + B: the live form after the bucket order of the card by the low B bits,
    // timed with the order (histogram, scan, scatter)
    let forms: [(&str, usize, u32); 14] = [("slot, dump order (live)", 1, 0), ("dense, dump order", 0, 0), ("dense, sorted by key", 0, 1),
        ("dense, sorted by low half", 0, 3), ("dense, by low 12 bits", 0, 6), ("dense, by low 16 bits", 0, 4), ("dense, by low 24 bits", 0, 5),
        ("dense, random order", 0, 2), ("warp per leaf, dump order", 2, 0),
        ("card bucket 12 bits + live form", 412, 0), ("card bucket 16 bits + live form", 416, 0), ("card bucket 20 bits + live form", 420, 0),
        ("bound: one key per warp, dump order", 3, 0), ("bound: one key per warp, sorted", 3, 1)];
    let mut secs = vec![0f64; forms.len()]; let mut bad = vec![0usize; forms.len()];
    for (size, sl, keys) in &reqs { let m = keys.len(); let mi = m as i32;
        // the live form, also the reference values (dump order)
        let mut table = vec![0u64; *size]; for j in 0..m { table[sl[j] as usize] = keys[j]; }
        cu.upload(dk, &table)?; cu.upload(dl, sl)?;
        let mut hv = vec![0f32; *size]; let mut refv = vec![0f32; m];
        for (f, &(_, kn, ord)) in forms.iter().enumerate() {
            let mut idx: Vec<usize> = (0..m).collect();
            match ord { 1 => idx.sort_by_key(|&j| keys[j]), 3 => idx.sort_by_key(|&j| (keys[j] as u32, keys[j])),
                4 => idx.sort_by_key(|&j| keys[j] & 0xFFFF), 5 => idx.sort_by_key(|&j| keys[j] & 0xFFFFFF), 6 => idx.sort_by_key(|&j| keys[j] & 0xFFF),
                2 => { let mut s = 0x9E3779B97F4A7C15u64; for j in (1..m).rev() { s ^= s << 13; s ^= s >> 7; s ^= s << 17; idx.swap(j, (s % (j as u64 + 1)) as usize); } }, _ => {} }
            let kd: Vec<u64> = idx.iter().map(|&j| keys[j]).collect();
            if kn != 1 && kn < 400 { cu.upload(dd, &kd)?; }
            let mut best = f64::MAX;
            for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now();
                match kn { 1 => cu.launch(&ks[1], ((m + 127) / 128) as u32, 128, 0, &mut args!(dw, dk, dv, dl, mi))?,
                    b if b >= 400 => { let nb = 1usize << (b - 400); let (bm, nbi) = ((nb - 1) as u32, nb as i32); let g = ((m + 127) / 128) as u32;
                        cu.zero(dh, nb * 4)?; cu.launch(&ks[4], g, 128, 0, &mut args!(dk, dl, mi, dh, bm))?; cu.launch(&ks[5], 1, 1024, 0, &mut args!(dh, nbi))?;
                        cu.launch(&ks[6], g, 128, 0, &mut args!(dk, dl, mi, dh, bm, dl2))?; cu.launch(&ks[1], g, 128, 0, &mut args!(dw, dk, dv, dl2, mi))?; }
                    2 => cu.launch(&ks[2], ((m * 32 + 127) / 128) as u32, 128, 0, &mut args!(dw, dd, ddv, mi))?,
                    k => cu.launch(&ks[k], ((m + 127) / 128) as u32, 128, 0, &mut args!(dw, dd, ddv, mi))? }
                cu.sync()?; best = best.min(t.elapsed().as_secs_f64()); }
            secs[f] += best;
            if kn == 1 { cu.download(dv, &mut hv)?; for j in 0..m { refv[j] = hv[sl[j] as usize]; } }
            else if kn >= 400 { cu.download(dv, &mut hv)?; for j in 0..m { if hv[sl[j] as usize].to_bits() != refv[j].to_bits() { bad[f] += 1; } }
                let mut l2 = vec![0u32; m]; cu.download(dl2, &mut l2)?; l2.sort(); let mut l1 = sl.clone(); l1.sort(); if l1 != l2 { bad[f] += m; } }
            else if kn != 3 { let mut v = vec![0f32; m]; cu.download(ddv, &mut v)?; for (q, &j) in idx.iter().enumerate() { if v[q].to_bits() != refv[j].to_bits() { bad[f] += 1; } } }
        }
    }
    for (f, &(l, _, _)) in forms.iter().enumerate() {
        println!("{l:<40} {:8.3} ms a request  ({:5.3} of live){}", 1e3 * secs[f] / reqs.len() as f64, secs[f] / secs[0],
                 if forms[f].1 == 3 { "  (not the same values: a bound)".to_string() } else if bad[f] > 0 { format!("  DIFFERENT: {} leaves", bad[f]) } else { "  same bits".to_string() }); }
    Ok(())
}

// valorder_bench NET NETNAME NODEDUMP REPS insert: the insert forms on node lists dumped by G2048_NODEDUMP. Each form runs the whole
// chance layer (insert, bucket order, values, combine); the combine output must be the same bits as with ch_insert_q, node by node.
// The insert is timed from the zeroing of the table to the end of the insert (best of REPS).
fn insert_bench(a: &[String], d: &[u64], reps: usize) -> anyhow::Result<()> {
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0;
    while i < d.len() { let n = d[i] as usize; reqs.push(d[i + 1..i + 1 + n].to_vec()); i += 1 + n; }
    let tot: usize = reqs.iter().map(|r| r.len()).sum();
    println!("{} requests, {} nodes ({:.0} a request)", reqs.len(), tot, tot as f64 / reqs.len() as f64);
    let net = Net::load(&a[1], &a[2]);
    let pats: Vec<String> = patterns(&a[2]).iter().map(|s| s.to_string()).collect();
    let cu = Cuda::open()?;
    let c = |f: &str| std::fs::read_to_string(format!("{}/kernels/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let src = c("td.cu").replace("#include \"board.cuh\"", &c("board.cuh")) + &c("fastleaf.cu") + &c("valbench.cu");
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut opts = vec![format!("-DTS={}", pats[0].len()), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                        format!("-DSTAGES={}", net.stages), "-DLOADW=__ldg".into(), "-fmad=false".into()];
    for (e, dn) in [("G2048_SUMSPLIT", "SUMSPLIT"), ("G2048_TIGHT", "TIGHT"), ("G2048_TMAP", "TMAP")] { if let Ok(v) = std::env::var(e) { opts.push(format!("-D{dn}={v}")); } }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let names = ["ch_insert_q", "ch_insert_p", "ch_ecnt", "ch_scan_a", "ch_scan_b", "ch_elist", "ch_insert_c", "ch_hist", "ch_scatter", "ch_value_p", "ch_combine_p", "vb_group128", "vb_group256", "vb_group128n", "ch_insert_ch", "vb_mlp4", "vb_mlp6", "vb_mlp8", "vb_mlp12", "vb_lb8"];
    let ks = cu.compile(&src, &names, &o)?;
    let (mut mlt, mut mlbad) = ([0f64; 6], [0usize; 6]);
    for (k, n) in ks.iter().zip(names) { let (r, l) = cu.regs(k); println!("{n}: {r} registers, {l} bytes of spill"); }
    let dw = cu.alloc(net.w.len() * 4)?; cu.upload(dw, &net.w[..])?;
    let maxn = reqs.iter().map(|r| r.len()).max().unwrap();
    let cands: Vec<usize> = reqs.iter().map(|r| r.iter().map(|&x| 8 * g2048::board::count_empty(x) as usize).sum()).collect();
    let maxs = cands.iter().map(|&c| (c + 1).next_power_of_two().max(1 << 16)).max().unwrap();
    let padn = (maxn + 1023) / 1024 * 1024;
    let (db, dk, dhv, dmine, drew, dlp, dlp2, dcount) = (cu.alloc(maxn * 8)?, cu.alloc(maxs * 8)?, cu.alloc(maxs * 4)?, cu.alloc(maxn * 128 * 4)?, cu.alloc(maxn * 128 * 4)?, cu.alloc(maxs * 4)?, cu.alloc(maxs * 4)?, cu.alloc(8)?);
    let (dhist, dtot, dcnt, dtot2, del, dout) = (cu.alloc((1 << 16) * 4)?, cu.alloc(1024 * 4)?, cu.alloc(padn * 4)?, cu.alloc(1024 * 4)?, cu.alloc(maxs * 4)?, cu.alloc(maxn * 4)?);
    let forms = ["q: (node, tile), live", "p: (node, cell, tile)", "c: (node, empty cell, tile), list on the card"];
    // the orders after the insert: cells 5 6 9 10 (the default since 03:58) and cells 7 6 5 4 (v10), as sort_bucket specs
    const SPECS: [u32; 2] = [4 | (5 << 4) | (6 << 8) | (9 << 12) | (10 << 16), 4 | (7 << 4) | (6 << 8) | (5 << 12) | (4 << 16)];
    let (mut vbt, mut vbad) = ([0f64; 9], [0usize; 9]);
    let (mut tins, mut bad) = (vec![0f64; 3], vec![0usize; 3]); let mut trest = [0f64; 2]; let mut bad_spec = [0usize; 2];
    for (r, nodes) in reqs.iter().enumerate() { let n = nodes.len(); let ni = n as i32; let cand = cands[r];
        let size = (cand + 1).next_power_of_two().max(1 << 16); let mask = (size - 1) as u32; let gc = ((cand + 127) / 128) as u32;
        cu.upload(db, nodes)?; let mut refo: Vec<u32> = vec![];
        for f in 0..3 { let mut best = f64::MAX;
            for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now();
                cu.zero(dk, size * 8)?; cu.zero(dcount, 8)?;
                match f { 0 => cu.launch(&ks[0], ((n * 2 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask, dmine, drew, dlp, dcount))?,
                    1 => cu.launch(&ks[1], ((n * 32 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask, dmine, drew, dlp, dcount))?,
                    _ => { let pn = (n + 1023) / 1024 * 1024; let ne2 = (cand / 4) as i32;
                        cu.zero(dcnt, pn * 4)?; cu.launch(&ks[2], ((n + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dcnt))?;
                        cu.launch(&ks[3], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[4], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
                        cu.launch(&ks[5], ((n + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dcnt, del))?;
                        cu.launch(&ks[6], ((ne2 as usize + 127) / 128) as u32, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount))?; } }
                cu.sync()?; best = best.min(t.elapsed().as_secs_f64()); }
            tins[f] += best;
            // the rest of the chance layer, as src/fastgpu.rs runs it: bucket order by the cells of `spec`, values, combine.
            // After q it runs with each order of SPECS (best of REPS, the output compared); after p and c with the first order.
            for (si, &spec) in SPECS.iter().enumerate() { if f > 0 && si > 0 { break; }
                let mut bt = f64::MAX;
                for _ in 0..(if f == 0 { reps + 1 } else { 1 }) { cu.sync()?; let t = Instant::now();
                    cu.zero(dhist, (1 << 16) * 4)?; cu.launch(&ks[7], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec))?;
                    cu.launch(&ks[3], 64, 1024, 0, &mut args!(dhist, dtot))?; cu.launch(&ks[4], 64, 1024, 0, &mut args!(dhist, dtot))?;
                    cu.launch(&ks[8], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec, dlp2))?;
                    cu.launch(&ks[9], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?;
                    cu.launch(&ks[10], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dout, ni, dhv, dmine, drew))?; cu.sync()?; bt = bt.min(t.elapsed().as_secs_f64()); }
                if f == 0 { trest[si] += bt; }
                let mut out = vec![0f32; n]; cu.download(dout, &mut out)?; let ob: Vec<u32> = out.iter().map(|x| x.to_bits()).collect();
                if f == 0 && si == 0 && std::env::var("G2048_VBLOCKS").is_ok() {
                    // the value kernel alone on this request's sorted list, by block size; the values compared slot by slot with block 128
                    let mut hr = vec![0f32; size]; cu.download(dhv, &mut hr)?; let mut cnt = [0u32; 2]; cu.download(dcount, &mut cnt)?; let mut lst = vec![0u32; cnt[0] as usize]; cu.download(dlp2, &mut lst)?;
                    for (bi, &bsz) in [32u32, 64, 128, 256, 512, 1024, 128, 256, 128].iter().enumerate() { let mut bt2 = f64::MAX; let kn = if bi >= 6 { 5 + bi } else { 9 };
                        for _ in 0..reps + 1 { cu.zero(dhv, size * 4)?; cu.sync()?; let t = Instant::now();
                            cu.launch(&ks[kn], ((cand as u32) + bsz - 1) / bsz, bsz, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?; cu.sync()?; bt2 = bt2.min(t.elapsed().as_secs_f64()); }
                        vbt[bi] += bt2; let mut h2 = vec![0f32; size]; cu.download(dhv, &mut h2)?; vbad[bi] += lst.iter().filter(|&&h| h2[h as usize].to_bits() != hr[h as usize].to_bits()).count(); } }
                if f == 0 && si == 0 && std::env::var("G2048_VMLP").is_ok() {
                    // ch_value_p (block 128) against the early-load forms, alone on this request's sorted list, values compared slot by slot
                    let mut hr = vec![0f32; size]; cu.download(dhv, &mut hr)?; let mut cnt = [0u32; 2]; cu.download(dcount, &mut cnt)?; let mut lst = vec![0u32; cnt[0] as usize]; cu.download(dlp2, &mut lst)?;
                    for (bi, kn) in [9usize, 15, 16, 17, 18, 19].iter().enumerate() { let mut bt2 = f64::MAX;
                        for _ in 0..reps + 1 { cu.zero(dhv, size * 4)?; cu.sync()?; let t = Instant::now();
                            cu.launch(&ks[*kn], ((cand as u32) + 127) / 128, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?; cu.sync()?; bt2 = bt2.min(t.elapsed().as_secs_f64()); }
                        mlt[bi] += bt2; let mut h2 = vec![0f32; size]; cu.download(dhv, &mut h2)?; mlbad[bi] += lst.iter().filter(|&&h| h2[h as usize].to_bits() != hr[h as usize].to_bits()).count(); } }
                if f == 0 && si == 0 { refo = ob; } else if f == 0 { bad_spec[si] += ob.iter().zip(&refo).filter(|(x, y)| x != y).count(); }
                else { bad[f] += ob.iter().zip(&refo).filter(|(x, y)| x != y).count(); } } } }
    let rn = reqs.len() as f64;
    if std::env::var("G2048_STEPS").is_ok() { let r2 = steps_bench(&cu, &ks, &reqs, &cands, reps, dw, db, dk, dhv, dmine, drew, dlp, dlp2, dcount, dhist, dtot, dcnt, dtot2, del, dout)?;
        let names = ["zero table", "empty-cell list", "insert", "zero hist + hist", "scan", "scatter", "value", "combine"];
        for q in 0..8 { println!("step {:<16} {:.4} ms a request (synchronised alone)", names[q], 1e3 * r2.0[q] / rn); }
        println!("steps summed {:.4} ms; chain without waits: live {:.4} ms, histogram in the insert {:.4} ms ({:.3}){}", 1e3 * r2.0.iter().sum::<f64>() / rn, 1e3 * r2.1 / rn, 1e3 * r2.2 / rn, r2.2 / r2.1,
                 if r2.3 > 0 { format!("  DIFFERENT: {} nodes", r2.3) } else { "  same bits, node by node".into() }); }
    let rn = reqs.len() as f64;
    println!("rest of the chance layer after q (bucket order, values, combine): cells 5 6 9 10 {:.3} ms a request, cells 7 6 5 4 {:.3} ms ({}) ",
             1e3 * trest[0] / rn, 1e3 * trest[1] / rn, if bad_spec[1] > 0 { format!("DIFFERENT: {} nodes", bad_spec[1]) } else { "same bits".into() });
    if std::env::var("G2048_VBLOCKS").is_ok() { for (bi, bsz) in [32, 64, 128, 256, 512, 1024, 128, 256, 128].iter().enumerate() {
        println!("value kernel{}, block {bsz:>4}: {:.3} ms a request ({:.3} of block 128){}", if bi == 8 { " staged, no regrouping" } else if bi >= 6 { " regrouped" } else { "" }, 1e3 * vbt[bi] / rn, vbt[bi] / vbt[2], if vbad[bi] > 0 { format!("  DIFFERENT: {} slots", vbad[bi]) } else { "  same bits".into() }); } }
    if std::env::var("G2048_VMLP").is_ok() { for (bi, l) in ["ch_value_p (live)", "early loads, 4 blocks/SM", "early loads, 6 blocks/SM", "early loads, 8 blocks/SM", "early loads, 12 blocks/SM", "live, 8 blocks/SM bound"].iter().enumerate() {
        println!("value kernel {l:<28} {:.4} ms a request ({:.3} of live){}", 1e3 * mlt[bi] / rn, mlt[bi] / mlt[0], if mlbad[bi] > 0 { format!("  DIFFERENT: {} leaves", mlbad[bi]) } else { "  same bits".into() }); } }
    for f in 0..3 { println!("{:<48} insert {:.3} ms a request ({:.3} of q){}", forms[f], 1e3 * tins[f] / rn, tins[f] / tins[0],
        if f == 0 { "  (reference)".to_string() } else if bad[f] > 0 { format!("  DIFFERENT: {} nodes", bad[f]) } else { "  same bits, node by node".to_string() }); }
    Ok(())
}

// valorder_bench NET NETNAME NODEDUMP 0 vproxy: CPU proxy of value-kernel forms on the leaves of dumped node lists (the distinct
// afterstates, in node order, then a stable bucket order). Counts distinct 32-byte sectors: per warp load (the live form), per warp
// and tuple over its 8 symmetries (a warp that regroups its loads), per block of 128 leaves and tuple (a block that regroups).
fn vproxy(a: &[String], d: &[u64]) -> anyhow::Result<()> {
    use g2048::net::syms;
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0;
    while i < d.len() { let n = d[i] as usize; reqs.push(d[i + 1..i + 1 + n].to_vec()); i += 1 + n; }
    let net = Net::load(&a[1], &a[2]); let tb = g2048::board::Tables::new();
    let key = |x: u64, cs: &[u32]| { let mut v = 0u64; for &c in cs { v = (v << 4) | ((x >> (4 * c)) & 0xF); } v };
    let spec = std::env::var("G2048_PROXYKEYS").unwrap_or("569a,569a4581".into());
    let mut leaves_all: Vec<Vec<u64>> = vec![];
    for nodes in &reqs { let mut seen = std::collections::HashSet::new(); let mut l = vec![];
        for &b in nodes { for c in 0..16 { if (b >> (4 * c)) & 0xF != 0 { continue; } for t in 1..=2u64 { let s = b | (t << (4 * c));
            for dd in 0..4 { let (x, _) = tb.mv(s, dd); if x != s && seen.insert(x) { l.push(x); } } } } }
        leaves_all.push(l); }
    let tot: usize = leaves_all.iter().map(|l| l.len()).sum(); println!("{} requests, {} leaves ({:.0} a request)", reqs.len(), tot, tot as f64 / reqs.len() as f64);
    for k in spec.split(',') { let cs: Vec<u32> = k.chars().map(|c| c.to_digit(16).unwrap()).collect();
        let (mut p0, mut p1, mut p2, mut p3, mut p4, mut warps) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        for l in &leaves_all { let mut o = l.clone(); o.sort_by_key(|&x| key(x, &cs));
            let ad: Vec<Vec<usize>> = o.iter().map(|&x| { let b = net.stage_base(x); let s = syms(x); let mut v = Vec::with_capacity(64);
                for kk in 0..8 { for p in 0..net.pats.len() { v.push((b + ((p << net.sh) | net.index(s[kk], p))) >> 3); } } v }).collect();
            let np = net.pats.len();
            for w in ad.chunks(32) { warps += 1;
                for p in 0..np { let mut all = vec![];
                    for kk in 0..8 { let mut v: Vec<usize> = w.iter().map(|q| q[kk * np + p]).collect(); all.extend_from_slice(&v); v.sort_unstable(); v.dedup(); p0 += v.len(); }
                    all.sort_unstable(); all.dedup(); p1 += all.len(); } }
            for bl in ad.chunks(128) { for p in 0..np { for kk in 0..8 { let mut v: Vec<usize> = bl.iter().map(|q| q[kk * np + p]).collect(); v.sort_unstable(); v.dedup(); p3 += v.len(); } } }
            for bl in ad.chunks(512) { for p in 0..np { for kk in 0..8 { let mut v: Vec<usize> = bl.iter().map(|q| q[kk * np + p]).collect(); v.sort_unstable(); v.dedup(); p4 += v.len(); } } }
            for bl in ad.chunks(128) { for p in 0..np { let mut all: Vec<usize> = bl.iter().flat_map(|q| (0..8).map(move |kk| q[kk * np + p])).collect(); all.sort_unstable(); all.dedup(); p2 += all.len(); } } }
        let wl = (warps * 64) as f64;
        println!("key {k:<10} sectors per warp load: live {:.2}, warp regroups {:.2}, block of 128 regroups {:.2}, block of 128 per symmetry {:.2}, block of 512 per symmetry {:.2}", p0 as f64 / wl, p1 as f64 / wl, p2 as f64 / wl, p3 as f64 / wl, p4 as f64 / wl); }
    Ok(())
}

// G2048_STEPS: the chance layer of form c with the centre order, step by step (each step synchronised alone, best of REPS), then the
// whole chain without waits as src/fastgpu.rs runs it, and the chain with the histogram counted inside the insert (ch_insert_ch, no
// ch_hist); the combine output of both chains compared node by node
#[allow(clippy::too_many_arguments)]
fn steps_bench(cu: &Cuda, ks: &[g2048::cuda::Kernel], reqs: &[Vec<u64>], cands: &[usize], reps: usize, dw: g2048::cuda::DevPtr, db: g2048::cuda::DevPtr, dk: g2048::cuda::DevPtr,
               dhv: g2048::cuda::DevPtr, dmine: g2048::cuda::DevPtr, drew: g2048::cuda::DevPtr, dlp: g2048::cuda::DevPtr, dlp2: g2048::cuda::DevPtr, dcount: g2048::cuda::DevPtr,
               dhist: g2048::cuda::DevPtr, dtot: g2048::cuda::DevPtr, dcnt: g2048::cuda::DevPtr, dtot2: g2048::cuda::DevPtr, del: g2048::cuda::DevPtr, dout: g2048::cuda::DevPtr)
               -> anyhow::Result<([f64; 8], f64, f64, usize)> {
    let spec: u32 = 4 | (5 << 4) | (6 << 8) | (9 << 12) | (10 << 16);
    let (mut st, mut ca, mut cb, mut bad) = ([0f64; 8], 0f64, 0f64, 0usize);
    for (r, nodes) in reqs.iter().enumerate() { let n = nodes.len(); let ni = n as i32; let cand = cands[r];
        let size = (cand + 1).next_power_of_two().max(1 << 16); let mask = (size - 1) as u32; let gc = ((cand + 127) / 128) as u32;
        let pn = (n + 1023) / 1024 * 1024; let ne2 = (cand / 4) as i32; let gn = ((n + 127) / 128) as u32; let ge = ((ne2 as usize + 127) / 128) as u32;
        cu.upload(db, nodes)?;
        // step q of the chain; fused: the histogram is zeroed before the insert and counted inside it
        let step = |q: usize, fused: bool| -> anyhow::Result<()> { match q {
            0 => { cu.zero(dk, size * 8)?; cu.zero(dcount, 8)?; if fused { cu.zero(dhist, (1 << 16) * 4)?; } }
            1 => { cu.zero(dcnt, pn * 4)?; cu.launch(&ks[2], gn, 128, 0, &mut args!(db, ni, dcnt))?;
                   cu.launch(&ks[3], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[4], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
                   cu.launch(&ks[5], gn, 128, 0, &mut args!(db, ni, dcnt, del))?; }
            2 => { if fused { cu.launch(&ks[14], ge, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount, dhist, spec))?; }
                   else { cu.launch(&ks[6], ge, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount))?; } }
            3 => { if !fused { cu.zero(dhist, (1 << 16) * 4)?; cu.launch(&ks[7], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec))?; } }
            4 => { cu.launch(&ks[3], 64, 1024, 0, &mut args!(dhist, dtot))?; cu.launch(&ks[4], 64, 1024, 0, &mut args!(dhist, dtot))?; }
            5 => { cu.launch(&ks[8], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec, dlp2))?; }
            6 => { cu.launch(&ks[9], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?; }
            _ => { cu.launch(&ks[10], gn, 128, 0, &mut args!(dw, db, dout, ni, dhv, dmine, drew))?; } } Ok(()) };
        let mut bs = [f64::MAX; 8];
        for _ in 0..reps + 1 { for q in 0..8 { cu.sync()?; let t = Instant::now(); step(q, false)?; cu.sync()?; bs[q] = bs[q].min(t.elapsed().as_secs_f64()); } }
        for q in 0..8 { st[q] += bs[q]; }
        let mut refo = vec![0f32; n]; cu.download(dout, &mut refo)?;
        for fused in [false, true] { let mut b = f64::MAX;
            for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now(); for q in 0..8 { step(q, fused)?; } cu.sync()?; b = b.min(t.elapsed().as_secs_f64()); }
            if fused { cb += b; let mut o = vec![0f32; n]; cu.download(dout, &mut o)?; bad += o.iter().zip(&refo).filter(|(x, y)| x.to_bits() != y.to_bits()).count(); } else { ca += b; } } }
    Ok((st, ca, cb, bad))
}

// valorder_bench NET NETNAME NODEDUMP 0 xreq: on a dump of consecutive requests (G2048_NODEDUMPEVERY=1), how many of the distinct
// leaves of a request were already leaves of one of the W requests before it (the bound of a value cache on the card across
// requests), by W; and how many leaves of a request remain up to symmetry. CPU only; the network is not loaded.
fn xreq(d: &[u64]) -> anyhow::Result<()> {
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0;
    while i < d.len() { let n = d[i] as usize; reqs.push(d[i + 1..i + 1 + n].to_vec()); i += 1 + n; }
    let tb = g2048::board::Tables::new();
    let ws = [1usize, 2, 4, 8, 16, 32, 64, 128, 256];
    let mut last: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
    let (mut tot, mut counted, mut canon) = (0usize, 0usize, 0usize); let mut hit = vec![0usize; ws.len()];
    let skip = 32.min(reqs.len() / 4);   // the first requests have no history; they set it only
    for (r, nodes) in reqs.iter().enumerate() {
        let mut l: Vec<u64> = vec![];
        for &b in nodes { for c in 0..16 { if (b >> (4 * c)) & 0xF != 0 { continue; } for t in 1..=2u64 { let s = b | (t << (4 * c));
            for dd in 0..4 { let (x, _) = tb.mv(s, dd); if x != s { l.push(x); } } } } }
        l.sort_unstable(); l.dedup(); tot += l.len();
        if r >= skip { counted += l.len();
            let mut cs: Vec<u64> = l.iter().map(|&x| g2048::net::syms(x).into_iter().min().unwrap()).collect(); cs.sort_unstable(); cs.dedup(); canon += cs.len();
            for &x in &l { if let Some(&p) = last.get(&x) { let age = r - p as usize; for (q, &w) in ws.iter().enumerate() { if age <= w { hit[q] += 1; } } } } }
        for &x in &l { last.insert(x, r as u32); } }
    println!("{} consecutive requests, {} distinct leaves ({:.0} a request); counted from request {}: {} leaves", reqs.len(), tot, tot as f64 / reqs.len() as f64, skip, counted);
    println!("up to symmetry inside a request: {:.4} of the distinct leaves remain", canon as f64 / counted as f64);
    for (q, &w) in ws.iter().enumerate() { println!("seen in the {w:>3} requests before: {:.4} of the distinct leaves", hit[q] as f64 / counted as f64); }
    Ok(())
}

#[repr(C)] #[derive(Clone, Copy)] struct PrevT { k: u64, v: u64, mask: u32, on: u32 }
// valorder_bench NET NETNAME SEQDUMP REPS cache: the chance layer of form c with the centre order on consecutive requests
// (G2048_NODEDUMPEVERY=1), without and with the value cache across the last 4 requests (ch_lookup, crate2 kernels/valbench.cu).
// Both chains are timed whole (best of REPS, the old tables are only read, so a repeat sees the same state); the combine output
// of the cached chain is compared with the plain one node by node. G2048_CACHEW = how many old tables (0 to 4, default 4).
fn cache_bench(a: &[String], d: &[u64], reps: usize) -> anyhow::Result<()> {
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0;
    while i < d.len() { let n = d[i] as usize; reqs.push(d[i + 1..i + 1 + n].to_vec()); i += 1 + n; }
    let wmax: usize = std::env::var("G2048_CACHEW").ok().and_then(|v| v.parse().ok()).unwrap_or(4).min(4);
    let net = Net::load(&a[1], &a[2]);
    let pats: Vec<String> = patterns(&a[2]).iter().map(|s| s.to_string()).collect();
    let cu = Cuda::open()?;
    let c = |f: &str| std::fs::read_to_string(format!("{}/kernels/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let src = c("td.cu").replace("#include \"board.cuh\"", &c("board.cuh")) + &c("fastleaf.cu") + &c("valbench.cu");
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut opts = vec![format!("-DTS={}", pats[0].len()), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                        format!("-DSTAGES={}", net.stages), "-DLOADW=__ldg".into(), "-fmad=false".into()];
    for (e, dn) in [("G2048_SUMSPLIT", "SUMSPLIT"), ("G2048_TIGHT", "TIGHT"), ("G2048_TMAP", "TMAP")] { if let Ok(v) = std::env::var(e) { opts.push(format!("-D{dn}={v}")); } }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let names = ["ch_ecnt", "ch_scan_a", "ch_scan_b", "ch_elist", "ch_insert_c", "ch_hist", "ch_scatter", "ch_value_p", "ch_combine_p", "ch_lookup"];
    let ks = cu.compile(&src, &names, &o)?;
    let dw = cu.alloc(net.w.len() * 4)?; cu.upload(dw, &net.w[..])?;
    let maxn = reqs.iter().map(|r| r.len()).max().unwrap();
    let cands: Vec<usize> = reqs.iter().map(|r| r.iter().map(|&x| 8 * g2048::board::count_empty(x) as usize).sum()).collect();
    let sizes: Vec<usize> = cands.iter().map(|&c| (c + 1).next_power_of_two().max(1 << 16)).collect();
    let maxs = *sizes.iter().max().unwrap(); let padn = (maxn + 1023) / 1024 * 1024;
    let mut tk = vec![]; let mut tv = vec![]; for _ in 0..5 { tk.push(cu.alloc(maxs * 8)?); tv.push(cu.alloc(maxs * 4)?); }
    println!("{} requests; tables of up to {} slots: {} MB for the 5 kept tables", reqs.len(), maxs, 5 * maxs * 12 >> 20);
    let (db, dmine, drew, dlp, dlp2, dmiss, dcount, dmc) = (cu.alloc(maxn * 8)?, cu.alloc(maxn * 128 * 4)?, cu.alloc(maxn * 128 * 4)?, cu.alloc(maxs * 4)?, cu.alloc(maxs * 4)?, cu.alloc(maxs * 4)?, cu.alloc(8)?, cu.alloc(8)?);
    let (dhist, dtot, dcnt, dtot2, del, dout) = (cu.alloc((1 << 16) * 4)?, cu.alloc(1024 * 4)?, cu.alloc(padn * 4)?, cu.alloc(1024 * 4)?, cu.alloc(maxs * 4)?, cu.alloc(maxn * 4)?);
    let spec: u32 = 4 | (5 << 4) | (6 << 8) | (9 << 12) | (10 << 16);
    let (mut ta, mut tb, mut bad, mut leaves, mut hits, mut counted) = (0f64, 0f64, 0usize, 0u64, 0u64, 0usize);
    let skip = 8;
    for (r, nodes) in reqs.iter().enumerate() { let n = nodes.len(); let ni = n as i32; let cand = cands[r]; let size = sizes[r]; let mask = (size - 1) as u32;
        let gc = ((cand + 127) / 128) as u32; let pn = (n + 1023) / 1024 * 1024; let ne2 = (cand / 4) as i32; let gn = ((n + 127) / 128) as u32;
        let ge = ((ne2 as usize + 127) / 128).max(1) as u32; let cur = r % 5; let (dk, dhv) = (tk[cur], tv[cur]);
        let mut prev = [PrevT { k: 0, v: 0, mask: 0, on: 0 }; 4];
        for q in 0..wmax { if r > q { let t = (r - 1 - q) % 5; prev[q] = PrevT { k: tk[t], v: tv[t], mask: (sizes[r - 1 - q] - 1) as u32, on: 1 }; } }
        cu.upload(db, nodes)?;
        let chain = |cache: bool| -> anyhow::Result<()> {
            cu.zero(dk, size * 8)?; cu.zero(dcount, 8)?; cu.zero(dcnt, pn * 4)?;
            cu.launch(&ks[0], gn, 128, 0, &mut args!(db, ni, dcnt))?;
            cu.launch(&ks[1], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[2], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
            cu.launch(&ks[3], gn, 128, 0, &mut args!(db, ni, dcnt, del))?;
            cu.launch(&ks[4], ge, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount))?;
            let (lst, cnt) = if cache { cu.zero(dmc, 8)?; cu.launch(&ks[9], gc, 128, 0, &mut args!(dk, dhv, dlp, dcount, prev[0], prev[1], prev[2], prev[3], dmiss, dmc))?; (dmiss, dmc) } else { (dlp, dcount) };
            cu.zero(dhist, (1 << 16) * 4)?; cu.launch(&ks[5], gc, 128, 0, &mut args!(dk, lst, cnt, dhist, spec))?;
            cu.launch(&ks[1], 64, 1024, 0, &mut args!(dhist, dtot))?; cu.launch(&ks[2], 64, 1024, 0, &mut args!(dhist, dtot))?;
            cu.launch(&ks[6], gc, 128, 0, &mut args!(dk, lst, cnt, dhist, spec, dlp2))?;
            cu.launch(&ks[7], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, cnt))?;
            cu.launch(&ks[8], gn, 128, 0, &mut args!(dw, db, dout, ni, dhv, dmine, drew))?; Ok(()) };
        let mut ba = f64::MAX; for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now(); chain(false)?; cu.sync()?; ba = ba.min(t.elapsed().as_secs_f64()); }
        let mut refo = vec![0f32; n]; cu.download(dout, &mut refo)?;
        let mut bb = f64::MAX; for _ in 0..reps + 1 { cu.sync()?; let t = Instant::now(); chain(true)?; cu.sync()?; bb = bb.min(t.elapsed().as_secs_f64()); }
        let mut ob = vec![0f32; n]; cu.download(dout, &mut ob)?; bad += ob.iter().zip(&refo).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
        if r >= skip { ta += ba; tb += bb; counted += 1; let mut c1 = [0u32; 2]; cu.download(dcount, &mut c1)?; let mut c2 = [0u32; 2]; cu.download(dmc, &mut c2)?; leaves += c1[0] as u64; hits += (c1[0] - c2[0]) as u64; } }
    println!("from request {skip}: {counted} requests, {:.0} new leaves a request, {:.4} found in the last {wmax} tables", leaves as f64 / counted as f64, hits as f64 / leaves as f64);
    println!("chance layer: plain {:.4} ms a request, with the cache {:.4} ms ({:.3}){}", 1e3 * ta / counted as f64, 1e3 * tb / counted as f64, tb / ta,
             if bad > 0 { format!("  DIFFERENT: {bad} nodes") } else { "  same bits, node by node, in every request".into() });
    Ok(())
}
