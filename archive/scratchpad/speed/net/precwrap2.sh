#!/bin/bash
exec perf record -F 1999 -o $PROUT -- $BINX "$@"
