#!/bin/bash
# cvarm.sh UNTIL_EPOCH GROUP (architecture agent, 2026-11-23, networks agent's G2048_ALTCV finding): leaf penalty K x relative spread of the
# 64 f94 lookups (sd / max(|mean|, 1)) on leaves with tile sum in [16384, 31744), kernels/td.cu value() under G2048_LEAFCV=K:16384:31744.
# luck_cv = live src + that hook (crate27). Base = luck_cv with nothing set. Arms: K = $KAPPAS (file cvarm.k). 1,000 games of leaf_f94_16384
# per seed and arm; GROUP a seeds 241 242, GROUP b seeds 243 244 (4,000 pairs per arm). First, once: K = 0 on 40 games must equal base.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1; GR=$2
P=$M/pools/leaf_f94_16384.bin; case $GR in a) SEEDS="241 242";; b) SEEDS="243 244";; *) exit 2;; esac; KS=$(cat $N/cvarm.k)
cd /home/amipo/workspace/Glass-of-water/g2048; unset G2048_LEAFCV; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_cv
exec 9> $N/cvarm_$GR.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -e $N/cv_k0.ok ]; then
  bash runs/player.sh 40 41 $N/cv_c_base_$GR.out $P > /dev/null 2>&1; G2048_LEAFCV=0:16384:31744 bash runs/player.sh 40 41 $N/cv_c_k0_$GR.out $P > /dev/null 2>&1
  cmp -s $N/cv_c_base_$GR.out $N/cv_c_k0_$GR.out && { touch $N/cv_k0.ok; echo "check: K = 0 = base bytes ($(date +%H:%M))"; } || { echo "check: K = 0 DIFFERENT, slot stops"; exit 0; }
fi
run() { local out=$1 seed=$2 k=$3; [ -s $out ] && return 0; [ $(left) -lt 1500 ] && return 1; local t0=$(date +%s)
  ( [ $k != base ] && export G2048_LEAFCV=$k:16384:31744; timeout $(( $(left) - 5 )) bash runs/player.sh 1000 $seed $out.part $P > /dev/null 2>&1 ) && [ $(wc -l < $out.part) -eq 1000 ] \
    && { mv $out.part $out; mv ${out%.out}.part.log ${out%.out}.log 2>/dev/null; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
for s in $SEEDS; do for k in base $KS; do run $N/cv_${k}_$s.out $s $k || { echo "slot exit $(date +%H:%M)"; exit 0; }; done; done
n=0; for s in 241 242 243 244; do for k in base $KS; do [ -s $N/cv_${k}_$s.out ] && n=$((n+1)); done; done
if [ $n -eq $(( 4 * (1 + $(echo $KS | wc -w)) )) ] && mkdir $N/cvarm.r.d 2>/dev/null; then echo "read reached at $(date +%H:%M)"
  for k in $KS; do a=""; b=""; for s in 241 242 243 244; do a="$a $N/cv_base_$s.out"; b="$b $N/cv_${k}_$s.out"; done
    echo "== cv: base against K = $k"; python3 runs/luckfit.py $a --pair $b 2>&1 | tail -3; python3 $N/stageout.py cv $k 2>/dev/null; done; fi
echo "slot exit $(date +%H:%M)"
