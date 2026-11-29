//! Differential, Invariant, and Negative CLI Tests for `fibre_rg` (Milestone M2B).

use g2048::anon_atlas::{decode_quad_u8, AnonTable};
use g2048::blkt::{fsym, hv, Blk, LOW};
use g2048::blku::{surv1, tile_sum, Uni};
use g2048::board::Tables;
use g2048::sro::{canon_board, map_move_mask_from_canon};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static GPU_LOCK: Mutex<()> = Mutex::new(());
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct WorkTmpDir(PathBuf);
impl WorkTmpDir {
    fn new(prefix: &str) -> Self {
        let base = option_env!("CARGO_TARGET_TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("target/fibre_rg_test_tmp"));
        let id = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = base.join(format!("frg_{prefix}_{}_{}", std::process::id(), id));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for WorkTmpDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone, Copy, Debug)]
struct RungRec {
    cb: u64,
    q_u8: u8,
    v_lo_u8: u8,
    v_hi_u8: u8,
    cmask4: u8,
}

fn read_rung_records(path: &Path) -> Vec<RungRec> {
    let raw = fs::read(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    assert_eq!(raw.len() % 12, 0, "unaligned record file {}", path.display());
    raw.chunks_exact(12)
        .map(|c| RungRec {
            cb: u64::from_le_bytes(c[0..8].try_into().unwrap()),
            q_u8: c[8],
            v_lo_u8: c[9],
            v_hi_u8: c[10],
            cmask4: c[11],
        })
        .collect()
}

fn read_u64_vec(path: &Path) -> Vec<u64> {
    let raw = fs::read(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    assert_eq!(raw.len() % 8, 0);
    raw.chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn fibre_rg_bin() -> &'static str {
    env!("CARGO_BIN_EXE_fibre_rg")
}

fn blk_gpu_bin() -> PathBuf {
    let frg = PathBuf::from(fibre_rg_bin());
    let cand = frg.parent().unwrap().join("blk_gpu");
    if cand.is_file() {
        return cand;
    }
    PathBuf::from("target/release/blk_gpu")
}

fn solve_uni_v_minus_and_plus(
    uni_arrs: &[(usize, u64)],
    hcap: usize,
    scap: u64,
    anon_tables: &[&AnonTable],
) -> (Uni, HashMap<u64, (f32, f32)>) {
    let mut u_minus = Uni::new_multi(&[(0, 7)], &[hcap], 15, uni_arrs);
    u_minus.scap = scap;
    u_minus.outv = 0.0;

    let mut u_plus = Uni::new_multi(&[(0, 7)], &[hcap], 15, uni_arrs);
    u_plus.scap = scap;
    u_plus.outv = 1.0;

    let smax = u_minus
        .fams
        .iter()
        .map(|f| f.cs + 2 * hcap.min(f.x.hmax) as u64)
        .max()
        .unwrap()
        .min(scap)
        & !1;
    let smin = u_minus.fams.iter().map(|f| f.cs).min().unwrap();
    let nf = u_minus.fams.len();

    let mut v1_m: Vec<Vec<f32>> = vec![Vec::new(); nf];
    let mut v2_m: Vec<Vec<f32>> = vec![Vec::new(); nf];
    let mut v1_p: Vec<Vec<f32>> = vec![Vec::new(); nf];
    let mut v2_p: Vec<Vec<f32>> = vec![Vec::new(); nf];
    let mut out_map: HashMap<u64, (f32, f32)> = HashMap::new();

    let mut s = smax;
    while s >= smin {
        let av_m: Vec<Vec<f32>> = (0..nf)
            .map(|f| match u_minus.layer(f, s) {
                Some(h) if u_minus.fams[f].x.len(h) > 0 => u_minus.pass_a_s(f, h, s, &v1_m, &v2_m),
                _ => Vec::new(),
            })
            .collect();
        let av_p: Vec<Vec<f32>> = (0..nf)
            .map(|f| match u_plus.layer(f, s) {
                Some(h) if u_plus.fams[f].x.len(h) > 0 => u_plus.pass_a_s(f, h, s, &v1_p, &v2_p),
                _ => Vec::new(),
            })
            .collect();

        if !anon_tables.is_empty() {
            let exits = u_plus.exits_of(s);
            let exv: Vec<f32> = exits
                .iter()
                .map(|&eb| {
                    let mut best: Option<f64> = None;
                    for tbl in anon_tables {
                        if let Some(v) = tbl.afterstate_f64(eb) {
                            best = Some(match best {
                                Some(cur) => cur.min(v),
                                None => v,
                            });
                        }
                    }
                    best.map(|v| v as f32).unwrap_or_else(|| surv1(eb))
                })
                .collect();
            u_plus.exk = exits;
            u_plus.exv = exv;
        } else {
            u_plus.exit_s1 = true;
        }

        for f in 0..nf {
            v2_m[f] = std::mem::take(&mut v1_m[f]);
            v2_p[f] = std::mem::take(&mut v1_p[f]);
            if let Some(h) = u_minus.layer(f, s) {
                if u_minus.fams[f].x.len(h) > 0 && h > 0 {
                    let (v0m, _) = u_minus.pass_v(f, h, s, &av_m, None);
                    let (v0p, _) = u_plus.pass_v(f, h, s, &av_p, None);
                    let fam = &u_minus.fams[f];
                    for p in 0..fam.x.len(h) {
                        let c = fam.x.unrank(h, p);
                        for l in 0..fam.nl {
                            let b = unsafe { std::arch::x86_64::_pdep_u64(c, fam.x.fm[l]) } | fam.arr[l];
                            let cb = canon_board(b);
                            let idx = p * fam.nl + l;
                            let vm = v0m[idx];
                            let vp = v0p[idx];
                            out_map.insert(cb, (vm, vp));
                        }
                    }
                    v1_m[f] = v0m;
                    v1_p[f] = v0p;
                }
            }
        }
        if s < smin + 2 {
            break;
        }
        s -= 2;
    }
    (u_minus, out_map)
}

#[test]
fn test_fibre_rg_vs_blk_gpu_0777_exact_u8() {
    let _guard = GPU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let blk_gpu = blk_gpu_bin();
    assert!(blk_gpu.is_file(), "missing blk_gpu at {}", blk_gpu.display());
    let tmp = WorkTmpDir::new("0777");
    let ref_v8 = tmp.0.join("ref_v8");
    let frg_v8 = tmp.0.join("frg_v8");
    let frg_out = tmp.0.join("frg_out");

    let st_ref = Command::new(&blk_gpu)
        .args(["7", "9", "--only", "XXX./XXX./XXX./....", "--u8", "--v8out"])
        .arg(&ref_v8)
        .status()
        .unwrap();
    assert!(st_ref.success(), "blk_gpu failed");

    let st_frg = Command::new(fibre_rg_bin())
        .args([
            "--mode", "test-rung",
            "--g", "7",
            "--k", "9",
            "--giant-mask", "0xFF80",
            "--target-exp", "7",
            "--only", "XXX./XXX./XXX./....",
            "--arr-cap", "1",
            "--h-cap", "224",
            "--anon-dir", "none",
            "--v-mode", "minus",
            "--dump-all",
        ])
        .arg("--v8out-test")
        .arg(&frg_v8)
        .arg("--out-dir")
        .arg(&frg_out)
        .status()
        .unwrap();
    assert!(st_frg.success(), "fibre_rg failed");

    let blk = Blk::new(4, 7, 9, Some(vec![0x0777]), false);
    let mut checked_states = 0usize;
    for h in 1..=224 {
        let len_h = blk.len(h);
        if len_h == 0 {
            continue;
        }
        let ref_bytes = fs::read(ref_v8.join(format!("U{h}.bin"))).unwrap();
        let frg_bytes = fs::read(frg_v8.join(format!("U{h}.bin"))).unwrap();
        assert_eq!(ref_bytes.len(), len_h);
        assert_eq!(frg_bytes.len(), len_h);
        for p in 0..len_h {
            let diff = ref_bytes[p].abs_diff(frg_bytes[p]);
            assert!(
                diff <= 1,
                "h={h}, p={p}: blk_gpu={} vs fibre_rg={}",
                ref_bytes[p],
                frg_bytes[p]
            );
            checked_states += 1;
        }
    }
    assert_eq!(checked_states, 823_542);

    // Also verify start value matches blk_gpu --u8 (0.04953)
    let u1 = fs::read(frg_v8.join("U1.bin")).unwrap();
    let u2 = fs::read(frg_v8.join("U2.bin")).unwrap();
    let mut start_sum = 0.0f64;
    for j in 0..blk.n {
        let v1 = decode_quad_u8(u1[blk.rank(1, 1 << (4 * j))]);
        let v2 = decode_quad_u8(u2[blk.rank(2, 2 << (4 * j))]);
        start_sum += 0.9 * v1 + 0.1 * v2;
    }
    let start_val = start_sum / blk.n as f64;
    assert!(
        (start_val - 0.04953).abs() < 0.002,
        "0x0777 u8 start value {start_val:.5} != blk_gpu --u8 0.04953"
    );
}

#[test]
fn test_fibre_rg_vs_blku_uni_single_rung_surv1() {
    let _guard = GPU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = WorkTmpDir::new("uni_single");
    let out_dir = tmp.0.join("out");
    let arr_path = tmp.0.join("arrs.u64");

    let st = Command::new(fibre_rg_bin())
        .args([
            "--mode", "test-rung",
            "--g", "7",
            "--k", "8",
            "--giant-mask", "0x7F80",
            "--target-exp", "15",
            "--h-cap", "14",
            "--arr-cap", "4",
            "--excursion-depth", "2",
            "--anon-dir", "none",
            "--dump-all",
        ])
        .arg("--arr-out")
        .arg(&arr_path)
        .arg("--out-dir")
        .arg(&out_dir)
        .status()
        .unwrap();
    assert!(st.success(), "fibre_rg single rung failed");

    let arrs: Vec<(usize, u64)> = read_u64_vec(&arr_path).into_iter().map(|a| (0usize, a)).collect();
    assert_eq!(arrs.len(), 4);
    let (_u, cpu_vals) = solve_uni_v_minus_and_plus(&arrs, 14, (1u64 << 15) + 100, &[]);

    let recs = read_rung_records(&out_dir.join("test_32640.bin"));
    assert!(!recs.is_empty());

    let tables = Tables::new();
    let mut max_diff_m = 0.0f64;
    let mut max_diff_p = 0.0f64;
    for rec in &recs {
        assert!(rec.v_lo_u8 <= rec.q_u8 && rec.q_u8 <= rec.v_hi_u8);
        assert!((1..=15).contains(&rec.cmask4));
        let omask = map_move_mask_from_canon(rec.cb, rec.cmask4);
        assert_ne!(omask, 0);
        for d in 0..4 {
            if ((omask >> d) & 1) != 0 {
                assert_ne!(tables.mv(rec.cb, d).0, rec.cb, "illegal move in cmask4");
            }
        }
        let &(cm, cp) = cpu_vals.get(&rec.cb).expect("record missing from CPU Uni");
        let gm = decode_quad_u8(rec.v_lo_u8);
        let gp = decode_quad_u8(rec.v_hi_u8);
        max_diff_m = max_diff_m.max((gm - cm as f64).abs());
        max_diff_p = max_diff_p.max((gp - cp as f64).abs());
        assert!(
            (gm - cm as f64).abs() <= 0.025,
            "V- mismatch cb=0x{:016x}: gpu={gm:.5}, cpu={cm:.5}",
            rec.cb
        );
        assert!(
            (gp - cp as f64).abs() <= 0.025,
            "V+ mismatch cb=0x{:016x}: gpu={gp:.5}, cpu={cp:.5}",
            rec.cb
        );
    }
    println!(
        "Single-rung Uni parity ({} records): max |V-_gpu - V-_cpu|={max_diff_m:.5}, max |V+_gpu - V+_cpu|={max_diff_p:.5}",
        recs.len()
    );
}

#[test]
fn test_fibre_rg_vs_blku_uni_zipper_bridge_transition() {
    let _guard = GPU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = WorkTmpDir::new("uni_zip");
    let out_dir = tmp.0.join("out");
    let arr_path = tmp.0.join("arrs.u64");

    // zip_test solves Zip(255, 14..=7) (h_cap=4, cs=32768) and Rung(255) (h_cap=68, cs=32640)
    let st = Command::new(fibre_rg_bin())
        .args([
            "--mode", "test-rung",
            "--zip-test",
            "--h-cap", "4",
            "--arr-cap", "2",
            "--excursion-depth", "1",
            "--anon-dir", "none",
            "--dump-all",
        ])
        .arg("--arr-out")
        .arg(&arr_path)
        .arg("--out-dir")
        .arg(&out_dir)
        .status()
        .unwrap();
    assert!(st.success(), "fibre_rg zip-test failed");

    let arrs: Vec<(usize, u64)> = read_u64_vec(&arr_path).into_iter().map(|a| (0usize, a)).collect();
    assert_eq!(arrs.len(), 18); // 8 zippers * 2 + rung_255 * 2
    let (_u, cpu_vals) = solve_uni_v_minus_and_plus(&arrs, 68, 32640 + 2 * 68, &[]);

    let recs_z = read_rung_records(&out_dir.join("zip_255_7.bin"));
    let recs_z14 = read_rung_records(&out_dir.join("zip_255_14.bin"));
    let recs_m = read_rung_records(&out_dir.join("rung_255.bin"));
    assert!(!recs_z.is_empty());
    assert!(!recs_z14.is_empty());
    assert!(!recs_m.is_empty());

    let mut positive_cross_bridge = 0usize;
    for rec in recs_z.iter().chain(recs_z14.iter()).chain(recs_m.iter()) {
        assert!(rec.v_lo_u8 <= rec.q_u8 && rec.q_u8 <= rec.v_hi_u8);
        assert!((1..=15).contains(&rec.cmask4));
        let &(cm, cp) = cpu_vals.get(&rec.cb).expect("record missing from CPU Uni");
        let gm = decode_quad_u8(rec.v_lo_u8);
        let gp = decode_quad_u8(rec.v_hi_u8);
        assert!(
            (gm - cm as f64).abs() <= 0.025,
            "Zip/Rung V- mismatch cb=0x{:016x} (S={}): gpu={gm:.5}, cpu={cm:.5}",
            rec.cb,
            tile_sum(rec.cb)
        );
        assert!(
            (gp - cp as f64).abs() <= 0.025,
            "Zip/Rung V+ mismatch cb=0x{:016x} (S={}): gpu={gp:.5}, cpu={cp:.5}",
            rec.cb,
            tile_sum(rec.cb)
        );
        if tile_sum(rec.cb) >= 32640 + 128 && rec.v_lo_u8 > 0 {
            positive_cross_bridge += 1;
        }
    }
    assert!(
        positive_cross_bridge > 0,
        "Expected positive V- states on Rung 255 h>=64 crossing into Zip(255, 7)"
    );
    println!(
        "Zipper-bridge Uni parity: {} zip + {} rung records, {} positive cross-bridge V- states",
        recs_z.len(),
        recs_m.len(),
        positive_cross_bridge
    );
}

#[test]
fn test_fibre_rg_vs_blku_uni_with_live_anon_atlas() {
    let anon_root = Path::new("/mnt/steamlibrary/alfayn_rg/anon");
    if !anon_root.is_dir() {
        return;
    }
    let _guard = GPU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = WorkTmpDir::new("uni_anon");
    let out_dir = tmp.0.join("out");
    let arr_path = tmp.0.join("arrs.u64");

    let st = Command::new(fibre_rg_bin())
        .args([
            "--mode", "test-rung",
            "--g", "7",
            "--k", "8",
            "--giant-mask", "0x7F80",
            "--target-exp", "15",
            "--h-cap", "6",
            "--arr-cap", "3",
            "--excursion-depth", "1",
            "--dump-all",
        ])
        .arg("--anon-dir")
        .arg(anon_root)
        .arg("--arr-out")
        .arg(&arr_path)
        .arg("--out-dir")
        .arg(&out_dir)
        .status()
        .unwrap();
    assert!(st.success(), "fibre_rg with AnonAtlas failed");

    let tbl_7_8 = AnonTable::open(anon_root.join("free8-128")).unwrap();
    let tbl_8_7 = AnonTable::open(anon_root.join("free9-256")).unwrap();
    let arrs: Vec<(usize, u64)> = read_u64_vec(&arr_path).into_iter().map(|a| (0usize, a)).collect();
    let (_u, cpu_vals) = solve_uni_v_minus_and_plus(
        &arrs,
        6,
        (1u64 << 15) + 100,
        &[&tbl_7_8, &tbl_8_7],
    );

    let recs = read_rung_records(&out_dir.join("test_32640.bin"));
    assert!(!recs.is_empty());
    let mut interior_pml = 0usize;
    for rec in &recs {
        assert!(rec.v_lo_u8 <= rec.q_u8 && rec.q_u8 <= rec.v_hi_u8);
        assert!((1..=15).contains(&rec.cmask4));
        let &(cm, cp) = cpu_vals.get(&rec.cb).expect("record missing from CPU Uni");
        let gm = decode_quad_u8(rec.v_lo_u8);
        let gp = decode_quad_u8(rec.v_hi_u8);
        assert!(
            (gm - cm as f64).abs() <= 0.025,
            "Anon V- mismatch cb=0x{:016x}: gpu={gm:.5}, cpu={cm:.5}",
            rec.cb
        );
        assert!(
            (gp - cp as f64).abs() <= 0.025,
            "Anon V+ mismatch cb=0x{:016x}: gpu={gp:.5}, cpu={cp:.5}",
            rec.cb
        );
        if rec.q_u8 > rec.v_lo_u8 && rec.q_u8 < rec.v_hi_u8 {
            interior_pml += 1;
        }
    }
    assert!(interior_pml > 0, "Expected interior V- < V_pml < V+ states");
}

#[test]
fn test_fibre_rg_m4_15_plus_15_to_16_and_m3_24576_no_false_win() {
    let _guard = GPU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = WorkTmpDir::new("m3_m4");

    // (a) M4 15 + 15 -> 16 exact win detection
    let out_m4_dup = tmp.0.join("m4_dup15");
    let st_m4 = Command::new(fibre_rg_bin())
        .args([
            "--mode", "test-rung",
            "--g", "7",
            "--giant-mask", "0xFF80", // 7..=15 (9 tiles)
            "--dup-exp", "15",         // + second 15 (K=10, two 15s)
            "--target-exp", "16",
            "--h-cap", "4",
            "--arr-cap", "2",
            "--excursion-depth", "0",
            "--anon-dir", "none",
            "--dump-all",
        ])
        .arg("--out-dir")
        .arg(&out_m4_dup)
        .status()
        .unwrap();
    assert!(st_m4.success(), "M4 15+15->16 test failed");
    let recs_16 = read_rung_records(&out_m4_dup.join("test_98176.bin"));
    assert!(!recs_16.is_empty());
    let win_count = recs_16.iter().filter(|r| r.v_lo_u8 == 255 && r.q_u8 == 255 && r.v_hi_u8 == 255).count();
    assert!(win_count > 0, "Expected 15+15 -> 16 immediate-win states with V-=V_pml=V+=255");

    // Also test --mode k9 entrypoint (K=9, 0xFF80, target_exp=16)
    let out_k9 = tmp.0.join("k9_entry");
    let st_k9 = Command::new(fibre_rg_bin())
        .args([
            "--mode", "k9",
            "--g", "7",
            "--k", "9",
            "--giant-mask", "0xFF80",
            "--target-exp", "16",
            "--h-cap", "4",
            "--arr-cap", "2",
            "--excursion-depth", "1",
            "--anon-dir", "none",
        ])
        .arg("--out-dir")
        .arg(&out_k9)
        .status()
        .unwrap();
    assert!(st_k9.success(), "--mode k9 entrypoint failed");
    let man_k9 = fs::read_to_string(out_k9.join("manifest.txt")).unwrap();
    assert!(man_k9.contains("kind=3 id=65408"));

    // (b) M3 non-contiguous 24576 carry (0x5FC0, target_exp=13): e=14 already present must NOT falsely win!
    let out_m3 = tmp.0.join("m3_24576");
    let st_m3 = Command::new(fibre_rg_bin())
        .args([
            "--mode", "carry",
            "--carry-id", "24576",
            "--g", "6",
            "--k", "8",
            "--giant-mask", "0x5FC0",
            "--target-exp", "13",
            "--h-cap", "6",
            "--arr-cap", "3",
            "--excursion-depth", "1",
            "--anon-dir", "none",
        ])
        .arg("--out-dir")
        .arg(&out_m3)
        .status()
        .unwrap();
    assert!(st_m3.success(), "M3 24576 carry test failed");
    let recs_24k = read_rung_records(&out_m3.join("carry_24576.bin"));
    assert!(!recs_24k.is_empty());
    for r in &recs_24k {
        assert_eq!(r.v_lo_u8, 0, "False win on M3 24576 carry at h<=6 for cb=0x{:016x}", r.cb);
        assert!(r.q_u8 < 255, "q_u8 saturated at 255 on M3 24576 carry");
    }
    let _ = (hv(1), fsym(0, 0), LOW);
}

#[test]
fn test_fibre_rg_cli_negative_no_panic() {
    let help = Command::new(fibre_rg_bin()).arg("--help").output().unwrap();
    assert!(help.status.success());

    for bad_args in [
        vec!["--definitely-invalid-flag-xyz"],
        vec!["/proc/nonexistent_dir_xyz/bad_arg"],
        vec!["--giant-mask", "not_hex"],
        vec!["--rungs", "100..200"],
        vec!["--seed-boards", "/proc/nonexistent_seed_xyz.u64"],
    ] {
        let out = Command::new(fibre_rg_bin()).args(&bad_args).output().unwrap();
        assert!(
            !out.status.success(),
            "Expected non-zero exit for {:?}",
            bad_args
        );
        assert!(
            out.status.code().is_some(),
            "Process terminated by signal (crash/abort) for {:?}",
            bad_args
        );
    }
}
