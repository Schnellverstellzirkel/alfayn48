#!/bin/bash
# usage: get.sh name url [name url ...]; saves into pdf/ and converts PDFs to text
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r2_gpu/pdf
UA="Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0"
while [ $# -ge 2 ]; do
  n="$1"; u="$2"; shift 2
  ( curl -sL -m 90 -A "$UA" -o "$D/$n" "$u"; t=$(file -b "$D/$n" | cut -c1-40); 
    if [[ "$t" == PDF* ]]; then pdftotext -layout "$D/$n" "$D/${n%.*}.txt" 2>/dev/null; echo "$n: $t, $(wc -l < "$D/${n%.*}.txt") lines"; else echo "$n: $t, $(wc -c < "$D/$n") bytes"; fi ) &
done
wait
