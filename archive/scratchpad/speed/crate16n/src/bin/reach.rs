//! reach SPEC: how many states of a frame can be reached from its empty region (one spawned tile) by moves that stay
//! in the frame. Forward pass by layers of the half-sum with one bit per state. Prints the reachable share per
//! band of layers and in all. A table stored by rank spends its bits on every state, reachable or not.
use g2048::{board::Tables, tb::Tb};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tb = Tb::load(&a[1], usize::MAX); let t = Tables::new(); let np = tb.cbs.len();
    let total: usize = np * tb.lsize.iter().sum::<usize>();
    let bits = |h: usize| vec![0u64; (np * tb.lsize[h] + 63) / 64];
    let mut cur = bits(1); let mut nxt = bits(2); let mut nn = bits(3);
    let set = |v: &mut Vec<u64>, i: usize| v[i / 64] |= 1 << (i % 64);
    // seeds: one tile 2 (layer 1) or 4 (layer 2) in each free cell of each placement
    for p in 0..np { for (j, _) in tb.free[p].iter().enumerate() { for (tile, lay) in [(1u8, 1usize), (2u8, 2usize)] {
        if (tile as usize) >= tb.capj[j] { continue; }
        let mut d = [0u8; 16]; d[j] = tile; let r = p * tb.lsize[lay] + tb.rank(&d, lay);
        if lay == 1 { set(&mut cur, r) } else { set(&mut nxt, r) } } } }
    let (mut reach, mut seen_tot) = (0usize, 0usize); let mut band = (0usize, 0usize); let hlast = tb.hmax;
    println!("{} placements, {} free cells, {} states", np, tb.n, total);
    for h in 1..=hlast {
        let l = tb.lsize[h]; if l == 0 && cur.iter().all(|&x| x == 0) { cur = std::mem::replace(&mut nxt, std::mem::replace(&mut nn, bits((h + 3).min(tb.hmax + 2)))); continue; }
        let list = tb.layer(h); let mut cnt = 0usize;
        for p in 0..np { for li in 0..l { let i = p * l + li; if cur[i / 64] >> (i % 64) & 1 == 0 { continue; }
            cnt += 1; let b = tb.board(p, list[li] as usize);
            for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; }
                let Some((p2, x2, _)) = tb.norm(x) else { continue };
                let (mut dg, hh) = tb.digits(p2, x2); debug_assert_eq!(hh, h);
                for j in 0..tb.n { if dg[j] != 0 { continue; }
                    dg[j] = 1; if 1 < tb.capj[j] { let r = p2 * tb.lsize[h + 1] + tb.rank(&dg, h + 1); set(&mut nxt, r); }
                    dg[j] = 2; if 2 < tb.capj[j] { let r = p2 * tb.lsize[h + 2] + tb.rank(&dg, h + 2); set(&mut nn, r); }
                    dg[j] = 0; } } } }
        reach += cnt; seen_tot += np * l; band.0 += cnt; band.1 += np * l;
        if h % (hlast / 12).max(1) == 0 || h == hlast { println!("  layers up to {h}: reachable {} of {} in this band ({:.2}%), {:.2}% so far", band.0, band.1, 100.0 * band.0 as f64 / band.1.max(1) as f64, 100.0 * reach as f64 / seen_tot.max(1) as f64); band = (0, 0); }
        cur = std::mem::replace(&mut nxt, std::mem::replace(&mut nn, bits((h + 3).min(tb.hmax + 2))));
    }
    println!("reachable: {} of {} states ({:.2}%)", reach, total, 100.0 * reach as f64 / total as f64);
}
