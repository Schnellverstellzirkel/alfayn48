#!/bin/bash
# compile one Lean file of g2048math with Lean 4.35: lc.sh NAME [-o]
cd /mnt/steamlibrary/g2048math
L=/mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean
if [ "$2" = "-o" ]; then LEAN_PATH=. /usr/bin/time -f "$1 %e s %M KB" $L -o $1.olean $1.lean; else LEAN_PATH=. /usr/bin/time -f "$1 %e s %M KB" $L $1.lean; fi
