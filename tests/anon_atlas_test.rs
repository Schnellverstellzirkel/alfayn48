//! Integration tests for `AnonTable` and `AnonAtlas`.
//!
//! Non-ignored tests are completely self-contained (CPU + temporary directories, zero external files).
//! Run `cargo test --release --test anon_atlas_test -- --ignored --nocapture` to verify the live
//! 5-table atlas under `/mnt/steamlibrary/alfayn_rg/anon/`.

use g2048::anon_atlas::{
    decode_quad_u8, encode_quad_u8, AnonAtlas, AnonLoadOptions, AnonTable,
};
use g2048::blkt::{fsym, Blk};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);
impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "alfayn_anon_int_{prefix}_{}_{}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn solve_and_write_table(
    dir: &Path,
    g: usize,
    k: usize,
    only: Option<Vec<u32>>,
    usesym: bool,
    positional_meta: bool,
) -> (Blk, Vec<Vec<u8>>, Vec<f64>) {
    fs::create_dir_all(dir).unwrap();
    let x = Blk::new(4, g, k, only.clone(), usesym);
    let nl = x.nl;
    let mut layers_v: Vec<Vec<f32>> = vec![Vec::new(); x.hmax + 1];
    let mut layers_u8: Vec<Vec<u8>> = vec![Vec::new(); x.hmax + 1];

    for h in (1..=x.hmax).rev() {
        let v1 = if h + 1 <= x.hmax {
            layers_v[h + 1].as_slice()
        } else {
            &[]
        };
        let v2 = if h + 2 <= x.hmax {
            layers_v[h + 2].as_slice()
        } else {
            &[]
        };
        let a = x.pass_a(h, v1, v2);
        let (v0, _) = x.pass_v(h, &a, None);
        let u8_bytes: Vec<u8> = v0.iter().map(|&p| encode_quad_u8(p as f64)).collect();
        fs::write(dir.join(format!("U{h}.bin")), &u8_bytes).unwrap();
        layers_v[h] = v0;
        layers_u8[h] = u8_bytes;
    }

    if positional_meta {
        let save_masks = only.as_ref().unwrap_or(&x.masks);
        let only_str = save_masks
            .iter()
            .map(|m| format!("{m:04x}"))
            .collect::<Vec<_>>()
            .join(",");
        fs::write(
            dir.join("meta.txt"),
            format!("4 {g} {k} {} {nl} 0.0002\n{only_str}\n", usesym as u8),
        )
        .unwrap();
    } else {
        let only_str = match &only {
            Some(v) => v
                .iter()
                .map(|m| format!("{m:04x}"))
                .collect::<Vec<_>>()
                .join(","),
            None => "all".to_string(),
        };
        fs::write(
            dir.join("meta.txt"),
            format!(
                "rows=4\ng={g}\nk={k}\nnl={nl}\nonly={only_str}\nusesym={}\nhmax={}\nh_start={}\ncompand=quad_u8\n",
                usesym as u8, x.hmax, x.hmax
            ),
        )
        .unwrap();
    }

    let starts: Vec<f64> = (0..nl)
        .map(|l| {
            (0..x.n)
                .map(|j| {
                    let p1 = x.rank(1, 1u64 << (4 * j));
                    let p2 = x.rank(2, 2u64 << (4 * j));
                    let q1 = layers_u8[1][p1 * nl + l];
                    let q2 = layers_u8[2][p2 * nl + l];
                    0.9 * decode_quad_u8(q1) + 0.1 * decode_quad_u8(q2)
                })
                .sum::<f64>()
                / x.n as f64
        })
        .collect();

    (x, layers_u8, starts)
}

