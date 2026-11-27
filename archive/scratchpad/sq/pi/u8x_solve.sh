#!/bin/bash
# u8x_solve.sh OUT PROBE PROBEOUT (Lean 2026-11-27, agreed with data 13:10): uni8q re-solved from 31744 on its own list and flags with the
# fitted exit bands (lean_sq/u8lin.txt), masks into OUT, --probe on data's option 3 pool. The first part is the dry start: RssAnon and
# RssFile sampled every 2 s; past the profile's peak (data's --sizes: tile sum 32568) the peak is logged; over 9.6 GB anon before or
# after it the solve stops (exit 7). Log: lean_sq/u8x_solve.log.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; B=/mnt/steamlibrary/g2048math/blk/uni8q; LIM=$((9600 * 1024))
rm -rf $1; /usr/bin/time -f "%e s %M KB" $T/blkud 8 $B/arr.bin --arrin $B/arr.bin --smin 31744 --target 15 --scap 32848 --dup 10 --hcap 160 --u16 --outv 0 \
  --eps 0.0002 --exitval lin:$L/u8lin.txt --maskout $1 --probe $2 $3 > $L/u8x_solve.log 2>&1 &
W=$!; ma=0; mf=0; told=0; t0=$(date +%s)
while kill -0 $W 2>/dev/null; do P=$(pgrep -x blkud -P $W | head -1); [ -z "$P" ] && P=$W
  a=$(awk '/RssAnon/{print $2}' /proc/$P/status 2>/dev/null); f=$(awk '/RssFile/{print $2}' /proc/$P/status 2>/dev/null)
  [ -n "$a" ] && [ "$a" -gt "$ma" ] && ma=$a; [ -n "$f" ] && [ "$f" -gt "$mf" ] && mf=$f
  if [ "$ma" -gt "$LIM" ]; then kill $P; echo "u8x: anon $((ma / 1024)) MB over the 9.6 GB limit, solve stopped"; exit 7; fi
  s=$(grep -o "tile sum [0-9]*" $L/u8x_solve.log | tail -1 | awk '{print $3}')
  if [ $told = 0 ] && [ -n "$s" ] && [ "$s" -le 32560 ]; then told=1; echo "u8x dry start: peak RssAnon $((ma / 1024)) MB, RssFile $((mf / 1024)) MB to tile sum $s ($(( $(date +%s) - t0 )) s)"; fi
  sleep 2; done
wait $W; r=$?; echo "u8x solve: exit $r, peak RssAnon $((ma / 1024)) MB, RssFile $((mf / 1024)) MB"; grep -E "^G = |mask table| s [0-9]+ KB|probe:|rror|panic" $L/u8x_solve.log; exit $r
