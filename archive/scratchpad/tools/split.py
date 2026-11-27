import sys, subprocess, collections, re
binp, data = sys.argv[1], sys.argv[2]
nm = {}
for l in subprocess.run(["nm", "-C", binp], capture_output=True, text=True).stdout.splitlines():
    p = l.split(None, 2)
    if len(p) == 3 and p[1] in "tT": nm.setdefault(p[2], int(p[0], 16))
cnt = collections.Counter(); tot = 0
out = subprocess.run(["perf", "script", "-i", data, "-F", "ip,sym,symoff"], capture_output=True, text=True).stdout
for l in out.splitlines():
    m = re.match(r"\s*([0-9a-f]+)\s+(.*)\+0x([0-9a-f]+)$", l)
    tot += 1
    if not m: cnt[None] += 1; continue
    s = m.group(2)
    if s in nm: cnt[nm[s] + int(m.group(3), 16)] += 1
    else: cnt[None] += 1
addrs = [a for a in cnt if a is not None]
r = subprocess.run(["addr2line", "-e", binp, "-i", "-f", "-C", "-a"] + [hex(a) for a in addrs], capture_output=True, text=True).stdout.splitlines()
# parse: line with 0x... starts a record, then pairs (function, file:line), innermost first
recs = {}; cur = None
for l in r:
    if l.startswith("0x"): cur = int(l, 16); recs[cur] = []
    else: recs[cur].append(l)
def short(fn): return re.sub(r"<([^<>]*)>", r"\1", fn)
groups = collections.Counter(); lines = collections.Counter(); inner = collections.Counter()
KEYS = ["tile_sum", "band", "stage_base", "idx8", "_pext_u64", "_mm_prefetch", "syms", "flip_h", "flip_v", "transpose", "v_batch", "Net>::v", "Tables>::mv", "count_empty", "flast", "fchance", "fbest"]
for a, n in cnt.items():
    if a is None: groups["(other symbols)"] += n; continue
    fr = recs.get(a, []); chain = [(fr[i], fr[i + 1]) for i in range(0, len(fr) - 1, 2)]
    names = [c[0] for c in chain]
    # the innermost frame that is one of the project's named functions
    g = None
    for nme in names:
        for k in KEYS:
            if nme.endswith(k) or (k in nme and k in ("Tables>::mv", "Net>::v")):
                g = k; break
        if g: break
    groups[g or names[-1] if names else "?"] += n
    # project source line: first frame whose file is in the crate
    pl = next((c[1] for c in chain if "/g2048/src/" in c[1]), chain[0][1] if chain else "?")
    lines[re.sub(r".*/g2048/src/", "", pl).split(" ")[0]] += n
print("samples", tot)
print("-- by innermost project function")
for k, n in groups.most_common(25): print(f"{100*n/tot:6.2f}%  {k}")
print("-- by project source line (inlined library code counted on the line that calls it)")
for k, n in lines.most_common(40): print(f"{100*n/tot:6.2f}%  {k}")
