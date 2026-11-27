# the 2-ply store loss for the base cut and Lean's near-chain variants k = 7, 6, 5 (D = 0, 1, 2), joined by key on the union values
S2=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; B=/home/amipo/workspace/Glass-of-water/g2048/target/release/repr_store2ply
V="$S2/keep9999v_L{L}.bin"; G="$S2/bag_L{L}.bin"; export RAYON_NUM_THREADS=2
echo "== base"; /usr/bin/time -f '%e s %M KB' $B "$V" "$G"
for k in 7 6 5; do echo "== k $k"; S2P_CUT="$S2/keepv${k}_L{L}.bin" S2P_D=$((7 - k)) /usr/bin/time -f '%e s %M KB' $B "$V" "$G"; done
echo "== base, bag diagnostics by level"; S2P_DIAG=1 S2P_DIAGONLY=1 $B "$V" "$G"
# real boards as roots (Lean 11-25): the plain 99.99% cut of the all-arrival 32512 closure with its visit weights, decided at level 0, every leaf shifted on its own
R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/roots32512_plain9999.bin
echo "== real roots, base"; S2P_ROOTS=$R /usr/bin/time -f '%e s %M KB' $B "$V" "$G"
for k in 7 6 5; do echo "== real roots, k $k"; S2P_ROOTS=$R S2P_CUT="$S2/keepv${k}_L{L}.bin" S2P_D=$((7 - k)) /usr/bin/time -f '%e s %M KB' $B "$V" "$G"; done
echo "== real roots, base, bag diagnostics by level"; S2P_ROOTS=$R S2P_DIAG=1 S2P_DIAGONLY=1 $B "$V" "$G"
