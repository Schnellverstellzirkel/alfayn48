#!/bin/bash
# sqprobe.sh (tech A 2026-11-26): st13c and st12i rebuilt as probe solves (same list, G 6, cap 80, target, dup, scap as their meta),
# move values on the window boards of the 400 picked games.
W=/mnt/steamlibrary/g2048math/techA/win16; B=/mnt/steamlibrary/g2048math/techA/arr32k/repr_probeu.bin; Z=/mnt/steamlibrary/g2048math/blkz
export RAYON_NUM_THREADS=2
$B 6 $Z/st13c/arr.bin --smin 23392 --min 1 --target 13 --dup 9 --scap 25088 --hcap 80 --u16 --probe $W/probe_sq.u64 $W/probe_st13c.txt > $W/probe_st13c.log 2>&1
$B 6 $Z/st12i/arr.bin --smin 26720 --min 1 --target 12 --dup 8 --scap 29184 --hcap 80 --u16 --probe $W/probe_sq.u64 $W/probe_st12i.txt > $W/probe_st12i.log 2>&1
echo done
