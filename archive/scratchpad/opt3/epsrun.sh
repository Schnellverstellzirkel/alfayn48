#!/bin/bash
# data agent 2026-11-25: the eps-set closure and cut (1 core), then solve A probed on the 99.99% need cut (2 cores)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; cd /home/amipo/workspace/Glass-of-water/g2048
bash runs/qrun.sh data 1 5 --est 1500 --value 60 -- bash $S/epsclos.sh > $S/epsclos.txt 2>&1 || { echo "closure step failed"; cat $S/epsclos.txt; exit 1; }
[ -s $S/cut32512_eps9999.u64 ] || { echo "no cut file"; cat $S/epsclos.txt; exit 1; }
sed "s|cut32512_plain9999|cut32512_eps9999|g" $S/probeA_cut.sh > $S/probeA_eps.sh
bash runs/qrun.sh data 2 9 --est 4000 --value 60 -- bash $S/probeA_eps.sh > $S/probeA_eps.txt 2>&1
cat $S/epsclos.txt; cat $S/probeA_eps.txt; ls -la $S/cut32512_eps9999_A.bin
