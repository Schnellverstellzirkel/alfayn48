#!/bin/bash
# ring_dry2.sh (copy of ring_dry.sh: the progress read now matches only the "  tile sum N," lines; ring_dry.sh matched the header "of tile sum 32740" and stopped after 2 s; Lean 2026-11-27, coordinator's memory order of 10:31): a short dry start of the sqX ring solve with the mapped --stream
# (blkud of 10:36, byte-checked 56/56 against sq8y). Runs past the profile's peak at tile sum 32824 (13% of the states) to 32812,
# samples RssAnon and RssFile every 2 s, then stops and removes its output.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release
SD=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/strm_ring; O=$L/sqX_dry; rm -rf $SD $O
$T/blkud 8 $L/arrX_all.bin --arrin $L/arrX_all.bin --smin 32740 --target 15 --scap 32848 --dup 10 --hcap 160 --u16 --outv 0 --eps 0.0002 --maskout $O --stream $SD > $L/ring_dry.log 2>&1 &
P=$!; ma=0; mf=0; t0=$(date +%s); s=""
while kill -0 $P 2>/dev/null; do a=$(awk '/RssAnon/{print $2}' /proc/$P/status 2>/dev/null); f=$(awk '/RssFile/{print $2}' /proc/$P/status 2>/dev/null)
  [ -n "$a" ] && [ "$a" -gt "$ma" ] && ma=$a; [ -n "$f" ] && [ "$f" -gt "$mf" ] && mf=$f
  s=$(grep -oE "^  tile sum [0-9]+," $L/ring_dry.log | tail -1 | tr -dc 0-9); if [ -n "$s" ] && [ "$s" -le 32812 ]; then break; fi
  [ $(( $(date +%s) - t0 )) -gt 2400 ] && break; sleep 2; done
kill $P 2>/dev/null; wait $P 2>/dev/null; echo "dry start: peak RssAnon $((ma / 1024)) MB, peak RssFile $((mf / 1024)) MB, reached tile sum $s in $(( $(date +%s) - t0 )) s"
grep -E "tile sum|rror|panic" $L/ring_dry.log | tail -3; du -sh $SD 2>/dev/null; rm -rf $SD $O
