#!/bin/bash
# data agent 2026-11-27 03:05: strict evaluation of pass I of the after-31744 PI (args: I POLICYFILE [FLOOR]): the closure of w32pi_A.sh with
# repr_freesolve14 FREE_UNKSTRICT=1 (a state without a live move takes (0, 1), so a certificate holds whatever the live player does there).
# Gain dump itIS_gain.bin (flag bit 0: the state took the live move). No pool files.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; POL=$2; F=${3:-24}; P=$D/it${I}S
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
env FREE_UNKSTRICT=1 FREE_POLICY=$POL FREE_PI=1 FREE_GAINDUMP=${P}_gain.bin FREE_OPEN0=0.0009765625 CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve14 $S/w32/roots31744.bin 5567 2>&1 | grep -E "UNKSTRICT|roots|live|round 0:|PI,|KB|panicked|FREE_RMAX" | cut -c1-420
