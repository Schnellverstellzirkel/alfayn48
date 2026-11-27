# compare the runtime and learned memory tables of two planner files on a copy of the live ledger and jobs
import importlib.util, json, os, sys
os.environ['G2048_Q'] = sys.argv[3]
def load(p, name):
    sp = importlib.util.spec_from_file_location(name, p); m = importlib.util.module_from_spec(sp); sp.loader.exec_module(m); return m
a, b = load(sys.argv[1], 'qa'), load(sys.argv[2], 'qb')
jobs = [j for j in json.load(open(sys.argv[3] + '/jobs.json')) if isinstance(j, dict)]
ra, rb = a.runtime_table(), b.runtime_table()
la, lb = a.learned_table(jobs), b.learned_table(jobs)
print('runtime keys', len(ra), '->', len(rb))
for k in sorted(set(ra) | set(rb)):
    if ra.get(k) != rb.get(k): print('  rt', k[:110], ra.get(k), '->', rb.get(k))
print('learned keys', len(la), '->', len(lb))
for k in sorted(set(la) | set(lb), key=str):
    if la.get(k) != lb.get(k): print('  mem', str(k)[:110], la.get(k), '->', lb.get(k))
