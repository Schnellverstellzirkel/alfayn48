#!/bin/bash
# techniques agent A: the record player's d8 move on each of our 2,000 window boards (MX_BOARDS mode of 2048b.v6), RSS sampled every 5 s
cd /mnt/steamlibrary/g2048math/macroxue/run || exit 1
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx
export MX_NOSAVE=1 MX_BOARDS=$D/${1:-mxin.txt}
../bin/2048b.v6 -d8 -R15 -s 2 > $D/mxout.txt 2> $D/mxerr.txt &
P=$!; mx=0
while kill -0 $P 2>/dev/null; do a=$(awk '/RssAnon/{print $2}' /proc/$P/status 2>/dev/null); f=$(awk '/RssFile/{print $2}' /proc/$P/status 2>/dev/null)
  [ -n "$a" ] && [ "$a" -gt "$mx" ] && mx=$a; echo "$(date +%T) anon_kB $a file_kB $f" >> $D/mx.mem; sleep 5; done
wait $P; echo "exit $? max RssAnon $mx kB" >> $D/mx.mem; echo "asked: done" >> $D/mx.mem
