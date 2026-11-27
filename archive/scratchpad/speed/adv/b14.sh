#!/bin/bash
# architecture agent 2026-11-25: build luck_cs14 (crate with patch_msmiss) (msmiss.sh checks its bytes: check mode must give the flag-off out lines)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
JOBS=1 bash $A/build.sh > $A/b14.txt 2>&1; grep -q Finished $A/b14.txt || { echo "build FAILED"; cat $A/b14.txt; exit 3; }
cp $S/tgt_adv/release/luck $A/luck_cs14.new && mv $A/luck_cs14.new $A/luck_cs14; md5sum $A/luck_cs14
