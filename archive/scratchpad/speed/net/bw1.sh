#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
cd /home/amipo/workspace/Glass-of-water/g2048
C=$(taskset -pc $$ | sed 's/.*: //'); ALL=$(python3 -c "
s='$C'; r=[]
for p in s.split(','):
  a,_,b=p.partition('-'); r+=list(range(int(a),int(b or a)+1))
print(' '.join(map(str,r)))"); set -- $ALL; FL="$1,$2"; ST="$3,$4,$5"
echo "bw1: job cores $C, flight on $FL, stream on $ST, card $(nvidia-smi --query-compute-apps=pid --format=csv,noheader | tr '\n' ' ')" >> $N/deep.log
L="taskset -c $FL target_speed/release/luck"
LUCK="$L" PLY=4 TMO=90 $N/deep4.sh bw1alone_a 64 3 $D --gpuflight 256
taskset -c $ST $N/stream 3 75 2>> $N/deep.log & SP=$!
sleep 2; LUCK="$L" PLY=4 TMO=90 $N/deep4.sh bw1beside 64 3 $D --gpuflight 256
kill $SP 2>/dev/null; wait $SP 2>/dev/null
LUCK="$L" PLY=4 TMO=90 $N/deep4.sh bw1alone_b 64 3 $D --gpuflight 256
