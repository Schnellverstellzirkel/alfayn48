import sys
def show(h):
    x=int(h,16); v=[(x>>(4*i))&15 for i in range(16)]
    return '\n'.join(' '.join(f"{(1<<e) if e else '.':>5}" for e in v[4*r:4*r+4]) for r in range(4))
for h in sys.argv[1:]: print(h); print(show(h)); print()
