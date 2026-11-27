#!/bin/bash
# data agent 2026-11-27 17:15: option 3 read. Waits for Lean's u8x solve (lean_sq/U.2.done and u8x_probe31744.txt), values the last two
# decisions before each real 31744 arrival with u8x's exact values (repr_lowent eval, frozen binary), prices the handoff (handoff.py).
cd /home/amipo/workspace/Glass-of-water/g2048; H=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/opt3u; L=/mnt/steamlibrary/g2048math/lean_sq; D=/mnt/steamlibrary/g2048math/chain
V=${VALS:-$L/u8x_probe31744.txt}; O=${OUTD:-$H/price}; mkdir -p $O
[ -n "${VALS:-}" ] || until [ -f $L/U.2.done ] && [ -s $V ]; do sleep 60; done
bash runs/qrun.sh data 1 2 --est 60 --value 63 -- bash -c "grep -v -i ' nan' $V > $O/vals.txt; wc -l < $V; wc -l < $O/vals.txt" > $O/log.txt 2>&1 || exit 1
bash runs/qrun.sh data 2 3 --est 600 --value 63 -- $H/repr_lowent_frozen eval 31744 2 $H/dec1.txt $O/vals.txt $O/eval1.txt >> $O/log.txt 2>&1 || exit 2
bash runs/qrun.sh data 2 3 --est 900 --value 63 -- $H/repr_lowent_frozen eval 31744 3 $H/dec2.txt $O/vals.txt $O/eval2.txt >> $O/log.txt 2>&1 || exit 3
bash runs/qrun.sh data 1 3 --est 300 --value 63 -- python3 $H/handoff.py $H/arr31744.txt $O/eval1.txt $O/eval2.txt $O/vals.txt > $O/handoff.txt 2>&1 || exit 4
[ -n "${VALS:-}" ] || { mkdir -p $D/handoff; cp $O/handoff.txt $O/eval1.txt $O/eval2.txt $H/handoff.py $D/handoff/; }
