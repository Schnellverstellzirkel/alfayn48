// repr_wlbench NET ARCH NODEDUMP [CYCLES] [REPS] (data agent, 2026-11-23): the card's value kernel on the leaves of a
// node dump, in the card's order, with the weights in file order and in the sector layout of src/repr_wperm.rs.
// The kernel is td.cu's value() (same idx4, syms, stage_of, summation order); only the tables the dump reads are on
// the card (a slot per table, so 512 MiB a table), and the one buffer is uploaded again for each layout.
// Checks: the permuted layout gives the same bits as file order on every leaf, and both give the bits of Net::v.
// Prints the summed best kernel time per layout, the best of REPS launches per request, the best over CYCLES cycles.
use g2048::board::{count_empty, Tables};
use g2048::cuda::Cuda;
use g2048::net::{patterns, Net};
use g2048::{args, repr_wperm};
use std::collections::HashMap;
use std::time::Instant;

const KER: &str = r#"
#ifndef WL_SLOT
#define WL_SLOT {0}
#endif
__constant__ int wl_slot[32] = WL_SLOT;
extern "C" __global__ void wl_value(const float *__restrict__ W0, const unsigned long long *__restrict__ keys, float *out, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x; if (i >= n) return;
    u64 b = keys[i];
    const WT *W = W0 + (size_t)wl_slot[stage_of(b)] * NP * T6;
    u64 s[8]; syms(b, s);
    WT v = 0;
    #pragma unroll
    for (int k = 0; k < 8; k++) {
        u32 o[NP]; idx4(s[k], o);
        #pragma unroll
        for (int t = 0; t < NP; t++) v += LOADW(&W[t * T6 + o[t]]);
    }
    out[i] = (float)v;
}
"#;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let cycles: usize = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(3);
    let reps: usize = a.get(5).and_then(|v| v.parse().ok()).unwrap_or(5);
    let net = Net::load(&a[1], &a[2]); let np = net.pats.len(); assert_eq!(net.sh, 24);
    let raw = std::fs::read(&a[3])?; let d: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let t = Tables::new();
    let key = |x: u64| -> u64 { let mut v = 0u64; for c in [5u32, 6, 9, 10] { v = (v << 4) | ((x >> (4 * c)) & 0xF); } v };
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0;
    while i < d.len() { let n = d[i] as usize; i += 1; let part = &d[i..i + n]; i += n;
        let mut seen: HashMap<u64, ()> = HashMap::new(); let mut leaves = vec![];
        for &nd in part { if count_empty(nd) == 0 { continue; } let sp = t.spawned(nd);
            for c in 0..16 { if (nd >> (4 * c)) & 0xF != 0 { continue; }
                for tile in [1u64, 2] { let (bs, _) = t.mv4(&sp, c, tile); let b = nd | tile << (4 * c);
                    for &x in &bs { if x != b && seen.insert(x, ()).is_none() { leaves.push(x); } } } } }
        leaves.sort_by_key(|&x| key(x)); reqs.push(leaves); }
    // the tables the leaves read, one slot each
    let mut tabs: Vec<usize> = reqs.iter().flatten().map(|&x| net.table_of(x)).collect(); tabs.sort_unstable(); tabs.dedup();
    let mut slot = vec![0i32; 32]; for (s, &tb) in tabs.iter().enumerate() { slot[tb] = s as i32; }
    let tot: usize = reqs.iter().map(|r| r.len()).sum();
    println!("{} requests, {tot} leaves, tables {tabs:?} on the card ({} MiB)", reqs.len(), tabs.len() * np * 64);
    // host weights of the slots, in file order and permuted
    let tl = np << 24; let mut wf = vec![0f32; tabs.len() * tl];
    for (s, &tb) in tabs.iter().enumerate() { wf[s * tl..(s + 1) * tl].copy_from_slice(&net.w[tb * tl..(tb + 1) * tl]); }
    let mut wp = vec![0f32; wf.len()];
    for s in 0..tabs.len() { for p in 0..np { let o = s * tl + (p << 24);
        wp[o..o + (1 << 24)].copy_from_slice(&repr_wperm::permute_block(&wf[o..o + (1 << 24)], repr_wperm::OFFB_8X6[p])); } }
    // the kernel: td.cu with the WPERM hook in idx4, as runs/data_wperm.patch puts it in the live file
    let pats: Vec<String> = patterns(&a[2]).iter().map(|s| s.to_string()).collect();
    let c = |f: &str| std::fs::read_to_string(format!("{}/kernels/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let td = c("td.cu").replace("#include \"board.cuh\"", &c("board.cuh"));
    let hook = "        o[p] = i;\n#endif";
    assert_eq!(td.matches(hook).count(), 1, "td.cu: the idx4 line moved");
    let td = td.replace(hook, "#ifdef WPERM\n        o[p] = wperm(i, p);\n#else\n        o[p] = i;\n#endif\n#endif");
    let src = format!("{}{}{}", repr_wperm::WPERM_CU, td, KER);
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut base = vec![format!("-DTS={}", pats[0].len()), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
        format!("-DSTAGES={}", net.stages), "-DLOADW=__ldg".into(), "-fmad=false".into(),
        format!("-DWL_SLOT={{{}}}", slot.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))];
    for (e, dn) in [("G2048_SUMSPLIT", "SUMSPLIT"), ("G2048_TIGHT", "TIGHT"), ("G2048_TMAP", "TMAP")] { if let Ok(v) = std::env::var(e) { base.push(format!("-D{dn}={v}")); } }
    let mut popt = base.clone(); popt.extend(repr_wperm::opts(np));
    let cu = Cuda::open()?;
    let bo: Vec<&str> = base.iter().map(|s| s.as_str()).collect(); let po: Vec<&str> = popt.iter().map(|s| s.as_str()).collect();
    // control: the permuting code with the identity layout (offset bits 0, 1, 2 for every tuple) on the file-order weights,
    // so a speed change of the code itself (registers, scheduling) is told apart from the layout
    let mut iopt = base.clone(); iopt.push("-DWPERM".into()); iopt.push(format!("-DWPERM_B={{{}}}", vec!["0,1,2"; np].join(",")));
    let io: Vec<&str> = iopt.iter().map(|s| s.as_str()).collect();
    // register mode (WL_REGS=64,96,128): the file-order kernel with only --maxrregcount changed, against the live compile
    if let Ok(rl) = std::env::var("WL_REGS") {
        let ns: Vec<u32> = rl.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let k0 = cu.compile(&src, &["wl_value"], &bo)?;
        let mut ks = vec![]; for &n in &ns { let mut o = base.clone(); o.push(format!("--maxrregcount={n}")); let oo: Vec<&str> = o.iter().map(|s| s.as_str()).collect(); ks.push(cu.compile(&src, &["wl_value"], &oo)?); }
        println!("registers and spill bytes: live {:?}, {}", cu.regs(&k0[0]), ns.iter().zip(&ks).map(|(n, k)| format!("max {n} {:?}", cu.regs(&k[0]))).collect::<Vec<_>>().join(", "));
        let maxm = reqs.iter().map(|r| r.len()).max().unwrap();
        let dw = cu.alloc(wf.len() * 4)?; let dk = cu.alloc(maxm * 8)?; let dv = cu.alloc(maxm * 4)?;
        cu.upload(dw, &wf[..])?;
        let pass = |k: &g2048::cuda::Kernel, best: &mut Vec<f64>, vals: &mut Vec<Vec<u32>>| -> anyhow::Result<()> {
            for (r, leaves) in reqs.iter().enumerate() { let n = leaves.len() as i32; cu.upload(dk, leaves)?; let g = ((leaves.len() + 127) / 128) as u32;
                for _ in 0..reps + 1 { cu.sync()?; let t0 = Instant::now(); cu.launch(k, g, 128, 0, &mut args!(dw, dk, dv, n))?; cu.sync()?; best[r] = best[r].min(t0.elapsed().as_secs_f64()); }
                let mut hv = vec![0f32; leaves.len()]; cu.download(dv, &mut hv)?; vals[r] = hv.iter().map(|x| x.to_bits()).collect(); }
            Ok(()) };
        let mut b0 = vec![f64::MAX; reqs.len()]; let mut v0 = vec![vec![]; reqs.len()];
        let mut bs = vec![vec![f64::MAX; reqs.len()]; ns.len()]; let mut vs = vec![vec![vec![]; reqs.len()]; ns.len()];
        for cy in 0..cycles {
            pass(&k0[0], &mut b0, &mut v0)?; for j in 0..ns.len() { pass(&ks[j][0], &mut bs[j], &mut vs[j])?; }
            let s0: f64 = b0.iter().sum();
            println!("cycle {cy}: live {:.3} ms a request; {}", 1e3 * s0 / reqs.len() as f64, ns.iter().zip(&bs).map(|(n, b)| { let s: f64 = b.iter().sum(); format!("max {n} {:.3} ({:.4})", 1e3 * s / reqs.len() as f64, s / s0) }).collect::<Vec<_>>().join(", "));
        }
        for j in 0..ns.len() { let d: usize = v0.iter().zip(&vs[j]).map(|(x, y)| x.iter().zip(y).filter(|(a, b)| a != b).count()).sum(); println!("bits: max {} against live {d} of {tot} leaves differ", ns[j]); }
        let cpu: usize = reqs.iter().zip(&v0).map(|(l, v)| l.iter().zip(v).step_by(97).filter(|(&x, &b)| net.v(x).to_bits() != b).count()).sum();
        println!("bits: live against Net::v {cpu} of {} sampled differ", tot / 97);
        return Ok(());
    }
    let kf = cu.compile(&src, &["wl_value"], &bo)?; let kp = cu.compile(&src, &["wl_value"], &po)?; let ki = cu.compile(&src, &["wl_value"], &io)?;
    println!("registers and spill bytes: file order {:?}, permuted {:?}, identity control {:?}", cu.regs(&kf[0]), cu.regs(&kp[0]), cu.regs(&ki[0]));
    let maxm = reqs.iter().map(|r| r.len()).max().unwrap();
    let dw = cu.alloc(wf.len() * 4)?; let dk = cu.alloc(maxm * 8)?; let dv = cu.alloc(maxm * 4)?;
    // one pass: every request, best of reps; returns the summed best time and the values
    let pass = |k: &g2048::cuda::Kernel, best: &mut Vec<f64>, vals: &mut Vec<Vec<u32>>| -> anyhow::Result<()> {
        for (r, leaves) in reqs.iter().enumerate() { let n = leaves.len() as i32; cu.upload(dk, leaves)?; let g = ((leaves.len() + 127) / 128) as u32;
            for _ in 0..reps + 1 { cu.sync()?; let t0 = Instant::now(); cu.launch(k, g, 128, 0, &mut args!(dw, dk, dv, n))?; cu.sync()?; best[r] = best[r].min(t0.elapsed().as_secs_f64()); }
            let mut hv = vec![0f32; leaves.len()]; cu.download(dv, &mut hv)?; vals[r] = hv.iter().map(|x| x.to_bits()).collect(); }
        Ok(()) };
    let (mut bf, mut bp) = (vec![f64::MAX; reqs.len()], vec![f64::MAX; reqs.len()]);
    let (mut vf, mut vp) = (vec![vec![]; reqs.len()], vec![vec![]; reqs.len()]);
    let mut bi = vec![f64::MAX; reqs.len()]; let mut vi = vec![vec![]; reqs.len()];
    for cy in 0..cycles {
        cu.upload(dw, &wf[..])?; pass(&kf[0], &mut bf, &mut vf)?; pass(&ki[0], &mut bi, &mut vi)?;
        cu.upload(dw, &wp[..])?; pass(&kp[0], &mut bp, &mut vp)?;
        let (sf, sp, si): (f64, f64, f64) = (bf.iter().sum(), bp.iter().sum(), bi.iter().sum());
        println!("cycle {cy}: file order {:.3} ms a request, identity control {:.3}, permuted {:.3}; ratios to file order: control {:.4}, permuted {:.4}", 1e3 * sf / reqs.len() as f64, 1e3 * si / reqs.len() as f64, 1e3 * sp / reqs.len() as f64, si / sf, sp / sf);
    }
    let dci: usize = vf.iter().zip(&vi).map(|(x, y)| x.iter().zip(y).filter(|(a, b)| a != b).count()).sum();
    println!("bits: identity control against file order {dci} differ");
    let diff: usize = vf.iter().zip(&vp).map(|(x, y)| x.iter().zip(y).filter(|(a, b)| a != b).count()).sum();
    let cpu: usize = reqs.iter().zip(&vf).map(|(l, v)| l.iter().zip(v).step_by(97).filter(|(&x, &b)| net.v(x).to_bits() != b).count()).sum();
    println!("bits: permuted against file order {diff} of {tot} leaves differ; file order against Net::v {cpu} of {} sampled differ", tot / 97);
    println!("per request ratios: {}", bf.iter().zip(&bp).map(|(f, p)| format!("{:.3}", p / f)).collect::<Vec<_>>().join(" "));
    Ok(())
}
