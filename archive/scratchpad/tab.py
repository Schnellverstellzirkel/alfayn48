import re,sys
for f in sys.argv[1:]:
    for l in open(f):
        if l.startswith('=='): print(l.strip()); continue
        if not l.startswith('RESULT'): 
            if l.strip(): print('   ??', l.strip()[:150])
            continue
        if 'cpu_ns' not in l: print('  ', l.strip()[7:160]); continue
        t=l.split()
        part=t[1]; size=t[2].split('=')[1]; dist=t[3]; huge=t[4].split('=')[1]; name=t[5]
        kv=dict(x.split('=',1) for x in t[6:] if '=' in x)
        extra=' '.join(f"{k}={kv[k]}" for k in ('tableB/rec','passes','hist_ns','scatter_ns','bucket_ns','maxbucket','storeB/rec','bytes_per_key','bits_per_key','sort_ns','join_ns','load','rbits','kb','prefix_bits','low_bits','ok') if k in kv)
        print(f"{part:5} {size:4} {dist:4} H{huge} {name:13} Mps={float(kv['Mps_thread']):8.2f} ns={float(kv['cpu_ns']):8.2f} sys={float(kv.get('sys_ns','nan')):6.2f} cyc={float(kv['cyc']):7.1f} miss={float(kv['miss']):6.3f} xB={float(kv['extraB']):5.2f} oth={kv.get('other','?'):4} thp={kv.get('thp','?'):12} {extra}")
