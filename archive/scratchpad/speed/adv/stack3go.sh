#!/bin/bash
# architecture agent 2026-11-26 09:40: after chk40 passes, install luck_v40 and run stack3 (runs/player_stack3.conf) from empty seed 3.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; C=$A/chk40.txt
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q "^chk40 end" $C 2>/dev/null; do sleep 30; done
ok=1; for p in "chk40: live conf: the same out" "chk40: stack1 conf: the same out" "chk40: stack2 conf: the same out" "chk40: s3veto.conf, games 0 to 99" "s3veto fires as luck_s3"; do
  grep -q "$p" $C || { echo "stack3go: chk40 lacks '$p'"; ok=0; }; done
[ $ok = 1 ] || { echo "stack3go: chk40 failed, stack3 not started $(date +%H:%M)"; exit 3; }
[ -x $M/bin/luck_v40 ] || { cp $A/luck_v40c $M/bin/luck_v40.new && mv $M/bin/luck_v40.new $M/bin/luck_v40; }
cmp $A/luck_v40c $M/bin/luck_v40 || exit 3
echo "stack3go: chk40 passed, luck_v40 installed, stack3 starts $(date +%H:%M)"
bash $A/pairretry.sh stack3_empty_3 runs/player_stack3.conf 4000 3 - --looks 4 --name stack3_empty_3 --ram 6 --gpu 900 --value 74 --kind speed
