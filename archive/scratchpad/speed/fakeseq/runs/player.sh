G=$1; OUT=$3; shift 4; f=0; while [ $# -gt 0 ]; do [ "$1" = --first ] && f=$2; shift; done; [ -n "$OLD" ] && f=0
: > $OUT; for ((i=f;i<f+G;i++)); do echo "game $i" >> $OUT; done
