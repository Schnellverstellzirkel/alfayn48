#!/bin/bash
# one arm on the forty-stage table, same 200 boards: F = eight tiles with 1e-2 in the last quarter before 20480, 24576, 28672, 30720 and 31744, the
# present setting elsewhere; I = --pcuttight 2 in the last quarter of every band up to 32768, the plain cut elsewhere
cd /home/amipo/workspace/Glass-of-water/g2048; export BE=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40.txt TAB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40_f.bin
ST="s24576:1 s28672:2 s30720:2 s31744:1 e15:2"; PO="--poolmin 14 --poolmax 14"
case F in
 F) /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/armz.sh q40 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_tight2 200 77 "$ST" "$PO" "schedF=--ahead 6 --pcut 1e-2 --carries 16384,20480,24576,28672,30720,31744 --nearlo 0.125 --nearhi 0.25 --hiahead 8 --hipcut 1e-2 --midahead 6 --midpcut 1e-2";;
 I) /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/armz.sh q40 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_tight2 200 77 "$ST" "$PO" "tightI=--ahead 6 --pcut 1e-2 --carries 16384,20480,24576,28672,30720,31744,32768 --nearlo 0 --nearhi 0.25 --midahead 6 --midpcut 1e-2 --hitight 2";;
esac
