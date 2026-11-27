import sys; sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/t70')
from evsim import Sim
s = Sim(sys.argv[1], '19:50')
s.add('net_d8', 'net', 1, 4, value=51, filler=True, r1=1.4, cmd=['runs/sched/d8two.sh', '8', '1', '2', '60', 'n1', 'n2', '1.5'])
s.add('u8x', 'math', 4, 10, dur=600, value=59, est=6000, r0=6.5, r1=6.5)
s.add('cardA', 'net', 1, 6, value=57, gpu=930, gshared='f94:5800', shared='f94:6', r1=2.2, card=678)
s.add('cardB', 'speed', 1, 6, value=55, gpu=930, gshared='f94:5800', shared='f94:6', r1=2.2, card=584)
s.add('cardC', 'speed', 1, 6, value=55, gpu=930, gshared='f94:5800', shared='f94:6', r1=2.2, card=584)
s.run_until('19:58'); s.show('after the warm-up ')
