//! repr_far (data agent, 2026-11-22): checks and times src/repr_far.rs on trace boards.
//!   repr_far cpu TRACE LO HI     the fast form against search::far_excess and search's lv arithmetic, and ns per leaf of each
//!   repr_far gpu TRACE LO HI     FAR_CU on the card against the CPU leaf_far, bit for bit, for C in 0.005, 0.02, 0.1 and K 2, 3
use g2048::repr_far::*;
use g2048::repr_trace::read_any;
fn boards(f: &str, lo: u64, hi: u64) -> Vec<u64> {
    let mut v: Vec<u64> = read_any(f).into_iter().filter(|&x| x != 0).collect(); v.sort_unstable(); v.dedup();
    let band: Vec<u64> = v.iter().copied().filter(|&x| { let s = tile_sum(x); s >= lo && s < hi }).collect();
    let mut o = band; let step = (v.len() / 500_000).max(1); o.extend(v.iter().step_by(step)); o }
fn vals(n: usize) -> Vec<f32> { let mut s = 0x2545F4914F6CDD1Du64; (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17;
    let u = (s >> 40) as f32 / (1u64 << 24) as f32; if s & 7 == 0 { -1e4 * u } else { 4e5 * u + (s & 0xFF) as f32 * 0.37 } }).collect() }
// search::lv's LEAFFAR arm as written there
fn lv_ref(x: u64, v: f32, c: f32, k: u64, lo: u64, hi: u64) -> f32 { let s: u64 = (0..16).map(|i| { let r = (x >> (4 * i)) & 15; if r == 0 { 0 } else { 1u64 << r } }).sum();
    if s >= lo && s < hi { v - c * v.abs() * g2048::search::far_excess(x, k) as f32 } else { v } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let bs = boards(&a[2], lo, hi); let vs = vals(bs.len()); println!("{}: {} boards ({} in [{lo}, {hi}))", a[2], bs.len(), bs.iter().filter(|&&x| { let s = tile_sum(x); s >= lo && s < hi }).count());
    match a[1].as_str() {
        "cpu" => {
            let mut bad = 0; for &x in &bs { for k in [2u64, 3] { if far_excess(x, k) != g2048::search::far_excess(x, k) { bad += 1; } } }
            for (&x, &v) in bs.iter().zip(&vs) { for c in [0.005f32, 0.02] { if leaf_far(x, v, c, 2, lo, hi).to_bits() != lv_ref(x, v, c, 2, lo, hi).to_bits() { bad += 1; } } }
            println!("  mismatches {bad}");
            let n = bs.len() as f64;
            let t = |name: &str, f: &dyn Fn(u64, f32) -> f32| { let mut best = f64::MAX; let mut acc = 0f64;
                for _ in 0..7 { let s = std::time::Instant::now(); for (&x, &v) in bs.iter().zip(&vs) { acc += f(std::hint::black_box(x), v) as f64; } best = best.min(s.elapsed().as_nanos() as f64 / n); }
                println!("  {name:<40} {best:6.2} ns per leaf (check {acc:.6e})"); };
            t("search.rs LEAFFAR (sum + far_excess)", &|x, v| lv_ref(x, v, 0.02, 2, lo, hi));
            t("repr_far::leaf_far", &|x, v| leaf_far(x, v, 0.02, 2, lo, hi));
            t("repr_far::far_excess alone", &|x, _| far_excess(x, 2) as f32);
            t("repr_far::tile_sum alone", &|x, _| tile_sum(x) as f32);
        }
        "gpu" => {
            use g2048::cuda::Cuda; use g2048::args;
            let cu = Cuda::open().unwrap(); let n = bs.len();
            let (dx, dv, do_) = (cu.alloc(n * 8).unwrap(), cu.alloc(n * 4).unwrap(), cu.alloc(n * 4).unwrap());
            cu.upload(dx, &bs).unwrap(); cu.upload(dv, &vs).unwrap();
            let src = format!("typedef unsigned long long u64; typedef unsigned int u32;\n{FAR_CU}\nextern \"C\" __global__ void far_t(const u64 *x, const float *v, float *o, int n) {{ int i = blockIdx.x * blockDim.x + threadIdx.x; if (i < n) o[i] = leaf_far(x[i], v[i]); }}\n");
            let mut tot = 0;
            for c in [0.005f32, 0.02, 0.1] { for k in [2u64, 3] {
                std::env::set_var("G2048_LEAFFAR", format!("{c}:{k}:{lo}:{hi}")); let mut opts = far_opts().unwrap(); opts.push("-fmad=false".into());
                let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect(); let ks = cu.compile(&src, &["far_t"], &o).unwrap();
                let ni = n as i32; cu.launch(&ks[0], ((n + 255) / 256) as u32, 256, 0, &mut args!(dx, dv, do_, ni)).unwrap(); cu.sync().unwrap();
                let mut out = vec![0f32; n]; cu.download(do_, &mut out).unwrap();
                let bad = (0..n).filter(|&i| out[i].to_bits() != leaf_far(bs[i], vs[i], c, k, lo, hi).to_bits()).count();
                let moved = (0..n).filter(|&i| out[i] != vs[i]).count(); tot += bad;
                println!("  C {c} K {k}: {bad} of {n} differ from the CPU in any bit; the term moved {moved} values"); } }
            println!("  total mismatches {tot}");
        }
        _ => panic!("cpu | gpu"),
    }
}
