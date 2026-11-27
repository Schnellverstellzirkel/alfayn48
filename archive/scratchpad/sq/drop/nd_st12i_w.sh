#!/bin/bash
# the nd2 split of st12i sums1w against live st12i, its check, the 9 gate boards and the set changes
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk; export RAYON_NUM_THREADS=2
F=$S/lean_exits/st12i_ss1wb64; O=$S/lean_exits/st12i_w_nd2
$T/dropstat merge $M/st12i $F $O --advised; du -sh $O
$T/dropstat mcheck $M/st12i $F $O --advised
$T/exitvis advise $M/st12i $F $O -- $(grep -v "^#" /mnt/steamlibrary/g2048math/techA/win16/sq_gate_boards.txt | awk '$4=="st12i" {print $1}') > $S/drop/advise_st12i_w_nd2.txt
python3 -c "
L=[l.rstrip().split('|') for l in open('$S/drop/advise_st12i_w_nd2.txt')]; g=lambda x: x.split(':')[1].strip(); v=[(g(a[1]),g(a[2]),g(a[3])) for a in L]
print(len(v),'gate boards; nd2 = full on',sum(b==c for a,b,c in v),'; the others are boards live does not advise:',all(a=='all' for a,b,c in v if b!=c))"
echo "== set changes of the nd2 split against live (games from empty)"; $T/exitvis cmpmask $M/st12i $O $S/census/exitadj_st12i.bin 12000 $S/census/disjoint_st12i_w_nd2.bin $S/census/admit_st12i_w_nd2.bin
echo "nd_st12i_w done $(date +%H:%M)"
