//! repr_envidx FILE: write FILE.eix, the sidecar of the on-demand envelope reader (src/repr_env.rs), after the full check
//! of the records. repr_envidx FILE check STEP: compare EnvLazy::get with the old binary search of luck.rs on every
//! STEP-th record of the file, on a changed copy of each of these boards, and on random boards (data agent, 2026-11-21).
use g2048::repr_env::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let p = &a[1];
    if a.len() < 3 {
        let t = std::time::Instant::now(); let o = build_index(p); std::fs::write(format!("{p}.eix"), &o).unwrap();
        println!("repr_envidx: {p}.eix written, {} bytes, {:.1} s", o.len(), t.elapsed().as_secs_f64()); return;
    }
    let step: usize = a[3].parse().unwrap();
    let e = EnvLazy::open(p).expect("no matching sidecar"); let v = g2048::repr_env::map_lazy(p); let n = v.len() / 9;
    let bd = |k: usize| u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap());
    let old = |b: u64, sum: u64| -> Option<usize> { let (s0, st) = (e.s0, &e.st);
        if sum < s0 { return None; } let l = ((sum - s0) / 2) as usize; if l + 1 >= st.len() { return None; }
        let (mut lo, mut hi) = (st[l], st[l + 1]);
        while lo < hi { let m = (lo + hi) / 2; let x = bd(m); if x == b { return Some(v[9 * m + 8] as usize); } if x < b { lo = m + 1; } else { hi = m; } }
        None };
    let (mut c, mut hit, mut bad) = (0u64, 0u64, 0u64); let mut r = 0x9E3779B97F4A7C15u64;
    let mut test = |b: u64| { let s = g2048::net::tile_sum(b); let (x, y) = (old(b, s), e.get(b, s)); c += 1; if x.is_some() { hit += 1; } if x != y { bad += 1; } };
    for k in (0..n).step_by(step) { let b = bd(k); test(b);
        r ^= r << 13; r ^= r >> 7; r ^= r << 17; let i = (r % 16) as u32 * 4; test(b ^ (1u64 << i));   // one cell changed
        test(b.wrapping_add(1)); test(b.wrapping_sub(1)); test(r & 0x7777_7777_7777_7777); }
    println!("repr_envidx check: {c} boards, {hit} in the table, {bad} differences");
    assert_eq!(bad, 0);
}
