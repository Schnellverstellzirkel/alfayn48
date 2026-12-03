import argparse, os, sys, time
import numpy as np
import torch

sys.path.insert(0, os.getcwd())
from alfayn2.sym_ngp_v2 import SymNGPv2, save_sngp, load_sngp, LIN14_SIZE, LIN15_SIZE, LIN26_S0_TOTAL, LIN49_R8_OFF


def extract_b14(stage_16_f32: np.ndarray, npats: int) -> np.ndarray:
    arr = stage_16_f32.reshape(npats, 16, 16, 16, 16, 16, 16)
    return np.ascontiguousarray(arr[:, :14, :14, :14, :14, :14, :14]).reshape(-1)


def extract_b15(stage_16_f32: np.ndarray, npats: int) -> np.ndarray:
    arr = stage_16_f32.reshape(npats, 16, 16, 16, 16, 16, 16)
    return np.ascontiguousarray(arr[:, :15, :15, :15, :15, :15, :15]).reshape(-1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ckpt", help="Raw train_gpu FP32 checkpoint (.bin)")
    ap.add_argument("out", help="Output SNGP .bf16 path")
    ap.add_argument("--lin-bits", type=int, required=True, choices=[44, 45, 46, 47, 48, 49])
    ap.add_argument("--s0", default="/content/data/s3_2152_ga.f32", help="Stage 0 8x6 Base-14 FP32 file (ignored for lin48)")
    ap.add_argument("--wink", type=float, default=300000.0)
    ap.add_argument("--check", default="out/d8_late_30720.u64")
    args = ap.parse_args()

    t0 = time.time()
    if args.lin_bits == 44:
        n_stages, npats, n_rel8 = 6, 8, 0
    elif args.lin_bits == 45:
        n_stages, npats, n_rel8 = 7, 8, 0
    elif args.lin_bits == 46:
        n_stages, npats, n_rel8 = 11, 8, 0
    elif args.lin_bits == 49:
        n_stages, npats, n_rel8 = 11, 16, 4
    else:
        n_stages, npats, n_rel8 = 11, 16, 0

    n_16 = (npats + n_rel8) * (1 << 24)
    n_15 = npats * LIN15_SIZE
    fsize = os.path.getsize(args.ckpt)
    expected = n_stages * n_16 * 4
    assert fsize == expected, f"Size mismatch for lin{args.lin_bits}: got {fsize}, expected {expected}"
    print(f"Packing FP32 lin{args.lin_bits} ({n_stages} stages, {npats}x6+{n_rel8}x8r) from {args.ckpt}, wink={args.wink}")

    mm = np.memmap(args.ckpt, dtype=np.float32, mode="r", shape=(n_stages, n_16))

    model = SymNGPv2(lin_bits=args.lin_bits).to(torch.bfloat16)
    with torch.no_grad():
        for name, p in model.named_parameters():
            if name != "lin6.weight":
                p.zero_()
        raw_i16 = model.lin6.weight.data.view(torch.int16).squeeze(-1)
        if args.lin_bits == 48:
            n_s0_u16 = 2 * 16 * LIN14_SIZE
            w14 = (extract_b14(mm[0], 16) * np.float32(1.0 / args.wink)).astype("<f4", copy=False)
            print(f"  S0(16x6 FP32): mean={w14[::200].mean():.6f} std={w14[::200].std():.6f} min={w14.min():.4f} max={w14.max():.4f}")
            raw_i16[:n_s0_u16].copy_(torch.from_numpy(w14.view(np.int16).copy()))
            late_base = n_s0_u16
        else:
            s0_raw = np.memmap(args.s0, dtype=np.float32, mode="r")
            s0 = np.array(s0_raw[:LIN26_S0_TOTAL], dtype=np.float32) * 1.0e-5
            model.lin6.weight.data[:LIN26_S0_TOTAL, 0].copy_(torch.from_numpy(s0).to(torch.bfloat16))
            late_base = LIN26_S0_TOTAL
        for slot in range(n_stages - 1):
            src_st = slot + 1
            w15 = (extract_b15(mm[src_st, : npats * (1 << 24)], npats) * np.float32(1.0 / args.wink)).astype("<f4", copy=False)
            print(f"  S{src_st}(6t): mean={w15[::200].mean():.6f} std={w15[::200].std():.6f} min={w15.min():.4f} max={w15.max():.4f}")
            off = late_base + slot * (2 * n_15)
            raw_i16[off : off + 2 * n_15].copy_(torch.from_numpy(w15.view(np.int16).copy()))
            if n_rel8 > 0:
                r8 = (np.array(mm[src_st, npats * (1 << 24) :], dtype=np.float32) * np.float32(1.0 / args.wink))
                print(f"  S{src_st}(8r): mean={r8[::200].mean():.6f} std={r8[::200].std():.6f} min={r8.min():.4f} max={r8.max():.4f}")
                r8_off = LIN49_R8_OFF + slot * n_rel8 * (1 << 24)
                model.lin6.weight.data[r8_off : r8_off + n_rel8 * (1 << 24), 0].copy_(torch.from_numpy(r8).to(torch.bfloat16))

    save_sngp(model, args.out)
    sz = os.path.getsize(args.out) / (1024 * 1024)
    print(f"Saved {args.out} ({sz:.2f} MiB) in {time.time() - t0:.1f}s")

    if args.check and os.path.exists(args.check):
        arr = np.fromfile(args.check, dtype=np.uint64, count=5)
        g = torch.tensor([[(int(b) >> (4 * i)) & 0xF for i in range(16)] for b in arr], dtype=torch.long).view(-1, 4, 4)
        b_corner = [[14, 4, 3, 2], [3, 2, 1, 0], [1, 0, 0, 0], [0, 0, 0, 0]]
        b_center = [[2, 4, 3, 2], [3, 14, 1, 0], [1, 0, 0, 0], [0, 0, 0, 0]]
        gs1 = torch.tensor([b_corner, b_center], dtype=torch.long)
        with torch.no_grad():
            l, _ = model(g)
            ps = torch.exp(l).numpy()
            l1, _ = model(gs1)
            p1 = torch.exp(l1).tolist()
        print("  d8_late_30720 first 5 probs:", [round(float(x), 6) for x in ps])
        print(f"  S1 corner vs center sanity: corner={p1[0]:.4f} vs center={p1[1]:.4f}")


if __name__ == "__main__":
    main()
