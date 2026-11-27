//! ngtest: checks ngrank against brute force (every content of every layer, through blkt's ranking)
use g2048::{blkt::Blk, ngrank::NgRank};
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let (n, g, hcap) = (a[0], a[1], a[2]);
    let x = Blk::new(4, g, 16 - n, Some(vec![((1u32 << 16) - 1) & !((1u32 << n) - 1)]), false); let ng = NgRank::new(n, g, hcap.min(x.hmax));
    let (mut tot, mut nog) = (0u64, 0u64);
    for h in 0..=hcap.min(x.hmax) { let mut cnt = 0usize; let mut seen = vec![false; ng.len(h)];
        for p in 0..x.len(h) { let c = x.unrank(h, p); tot += 1; let gap = ng.levels(c) != (1 << (g - 1)) - 1;
            match ng.rank(h, c) { None => assert!(gap, "h {h} c {c:x} no gap but no rank"), Some(k) => { assert!(!gap); assert!(k < seen.len() && !seen[k], "h {h} c {c:x} rank {k}"); seen[k] = true; assert_eq!(ng.unrank(h, k), c); cnt += 1; } } }
        assert_eq!(cnt, ng.len(h), "h {h}"); nog += cnt as u64; }
    println!("ngtest n {n} g {g} hcap {hcap}: {tot} contents, {nog} without a gap, ranks and unranks agree");
}
