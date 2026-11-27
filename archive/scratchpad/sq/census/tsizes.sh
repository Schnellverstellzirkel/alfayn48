#!/bin/bash
# peak and state count of a re-solve of each live table on its own arrangement list
B=/mnt/steamlibrary/g2048math/tgt_lean/release/blkud; M=/mnt/steamlibrary/g2048math/blk
one() { n=$1; shift; echo "== $n $*"; /usr/bin/time -f '%e s %M KB' $B "$@" --u16 --size2 --profile 2>&1 | grep -E "^G = |live layers|peak|rror|panic| s [0-9]+ KB"; }
one sq8y 8 $M/sq8y/arr.bin --arrin $M/sq8y/arr.bin --smin 32640 --dup 10 --hcap 160
one uni8q 8 $M/uni8q/arr.bin --arrin $M/uni8q/arr.bin --smin 31744 --dup 10 --hcap 160
one st11k 6 $M/st11k/arr.bin --arrin $M/st11k/arr.bin --smin 28928 --target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.5
one uni6x 6 $M/uni6x/arr.bin --arrin $M/uni6x/arr.bin --smin 30720 --dup 10 --hcap 80
one st13c 6 $M/st13c/arr.bin --arrin $M/st13c/arr.bin --smin 23552 --target 13 --scap 25088 --dup 9 --hcap 80
one st12i 6 $M/st12i/arr.bin --arrin $M/st12i/arr.bin --smin 26880 --target 12 --scap 29184 --dup 8 --hcap 80
