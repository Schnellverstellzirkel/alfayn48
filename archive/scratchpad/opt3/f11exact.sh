#!/bin/bash
# data agent 2026-11-26 06:20: exact 31744 leaf for the late free11 window, iteration I (args: I [home]): the f12exact.sh list (789
# arrangements, G 6 then 8 from 32256, --dup 11), probes = the stop boards of pass A (f11pi/itI_stop.u64). With 'home' the --homed guard
# of f12exact_home.sh (16 two-2048 formations). Writes exact/f11itI_exact[_home].bin (12-byte board, value records).
SP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; S=$SP/opt3; I=$1; H=${2:-}
cd /home/amipo/workspace/Glass-of-water/g2048
X=""; O=$S/exact/f11it${I}_exact.bin; [ "$H" = home ] && X="--homed $(cat $S/f12casc_home.txt)" && O=$S/exact/f11it${I}_exact_home.bin
/usr/bin/time -f "%e s %M KB" target/release/repr_blkuprobe 6 $S/exact/r4_late.u64,$SP/traces3.bin --smin 31744 --min 10 --dup 11 --gsteps 0:6,32256:8 --u16 $X --probe $S/f11pi/it${I}_stop.u64 --probebin $O 2>&1 | grep -v "^   family\|^  tile sum" | cut -c1-300
