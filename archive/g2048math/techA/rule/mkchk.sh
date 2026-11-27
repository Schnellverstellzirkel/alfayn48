#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP; T=/mnt/steamlibrary/g2048math/techA; P=/mnt/steamlibrary/g2048math/pools/arr31744_ours.bin; O=$T/rule/play
cd $T/src_t3 && CARGO_TARGET_DIR=$T/target cargo build --release --offline --bin luck 2>&1 | grep -E '^error|Finished' -A7 | head -20; cp $T/target/release/luck $T/luck_t3m; cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=64
PLAYER_BIN=$T/luck_t3r bash runs/player.sh 64 7 $O/mkchk_r.out $P > /dev/null 2>&1; PLAYER_BIN=$T/luck_t3m bash runs/player.sh 64 7 $O/mkchk_m.out $P > /dev/null 2>&1
cmp $O/mkchk_r.out $O/mkchk_m.out && echo "MASKKEEP OFF: same bytes" || echo "MASKKEEP OFF: DIFFER"
: > $O/empty.u64; G2048_MASKKEEP=$O/empty.u64:1 PLAYER_BIN=$T/luck_t3m bash runs/player.sh 64 7 $O/mkchk_e.out $P > /dev/null 2>&1; grep -o 'G2048_MASKKEEP: [0-9].*' $O/mkchk_e.log
