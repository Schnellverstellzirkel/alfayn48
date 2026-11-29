# alfayn48

2048 solver and player targeting `P(32768)` from an empty board (published reference record: `87.67%`).

## Build

```bash
cargo build --release --bin <binary>
```

## Key Components

- `src/bin/play_hash.rs` + `kernels/play_hash.cu`: GPU-resident batched expectimax player supporting hashed/dense/INT16+outlier (`215`) N-tuple networks and GPU hash-table endgame lookups (`.ht` / `.vht`).
- `src/bin/blk_gpu.rs` + `kernels/blk_gpu.cu`: GPU retrograde solver for anonymous-wall block subgames.
- `src/bin/distill_blk_ht.rs`: On-policy rollout distiller converting `blk_gpu` outputs into compact GPU `.ht` / `.vht` tables.
- `src/bin/blku.rs`, `src/bin/blkud.rs`, `src/bin/pack_eg_ht.rs`: Distinct-tile exact endgame solvers and `.ht` packer.
- `src/bin/train_gpu.rs` + `kernels/td.cu`: GPU N-tuple TD trainer.
- `src/bin/distill_hash.rs`, `src/bin/distill_hier.rs`: Supervised hash-table distillation tools.
- `alfayn2/`: Python/PyTorch training, distillation, and search prototypes.

## Local Directories

- `weights/`: local quantized/trained networks and GPU `.ht` / `.vht` endgame tables (gitignored).
- `eval/`: pre-trained networks (`combo_w64.bin`, `main8_s3_2152.bin`, `main8_e75M_neutral.bin`) and evaluation logs.
- `out/`: local datasets (`f94_boards.bin`, `f94_afterstates.bin`, `d8_dataset.pt`) and exact endgame tables (`eg_32256_g8/`, `eg_32512_g8/`) (gitignored).
- Large temporary files belong on `/mnt/steamlibrary` (secondary NVMe) rather than `/`.
