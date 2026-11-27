#!/bin/bash
# architecture agent 2026-11-25: the free12 advisor of luck_v35c against data's 994 reference rows: each row's board is one game of one
# move (G2048_BLIST), G2048_F12DUMP prints the stored bits as a mask over the real directions; both must match the row's best_dirs
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=${2:-$S/opt3/f12pol/f12pol_r0_ref.txt}; ST=${1:-$M/mstore/f12_r0_best.cs}
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG G2048_MSTORE
python3 -c "
import struct; open('$A/f12ref_pool.bin', 'wb').write(b''.join(struct.pack('<Q', int(l.split()[0], 16)) for l in open('$R')))"
N=$(( $(stat -c %s $A/f12ref_pool.bin) / 8 ))
G2048_F12=$ST G2048_F12DUMP=1 G2048_BLIST=3 PLAYER_BIN=$A/luck_v35c bash runs/player.sh $N 7 $A/f12ref.out $A/f12ref_pool.bin > /dev/null
python3 - $R $A/f12ref.log <<'PY'
import sys
ref = [l.split() for l in open(sys.argv[1])]; F = {}; B = {}
for l in open(sys.argv[2]):
    p = l.split()
    if p[:1] == ['f12']: F[int(p[1], 16)] = (int(p[2], 16), int(p[3]))
    if p[:1] == ['blist']: B[int(p[2], 16)] = (int(p[3]), int(p[6]), int(p[7]))
km = sum(1 for r in ref if F.get(int(r[0], 16), (None,))[0] == int(r[1], 16))
mm = sum(1 for r in ref if F.get(int(r[0], 16), (0, -1))[1] == int(r[2]))
pm = sum(1 for r in ref if int(r[0], 16) in B and B[int(r[0], 16)][0] < 4 and (int(r[2]) >> B[int(r[0], 16)][0]) & 1 and B[int(r[0], 16)][1:] == (1, 7))
print(f"f12ref: {len(ref)} rows; held with the same key {km}; mask equal to best_dirs {mm}; move played inside best_dirs by free12 (src 1, table 7) {pm}")
PY
grep -h "G2048_F12" $A/f12ref.log | cut -c1-200; echo "f12ref end $(date +%H:%M)"
