#!/bin/bash
# st11k_xd.sh (Lean 2026-11-26, the coordinator's 21:50 order): one st11k build with both fixes. Exits are valued by their destination:
# exits landing in uni6x's family at the "in" survivor bands, others at the "out" bands, both times surv1 (dropstat exitpipe through
# blkud --exitval pipe), and an away 2048 is worth 0.32 of home. First a byte test of the valuer: with the same bands on both sides it
# must give the --vsum of --exitval sums1 on the top layers. Then the full solve, its nd2 split against live st11k, the checks, and the
# sets of live, full and nd2 on the 110 flip boards of stack4st11nd2_own26880_1.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; C=$S/census; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
P=/mnt/steamlibrary/g2048math/u6log/cal/st11kpool; FL=$P.in_uni6x.u8; [ -s $FL ] || { echo "no uni6x flags: run poolsplit.py first"; exit 2; }
A="--target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.32"
# STAGE=prep: the split bands and the byte test only (run at the resume); STAGE=solve: the full solve onward, after the byte test
if [ "${STAGE:-prep}" = prep ]; then
echo "== split bands (away 0.32)"; python3 $C/bands_split.py $C/bands_st11k_s1a32.txt $P $FL $C/bands_st11k_xin.txt $C/bands_st11k_xout.txt home:0.32 || exit 3
echo "== byte test of the valuer on the top layers (sums1 against the pipe with the same bands)"
v1=$($T/blkud 6 $M/st11k/arr.bin --arrin $M/st11k/arr.bin --smin 30720 $A --u16 --outv 0 --exitval sums1:$C/bands_st11k_s1a32.txt --vsum 2>&1 | grep -i "vsum\|checksum")
v2=$(env XP_IN=$C/bands_st11k_s1a32.txt XP_OUT=$C/bands_st11k_s1a32.txt $T/blkud 6 $M/st11k/arr.bin --arrin $M/st11k/arr.bin --smin 30720 $A --u16 --outv 0 --exitval pipe:$S/drop/xp_st11k.sh --vsum 2>&1 | grep -i "vsum\|checksum\|exitpipe")
echo "sums1: $v1"; echo "pipe:  $v2"; [ -n "$v1" ] && [ "$(echo "$v1" | grep -oE "[0-9a-f]{8,}" | head -1)" = "$(echo "$v2" | grep -i "vsum\|checksum" | grep -oE "[0-9a-f]{8,}" | head -1)" ] || { echo "BYTE TEST FAILED: no full solve"; exit 4; }
[ "$(echo "$v1" | grep -oE "[0-9a-f]{16}" | head -1)" != 0000000000000000 ] && echo "$v2" | grep -q "exitpipe: [1-9]" || { echo "BYTE TEST EMPTY: no states or no exits"; exit 4; }
touch $C/xd32_bytetest.ok; echo "byte test passed $(date +%H:%M)"
echo "prep done"; exit 0; fi
[ -f $C/xd32_bytetest.ok ] || { echo "no byte test: run STAGE=prep first"; exit 4; }
# FROOT: the disk of the full mask (about 37 GB), NROOT: the disk of the nd2 split (about 7.5 GB)
FROOT=${FROOT:-$S/lean_exits}; NROOT=${NROOT:-/mnt/steamlibrary/g2048math/lean_exits}; F=$FROOT/st11k_sxd32; O=$NROOT/st11k_xd32nd2
# df watchdog (the floors: / 40 GB, /mnt 50 GB): under 41 or 51 GB the solve is stopped (SIGSTOP, not killed) and the script says so
( while sleep 60; do r=$(df -BG --output=avail / | tail -1 | tr -dc 0-9); m=$(df -BG --output=avail /mnt/steamlibrary | tail -1 | tr -dc 0-9)
    if [ "$r" -lt 41 ] || [ "$m" -lt 51 ]; then for p in $(pgrep -f "blkud.*st11k_sxd32"); do kill -STOP $p; done; echo "WATCHDOG $(date +%H:%M): / $r GB, /mnt $m GB: the solve is stopped (kill -CONT to go on)"; break; fi; done ) &
WD=$!
echo "== full solve into $F"
env EXM=pipe XROOT=$FROOT GB=$C/gate_st11k.txt bash $C/resolve_sums.sh st11k xd32 $S/drop/xp_st11k.sh 6 --smin 28928 $A
kill $WD 2>/dev/null
[ -f $C/resolve_st11k_sxd32.done ] || { echo "solve did not finish"; exit 5; }
echo "== nd2 split against live st11k"; $T/dropstat merge $M/st11k $F $O --advised; du -sh $O; $T/dropstat mcheck $M/st11k $F $O --advised
echo "== set changes of nd2 against live (games from empty)"; $T/exitvis cmpmask $M/st11k $O $C/exitadj_st11k.bin 12000 $C/disjoint_st11k_xd32nd2.bin $C/admit_st11k_xd32nd2.bin
echo "== the 110 flip boards: sets of live, st11k_nd2, full and nd2"; python3 $S/drop/flip11_div.py $F $O > $S/drop/flip11_div_xd32.txt; grep -v "^gained\|^lost" $S/drop/flip11_div_xd32.txt | head -40
python3 - $S/drop/flip11_div_xd32.txt <<'PY'
import sys, collections
C = collections.Counter()
for l in open(sys.argv[1]):
    if not l.startswith(('gained', 'lost')): continue
    res = l.split()[0]; p = l.split(' | '); sets = p[3]; w = sets.split()
    live, nd2, full, xnd2 = w[1], w[3], w[5], w[7]
    C[(res, 'full = live' if full == live else ('full = st11k_nd2' if full == nd2 else 'full other'))] += 1
    C[(res, 'xd nd2 = live' if xnd2 == live else ('xd nd2 = st11k_nd2' if xnd2 == nd2 else 'xd nd2 other'))] += 1
for k in sorted(C): print(k, C[k])
PY
echo "st11k_xd done $(date +%H:%M)"
