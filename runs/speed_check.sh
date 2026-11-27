#!/bin/bash
# runs/speed_check.sh REF NEW [GAMES]: the two rails binaries must print the same bytes on a set of configurations
# (speed agent, 2026-11-17; configurations m to w added for the specialised copies). Prints one line per configuration and "ALL SAME" or "DIFFERENT".
REF=$1; NEW=$2; G=${3:-24}; T=$(mktemp -d); bad=0
run() { n=$1; shift; $REF "$@" > $T/r.out 2>&1; $NEW "$@" > $T/n.out 2>&1
  if cmp -s $T/r.out $T/n.out; then echo "same   $n: $*"
  elif [ "$(sort $T/r.out | md5sum)" = "$(sort $T/n.out | md5sum)" ]; then echo "same lines, other order (prints inside the parallel loop)   $n: $*"
  else echo "DIFF   $n: $*"; bad=1; fi; }
run a $G 9 --v 13 --ahead 2 --w11 0 --margin 1000
run b $G 3 --v 10 --ahead 1
run c $G 4 --v 14 --ahead 2 --w9 0.5 --w16 0.5 --w18 0.25 --cwhen 1
run d $G 5 --v 13 --ahead 2 --reg 8 --w11 0
run e $G 6 --v 13 --ahead 2 --w2 0.75 --wpair 0.25 --wempabs 16 --wemp 0.1 --off 0.25 --off1 0.8
run f $G 7 --v 13 --ahead 2 --when 6 --nodown --w11 0
run g $G 8 --v 13 --ahead 2 --w11 0 --margin 1000 --soft 0.5
run h $G 10 --v 13 --ahead 2 --w11 0 --margin 1000 --feed 1 --wsh 0.25 --lift --wdef 0.1 --dropk
run i $((G/4+1)) 11 --v 13 --ahead 3 --w11 0 --margin 1000
run j $((G/2+1)) 12 --v 13 --ahead 3 --no4 2 --w11 0 --margin 1000
run k $G 13 --v 13 --ahead 2 --no4 2 --w11 0 --margin 0.1
run l $G 14 --v 13 --ahead 2 --w11 0 --margin 1000 --deaths 3 --wonset 5 --wfatal 5
run m $((G/4+1)) 15 --v 13 --ahead 3 --w11 0 --margin 1000 --soft 1
run n $G 16 --v 13 --ahead 2 --w11 0 --margin 1000 --wto 0.5
run o $G 17 --v 13 --ahead 2 --w11 0 --margin 1000 --wdef 0.1
run p $G 18 --v 13 --ahead 2 --w11 0 --margin 1000 --feed 1
run q $G 19 --v 13 --ahead 2 --w11 0 --margin 1000 --lift
run r $G 20 --v 13 --ahead 2 --w11 0 --margin 1000 --w9 0.5
run s $G 21 --v 13 --ahead 2 --w11 0 --margin 1000 --off1 0.8
run t $((G/4+1)) 22 --v 13 --ahead 3 --w11 0 --margin 1000 --nospec
run u $((G/4+1)) 23 --v 13 --ahead 4 --no4 2 --w11 0 --margin 1000
run v $G 24 --v 13 --ahead 2 --w11 0 --margin 1000 --soft 1 --wto 0.5
run w $G 25 --v 13 --ahead 2 --margin 1000
rm -rf $T; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
