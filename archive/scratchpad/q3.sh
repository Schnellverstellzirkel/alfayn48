#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
cd /home/amipo/workspace/Glass-of-water/g2048
while pgrep -f "$S/q2.sh" >/dev/null; do sleep 2; done
echo "### knob sweeps on v2 (W1)"; date
for lc in 14 15 16 18; do G2048_LCBITS=$lc $S/meas.sh $T/v2/release v2lc$lc w1; done
for tt in 14 16; do G2048_TTBITS=$tt $S/meas.sh $T/v2/release v2tt$tt w1; done
G2048_HUGE=0 $S/meas.sh $T/v2/release v2nohuge w1 cycles:u,instructions:u,cache-misses:u,dTLB-load-misses:u
echo "### huge pages of a default run"
( export RAYON_NUM_THREADS=2 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  taskset -c 2,3 $T/v2/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > /dev/null 2>&1 &
  P=$!; sleep 9; grep -E 'Rss|AnonHugePages' /proc/$P/smaps_rollup; wait $P )
echo "### build v4a: nightly, build-std, fat LTO"; date
( time CARGO_TARGET_DIR=$T/v4a RUSTFLAGS="-C target-cpu=native" taskset -c 2,3 cargo +nightly build --release -j2 --offline --locked -Z build-std=std,panic_abort --target x86_64-unknown-linux-gnu --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck --bin minifree --bin tb2 ) 2>&1 | tail -8
if [ -x $T/v4a/x86_64-unknown-linux-gnu/release/luck ]; then mkdir -p $T/v4a/release; cp $T/v4a/x86_64-unknown-linux-gnu/release/{luck,minifree,tb2} $T/v4a/release/; $S/runvar.sh v4a; fi
echo "### build v4b: v2 + inline-threshold=1000"; date
( time CARGO_TARGET_DIR=$T/v4b RUSTFLAGS="-C target-cpu=native -C llvm-args=-inline-threshold=1000" taskset -c 2,3 cargo build --release -j2 --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck --bin minifree --bin tb2 ) 2>&1 | tail -4
$S/runvar.sh v4b
date; echo "### q3 done"
