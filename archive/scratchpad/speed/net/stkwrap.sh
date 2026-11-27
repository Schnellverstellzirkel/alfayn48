#!/bin/bash
exec strace -f -k -e trace=clock_gettime -o $STOUT -- $BINX "$@"
