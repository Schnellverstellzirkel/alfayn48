#!/bin/bash
# B's large job (re-queued at 20 GB, stops at 19 GB or 35 min): wait until a process above 12 GB has run and gone, or until $S/bgo (the coordinator's hold lift); then D's slot and the --form chain. The rule arms are closed.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
big() { ps -eo rss= | awk '$1 > 12000000 {n++} END {print n+0}'; }
until [ $(big) -gt 0 ] || [ -e $S/bgo ]; do sleep 20; done
z=0; while [ ! -e $S/bgo ] && [ $z -lt 3 ]; do [ $(big) -gt 0 ] && z=0 || z=$((z+1)); sleep 20; done
echo "- Networks agent $(date +%H:%M): techniques agent B's large job has ended (or the hold was lifted); my GPU chain resumes with D's slot, then the --form chain." >> JOURNAL.md
bash $S/formrun.sh > $S/formrun.log 2>&1
