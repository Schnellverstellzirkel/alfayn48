import re, sys
S = sys.argv[1]; rows = []
for l in open(S + '/cost2.log'):
    f = [x.strip() for x in l.split('|')]
    name, games, cpu, moves, ms = f[0], f[1], f[2], f[3], f[4]
    m = re.search(r'([\d.]+) nodes expanded, ([\d.]+) answered by the table, ([\d.]+) leaves asked, ([\d.]+) nodes cut', l)
    cnt = f"{float(m.group(1)):,.0f} expanded, {float(m.group(3)):,.0f} leaves, {float(m.group(4)):,.0f} cut" if m else "exact look-ahead"
    rows.append((name, cpu.replace(' CPU s per game', ''), moves.replace(' moves per game', ''), ms.replace(' ms per move', ''), cnt))
order = lambda r: (0 if r[0].startswith('v30') else 1, 0 if 'exact' in r[0] else 1, r[0])
out = "| look-ahead | CPU s per game | moves per game | ms per move | per move |\n|---|---|---|---|---|\n"
for r in sorted(rows, key=order): out += f"| {r[0]} | {r[1]} | {int(r[2]):,} | {r[3]} | {r[4]} |\n"
p = 'SPEED.md'; s = open(p).read(); assert s.count('COSTTABLE') == 1; open(p, 'w').write(s.replace('COSTTABLE', out.rstrip('\n'))); print(out)
