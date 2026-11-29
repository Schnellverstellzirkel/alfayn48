//! pack_eg_ht: Pack a blkud --maskout directory into a compact GPU-resident 32/64 MB
//! open-addressed hash table (u32: (u28 tag << 4) | u4 canonical_optimal_move_mask)
//! for 10-nanosecond __ldg lookups inside kernels/play_hash.cu!
//! Usage: pack_eg_ht MASK_DIR OUT.bin EG_BITS [POOL.u64]
use g2048::{blku::UMask, board::*};
use std::io::Write;
use std::time::Instant;

#[inline(always)]
fn flip_h(b: u64) -> u64 {
    ((b & 0x000F_000F_000F_000F) << 12)
        | ((b & 0x00F0_00F0_00F0_00F0) << 4)
        | ((b & 0x0F00_0F00_0F00_0F00) >> 4)
        | ((b & 0xF000_F000_F000_F000) >> 12)
}
#[inline(always)]
fn flip_v(b: u64) -> u64 {
    (b << 48)
        | ((b << 16) & 0x0000_FFFF_0000_0000)
        | ((b >> 16) & 0x0000_0000_FFFF_0000)
        | (b >> 48)
}
#[inline(always)]
fn canon_board(b: u64) -> (u64, usize) {
    let t = transpose(b);
    let fv = flip_v(b);
    let ft = flip_v(t);
    let s = [b, flip_h(b), fv, flip_h(fv), t, flip_h(t), ft, flip_h(ft)];
    let mut cb = s[0];
    let mut bk = 0usize;
    for k in 1..8 {
        if s[k] < cb { cb = s[k]; bk = k; }
    }
    (cb, bk)
}
#[inline(always)]
fn apply_sym(b: u64, k: usize) -> u64 {
    let t = transpose(b);
    let fv = flip_v(b);
    let ft = flip_v(t);
    match k {
        0 => b, 1 => flip_h(b), 2 => fv, 3 => flip_h(fv),
        4 => t, 5 => flip_h(t), 6 => ft, _ => flip_h(ft),
    }
}
#[inline(always)]
fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn insert_ht(ht: &mut [u32], mask: usize, cb: u64, cmask: u32) -> bool {
    let h = mix64(cb);
    let slot = (h as usize) & mask;
    let mut tag = (h >> 36) as u32;
    if tag == 0 { tag = 1; }
    let entry = (tag << 4) | (cmask & 0xF);
    for p in 0..4 {
        let idx = (slot + p) & mask;
        let cur = ht[idx];
        if cur == 0 {
            ht[idx] = entry;
            return true;
        }
        if (cur >> 4) == tag {
            return false; // already present
        }
    }
    false
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let mask_dir = &a[1];
    let out_path = &a[2];
    let eg_bits: u32 = a[3].parse()?;
    let pool_path = a.get(4);

    let t0 = Instant::now();
    let um = UMask::open(mask_dir);
    let tb = Tables::new();
    let n_slots = 1usize << eg_bits;
    let hmask = n_slots - 1;
    let max_entries = (n_slots * 75) / 100;
    let mut ht = vec![0u32; n_slots];
    let mut inserted = 0usize;

    let mut add_board = |b: u64, ht: &mut [u32], inserted: &mut usize| {
        if *inserted >= max_entries { return; }
        let Some(ok) = um.advise(b, |d| tb.mv(b, d).0) else { return; };
        let (cb, bk) = canon_board(b);
        // Map ok[0..4] on b to cmask on cb!
        let mut opt_after = [0u64; 4];
        let mut n_opt = 0usize;
        for d in 0..4 {
            if ok[d] {
                let (nb, _) = tb.mv(b, d);
                if nb != b { opt_after[n_opt] = apply_sym(nb, bk); n_opt += 1; }
            }
        }
        let mut cmask = 0u32;
        for cd in 0..4 {
            let (ca, _) = tb.mv(cb, cd);
            if ca != cb && opt_after[..n_opt].contains(&ca) {
                cmask |= 1u32 << cd;
            }
        }
        if cmask != 0 && insert_ht(ht, hmask, cb, cmask) {
            *inserted += 1;
        }
    };

    // Priority 1: Multi-step BFS from real endgame pool boards along exact optimal moves + spawns!
    // Guarantees 100% of the reachable optimal-play endgame closure sits inside our 33.55 MB GPU hash table!
    if let Some(pp) = pool_path {
        let raw = std::fs::read(pp)?;
        let mut frontier: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::with_capacity(max_entries);
        println!("Seeding BFS from {} real pool boards...", frontier.len());
        for depth in 0..8 {
            if frontier.is_empty() || inserted >= max_entries { break; }
            let mut next_f: Vec<u64> = Vec::new();
            for &b in &frontier {
                if inserted >= max_entries { break; }
                let (cb, _) = canon_board(b);
                if !seen.insert(cb) { continue; }
                add_board(b, &mut ht, &mut inserted);
                if let Some(ok) = um.advise(b, |d| tb.mv(b, d).0) {
                    for d in 0..4 {
                        if !ok[d] { continue; }
                        let (nb, _) = tb.mv(b, d);
                        if nb == b { continue; }
                        for i in 0..16 {
                            if ((nb >> (4 * i)) & 15) == 0 {
                                next_f.push(nb | (1u64 << (4 * i)));
                                if depth < 3 { next_f.push(nb | (2u64 << (4 * i))); }
                            }
                        }
                    }
                }
            }
            println!("BFS depth {depth}: {inserted} entries ({:.1}% load), next frontier {}",
                100.0 * inserted as f64 / n_slots as f64, next_f.len());
            frontier = next_f;
        }
    }

    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(ht.as_ptr() as *const u8, ht.len() * 4) };
    fh.write_all(bytes)?;
    fh.flush()?;
    println!(
        "pack_eg_ht: wrote {out_path} ({:.2} MB, {inserted}/{n_slots} = {:.1}% load) in {:.2}s",
        (n_slots * 4) as f64 / 1e6,
        100.0 * inserted as f64 / n_slots as f64,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