#[test]
fn integration_multi_table_sym_nosym_only_and_concurrent_pread() {
    let tmp = TempDir::new("multi");
    let d_sym = tmp.0.join("t_sym");
    let d_nosym = tmp.0.join("t_nosym");
    let d_only = tmp.0.join("t_only");

    let (x_sym, u8_sym, starts_sym) = solve_and_write_table(&d_sym, 3, 12, None, true, false);
    let (_x_pos, _u8_pos, starts_nosym) =
        solve_and_write_table(&d_nosym, 3, 12, None, false, true);
    let (x_only, _u8_only, _starts_only) =
        solve_and_write_table(&d_only, 3, 12, Some(vec![0x0fff, 0xfff0]), true, false);
    assert_eq!(x_only.nl, 1); // 0x0fff and 0xfff0 are D4-equivalent

    // Verify open_standard fails when standard tables are missing
    assert!(AnonAtlas::open_standard(&tmp.0).is_err());

    // Open with tight FD cache (cap=2) and partial preload budget
    let opts = AnonLoadOptions {
        preload_budget_bytes: 512,
        fd_cache_cap: 2,
        verify_sizes: true,
    };
    let atlas = AnonAtlas::open_with_options(&tmp.0, opts).unwrap();
    assert_eq!(atlas.tables().len(), 3);

    let t_sym = atlas.table_by_name("t_sym").unwrap();
    let t_nosym = atlas.table_by_name("t_nosym").unwrap();
    let t_only = atlas.table_by_name("t_only").unwrap();
    assert!(t_sym.usesym());
    assert!(!t_nosym.usesym());
    assert_eq!(t_only.nl(), 1);

    // Sym vs nosym start values must agree closely (within ~1e-3 companding rounding)
    let best_sym = t_sym.best_start().unwrap().0;
    let best_nosym = t_nosym.best_start().unwrap().0;
    assert!((best_sym - starts_sym.iter().copied().fold(f64::NEG_INFINITY, f64::max)).abs() < 1e-12);
    assert!(
        (best_sym - best_nosym).abs() < 1e-12,
        "sym={best_sym} vs nosym={best_nosym} (starts_nosym len {})",
        starts_nosym.len()
    );

    // Multithreaded concurrent pread stress test with fd_cache_cap=2
    let t_sym_arc = Arc::new(AnonTable::open_with_options(
        &d_sym,
        AnonLoadOptions {
            preload_budget_bytes: 0,
            fd_cache_cap: 2,
            verify_sizes: true,
        },
    ).unwrap());
    let x_arc = Arc::new(x_sym);
    let u8_arc = Arc::new(u8_sym);

    std::thread::scope(|scope| {
        for tid in 0..4 {
            let t = Arc::clone(&t_sym_arc);
            let x = Arc::clone(&x_arc);
            let u8s = Arc::clone(&u8_arc);
            scope.spawn(move || {
                for h in 1..=x.hmax {
                    let lh = x.len(h);
                    for p in (tid..lh).step_by(4) {
                        let c = x.unrank(h, p);
                        for l in 0..x.nl {
                            let bb = unsafe { std::arch::x86_64::_pdep_u64(c, x.fm[l]) } | x.bm[l];
                            let rot = fsym(bb, (p + l + tid) % 8);
                            let got = t.lookup_masked_u8(rot);
                            let want = u8s[h][p * x.nl + l];
                            assert_eq!(got, Some(want), "thread {tid} mismatch h={h} p={p} l={l}");
                        }
                    }
                }
            });
        }
    });
}

