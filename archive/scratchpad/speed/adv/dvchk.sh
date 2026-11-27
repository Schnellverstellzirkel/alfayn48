#!/bin/bash
# architecture agent 2026-11-26 15:05: port check of tech A's dvwin (G2048_DEATHVETO=0.5 G2048_DEATHVETOALL=1 G2048_DEATHVETOHI=31744) into
# luck_v40 (repo luck.rs 2a0328b7, whose dvall code is luck_dvh's plus s3veto and the networks head, both off here). 500 games of own16384
# seed 1 from --first 0 (tech A's fired games 8 163 228 288 321 470 among them) on the live conf at FLIGHT 256, against tech A's
# luck_dvh chunk techA/win16/dvw_own/s1_0.out (same conf, same pool and seed; its G2048_DVLOG and --srclog only print). Byte check: 0 lines differ.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; D=$A/dvchk; mkdir -p $D
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DEATHVETO G2048_DEATHVETOALL G2048_DVLOG
PLAYER_CONF=$A/player_dvchk.conf bash runs/player.sh 500 1 $D/v40.out $M/pools/own/own16384.bin --first 0 | tail -1 | cut -c1-200
grep "G2048_DEATHVETO" $D/v40.log | cut -c1-200
python3 - $D/v40.out $M/techA/win16/dvw_own/s1_0.out <<'PY'
import sys
a = open(sys.argv[1]).read().splitlines(); b = open(sys.argv[2]).read().splitlines()[:500]; assert len(a) == len(b) == 500, (len(a), len(b))
d = [g for g in range(500) if a[g] != b[g]]; f = [8, 163, 228, 288, 321, 470]
print(f"dvchk: 500 games, {len(d)} differ from luck_dvh (byte check: 0); fired games {' '.join(map(str, f))}: {'all equal' if not set(f) & set(d) else 'DIFFER ' + str(sorted(set(f) & set(d)))}; wins {sum(int(x.split()[0]) for x in a)} against {sum(int(x.split()[0]) for x in b)}")
PY
echo "dvchk end $(date +%H:%M)"
