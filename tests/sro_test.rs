//! Integration & CPU/GPU Parity Tests for `g2048::sro` and `kernels/sro_common.cuh` (Milestone M2A).

use g2048::blkt::fsym;
use g2048::board::Rng;
use g2048::cuda::Cuda;
use g2048::sro::{
    base_policy_d0, base_policy_d0_board, build_sro1_chunk, canon_board, canon_board_with_k,
    decode_quad_log_f32, lookup_sro1, lookup_sro1_canon, lookup_srob, mix64, move_board_alu,
    zipper_id, Sro1Chunk, SrobBundle, Vht2Builder, Vht2Table, SRO_KIND_CARRY, SRO_KIND_RUNG,
    SRO_KIND_WAVEGUIDE, SRO_KIND_ZIPPER,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct WorkTmpDir(PathBuf);
impl WorkTmpDir {
    fn new(prefix: &str) -> Self {
        let base = option_env!("CARGO_TARGET_TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("target/sro_test_tmp"));
        let id = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = base.join(format!("sro_{prefix}_{}_{}", std::process::id(), id));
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

const PARITY_KERNEL_SRC: &str = r#"
extern "C" __global__ void sro_parity_kernel(
    const u64 *__restrict__ boards,
    int n,
    const u8 *__restrict__ chunk0_bytes,
    const u8 *__restrict__ chunk_empty_bytes,
    const u8 *__restrict__ srob_bytes,
    u32 zip_id,
    const u32 *__restrict__ vht2_slots,
    u64 vht2_mask,
    u64 *__restrict__ out_mix64,
    u64 *__restrict__ out_canon,
    u8  *__restrict__ out_best_k,
    u8  *__restrict__ out_d0_cb,
    u8  *__restrict__ out_d0_b,
    u8  *__restrict__ out_sro1_cb,
    u8  *__restrict__ out_sro1_b,
    u8  *__restrict__ out_sro1_empty,
    u8  *__restrict__ out_srob_k0,
    u8  *__restrict__ out_srob_k1,
    u8  *__restrict__ out_srob_k2,
    u8  *__restrict__ out_srob_k3,
    u8  *__restrict__ out_srob_miss,
    u8  *__restrict__ out_vht_hit,
    u8  *__restrict__ out_vht_q,
    u32 *__restrict__ out_vht_omask,
    float *__restrict__ out_vht_logs
) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= n) return;

    u64 b = boards[idx];
    out_mix64[idx] = sro_mix64(b);

    u32 bk = 0u;
    u64 cb = sro_canon_board_sym(b, bk);
    out_canon[idx] = cb;
    out_best_k[idx] = (u8)bk;

    out_d0_cb[idx] = base_policy_d0_dev(cb);
    out_d0_b[idx]  = base_policy_d0_board_dev(b);

    out_sro1_cb[idx]    = lookup_sro1_canon_dev(cb, chunk0_bytes);
    out_sro1_b[idx]     = lookup_sro1_dev(b, chunk0_bytes);
    out_sro1_empty[idx] = lookup_sro1_dev(b, chunk_empty_bytes);

    out_srob_k0[idx]   = lookup_srob_dev(b, srob_bytes, SRO_KIND_RUNG, 224u);
    out_srob_k1[idx]   = lookup_srob_dev(b, srob_bytes, SRO_KIND_ZIPPER, zip_id);
    out_srob_k2[idx]   = lookup_srob_dev(b, srob_bytes, SRO_KIND_CARRY, 16384u);
    out_srob_k3[idx]   = lookup_srob_dev(b, srob_bytes, SRO_KIND_WAVEGUIDE, 65408u);
    out_srob_miss[idx] = lookup_srob_dev(b, srob_bytes, SRO_KIND_RUNG, 999u);

    u8 q = 0u;
    u32 omask = 0u;
    float ls = 0.0f;
    bool hit = probe_vht2_dev(b, vht2_slots, vht2_mask, q, omask, ls);
    out_vht_hit[idx]   = hit ? 1u : 0u;
    out_vht_q[idx]     = q;
    out_vht_omask[idx] = omask;
    out_vht_logs[idx]  = ls;
}
"#;

#[test]
fn nvrtc_compile_all_header_combinations() {
    let cuda = Cuda::open().expect("CUDA/NVRTC must be available");
    let board_cuh = include_str!("../kernels/board.cuh");
    let sro_cuh = include_str!("../kernels/sro_common.cuh");

    let dummy_kernel = r#"
    extern "C" __global__ void check_compiles(u64 *out, u64 b) {
        if (threadIdx.x == 0 && blockIdx.x == 0) {
            out[0] = mix64(sro_canon_board(b)) ^ (u64)base_policy_d0_board_dev(b);
        }
    }
    "#;

    // 1. Standalone sro_common.cuh
    let src_standalone = format!("{sro_cuh}\n{dummy_kernel}");
    cuda.compile(&src_standalone, &["check_compiles"], &[])
        .expect("standalone sro_common.cuh compile");

    // 2. board.cuh then sro_common.cuh (default and -DUSE_TABLE)
    let src_board_then_sro = format!("{board_cuh}\n{sro_cuh}\n{dummy_kernel}");
    cuda.compile(&src_board_then_sro, &["check_compiles"], &[])
        .expect("board.cuh + sro_common.cuh compile");
    cuda.compile(&src_board_then_sro, &["check_compiles"], &["-DUSE_TABLE"])
        .expect("board.cuh + sro_common.cuh -DUSE_TABLE compile");

    // 3. sro_common.cuh then board.cuh (default and -DUSE_TABLE)
    let src_sro_then_board = format!("{sro_cuh}\n{board_cuh}\n{dummy_kernel}");
    cuda.compile(&src_sro_then_board, &["check_compiles"], &[])
        .expect("sro_common.cuh + board.cuh compile");
    cuda.compile(&src_sro_then_board, &["check_compiles"], &["-DUSE_TABLE"])
        .expect("sro_common.cuh + board.cuh -DUSE_TABLE compile");

    // 4. Multiple inclusion guard + pre-defined ALFAYN_MIX64_DEFINED
    let custom_mix_src = format!(
        "typedef unsigned long long u64;\n\
         #define ALFAYN_MIX64_DEFINED\n\
         __device__ __forceinline__ u64 mix64(u64 z) {{ return z ^ 1ULL; }}\n\
         {sro_cuh}\n{sro_cuh}\n{dummy_kernel}"
    );
    cuda.compile(&custom_mix_src, &["check_compiles"], &[])
        .expect("guarded ALFAYN_MIX64_DEFINED + double include sro_common.cuh compile");
}

fn load_u64_samples(path: &Path, take: usize, out: &mut Vec<u64>) -> usize {
    let Ok(bytes) = fs::read(path) else {
        return 0;
    };
    let n = bytes.len() / 8;
    if n == 0 {
        return 0;
    }
    let step = (n / take).max(1);
    let mut added = 0usize;
    for i in (0..n).step_by(step) {
        if added >= take {
            break;
        }
        let off = i * 8;
        let b = u64::from_le_bytes(bytes[off..off + 8].try_into().unwrap());
        out.push(b);
        added += 1;
    }
    added
}

fn build_diverse_120k_boards() -> Vec<u64> {
    let mut boards = Vec::with_capacity(120_000);
    let mut rng = Rng(0x2048_4D32_415F_5445);

    // 1. 40,000 random boards across sparse/mid/dense densities (max_e up to 15)
    for i in 0..40_000usize {
        let mut b = rng.next();
        match i % 4 {
            0 => b &= rng.next() & rng.next(), // very sparse
            1 => b &= rng.next(),              // medium
            2 => {
                // high-tile realistic mask
                b &= rng.next();
                b |= 0x0000_0000_00CD_EF00 & (0xFFFF_FFFF_FFFF_FFFF << (4 * (i % 4)));
            }
            _ => {}
        }
        boards.push(b);
    }

    // 2. 10,000 terminal, near-terminal, 15+15, single-legal-move, and tie-break boards
    boards.push(0); // empty
    boards.push(0x1234_2345_3456_4567); // terminal
    boards.push(0xFEDC_EDCB_DCBA_CBA9); // terminal high tiles
    boards.push(0x0000_0000_0000_00FF); // 15+15
    boards.push(0xFF00_0000_0000_00FF); // dual 15+15
    boards.push(0x1234_2345_3456_45FF); // terminal except 15+15 non-merge
    while boards.len() < 50_000 {
        let idx = boards.len();
        let b = match idx % 5 {
            0 => {
                // checkerboard terminal-like
                let base = 0x1234_2345_3456_4567u64;
                let shift = (rng.next() & 3) * 4;
                fsym(base, (idx % 8) as usize) ^ (0x1111_0000_0000_0000 & (rng.next() << shift))
            }
            1 => {
                // 15+15 pairs
                let pos1 = (rng.next() % 15) as usize;
                let pos2 = pos1 + 1;
                (rng.next() & rng.next())
                    | (0xFu64 << (4 * pos1))
                    | (0xFu64 << (4 * pos2))
            }
            2 => {
                // single-tile board (strong tie-break cases)
                let cell = (rng.next() & 15) as usize;
                let exp = 1 + (rng.next() % 15);
                exp << (4 * cell)
            }
            3 => {
                // single-row populated
                let row = rng.next() & 0xFFFF;
                row << (16 * (rng.next() & 3))
            }
            _ => {
                // dense 15-tile board with 1 empty
                let mut x = rng.next() | 0x1111_1111_1111_1111;
                let e = (rng.next() & 15) as usize;
                x &= !(0xFu64 << (4 * e));
                x
            }
        };
        boards.push(b);
    }

    // 3. 20,000 full D4 orbits (2,500 seeds x 8 fsym transforms, exercising k=5,6)
    for _ in 0..2_500 {
        let seed_b = rng.next() & rng.next();
        for k in 0..8usize {
            boards.push(fsym(seed_b, k));
        }
    }
    assert_eq!(boards.len(), 70_000);

    // 4. 50,000 real late-game samples from out/*.u64 (synthetic fallback if missing)
    let out_files = [
        ("out/d8_late_30720.u64", 10_000usize),
        ("out/d8_late_31744.u64", 10_000usize),
        ("out/d8_late_32256.u64", 10_000usize),
        ("out/d8_late_32512.u64", 10_000usize),
        ("out/f94_late_32256.u64", 10_000usize),
    ];
    for (rel, quota) in out_files {
        let got = load_u64_samples(Path::new(rel), quota, &mut boards);
        for _ in got..quota {
            let b = (rng.next() & rng.next()) | 0x0000_0000_ABCD_EF00;
            boards.push(b);
        }
    }
    assert_eq!(boards.len(), 120_000);
    boards
}

#[test]
fn cpu_gpu_120k_bit_identical_parity_and_python_cross_validation() {
    let boards = build_diverse_120k_boards();
    let n = boards.len();

    // Build real multi-block SRO1 chunks + SROB bundle covering kinds 0..=3
    let mut seen_cb = HashSet::new();
    let mut sample_states = Vec::new();
    for &b in boards.iter().step_by(43) {
        let cb = canon_board(b);
        if base_policy_d0(cb) == 0xFF || !seen_cb.insert(cb) {
            continue;
        }
        let mut legal = 0u8;
        for d in 0..4u8 {
            if move_board_alu(cb, d).0 != cb {
                legal |= 1 << d;
            }
        }
        // Pick deterministic optimal move (mix of base_policy_d0 and non-d0 to trigger F1 + R2)
        let pick = ((mix64(cb) >> 2) & 3) as u8;
        let best_d = (0..4u8)
            .map(|off| (pick + off) & 3)
            .find(|&d| ((legal >> d) & 1) != 0)
            .unwrap();
        sample_states.push((cb, 1u8 << best_d));
        if sample_states.len() >= 1_200 {
            break;
        }
    }
    assert!(sample_states.len() >= 600);

    let chunk_rung = build_sro1_chunk(224, &sample_states[..600], 4).unwrap();
    let zip_id = zipper_id(225, 13);
    let chunk_zip = build_sro1_chunk(zip_id, &sample_states[600..800], 2).unwrap();
    let chunk_carry = build_sro1_chunk(16384, &sample_states[800..1000], 2).unwrap();
    let chunk_wg = build_sro1_chunk(65408, &sample_states[1000..], 2).unwrap();
    let chunk_empty = Sro1Chunk::new(999, 0, 0, 11, 22, vec![], vec![]).unwrap();

    let srob = SrobBundle::from_items(vec![
        (SRO_KIND_RUNG, 224, 7, 3, chunk_rung.clone()),
        (SRO_KIND_ZIPPER, zip_id, 7, 4, chunk_zip.clone()),
        (SRO_KIND_CARRY, 16384, 6, 8, chunk_carry.clone()),
        (SRO_KIND_WAVEGUIDE, 65408, 7, 9, chunk_wg.clone()),
    ])
    .unwrap();

    let chunk_rung_bytes = chunk_rung.to_bytes(true).unwrap();
    let chunk_empty_bytes = chunk_empty.to_bytes(true).unwrap();
    let srob_bytes = srob.to_bytes().unwrap();

    // Build VHT2 table with tag20==0 board + q_u8 range + sample_states
    let mut bld = Vht2Builder::new(4096).unwrap();
    // Add one board with (mix64(cb) >> 44) & 0xFFFFF == 0 to verify GPU tag20==0 -> 1 clamping
    let mut rng_z = Rng(1);
    let zero_tag_cb = loop {
        let cb = canon_board(rng_z.next());
        if ((mix64(cb) >> 44) & 0xF_FFFF) == 0 {
            break cb;
        }
    };
    bld.insert_canon_lenient(zero_tag_cb, 254, 0b1011).unwrap();
    for (idx, &(cb, _)) in sample_states.iter().enumerate() {
        let q = ((idx * 17) % 256) as u8;
        let cm = ((idx % 15) + 1) as u8;
        let _ = bld.insert_canon_lenient(cb, q, cm).unwrap();
    }
    // Also insert a few boards straight from `boards` so hits occur densely in the 120k pass
    for &b in boards.iter().step_by(97).take(400) {
        let cb = canon_board(b);
        let q = (mix64(cb) & 0xFF) as u8;
        let cm = (((mix64(cb) >> 8) % 15) + 1) as u8;
        let _ = bld.insert_canon_lenient(cb, q, cm).unwrap();
    }
    let vht2 = bld.build();
    let vht2_bytes = vht2.to_bytes().unwrap();

    // File roundtrip & Python binary_codecs.py cross-validation
    let tmp = WorkTmpDir::new("codecs");
    let sro_path = tmp.0.join("test_bundle.sro");
    let vht_path = tmp.0.join("test_table.vht2");
    srob.write_to_file(&sro_path).unwrap();
    vht2.write_to_file(&vht_path).unwrap();
    assert_eq!(SrobBundle::open_file(&sro_path).unwrap(), srob);
    assert_eq!(Vht2Table::open_file(&vht_path).unwrap(), vht2);

    // Cross-validate generated .sro and .vht2 using tests/e2e/binary_codecs.py
    let py_status = std::process::Command::new("python3")
        .arg("-c")
        .arg(
            "import sys; from tests.e2e import binary_codecs as bc; \
             b = bc.unpack_srob(open(sys.argv[1], 'rb').read()); \
             assert len(b.entries) == 4; \
             t = bc.Vht2Table.open(sys.argv[2]); \
             assert t.header.num_slots == 4096; \
             t.close()",
        )
        .arg(&sro_path)
        .arg(&vht_path)
        .status();
    match py_status {
        Ok(st) => assert!(st.success(), "binary_codecs.py cross-validation failed"),
        Err(e) => panic!("failed to spawn python3 for binary_codecs.py check: {e}"),
    }

    // Compile and run GPU parity kernel across all 120,000 boards (plus zero_tag_cb at index 0 via replace or extra check)
    let mut test_boards = boards;
    test_boards[1] = fsym(zero_tag_cb, 5); // ensure tag20==0 board is tested on GPU too!

    let cuda = Cuda::open().expect("CUDA/NVRTC required for 120k parity test");
    let sro_cuh = include_str!("../kernels/sro_common.cuh");
    let board_cuh = include_str!("../kernels/board.cuh");
    let src = format!("{board_cuh}\n{sro_cuh}\n{PARITY_KERNEL_SRC}");
    let kernels = cuda
        .compile(&src, &["sro_parity_kernel"], &["-DUSE_TABLE"])
        .expect("compile parity kernel");
    let kern = &kernels[0];

    let d_boards = cuda.alloc(n * 8).unwrap();
    let d_chunk0 = cuda.alloc(chunk_rung_bytes.len()).unwrap();
    let d_chunk_empty = cuda.alloc(chunk_empty_bytes.len()).unwrap();
    let d_srob = cuda.alloc(srob_bytes.len()).unwrap();
    let d_vht_slots = cuda.alloc(vht2.slots.len() * 4).unwrap();

    cuda.upload(d_boards, &test_boards).unwrap();
    cuda.upload(d_chunk0, &chunk_rung_bytes).unwrap();
    cuda.upload(d_chunk_empty, &chunk_empty_bytes).unwrap();
    cuda.upload(d_srob, &srob_bytes).unwrap();
    cuda.upload(d_vht_slots, &vht2.slots).unwrap();

    let d_out_mix64 = cuda.alloc(n * 8).unwrap();
    let d_out_canon = cuda.alloc(n * 8).unwrap();
    let d_out_best_k = cuda.alloc(n).unwrap();
    let d_out_d0_cb = cuda.alloc(n).unwrap();
    let d_out_d0_b = cuda.alloc(n).unwrap();
    let d_out_sro1_cb = cuda.alloc(n).unwrap();
    let d_out_sro1_b = cuda.alloc(n).unwrap();
    let d_out_sro1_empty = cuda.alloc(n).unwrap();
    let d_out_srob_k0 = cuda.alloc(n).unwrap();
    let d_out_srob_k1 = cuda.alloc(n).unwrap();
    let d_out_srob_k2 = cuda.alloc(n).unwrap();
    let d_out_srob_k3 = cuda.alloc(n).unwrap();
    let d_out_srob_miss = cuda.alloc(n).unwrap();
    let d_out_vht_hit = cuda.alloc(n).unwrap();
    let d_out_vht_q = cuda.alloc(n).unwrap();
    let d_out_vht_omask = cuda.alloc(n * 4).unwrap();
    let d_out_vht_logs = cuda.alloc(n * 4).unwrap();

    let n_i32 = n as i32;
    let vht2_mask = vht2.num_slots() - 1;
    let block = 256u32;
    let grid = ((n as u32) + block - 1) / block;
    let mut args = g2048::args!(
        d_boards,
        n_i32,
        d_chunk0,
        d_chunk_empty,
        d_srob,
        zip_id,
        d_vht_slots,
        vht2_mask,
        d_out_mix64,
        d_out_canon,
        d_out_best_k,
        d_out_d0_cb,
        d_out_d0_b,
        d_out_sro1_cb,
        d_out_sro1_b,
        d_out_sro1_empty,
        d_out_srob_k0,
        d_out_srob_k1,
        d_out_srob_k2,
        d_out_srob_k3,
        d_out_srob_miss,
        d_out_vht_hit,
        d_out_vht_q,
        d_out_vht_omask,
        d_out_vht_logs
    );
    cuda.launch(kern, grid, block, 0, &mut args).unwrap();
    cuda.sync().unwrap();

    let mut gpu_mix64 = vec![0u64; n];
    let mut gpu_canon = vec![0u64; n];
    let mut gpu_best_k = vec![0u8; n];
    let mut gpu_d0_cb = vec![0u8; n];
    let mut gpu_d0_b = vec![0u8; n];
    let mut gpu_sro1_cb = vec![0u8; n];
    let mut gpu_sro1_b = vec![0u8; n];
    let mut gpu_sro1_empty = vec![0u8; n];
    let mut gpu_srob_k0 = vec![0u8; n];
    let mut gpu_srob_k1 = vec![0u8; n];
    let mut gpu_srob_k2 = vec![0u8; n];
    let mut gpu_srob_k3 = vec![0u8; n];
    let mut gpu_srob_miss = vec![0u8; n];
    let mut gpu_vht_hit = vec![0u8; n];
    let mut gpu_vht_q = vec![0u8; n];
    let mut gpu_vht_omask = vec![0u32; n];
    let mut gpu_vht_logs = vec![0f32; n];

    cuda.download(d_out_mix64, &mut gpu_mix64).unwrap();
    cuda.download(d_out_canon, &mut gpu_canon).unwrap();
    cuda.download(d_out_best_k, &mut gpu_best_k).unwrap();
    cuda.download(d_out_d0_cb, &mut gpu_d0_cb).unwrap();
    cuda.download(d_out_d0_b, &mut gpu_d0_b).unwrap();
    cuda.download(d_out_sro1_cb, &mut gpu_sro1_cb).unwrap();
    cuda.download(d_out_sro1_b, &mut gpu_sro1_b).unwrap();
    cuda.download(d_out_sro1_empty, &mut gpu_sro1_empty).unwrap();
    cuda.download(d_out_srob_k0, &mut gpu_srob_k0).unwrap();
    cuda.download(d_out_srob_k1, &mut gpu_srob_k1).unwrap();
    cuda.download(d_out_srob_k2, &mut gpu_srob_k2).unwrap();
    cuda.download(d_out_srob_k3, &mut gpu_srob_k3).unwrap();
    cuda.download(d_out_srob_miss, &mut gpu_srob_miss).unwrap();
    cuda.download(d_out_vht_hit, &mut gpu_vht_hit).unwrap();
    cuda.download(d_out_vht_q, &mut gpu_vht_q).unwrap();
    cuda.download(d_out_vht_omask, &mut gpu_vht_omask).unwrap();
    cuda.download(d_out_vht_logs, &mut gpu_vht_logs).unwrap();

    for ptr in [
        d_boards,
        d_chunk0,
        d_chunk_empty,
        d_srob,
        d_vht_slots,
        d_out_mix64,
        d_out_canon,
        d_out_best_k,
        d_out_d0_cb,
        d_out_d0_b,
        d_out_sro1_cb,
        d_out_sro1_b,
        d_out_sro1_empty,
        d_out_srob_k0,
        d_out_srob_k1,
        d_out_srob_k2,
        d_out_srob_k3,
        d_out_srob_miss,
        d_out_vht_hit,
        d_out_vht_q,
        d_out_vht_omask,
        d_out_vht_logs,
    ] {
        cuda.free(ptr);
    }

    let mut vht_hits = 0usize;
    for (i, &b) in test_boards.iter().enumerate() {
        assert_eq!(gpu_mix64[i], mix64(b), "mix64 mismatch at i={i}");
        let (cb, bk) = canon_board_with_k(b);
        assert_eq!(gpu_canon[i], cb, "canon_board mismatch at i={i}");
        assert_eq!(gpu_best_k[i], bk, "best_k mismatch at i={i}");

        assert_eq!(gpu_d0_cb[i], base_policy_d0(cb), "d0_cb mismatch at i={i}");
        assert_eq!(gpu_d0_b[i], base_policy_d0_board(b), "d0_b mismatch at i={i}");

        assert_eq!(
            gpu_sro1_cb[i],
            lookup_sro1_canon(cb, &chunk_rung),
            "sro1_cb mismatch at i={i}"
        );
        assert_eq!(
            gpu_sro1_b[i],
            lookup_sro1(b, &chunk_rung),
            "sro1_b mismatch at i={i}"
        );
        assert_eq!(
            gpu_sro1_empty[i],
            lookup_sro1(b, &chunk_empty),
            "sro1_empty mismatch at i={i}"
        );

        assert_eq!(
            gpu_srob_k0[i],
            lookup_srob(b, &srob, SRO_KIND_RUNG, 224).unwrap(),
            "srob_k0 mismatch at i={i}"
        );
        assert_eq!(
            gpu_srob_k1[i],
            lookup_srob(b, &srob, SRO_KIND_ZIPPER, zip_id).unwrap(),
            "srob_k1 mismatch at i={i}"
        );
        assert_eq!(
            gpu_srob_k2[i],
            lookup_srob(b, &srob, SRO_KIND_CARRY, 16384).unwrap(),
            "srob_k2 mismatch at i={i}"
        );
        assert_eq!(
            gpu_srob_k3[i],
            lookup_srob(b, &srob, SRO_KIND_WAVEGUIDE, 65408).unwrap(),
            "srob_k3 mismatch at i={i}"
        );
        assert_eq!(
            gpu_srob_miss[i], 0xFF,
            "srob_miss should return 0xFF at i={i}"
        );

        match vht2.lookup_orig(b) {
            Some((q, omask, ls)) => {
                vht_hits += 1;
                assert_eq!(gpu_vht_hit[i], 1, "vht hit mismatch at i={i}");
                assert_eq!(gpu_vht_q[i], q, "vht q_u8 mismatch at i={i}");
                assert_eq!(
                    gpu_vht_omask[i], omask as u32,
                    "vht orig_mask mismatch at i={i}"
                );
                assert!(
                    (gpu_vht_logs[i] - ls).abs() <= 1e-6,
                    "vht log_s mismatch at i={i}: gpu={} vs cpu={ls}",
                    gpu_vht_logs[i]
                );
                assert_eq!(decode_quad_log_f32(q), ls);
            }
            None => {
                assert_eq!(gpu_vht_hit[i], 0, "vht miss mismatch at i={i}");
            }
        }
    }
    assert!(vht_hits > 100, "expected >100 VHT2 hits, got {vht_hits}");
    let _ = vht2_bytes;
}
