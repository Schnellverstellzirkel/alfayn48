#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
cd /home/amipo/workspace/Glass-of-water/g2048
while pgrep -f "$S/q1.sh" >/dev/null; do sleep 2; done
FAT="--config profile.release.lto=\"fat\" --config profile.release.codegen-units=1 --config profile.release.panic=\"abort\""
BINS="--bin luck --bin minifree --bin tb2"
echo "### build v2g (v2 flags + debuginfo=2)"; date
( time CARGO_TARGET_DIR=$T/v2g RUSTFLAGS="-C target-cpu=native -C debuginfo=2" taskset -c 2,3 cargo build --release -j2 --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck ) 2>&1 | tail -4
echo "### build lcount"; date
( cd $S/lcount && time CARGO_TARGET_DIR=$T/lcount RUSTFLAGS="-C target-cpu=native" taskset -c 2,3 cargo build --release -j2 --offline ) 2>&1 | tail -6
echo "### extra counters v2 W1"; date
$S/meas.sh $T/v2/release v2x1 w1 cycles:u,instructions:u,L1-dcache-loads:u,L1-dcache-load-misses:u,cache-misses:u,dTLB-load-misses:u
$S/meas.sh $T/v2/release v2x2 w1 ls_dmnd_fills_from_sys.local_l2:u,ls_dmnd_fills_from_sys.local_ccx:u,ls_dmnd_fills_from_sys.dram_io_near:u,ls_sw_pf_dc_fills.local_l2:u,ls_sw_pf_dc_fills.local_ccx:u,ls_sw_pf_dc_fills.dram_io_near:u
$S/meas.sh $T/v2/release v2x3 w1 ls_pref_instr_disp.prefetch:u,ls_hw_pf_dc_fills.all:u,ls_l1_d_tlb_miss.all:u,ls_l1_d_tlb_miss.all_l2_miss:u,ls_l1_d_tlb_miss.tlb_reload_4k_l2_miss:u,ls_l1_d_tlb_miss.tlb_reload_2m_l2_miss:u
echo "### perf record v2g W1"; date
export RAYON_NUM_THREADS=2 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
taskset -c 2,3 perf record -o $S/res/v2g.perf.data -e cycles:u -F 4999 -- $T/v2g/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > $S/res/v2g.rec.out 2> $S/res/v2g.rec.err
tail -2 $S/res/v2g.rec.err
echo "### lcount"; date
taskset -c 2,3 $T/lcount/release/lcount /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 /mnt/steamlibrary/g2048math/pools/scr30720_row.bin $S/res/lcount.games > $S/res/lcount.out 2>&1
cat $S/res/lcount.out
awk '{print $3, $4}' $S/res/v0.w1a.games | cmp - $S/res/lcount.games && echo "lcount replays the same games as luck"
echo "### PGO"; date
rm -rf $S/pgo; mkdir -p $S/pgo
( time CARGO_TARGET_DIR=$T/v3gen RUSTFLAGS="-C target-cpu=native -C profile-generate=$S/pgo" taskset -c 2,3 cargo build --release -j2 --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck --bin minifree --bin tb2 ) 2>&1 | tail -4
$S/meas.sh $T/v3gen/release pgogen w1
W2G=5 $S/meas.sh $T/v3gen/release pgogen w2
$S/meas.sh $T/v3gen/release pgogen w3
ls -la $S/pgo | head
~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata merge -o $S/pgo/merged.profdata $S/pgo/*.profraw; ls -la $S/pgo/merged.profdata
( time CARGO_TARGET_DIR=$T/v3 RUSTFLAGS="-C target-cpu=native -C profile-use=$S/pgo/merged.profdata" taskset -c 2,3 cargo build --release -j2 --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck --bin minifree --bin tb2 ) 2>&1 | tail -6
$S/runvar.sh v3
date; echo "### q2 done"
