exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/resid_first.py').read().split('LOCN = ')[0])
top = -np.sort(-E, axis=1)[:, :4]; r1 = O[:, 0, :]
cA = corner & (r1 == top).all(1)
cB = corner & (r1[:, :3] == top[:, :3]).all(1) & (r1[:, 3] != top[:, 3])
cC = corner & (r1[:, :2] == top[:, :2]).all(1) & (r1[:, 2] != top[:, 2])
cD = corner & ~(cA | cB | cC)
plug = r1[:, 3]
for lo, hi in ((16384, 28672), (28672, 30720), (30720, 31744), (31744, 32768)):
    B0 = (s >= lo) & (s < hi); CUR = B0 & full
    print(f"\ntile sum {lo} to {hi}: row 1 against the four largest tiles (cornered boards)")
    for nm, c in (('row 1 = the four largest in order', cA), ('three largest, then a plug', cB), ('  plug 2 or 4', cB & (plug <= 2)), ('  plug 8 to 64', cB & (plug >= 3) & (plug <= 6)), ('  plug 128 up', cB & (plug >= 7)), ('two largest only', cC), ('other', cD)):
        line('full: ' + nm, CUR & c)
        first('first full board: ' + nm, B0 & full & c)
        first('first board (any): ' + nm, B0 & (full | samp) & c)