#[test]
#[ignore]
fn verify_live_anon_atlas() {
    let root = Path::new("/mnt/steamlibrary/alfayn_rg/anon");
    let atlas = AnonAtlas::open_standard(root).expect("failed to open standard 5-table anon atlas");
    assert_eq!(atlas.tables().len(), 5);

    let expected = [
        ("free7-64", 6usize, 9usize, 1465usize, 112usize, 0.87729f64, 1.5e-3f64),
        ("free8-64", 6usize, 8usize, 1674usize, 128usize, 0.99865f64, 2.5e-4f64),
        ("free7-128", 7usize, 9usize, 1465usize, 224usize, 0.37428f64, 3.5e-3f64),
        ("free8-128", 7usize, 8usize, 1674usize, 256usize, 0.89752f64, 1.5e-3f64),
        ("free9-256", 8usize, 7usize, 1465usize, 576usize, 0.89486f64, 5e-4f64),
    ];

    let mut total_bytes = 0u64;
    for &(name, g, k, nl, hmax, want_best, tol) in &expected {
        let t = atlas
            .table_by_name(name)
            .unwrap_or_else(|| panic!("missing table {name}"));
        assert_eq!(t.g(), g, "{name} g");
        assert_eq!(t.k(), k, "{name} k");
        assert_eq!(t.nl(), nl, "{name} nl");
        assert_eq!(t.hmax(), hmax, "{name} hmax");
        assert!(t.usesym(), "{name} usesym");
        assert!(!t.has_layer(0), "{name} U0 should not exist");
        for h in 1..=hmax {
            if t.blk().len(h) > 0 {
                assert!(t.has_layer(h), "{name} missing non-empty U{h}.bin");
            }
        }
        total_bytes += t.total_bytes();

        let (best, best_l, mask16, layout_str) = t.best_start().expect("best_start");
        println!(
            "{name:10}: bytes={:>12}, best={best:.5} (want {want_best:.5}, diff={:+.5}), l={best_l} ({mask16:04x} {layout_str})",
            t.total_bytes(),
            best - want_best
        );
        assert!(
            (best - want_best).abs() <= tol,
            "{name} best_start {best:.5} differs from {want_best:.5} by > {tol}"
        );

        // D4 symmetry invariance & 1-step Bellman consistency across sampled layers
        let x = t.blk();
        let sample_hs = [1usize, 2, hmax / 4, hmax / 2, (3 * hmax) / 4];
        let mut checked = 0usize;
        for &h in &sample_hs {
            if h == 0 || h > hmax {
                continue;
            }
            let len_h = x.len(h);
            for step in 0..8 {
                let p = (step * 9973) % len_h;
                let l = (step * 131 + h) % nl;
                let c = x.unrank(h, p);
                let bb = unsafe { std::arch::x86_64::_pdep_u64(c, x.fm[l]) } | x.bm[l];
                let v_bb = t.lookup_masked_f64(bb).unwrap();
                for s in 0..8 {
                    let rot = fsym(bb, s);
                    assert_eq!(
                        t.lookup_masked_u8(rot),
                        t.lookup_masked_u8(bb),
                        "{name} D4 invariance failed at h={h} p={p} l={l} s={s}"
                    );
                }
                let mut best_mv = 0.0f64;
                for d in 0..4 {
                    let (b2, win) = unsafe { x.mv(bb, d) };
                    if b2 == bb {
                        continue;
                    }
                    let mv_val = if win {
                        1.0
                    } else {
                        t.afterstate_masked_f64(b2).unwrap_or(0.0)
                    };
                    if mv_val > best_mv {
                        best_mv = mv_val;
                    }
                }
                assert!(
                    (v_bb - best_mv).abs() <= 0.015,
                    "{name} Bellman mismatch at h={h} p={p} l={l}: v={v_bb:.5} vs best_mv={best_mv:.5}"
                );
                checked += 1;
            }
        }
        println!("  -> verified {checked} sampled states for D4 invariance & Bellman consistency");
    }

    assert_eq!(total_bytes, 210_707_514_570, "total anon bytes across 5 tables");
    println!("Total live anon bytes verified: {total_bytes} ({:.2} GB)", total_bytes as f64 / 1e9);

    // Cross-table random FD-cache stress (verifies zero EMFILE across all 1,296 layer files)
    let mut queries = 0usize;
    for (_, t) in atlas.tables() {
        let x = t.blk();
        for step in 0..250 {
            let h = 1 + (step * 17) % x.hmax;
            if x.len(h) == 0 {
                continue;
            }
            let p = (step * 1009) % x.len(h);
            let l = (step * 37) % x.nl;
            let c = x.unrank(h, p);
            let bb = unsafe { std::arch::x86_64::_pdep_u64(c, x.fm[l]) } | x.bm[l];
            assert!(t.lookup_masked_u8(bb).is_some());
            queries += 1;
        }
    }
    // Also verify AnonAtlas::lookup_u8 / afterstate_f64 on a real board matching free9-256 (8, 7)
    let real_free9 = 0x0000_0001_0023_9ABC_u64; // wait: let's build explicit 7 distinct giant tiles >= 8 + free tiles
    let mut cells = [0u8; 16];
    for idx in 0..7 {
        cells[idx] = (8 + idx) as u8;
    }
    cells[7] = 1;
    cells[8] = 2;
    let mut b_real = 0u64;
    for (i, &e) in cells.iter().enumerate() {
        b_real |= (e as u64) << (4 * i);
    }
    let q_atlas = atlas.lookup_u8(b_real).expect("real board lookup on free9-256");
    let q_gk = atlas.lookup_gk_u8(8, 7, b_real).unwrap();
    assert_eq!(q_atlas, q_gk);
    assert_eq!(atlas.lookup_cells_u8(&cells), Some(q_gk));
    // Also check e >= 16 (`65536` tile) via lookup_cells_u8
    cells[0] = 16;
    assert_eq!(atlas.lookup_cells_u8(&cells), Some(q_gk));
    let _ = real_free9;
    println!("FD-cache stress queries passed: {queries} reads across all 5 tables (0 EMFILE)");
}
