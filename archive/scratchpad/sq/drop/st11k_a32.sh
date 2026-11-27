#!/bin/bash
# st11k with an away 2048 worth 0.32 of home (networks' R), exits sums1 with the same away weight; then the nd2 split against live st11k
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
env EXM=sums1 XROOT=$S/lean_exits GB=$S/census/gate_st11k.txt bash $S/census/resolve_sums.sh st11k s1a32 $S/census/bands_st11k_s1a32.txt 6 --smin 28928 --target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.32
echo "== nd2 split against live st11k"
$T/dropstat merge $M/st11k $S/lean_exits/st11k_ss1a32 $S/lean_exits/st11k_a32nd2 --advised; du -sh $S/lean_exits/st11k_a32nd2
$T/dropstat mcheck $M/st11k $S/lean_exits/st11k_ss1a32 $S/lean_exits/st11k_a32nd2 --advised
$T/exitvis advise $M/st11k $S/lean_exits/st11k_ss1a32 $S/lean_exits/st11k_a32nd2 -- $(grep -v "^#" $S/census/gate_st11k.txt | awk '{print $1}') > $S/drop/advise_st11k_a32nd2.txt
python3 -c "
L=[l.rstrip().split('|') for l in open('$S/drop/advise_st11k_a32nd2.txt')]; g=lambda x: x.split(':')[1].strip(); v=[(g(a[1]),g(a[2]),g(a[3])) for a in L]
print(len(v),'gate boards; nd2 = full on',sum(b==c for a,b,c in v),'; the others are boards live does not advise:',all(a=='all' for a,b,c in v if b!=c))"
echo "== set changes of the nd2 split against live (games from empty)"; $T/exitvis cmpmask $M/st11k $S/lean_exits/st11k_a32nd2 $S/census/exitadj_st11k.bin 12000 $S/census/disjoint_st11k_a32nd2.bin $S/census/admit_st11k_a32nd2.bin
echo "st11k_a32 done $(date +%H:%M)"
