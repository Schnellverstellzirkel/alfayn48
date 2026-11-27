#!/bin/bash
# architecture agent 2026-11-25: data's eps-set cut (every move of uni8q's eps set expanded, free boards held), u16 store, mask 1 on luck_v27c:
# fidelity on the 1,000 games (seed 73) and the paired test (seeds 75 + 76 against the flag-off outs of luck_cs3)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; B=$A/luck_v27c
python3 - "$O/cut32512_eps9999_A.bin" "$A/ekeep_L0.bin" <<'PY'
import sys, numpy as np
r = np.fromfile(sys.argv[1], dtype=[('b', '<u8'), ('v', '<f8')]); print(f"{len(r)} boards with values, mean {r['v'].mean():.5f}, NaN {np.isnan(r['v']).sum()}")
o = np.zeros(len(r), dtype=[('b', '<u8'), ('v', '<f4'), ('w', '<f4')]); o['b'] = r['b']; o['v'] = r['v']; o['w'] = 1.0; o.tofile(sys.argv[2])
PY
$A/chainstore_v27c build $A/e_u16.cs "$A/ekeep_L{L}.bin" "$A/none_{L}.bin" --code u16 --d 8 | tail -1 | cut -c150-330
rm -f "${A:?}/ekeep_L0.bin"
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSMASK=1 G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$B runs/player.sh 1000 73 $A/em_u16.txt $P | tail -1
cmp $A/rc_off.txt $A/em_u16.txt && echo "mask 1 check, eps store: same bytes as flag off"; grep -h "G2048_CHAINSTORE mask\|G2048_CSMASK" $A/em_u16.log | cut -c1-560
python3 - $A/em_u16.log <<'PY'
import sys, re, collections
C = collections.Counter()
for l in open(sys.argv[1]):
    if not l.startswith("csmdump"): continue
    m = re.search(r"k (\d) store (.*) uni8q (.*)$", l); k = int(m.group(1))
    if k != 1: C[f"k{k}"] += 1; continue
    s = [x == "true" for x in re.findall(r"true|false", m.group(2))]; u = [x == "true" for x in re.findall(r"true|false", m.group(3))]
    sub = all(not a or b for a, b in zip(s, u)); sup = all(not b or a for a, b in zip(s, u))
    C["store narrower" if sub else "store wider" if sup else "crossed"] += 1
print("set differences:", dict(C))
PY
echo "==== pair $(date +%H:%M)"
for r in "75 5839" "76 2353"; do set -- $r
  G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSMASK=1 PLAYER_BIN=$B runs/player.sh $2 $1 $A/pe_u16_$1.txt $P | tail -1
  grep -h "G2048_CHAINSTORE mask" $A/pe_u16_$1.log | cut -c1-300; done
cat $A/pe_u16_75.txt $A/pe_u16_76.txt > $A/pe_u16.txt; python3 runs/luckpair.py $A/pr_off.txt $A/pe_u16.txt
echo "epsm end $(date +%H:%M)"
