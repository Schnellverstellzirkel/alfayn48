#!/bin/bash
exec strace -f -c -o $STOUT -- $BINX "$@"
