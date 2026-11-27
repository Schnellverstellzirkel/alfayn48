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
    let src = c("td.cu").replace("#include \"board.cuh\"", &c("board.cuh")) + &c("fastleaf.cu");
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut opts = vec![format!("-DTS={}", pats[0].len()), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                        format!("-DSTAGES={}", net.stages), "-DLOADW=__ldg".into(), "-fmad=false".into()];
    for (e, dn) in [("G2048_SUMSPLIT", "SUMSPLIT"), ("G2048_TIGHT", "TIGHT"), ("G2048_TMAP", "TMAP")] { if let Ok(v) = std::env::var(e) { opts.push(format!("-D{dn}={v}")); } }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let names = ["ch_insert_q", "ch_insert_p", "ch_ecnt", "ch_scan_a", "ch_scan_b", "ch_elist", "ch_insert_c", "ch_hist", "ch_scatter", "ch_value_p", "ch_combine_p"];
    let ks = cu.compile(&src, &names, &o)?;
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
                if f == 0 && si == 0 { refo = ob; } else if f == 0 { bad_spec[si] += ob.iter().zip(&refo).filter(|(x, y)| x != y).count(); }
                else { bad[f] += ob.iter().zip(&refo).filter(|(x, y)| x != y).count(); } } } }
    let rn = reqs.len() as f64;
    println!("rest of the chance layer after q (bucket order, values, combine): cells 5 6 9 10 {:.3} ms a request, cells 7 6 5 4 {:.3} ms ({}) ",
             1e3 * trest[0] / rn, 1e3 * trest[1] / rn, if bad_spec[1] > 0 { format!("DIFFERENT: {} nodes", bad_spec[1]) } else { "same bits".into() });
    for f in 0..3 { println!("{:<48} insert {:.3} ms a request ({:.3} of q){}", forms[f], 1e3 * tins[f] / rn, tins[f] / tins[0],
        if f == 0 { "  (reference)".to_string() } else if bad[f] > 0 { format!("  DIFFERENT: {} nodes", bad[f]) } else { "  same bits, node by node".to_string() }); }
    Ok(())
}
