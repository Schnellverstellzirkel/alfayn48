#!/usr/bin/env python3
"""armtest.py: a paired test of extra exact tables against the stack6 control (merge-back fork, runs/forkwin.sh).

  python3 runs/armtest.py NAME --lo LO [--hi 32768] [--tables DIR ...] [--base runs/player_stack6.conf] [--seed 1] [--games 4000] [--value 74]

Writes M/work_1128/conf_NAME.conf: BASE with the tables put first in UMASK (their order), the uni8q guard and G2048_MSTORE index moved
to uni8q's new place; writes M/work_1128/NAME_run.sh (4 chunks of 1,000 games of SEED through forkwin.sh, then forkpair.py and luckfit.py
against out/fork/stack6_empty_4000_SEED.out) and queues it on the planner as a card job. The result is in M/work_1128/NAME.out.txt.
Tables already in BASE stay where they are after the new ones.
"""
import argparse, os, re, subprocess

M = '/mnt/steamlibrary/g2048math'
G = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W = f'{M}/work_1128'


def main():
    p = argparse.ArgumentParser()
    p.add_argument('name')
    p.add_argument('--lo', type=int, required=True)
    p.add_argument('--hi', type=int, default=32768)
    p.add_argument('--tables', nargs='*', default=[])
    p.add_argument('--base', default=os.path.join(G, 'runs/player_stack6.conf'))
    p.add_argument('--seed', type=int, default=1)
    p.add_argument('--games', type=int, default=4000)
    p.add_argument('--value', type=int, default=74)
    a = p.parse_args()
    s = open(a.base).read()
    m = re.search(r'UMASK=\(\n', s)
    entries = ''.join(f'  "{t}"\n' for t in a.tables)
    s = s[:m.end()] + entries + s[m.end():]
    # uni8q's place: the guard line and the mask-store index name it
    g = re.search(r'UMASK\[(\d+)\]\}"\)" = uni8q', s)
    old = int(g.group(1))
    new = old + len(a.tables)
    s = s.replace(f'UMASK[{old}]', f'UMASK[{new}]').replace(f'u8m_CD.cs:{old}', f'u8m_CD.cs:{new}')
    conf = f'{W}/conf_{a.name}.conf'
    open(conf, 'w').write(s)
    ctl = f'{G}/out/fork/stack6_empty_4000_{a.seed}.out'
    chunks = list(range(0, a.games, 1000))
    run = f'''#!/bin/bash
G={G}; M={M}; W=$M/work_1128/play_{a.name}; C={ctl}; CONF={conf}
mkdir -p $W; cd $G; export G2048_ALLOCWAIT=900 G2048_GPUCHUNK=65536
for f in {' '.join(map(str, chunks))}; do o=$W/c_$f
  [ -s $o.out ] && [ "$(wc -l < $o.out)" = 1000 ] && continue
  t1=$(date +%s); bash runs/forkwin.sh $CONF {a.seed} {a.lo} {a.hi} $o.out 1000 $f > $o.run 2>&1; rc=$?
  echo "{a.name}: games $f..$((f+999)) rc=$rc wins=$(awk '{{w+=$1}} END{{print w}}' $o.out) vs ctrl=$(sed -n "$((f+1)),$((f+1000))p" $C | awk '{{w+=$1}} END{{print w}}') in $(($(date +%s)-t1))s ($(date +%H:%M))"
  [ "$rc" = 0 ] || exit 1
done
for f in {' '.join(map(str, chunks))}; do cat $W/c_$f.out; done > $W/{a.name}.out
python3 runs/forkpair.py $C $W/{a.name}.out
python3 runs/luckfit.py $C --pair $W/{a.name}.out
'''
    sh = f'{W}/{a.name}_run.sh'
    open(sh, 'w').write(run)
    os.chmod(sh, 0o755)
    q = ['python3', f'{G}/runs/q.py', 'add', f'math_arm_{a.name}', '--cores', '1', '--ram', '8', '--gpu', '600', '--value', str(a.value),
         '--out', f'{W}/{a.name}.out.txt', '--err', f'{W}/{a.name}.out.txt', '--', 'bash', sh]
    print(subprocess.run(q, capture_output=True, text=True, cwd=G).stdout.strip())


if __name__ == '__main__':
    main()
