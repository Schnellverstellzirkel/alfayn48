O=$1; end=$(( $(date +%s) + 3600 )); : > $O
while [ $(date +%s) -lt $end ]; do echo "$(date +%H:%M:%S) $(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits) $(awk '/MemAvailable/{printf "%.1f", $2/1048576}' /proc/meminfo) $(nvidia-smi --query-compute-apps=pid --format=csv,noheader | wc -l)" >> $O; sleep 20; done
awk '{u+=$2; n++; if(min==""||$3<min)min=$3; if($2<85)lo++} END{printf "card mean %.1f%% over %d samples, %d%% of samples under 85, min MemAvailable %.1f GB\n", u/n, n, 100*lo/n, min}' $O
awk '{h=substr($1,1,5); s[substr(h,1,4)]+=$2; c[substr(h,1,4)]++} END{for(k in s) printf "%s0 %.1f\n", k, s[k]/c[k]}' $O | sort
