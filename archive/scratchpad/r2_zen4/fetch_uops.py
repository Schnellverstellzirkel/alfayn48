import sys, re, subprocess, os, html
names = sys.argv[2:]
outdir = sys.argv[1]
for n in names:
    p = os.path.join(outdir, n + ".html")
    if not os.path.exists(p) or os.path.getsize(p) < 500:
        r = subprocess.run(["curl","-sS","-m","30","-o",p,"-w","%{http_code}","https://uops.info/html-instr/%s.html" % n],capture_output=True,text=True)
        code = r.stdout.strip()
        if code != "200":
            print("%-40s HTTP %s" % (n, code)); 
            try: os.remove(p)
            except: pass
            continue
    s = open(p, encoding="utf-8", errors="replace").read()
    m = re.search(r'<h2 id="ZEN4">.*?</h2>(.*?)(?=<hr>|<h2 id=|$)', s, re.S)
    if not m:
        print("%-40s no ZEN4 section" % n); continue
    t = m.group(1)
    t = re.sub(r'<li>', '\n', t)
    t = re.sub(r'<[^>]+>', ' ', t)
    t = html.unescape(t)
    lines = [re.sub(r'\s+', ' ', l).strip() for l in t.split('\n')]
    lines = [l for l in lines if l and l not in ("Measurements","Latencies","Throughput")]
    print("%-40s %s" % (n, " | ".join(lines)))
