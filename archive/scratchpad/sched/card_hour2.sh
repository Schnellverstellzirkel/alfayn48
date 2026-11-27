O=$1; end=$(( $(date +%s) + 3600 )); : > $O
while [ $(date +%s) -lt $end ]; do echo "$(date +%H:%M:%S) $(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) $(awk '/MemAvailable/{printf "%.1f", $2/1048576}' /proc/meminfo) $(nvidia-smi --query-compute-apps=pid --format=csv,noheader | wc -l)" >> $O; sleep 20; done
awk '{u+=$2; n++; if(min==""||$3<min)min=$3; if($2<85)lo++} END{printf "card mean %.1f%% over %d samples, %d%% of samples under 85, min MemAvailable %.1f GB\n", u/n, n, 100*lo/n, min}' $O
awk '{k=substr($1,1,4); s[k]+=$2; c[k]++} END{for(k in s) printf "%s0 %.1f\n", k, s[k]/c[k]}' $O | sort
awk '{c[$4]++; s[$4]+=$2} END{for(k in c) printf "%s card processes: %d samples, mean %.1f%%\n", k, c[k], s[k]/c[k]}' $O
