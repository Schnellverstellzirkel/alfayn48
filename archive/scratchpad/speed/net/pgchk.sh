#!/bin/bash
# pgchk.sh UNTIL (architecture agent, 2026-11-23, networks' defect "a game did not finish"): par_games let a worker leave when its groups were
# empty even with games unstarted. N/luck_pgfix = shared src + the fix (crate32). (1) the repro: 16 games of f94_3ply_31744 with every board on
# the CPU searcher (--cfull 0:16:0.05), shared build (N/luck_fol2) and fixed build; (2) the fixed build against PLAYER_FLIGHT=0 on the same games;
# (3) live: 100 games of entry_28672 seed 7 against lvchk's bytes (b4d82e9809).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf; P=$M/pools/f94_3ply_31744.bin
PLAYER_BIN=$N/luck_fol2 bash runs/player.sh 16 5 $N/pg_old.out $P --cfull 0:16:0.05 > $N/pg_old.txt 2>&1; echo "(1) shared build: exit $?, $(wc -l < $N/pg_old.out 2>/dev/null) lines, $(grep -ho "a game did not finish" $N/pg_old.log $N/pg_old.txt 2>/dev/null | head -1)"
PLAYER_BIN=$N/luck_pgfix bash runs/player.sh 16 5 $N/pg_new.out $P --cfull 0:16:0.05 > /dev/null 2>&1; echo "(1) fixed build: exit $?, $(wc -l < $N/pg_new.out) lines"
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_pgfix bash runs/player.sh 16 5 $N/pg_cpu.out $P --cfull 0:16:0.05 > /dev/null 2>&1
cmp -s $N/pg_new.out $N/pg_cpu.out && echo "(2) fixed flight = PLAYER_FLIGHT=0 bytes" || echo "(2) fixed flight DIFFERS from PLAYER_FLIGHT=0"
PLAYER_BIN=$N/luck_pgfix bash runs/player.sh 100 7 $N/pg_live.out $M/pools/entry_28672.bin > /dev/null 2>&1
[ "$(md5sum < $N/pg_live.out | cut -c1-10)" = b4d82e9809 ] && echo "(3) live 100 games: same bytes as lvchk (b4d82e9809)" || echo "(3) live 100 games: DIFFERENT ($(md5sum < $N/pg_live.out | cut -c1-10))"
